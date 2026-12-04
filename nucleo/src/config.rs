//! Configuração do projeto (etapas 2 e 3 do `docs/roteiro-vault.md`): prefixo e modelo do código
//! dos documentos, categorias (tipos de documento), padrão da revisão formal e cliente/obra padrão.
//!
//! Cada categoria pode ter regras próprias (etapa 3), como as categorias do Autodesk Vault:
//! ciclo de vida ([`CicloCategoria`]), modelo de código e padrão de revisão. Sem regra própria,
//! vale a do projeto.
//!
//! Como todo o resto, a configuração é só acrescentada: cada "Salvar" grava um evento em
//! `ENGVAULT_DATA/config/<event_id>.json` e vale o mais recente. Sem nenhum evento vale
//! [`Configuracao::padrao`]. Mudar o padrão de revisão não reescreve o histórico: cada liberação
//! guarda o rótulo que recebeu.

use crate::projeto;
use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};
use uuid::Uuid;

/// Como a revisão formal é numerada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PadraoRevisao {
    /// Rev. 0, Rev. 1, Rev. 2…
    #[default]
    Numeros,
    /// Rev. A, Rev. B, … Rev. Z, Rev. AA…
    Letras,
}

/// Qual ciclo de vida os documentos de uma categoria seguem (como os "processos de liberação"
/// do Autodesk Vault).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CicloCategoria {
    /// Pode liberar direto de Em trabalho (escritório de uma pessoa).
    #[default]
    Simples,
    /// Precisa passar por Em revisão antes de liberar (conferência obrigatória).
    ComRevisao,
    /// Sem ciclo de vida: só versões (fotos, correspondência, registros). Não libera nem fica
    /// obsoleto; sempre aceita versão nova.
    SemCiclo,
}

/// Uma categoria = tipo de documento (ex.: `RIG` — Plano de rigging). A sigla entra no código.
///
/// Os campos de regra são opcionais e chegaram na 0.5: projetos antigos leem com o padrão.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TipoDocumento {
    /// Sigla em maiúsculas, 2 a 6 letras/números (entra no código).
    pub sigla: String,
    /// Nome por extenso.
    pub nome: String,
    /// Ciclo de vida dos documentos desta categoria.
    #[serde(default)]
    pub ciclo: CicloCategoria,
    /// Modelo do código só desta categoria (`None` = o do projeto).
    #[serde(default)]
    pub modelo_codigo: Option<String>,
    /// Padrão de revisão só desta categoria (`None` = o do projeto).
    #[serde(default)]
    pub padrao_revisao: Option<PadraoRevisao>,
}

impl TipoDocumento {
    /// Categoria com as regras do projeto (sem regra própria).
    pub fn nova(sigla: &str, nome: &str) -> Self {
        TipoDocumento {
            sigla: sigla.into(),
            nome: nome.into(),
            ciclo: CicloCategoria::Simples,
            modelo_codigo: None,
            padrao_revisao: None,
        }
    }
}

/// O que o usuário edita na tela de configurações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DadosConfiguracao {
    /// Prefixo da empresa no código (ex.: `DPG`).
    pub prefixo: String,
    /// Modelo do código. Marcadores: `{PREFIXO}`, `{TIPO}`, `{ANO}` e `{SEQ}` (obrigatório; 4
    /// dígitos) ou `{SEQ:n}` (n dígitos). Ex.: `{PREFIXO}-{TIPO}-{SEQ}` → `DPG-RIG-0012`.
    pub modelo_codigo: String,
    /// Tipos de documento.
    pub tipos: Vec<TipoDocumento>,
    /// Padrão da revisão formal.
    pub padrao_revisao: PadraoRevisao,
    /// Cliente sugerido nos documentos novos.
    pub cliente_padrao: String,
    /// Obra sugerida nos documentos novos.
    pub obra_padrao: String,
}

impl Default for DadosConfiguracao {
    fn default() -> Self {
        Configuracao::padrao().dados
    }
}

/// Um evento de configuração (imutável).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Configuracao {
    /// Versão do formato.
    pub schema_version: u32,
    /// Identificador do evento (`nil` na configuração padrão, que não está no disco).
    pub event_id: Uuid,
    /// Os dados.
    #[serde(flatten)]
    pub dados: DadosConfiguracao,
    /// Quem salvou.
    pub autor: String,
    /// Quando (UTC).
    pub created_at: DateTime<Utc>,
}

impl Configuracao {
    /// A configuração de fábrica: prefixo `DPG`, modelo `{PREFIXO}-{TIPO}-{SEQ}`, revisão 0, 1, 2…
    /// e os tipos de documento mais comuns num escritório de engenharia mecânica.
    pub fn padrao() -> Self {
        let t = TipoDocumento::nova;
        Configuracao {
            schema_version: projeto::SCHEMA_VERSION,
            event_id: Uuid::nil(),
            dados: DadosConfiguracao {
                prefixo: "DPG".into(),
                modelo_codigo: "{PREFIXO}-{TIPO}-{SEQ}".into(),
                tipos: vec![
                    t("DES", "Desenho"),
                    t("MEM", "Memorial de cálculo"),
                    t("RIG", "Plano de rigging"),
                    t("LAU", "Laudo técnico"),
                    t("REL", "Relatório"),
                    t("ESP", "Especificação técnica"),
                    t("ART", "ART"),
                    t("PMOC", "PMOC"),
                    t("OUT", "Outros"),
                ],
                padrao_revisao: PadraoRevisao::Numeros,
                cliente_padrao: String::new(),
                obra_padrao: String::new(),
            },
            autor: String::new(),
            created_at: DateTime::<Utc>::UNIX_EPOCH,
        }
    }

    /// A categoria pela sigla (`None` = sem tipo ou tipo removido).
    pub fn categoria(&self, sigla: &str) -> Option<&TipoDocumento> {
        self.dados.tipos.iter().find(|t| t.sigla == sigla)
    }

    /// Ciclo de vida dos documentos com esta sigla (sem tipo = [`CicloCategoria::Simples`]).
    pub fn ciclo_do_tipo(&self, sigla: &str) -> CicloCategoria {
        self.categoria(sigla).map(|t| t.ciclo).unwrap_or_default()
    }

    /// Modelo do código para esta sigla: o da categoria ou, sem ele, o do projeto.
    pub fn modelo_do_tipo(&self, sigla: &str) -> &str {
        self.categoria(sigla)
            .and_then(|t| t.modelo_codigo.as_deref())
            .unwrap_or(&self.dados.modelo_codigo)
    }

    /// Padrão de revisão para esta sigla: o da categoria ou, sem ele, o do projeto.
    pub fn padrao_do_tipo(&self, sigla: &str) -> PadraoRevisao {
        self.categoria(sigla)
            .and_then(|t| t.padrao_revisao)
            .unwrap_or(self.dados.padrao_revisao)
    }

    /// Nome do tipo pela sigla (ou a própria sigla, se o tipo foi removido).
    pub fn nome_do_tipo(&self, sigla: &str) -> String {
        self.dados
            .tipos
            .iter()
            .find(|t| t.sigla == sigla)
            .map(|t| t.nome.clone())
            .unwrap_or_else(|| sigla.to_owned())
    }
}

/// A configuração em vigor: o evento mais recente, ou a padrão.
pub fn atual(eventos: &[Configuracao]) -> Configuracao {
    eventos
        .iter()
        .max_by(|a, b| {
            a.created_at
                .cmp(&b.created_at)
                .then(a.event_id.cmp(&b.event_id))
        })
        .cloned()
        .unwrap_or_else(Configuracao::padrao)
}

/// Rótulo da `n`-ésima revisão formal (n = 0 na primeira liberação).
/// Números: 0, 1, 2…; letras: A…Z, AA, AB… (como as colunas de planilha).
pub fn rotulo_revisao(padrao: PadraoRevisao, n: usize) -> String {
    match padrao {
        PadraoRevisao::Numeros => n.to_string(),
        PadraoRevisao::Letras => {
            let mut k = n + 1;
            let mut s = Vec::new();
            while k > 0 {
                k -= 1;
                s.push(b'A' + (k % 26) as u8);
                k /= 26;
            }
            s.reverse();
            String::from_utf8(s).unwrap_or_default()
        }
    }
}

/// Confere e normaliza os dados (siglas e prefixo em maiúsculas, espaços tirados).
pub fn validar(mut d: DadosConfiguracao) -> Result<DadosConfiguracao> {
    let codigo_ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric());
    d.prefixo = d.prefixo.trim().to_uppercase();
    if !codigo_ok(&d.prefixo) || d.prefixo.len() > 10 {
        return Err(anyhow!(
            "O prefixo deve ter de 1 a 10 letras ou números, sem espaços (ex.: DPG)."
        ));
    }
    d.modelo_codigo = d.modelo_codigo.trim().to_owned();
    if !d.modelo_codigo.contains("{SEQ") {
        return Err(anyhow!(
            "O modelo do código precisa do marcador {{SEQ}} (número sequencial)."
        ));
    }
    if d.modelo_codigo.matches("{SEQ").count() > 1 {
        return Err(anyhow!(
            "Use o marcador {{SEQ}} uma vez só no modelo do código."
        ));
    }
    let mut siglas = HashSet::new();
    for t in &mut d.tipos {
        t.sigla = t.sigla.trim().to_uppercase();
        t.nome = t.nome.trim().to_owned();
        if !codigo_ok(&t.sigla) || !(2..=6).contains(&t.sigla.len()) {
            return Err(anyhow!(
                "A sigla \"{}\" deve ter de 2 a 6 letras ou números.",
                t.sigla
            ));
        }
        if t.nome.is_empty() {
            return Err(anyhow!("Dê um nome ao tipo {}.", t.sigla));
        }
        if !siglas.insert(t.sigla.clone()) {
            return Err(anyhow!("A sigla {} está repetida.", t.sigla));
        }
        // modelo próprio vazio = usa o do projeto
        t.modelo_codigo = t
            .modelo_codigo
            .take()
            .map(|m| m.trim().to_owned())
            .filter(|m| !m.is_empty());
        if let Some(m) = &t.modelo_codigo {
            if m.matches("{SEQ").count() != 1 {
                return Err(anyhow!(
                    "O modelo do código da categoria {} precisa do marcador {{SEQ}} (uma vez).",
                    t.sigla
                ));
            }
        }
    }
    d.cliente_padrao = d.cliente_padrao.trim().to_owned();
    d.obra_padrao = d.obra_padrao.trim().to_owned();
    Ok(d)
}

/// Salva uma configuração nova (vira a que está em vigor).
///
/// Não deixa remover um tipo que algum documento usa (o código dele perderia o sentido).
pub fn salvar(root: &Path, dados: DadosConfiguracao, autor: &str) -> Result<Configuracao> {
    if autor.trim().is_empty() {
        return Err(anyhow!(
            "Informe o responsável antes de salvar a configuração."
        ));
    }
    let dados = validar(dados)?;
    let p = projeto::open_project(root)?;
    let siglas: HashSet<&str> = dados.tipos.iter().map(|t| t.sigla.as_str()).collect();
    for a in &p.artifacts {
        let props = crate::propriedades::atuais(&p.properties, a.id).0;
        if !props.tipo.is_empty() && !siglas.contains(props.tipo.as_str()) {
            return Err(anyhow!(
                "O tipo {} está em uso (ex.: {}). Mude o tipo desses documentos antes de removê-lo.",
                props.tipo,
                a.file_name
            ));
        }
    }
    let c = Configuracao {
        schema_version: projeto::SCHEMA_VERSION,
        event_id: Uuid::new_v4(),
        dados,
        autor: autor.trim().to_owned(),
        created_at: chrono::Utc::now(),
    };
    projeto::write_json_atomic(
        &projeto::data_root(root)
            .join("config")
            .join(format!("{}.json", c.event_id)),
        &c,
    )?;
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotulos() {
        let l = |n| rotulo_revisao(PadraoRevisao::Letras, n);
        assert_eq!(
            (l(0), l(1), l(25), l(26), l(27)),
            ("A".into(), "B".into(), "Z".into(), "AA".into(), "AB".into())
        );
        assert_eq!(rotulo_revisao(PadraoRevisao::Numeros, 3), "3");
    }

    #[test]
    fn validacao() {
        let mut d = DadosConfiguracao {
            prefixo: " dpg ".into(),
            ..Default::default()
        };
        d.tipos[0].sigla = "des".into();
        let v = validar(d.clone()).unwrap();
        assert_eq!(
            (v.prefixo.as_str(), v.tipos[0].sigla.as_str()),
            ("DPG", "DES")
        );
        let mut sem_seq = d.clone();
        sem_seq.modelo_codigo = "{PREFIXO}-{TIPO}".into();
        assert!(validar(sem_seq).is_err());
        let mut repetida = d;
        repetida.tipos[1].sigla = "DES".into();
        assert!(validar(repetida).is_err());
    }
}
