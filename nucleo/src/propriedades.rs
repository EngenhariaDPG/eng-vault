//! Propriedades dos documentos e código automático (etapa 2 do `docs/roteiro-vault.md`).
//!
//! Cada artefato tem: código (ex.: `DPG-RIG-0012`), título, tipo, disciplina, cliente, obra, ART e
//! propriedades livres. Cada "Salvar" grava um evento com o conjunto inteiro em
//! `ENGVAULT_DATA/properties/<event_id>.json`; vale o mais recente.
//!
//! Regras (como no Autodesk Vault):
//! - O **código** é gerado uma vez e não muda mais (é a identidade do documento na lista mestra).
//! - Fora de "Em trabalho" as propriedades ficam travadas, **exceto** no primeiro preenchimento —
//!   para cadastrar documentos que já estavam liberados antes desta versão.
//! - Dois computadores offline podem gerar o mesmo código; a tela mostra "código repetido" e o
//!   usuário corrige no que estiver errado (abrindo nova revisão, se necessário).

use crate::{
    ciclo,
    config::{self, Configuracao},
    projeto,
};
use anyhow::{anyhow, Result};
use chrono::{DateTime, Datelike, Utc};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
};
use uuid::Uuid;

/// As propriedades de um documento.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Propriedades {
    /// Código do documento (`None` até ser gerado).
    pub codigo: Option<String>,
    /// Título do documento (ex.: "Plano de rigging — içamento da torre").
    pub titulo: String,
    /// Sigla do tipo (ver [`config::TipoDocumento`]); vazio = sem tipo.
    pub tipo: String,
    /// Disciplina (mecânica, estrutural, elétrica, segurança…).
    pub disciplina: String,
    /// Cliente.
    pub cliente: String,
    /// Obra / local.
    pub obra: String,
    /// Número da ART.
    pub art: String,
    /// Propriedades livres (nome → valor).
    pub extras: BTreeMap<String, String>,
}

/// Um evento de propriedades (imutável): o conjunto inteiro no momento.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventoPropriedades {
    /// Versão do formato.
    pub schema_version: u32,
    /// Identificador do evento (nome do arquivo).
    pub event_id: Uuid,
    /// Artefato.
    pub artifact_id: Uuid,
    /// Posição no histórico (1, 2, 3…).
    pub sequence: u32,
    /// As propriedades.
    #[serde(flatten)]
    pub propriedades: Propriedades,
    /// Quem salvou.
    pub autor: String,
    /// Observação (opcional).
    pub nota: String,
    /// Quando (UTC).
    pub created_at: DateTime<Utc>,
}

/// Propriedades atuais de um artefato e o histórico delas (em ordem).
pub fn atuais(
    eventos: &[EventoPropriedades],
    artifact_id: Uuid,
) -> (Propriedades, Vec<EventoPropriedades>) {
    let mut h: Vec<EventoPropriedades> = eventos
        .iter()
        .filter(|e| e.artifact_id == artifact_id)
        .cloned()
        .collect();
    h.sort_by(|a, b| {
        a.sequence
            .cmp(&b.sequence)
            .then(a.created_at.cmp(&b.created_at))
            .then(a.event_id.cmp(&b.event_id))
    });
    let atual = h.last().map(|e| e.propriedades.clone()).unwrap_or_default();
    (atual, h)
}

/// Códigos usados por mais de um artefato (gerados ao mesmo tempo em computadores offline).
pub fn codigos_repetidos(p: &projeto::LoadedProject) -> HashSet<String> {
    let mut contagem: HashMap<String, usize> = HashMap::new();
    for a in &p.artifacts {
        if let Some(c) = atuais(&p.properties, a.id).0.codigo {
            *contagem.entry(c).or_default() += 1;
        }
    }
    contagem
        .into_iter()
        .filter(|(_, n)| *n > 1)
        .map(|(c, _)| c)
        .collect()
}

/// Gera o próximo código para o `tipo`, olhando os códigos que já existem.
///
/// O modelo é montado com prefixo, tipo e ano; o `{SEQ}` vira o maior número já usado com o mesmo
/// começo e fim, mais um. Assim a sequência é por tipo (e por ano, se o modelo tiver `{ANO}`).
pub fn gerar_codigo(
    cfg: &Configuracao,
    tipo: &str,
    existentes: &[String],
    agora: DateTime<Utc>,
) -> Result<String> {
    // a categoria pode ter modelo próprio (etapa 3); senão, vale o do projeto
    let modelo = cfg.modelo_do_tipo(tipo);
    if modelo.contains("{TIPO}") && tipo.is_empty() {
        return Err(anyhow!(
            "Escolha o tipo do documento antes de gerar o código."
        ));
    }
    let montado = modelo
        .replace("{PREFIXO}", &cfg.dados.prefixo)
        .replace("{TIPO}", tipo)
        .replace("{ANO}", &agora.year().to_string());
    // separa o que vem antes e depois do {SEQ} ou {SEQ:n}
    let ini = montado
        .find("{SEQ")
        .ok_or_else(|| anyhow!("O modelo do código não tem {{SEQ}}."))?;
    let fim = ini
        + montado[ini..]
            .find('}')
            .ok_or_else(|| anyhow!("Marcador {{SEQ}} sem fechar no modelo."))?;
    let digitos: usize = montado[ini + 4..fim]
        .strip_prefix(':')
        .map(|n| n.parse().unwrap_or(4))
        .unwrap_or(4)
        .clamp(1, 9);
    let (antes, depois) = (&montado[..ini], &montado[fim + 1..]);
    let maior = existentes
        .iter()
        .filter(|c| {
            c.len() > antes.len() + depois.len() && c.starts_with(antes) && c.ends_with(depois)
        })
        .filter_map(|c| c[antes.len()..c.len() - depois.len()].parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    Ok(format!("{antes}{:0digitos$}{depois}", maior + 1))
}

/// Salva as propriedades de um artefato. `gerar_codigo` = gerar o código agora, se ainda não tem.
///
/// O código informado em `novas` é ignorado: ele só nasce por [`gerar_codigo`] e não muda depois.
pub fn salvar(
    root: &Path,
    artifact_id: Uuid,
    novas: Propriedades,
    gerar: bool,
    autor: &str,
    nota: &str,
) -> Result<EventoPropriedades> {
    if autor.trim().is_empty() {
        return Err(anyhow!(
            "Informe o responsável antes de salvar as propriedades."
        ));
    }
    let p = projeto::open_project(root)?;
    if !p.artifacts.iter().any(|a| a.id == artifact_id) {
        return Err(anyhow!("Artefato não encontrado no projeto."));
    }
    let cfg = config::atual(&p.configuration);
    let (atual, historico) = atuais(&p.properties, artifact_id);
    let estado = ciclo::ciclo_de(&p.lifecycle, artifact_id).estado;
    if !estado.aceita_versao() && !historico.is_empty() {
        return Err(anyhow!(
            "O documento está {}: propriedades travadas. Volte para Em trabalho (ou abra nova revisão) para alterar.",
            estado.rotulo()
        ));
    }
    // limpa e confere
    let limpa = |s: String| s.trim().to_owned();
    let mut props = Propriedades {
        codigo: atual.codigo.clone(),
        titulo: limpa(novas.titulo),
        tipo: limpa(novas.tipo).to_uppercase(),
        disciplina: limpa(novas.disciplina),
        cliente: limpa(novas.cliente),
        obra: limpa(novas.obra),
        art: limpa(novas.art),
        extras: novas
            .extras
            .into_iter()
            .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
            .filter(|(k, _)| !k.is_empty())
            .collect(),
    };
    if !props.tipo.is_empty() && !cfg.dados.tipos.iter().any(|t| t.sigla == props.tipo) {
        return Err(anyhow!(
            "O tipo {} não existe nas configurações do projeto.",
            props.tipo
        ));
    }
    if atual.codigo.is_some() && atual.tipo != props.tipo && !atual.tipo.is_empty() {
        return Err(anyhow!(
            "O código {} já foi gerado com o tipo {}: o tipo não muda mais.",
            atual.codigo.unwrap_or_default(),
            atual.tipo
        ));
    }
    if props.codigo.is_none() && gerar {
        let existentes: Vec<String> = p
            .artifacts
            .iter()
            .filter_map(|a| atuais(&p.properties, a.id).0.codigo)
            .collect();
        props.codigo = Some(gerar_codigo(&cfg, &props.tipo, &existentes, Utc::now())?);
    }
    if props == atual && !historico.is_empty() {
        return Err(anyhow!("Nada mudou nas propriedades."));
    }
    let evento = EventoPropriedades {
        schema_version: projeto::SCHEMA_VERSION,
        event_id: Uuid::new_v4(),
        artifact_id,
        sequence: historico.last().map(|e| e.sequence + 1).unwrap_or(1),
        propriedades: props,
        autor: autor.trim().to_owned(),
        nota: nota.trim().to_owned(),
        created_at: Utc::now(),
    };
    projeto::write_json_atomic(
        &projeto::data_root(root)
            .join("properties")
            .join(format!("{}.json", evento.event_id)),
        &evento,
    )?;
    Ok(evento)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ciclo::{mudar_estado, Estado},
        config::{salvar as salvar_config, DadosConfiguracao},
        projeto::{add_artifact, initialize_project, open_project},
    };
    use chrono::TimeZone;
    use std::fs;

    fn cfg(modelo: &str) -> Configuracao {
        let mut c = Configuracao::padrao();
        c.dados.modelo_codigo = modelo.into();
        c
    }

    #[test]
    fn sequencia_por_tipo_e_ano() -> Result<()> {
        let agora = Utc.with_ymd_and_hms(2026, 12, 4, 10, 0, 0).unwrap();
        let ex = vec![
            "DPG-RIG-0001".into(),
            "DPG-RIG-0007".into(),
            "DPG-MEM-0003".into(),
            "XYZ".into(),
        ];
        assert_eq!(
            gerar_codigo(&cfg("{PREFIXO}-{TIPO}-{SEQ}"), "RIG", &ex, agora)?,
            "DPG-RIG-0008"
        );
        assert_eq!(
            gerar_codigo(&cfg("{PREFIXO}-{TIPO}-{SEQ}"), "LAU", &ex, agora)?,
            "DPG-LAU-0001"
        );
        let ano = vec!["DPG-2025-012".into()];
        assert_eq!(
            gerar_codigo(&cfg("{PREFIXO}-{ANO}-{SEQ:3}"), "", &ano, agora)?,
            "DPG-2026-001"
        );
        assert!(gerar_codigo(&cfg("{PREFIXO}-{TIPO}-{SEQ}"), "", &ex, agora).is_err());
        Ok(())
    }

    #[test]
    fn codigo_fixo_travas_e_primeiro_preenchimento() -> Result<()> {
        let t = tempfile::tempdir()?;
        let root = t.path().join("p");
        initialize_project(&root, "Teste")?;
        let arq = t.path().join("plano.pdf");
        fs::write(&arq, b"x")?;
        let id = add_artifact(&root, &arq, "DPG", "v1")?.artifact_id;
        // documento antigo, já liberado: o primeiro preenchimento é aceito
        mudar_estado(&root, id, Estado::Liberado, "DPG", "Emitido")?;
        let novas = Propriedades {
            titulo: "Plano de rigging".into(),
            tipo: "rig".into(),
            ..Default::default()
        };
        let e = salvar(&root, id, novas.clone(), true, "DPG", "")?;
        assert_eq!(e.propriedades.codigo.as_deref(), Some("DPG-RIG-0001"));
        // depois disso, travado enquanto liberado
        let mais = Propriedades {
            cliente: "INC".into(),
            ..novas.clone()
        };
        assert!(salvar(&root, id, mais.clone(), false, "DPG", "").is_err());
        mudar_estado(&root, id, Estado::EmTrabalho, "DPG", "Nova revisão")?;
        // o código não muda, nem o tipo
        let e = salvar(
            &root,
            id,
            Propriedades {
                codigo: Some("OUTRO".into()),
                ..mais
            },
            true,
            "DPG",
            "",
        )?;
        assert_eq!(e.propriedades.codigo.as_deref(), Some("DPG-RIG-0001"));
        assert!(salvar(
            &root,
            id,
            Propriedades {
                tipo: "MEM".into(),
                ..novas
            },
            false,
            "DPG",
            ""
        )
        .is_err());
        Ok(())
    }

    #[test]
    fn tipo_em_uso_nao_sai_da_configuracao_e_repetidos() -> Result<()> {
        let t = tempfile::tempdir()?;
        let root = t.path().join("p");
        initialize_project(&root, "Teste")?;
        let (a, b) = (t.path().join("a.dwg"), t.path().join("b.dwg"));
        fs::write(&a, b"a")?;
        fs::write(&b, b"b")?;
        let ia = add_artifact(&root, &a, "DPG", "v1")?.artifact_id;
        let ib = add_artifact(&root, &b, "DPG", "v1")?.artifact_id;
        salvar(
            &root,
            ia,
            Propriedades {
                tipo: "DES".into(),
                ..Default::default()
            },
            true,
            "DPG",
            "",
        )?;
        let mut sem_des = DadosConfiguracao::default();
        sem_des.tipos.retain(|t| t.sigla != "DES");
        assert!(salvar_config(&root, sem_des, "DPG").is_err());
        // simula o mesmo código gerado offline em outro computador
        let mut e = salvar(
            &root,
            ib,
            Propriedades {
                tipo: "DES".into(),
                ..Default::default()
            },
            false,
            "DPG",
            "",
        )?;
        e.event_id = Uuid::new_v4();
        e.sequence += 1;
        e.propriedades.codigo = Some("DPG-DES-0001".into());
        projeto::write_json_atomic(
            &projeto::data_root(&root)
                .join("properties")
                .join(format!("{}.json", e.event_id)),
            &e,
        )?;
        assert!(codigos_repetidos(&open_project(&root)?).contains("DPG-DES-0001"));
        Ok(())
    }
}
