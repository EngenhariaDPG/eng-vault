//! Ciclo de vida dos artefatos e revisão formal (etapa 1 do `docs/roteiro-vault.md`).
//!
//! Como no Autodesk Vault, cada artefato tem um **estado**:
//!
//! ```text
//! Em trabalho ──► Em revisão ──► Liberado ──► Obsoleto
//!      ▲              │              │            │
//!      └──────────────┴──────────────┴────────────┘  (voltar / abrir nova revisão / reativar)
//! ```
//!
//! - Só **Em trabalho** aceita versão nova. Em revisão, Liberado e Obsoleto ficam travados.
//! - **Liberar** dá à versão atual a revisão formal seguinte, no padrão do projeto
//!   (Rev. 0, Rev. 1… ou Rev. A, Rev. B…, ver `config.rs`).
//! - Liberado → Em trabalho é "abrir nova revisão": a próxima liberação recebe o número seguinte.
//!
//! Os eventos ficam em `ENGVAULT_DATA/lifecycle/<event_id>.json` e nunca são editados. Sem eventos,
//! o artefato está Em trabalho. Duas mudanças concorrentes (dois computadores offline) partindo do
//! mesmo evento marcam o ciclo como divergente.

use crate::{
    config::{self, CicloCategoria},
    projeto, propriedades, reserva,
};
use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

/// Estado do artefato no ciclo de vida.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    /// Em elaboração: aceita versões novas.
    EmTrabalho,
    /// Aguardando conferência: travado para alterações.
    EmRevisao,
    /// Emitido com revisão formal: travado.
    Liberado,
    /// Fora de uso: travado.
    Obsoleto,
}

impl Estado {
    /// Todos os estados, na ordem do caminho normal.
    pub const TODOS: [Self; 4] = [
        Self::EmTrabalho,
        Self::EmRevisao,
        Self::Liberado,
        Self::Obsoleto,
    ];

    /// Nome do estado em português.
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::EmTrabalho => "Em trabalho",
            Self::EmRevisao => "Em revisão",
            Self::Liberado => "Liberado",
            Self::Obsoleto => "Obsoleto",
        }
    }

    /// Regra de transição (sem ficar no mesmo estado: toda mudança é uma mudança de verdade).
    pub fn pode_ir_para(self, para: Self) -> bool {
        use Estado::*;
        matches!(
            (self, para),
            (EmTrabalho, EmRevisao)
                | (EmTrabalho, Liberado)   // escritório de uma pessoa: liberar direto
                | (EmTrabalho, Obsoleto)
                | (EmRevisao, EmTrabalho)  // reprovado na conferência
                | (EmRevisao, Liberado)
                | (Liberado, EmTrabalho)   // abrir nova revisão
                | (Liberado, Obsoleto)
                | (Obsoleto, EmTrabalho) // reativar
        )
    }

    /// Estados para onde se pode ir a partir deste (a tela só oferece estes).
    pub fn permitidos(self) -> Vec<Self> {
        Self::TODOS
            .into_iter()
            .filter(|p| self.pode_ir_para(*p))
            .collect()
    }

    /// Estados permitidos levando em conta a categoria do documento (etapa 3):
    /// - [`CicloCategoria::SemCiclo`]: nenhum (o documento não tem ciclo de vida);
    /// - [`CicloCategoria::ComRevisao`]: não libera direto de Em trabalho (conferência obrigatória);
    /// - [`CicloCategoria::Simples`]: os de [`Estado::permitidos`].
    pub fn permitidos_na_categoria(self, categoria: CicloCategoria) -> Vec<Self> {
        match categoria {
            CicloCategoria::SemCiclo => Vec::new(),
            CicloCategoria::ComRevisao => self
                .permitidos()
                .into_iter()
                .filter(|p| !(self == Estado::EmTrabalho && *p == Estado::Liberado))
                .collect(),
            CicloCategoria::Simples => self.permitidos(),
        }
    }

    /// `true` se o artefato aceita versão nova neste estado.
    pub fn aceita_versao(self) -> bool {
        self == Self::EmTrabalho
    }
}

/// Uma mudança de estado (imutável).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventoCiclo {
    /// Versão do formato.
    pub schema_version: u32,
    /// Identificador do evento (nome do arquivo).
    pub event_id: Uuid,
    /// Artefato que mudou de estado.
    pub artifact_id: Uuid,
    /// Posição no ciclo do artefato (1, 2, 3…).
    pub sequence: u32,
    /// Evento anterior do ciclo (`None` no primeiro).
    pub parent_event_id: Option<Uuid>,
    /// Estado antes da mudança.
    pub de: Estado,
    /// Estado depois da mudança.
    pub para: Estado,
    /// Versão do artefato no momento da mudança (a liberada, quando `para` = Liberado).
    pub revision_id: Uuid,
    /// Revisão formal dada na liberação ("0", "1"…); `None` nas outras mudanças.
    pub revisao_formal: Option<String>,
    /// Quem mudou o estado.
    pub autor: String,
    /// Justificativa (obrigatória).
    pub nota: String,
    /// Quando (UTC).
    pub created_at: DateTime<Utc>,
}

/// O ciclo de vida de um artefato, calculado dos eventos.
#[derive(Debug, Clone, Serialize)]
pub struct CicloArtefato {
    /// Estado atual.
    pub estado: Estado,
    /// Última revisão formal dada (ex.: "1"), mesmo que depois tenha aberto nova revisão.
    pub revisao_formal: Option<String>,
    /// Versão que recebeu a última revisão formal.
    pub versao_liberada: Option<Uuid>,
    /// Há mudanças concorrentes partindo do mesmo evento.
    pub divergente: bool,
    /// Eventos em ordem.
    pub historico: Vec<EventoCiclo>,
}

/// Monta o ciclo de um artefato a partir de todos os eventos de ciclo do projeto.
pub fn ciclo_de(eventos: &[EventoCiclo], artifact_id: Uuid) -> CicloArtefato {
    let mut historico: Vec<EventoCiclo> = eventos
        .iter()
        .filter(|e| e.artifact_id == artifact_id)
        .cloned()
        .collect();
    historico.sort_by(|a, b| {
        a.sequence
            .cmp(&b.sequence)
            .then_with(|| a.created_at.cmp(&b.created_at))
            .then_with(|| a.event_id.cmp(&b.event_id))
    });
    // divergência: dois eventos com o mesmo pai (ou duas raízes)
    let mut pais = std::collections::HashMap::new();
    for e in &historico {
        *pais.entry(e.parent_event_id).or_insert(0usize) += 1;
    }
    let divergente = pais.values().any(|n| *n > 1);
    let ultima_liberacao = historico.iter().rev().find(|e| e.para == Estado::Liberado);
    CicloArtefato {
        estado: historico
            .last()
            .map(|e| e.para)
            .unwrap_or(Estado::EmTrabalho),
        revisao_formal: ultima_liberacao.and_then(|e| e.revisao_formal.clone()),
        versao_liberada: ultima_liberacao.map(|e| e.revision_id),
        divergente,
        historico,
    }
}

/// Muda o estado de um artefato.
///
/// Confere: artefato existe e tem versão; transição permitida; nenhuma reserva ativa (como no
/// Vault, arquivo reservado não muda de estado). Na liberação, dá a revisão formal seguinte.
pub fn mudar_estado(
    root: &Path,
    artifact_id: Uuid,
    para: Estado,
    autor: &str,
    nota: &str,
) -> Result<EventoCiclo> {
    if autor.trim().is_empty() {
        return Err(anyhow!("Informe o responsável pela mudança de estado."));
    }
    if nota.trim().is_empty() {
        return Err(anyhow!("Informe a justificativa da mudança de estado."));
    }
    let p = projeto::open_project(root)?;
    let artefato = p
        .artifacts
        .iter()
        .find(|a| a.id == artifact_id)
        .ok_or_else(|| anyhow!("Artefato não encontrado no projeto."))?;
    let versao = artefato
        .latest()
        .ok_or_else(|| anyhow!("O artefato não tem versões."))?;
    let ciclo = ciclo_de(&p.lifecycle, artifact_id);
    // regras da categoria do documento (etapa 3)
    let cfg = config::atual(&p.configuration);
    let tipo = propriedades::atuais(&p.properties, artifact_id).0.tipo;
    match cfg.ciclo_do_tipo(&tipo) {
        CicloCategoria::SemCiclo => {
            return Err(anyhow!(
                "Documentos da categoria {} não têm ciclo de vida: só versões.",
                cfg.nome_do_tipo(&tipo)
            ))
        }
        CicloCategoria::ComRevisao
            if ciclo.estado == Estado::EmTrabalho && para == Estado::Liberado =>
        {
            return Err(anyhow!(
                "Documentos da categoria {} precisam passar por Em revisão antes de liberar.",
                cfg.nome_do_tipo(&tipo)
            ))
        }
        _ => {}
    }
    if !ciclo.estado.pode_ir_para(para) {
        return Err(anyhow!(
            "Não é possível passar de {} para {}.",
            ciclo.estado.rotulo(),
            para.rotulo()
        ));
    }
    if let Some(r) = reserva::ativas(&p.reservations, artifact_id).first() {
        return Err(anyhow!(
            "O arquivo está reservado por {} desde {}. Devolva a reserva antes de mudar o estado.",
            r.autor,
            r.created_at.format("%d/%m/%Y %H:%M UTC")
        ));
    }
    // revisão formal no padrão da categoria (ou do projeto): 0, 1, 2… ou A, B, C…
    let padrao = cfg.padrao_do_tipo(&tipo);
    let revisao_formal = (para == Estado::Liberado).then(|| {
        let liberacoes = ciclo
            .historico
            .iter()
            .filter(|e| e.para == Estado::Liberado)
            .count();
        config::rotulo_revisao(padrao, liberacoes)
    });
    let anterior = ciclo.historico.last();
    let evento = EventoCiclo {
        schema_version: projeto::SCHEMA_VERSION,
        event_id: Uuid::new_v4(),
        artifact_id,
        sequence: anterior.map(|e| e.sequence + 1).unwrap_or(1),
        parent_event_id: anterior.map(|e| e.event_id),
        de: ciclo.estado,
        para,
        revision_id: versao.revision_id,
        revisao_formal,
        autor: autor.trim().to_owned(),
        nota: nota.trim().to_owned(),
        created_at: Utc::now(),
    };
    projeto::write_json_atomic(
        &projeto::data_root(root)
            .join("lifecycle")
            .join(format!("{}.json", evento.event_id)),
        &evento,
    )?;
    Ok(evento)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projeto::{add_artifact, add_revision, initialize_project};
    use std::fs;

    /// Projeto com um artefato de uma versão.
    fn projeto() -> Result<(
        tempfile::TempDir,
        std::path::PathBuf,
        std::path::PathBuf,
        Uuid,
    )> {
        let t = tempfile::tempdir()?;
        let root = t.path().join("p");
        let arq = t.path().join("planta.dwg");
        initialize_project(&root, "Teste")?;
        fs::write(&arq, b"v1")?;
        let v1 = add_artifact(&root, &arq, "DPG", "Primeira versão")?;
        Ok((t, root, arq, v1.artifact_id))
    }

    #[test]
    fn liberar_numera_revisoes_e_trava() -> Result<()> {
        let (_t, root, arq, id) = projeto()?;
        let e = mudar_estado(&root, id, Estado::Liberado, "DPG", "Emitido")?;
        assert_eq!(e.revisao_formal.as_deref(), Some("0"));
        // liberado não aceita versão nova
        fs::write(&arq, b"v2")?;
        let erro = add_revision(&root, id, None, &arq, "DPG", "x")
            .unwrap_err()
            .to_string();
        assert!(erro.contains("Liberado"), "{erro}");
        // abre nova revisão, altera e libera de novo: Rev. 1
        mudar_estado(
            &root,
            id,
            Estado::EmTrabalho,
            "DPG",
            "Comentário do cliente",
        )?;
        add_revision(&root, id, None, &arq, "DPG", "Ajuste")?;
        let e = mudar_estado(&root, id, Estado::Liberado, "DPG", "Reemitido")?;
        assert_eq!(e.revisao_formal.as_deref(), Some("1"));
        let p = projeto::open_project(&root)?;
        let c = ciclo_de(&p.lifecycle, id);
        assert_eq!(c.estado, Estado::Liberado);
        assert_eq!(c.revisao_formal.as_deref(), Some("1"));
        assert_eq!(
            c.versao_liberada,
            p.artifacts[0].latest().map(|v| v.revision_id)
        );
        assert!(!c.divergente);
        Ok(())
    }

    #[test]
    fn revisao_por_letras_segue_a_configuracao() -> Result<()> {
        let (_t, root, _arq, id) = projeto()?;
        let d = crate::config::DadosConfiguracao {
            padrao_revisao: crate::config::PadraoRevisao::Letras,
            ..Default::default()
        };
        crate::config::salvar(&root, d, "DPG")?;
        let e = mudar_estado(&root, id, Estado::Liberado, "DPG", "Emitido")?;
        assert_eq!(e.revisao_formal.as_deref(), Some("A"));
        Ok(())
    }

    #[test]
    fn regras_da_categoria() -> Result<()> {
        use crate::propriedades::{salvar, Propriedades};
        let (_t, root, _arq, id) = projeto()?;
        let mut d = config::DadosConfiguracao::default();
        for t in &mut d.tipos {
            match t.sigla.as_str() {
                "DES" => {
                    t.ciclo = CicloCategoria::ComRevisao;
                    t.padrao_revisao = Some(config::PadraoRevisao::Letras);
                }
                "ART" => t.ciclo = CicloCategoria::SemCiclo,
                _ => {}
            }
        }
        config::salvar(&root, d, "DPG")?;
        salvar(
            &root,
            id,
            Propriedades {
                tipo: "DES".into(),
                ..Default::default()
            },
            false,
            "DPG",
            "",
        )?;
        // com revisão obrigatória: não libera direto
        assert!(mudar_estado(&root, id, Estado::Liberado, "DPG", "x").is_err());
        mudar_estado(&root, id, Estado::EmRevisao, "DPG", "Conferência")?;
        let e = mudar_estado(&root, id, Estado::Liberado, "DPG", "Aprovado")?;
        assert_eq!(
            e.revisao_formal.as_deref(),
            Some("A"),
            "padrão da categoria"
        );
        assert_eq!(
            Estado::EmTrabalho.permitidos_na_categoria(CicloCategoria::ComRevisao),
            vec![Estado::EmRevisao, Estado::Obsoleto]
        );
        assert!(Estado::EmTrabalho
            .permitidos_na_categoria(CicloCategoria::SemCiclo)
            .is_empty());
        Ok(())
    }

    #[test]
    fn transicao_invalida_e_recusada() -> Result<()> {
        let (_t, root, _arq, id) = projeto()?;
        mudar_estado(&root, id, Estado::Obsoleto, "DPG", "Substituído")?;
        let erro = mudar_estado(&root, id, Estado::Liberado, "DPG", "x").unwrap_err();
        assert!(erro.to_string().contains("Não é possível"));
        Ok(())
    }

    #[test]
    fn estados_permitidos() {
        assert_eq!(
            Estado::EmRevisao.permitidos(),
            vec![Estado::EmTrabalho, Estado::Liberado]
        );
        assert!(Estado::EmTrabalho.aceita_versao());
        assert!(!Estado::EmRevisao.aceita_versao());
    }
}
