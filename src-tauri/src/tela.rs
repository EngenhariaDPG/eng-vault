//! O projeto no formato que a tela recebe (JSON).
//!
//! Tudo que a tela mostra é calculado aqui, uma vez, ao carregar o projeto: se o conteúdo de
//! cada revisão já está no disco, se há divergência, quais etapas do Kaizen são permitidas.
//! Assim a tela não faz nenhum acesso ao disco enquanto desenha (antes, a versão egui conferia o
//! disco para cada revisão a cada quadro).

use engvault_nucleo::{
    kaizen::{ImprovementEvent, ImprovementStatus},
    projeto::{self, LoadedProject, RevisionEvent},
};
use serde::Serialize;
use uuid::Uuid;

/// Projeto aberto, pronto para a tela.
#[derive(Serialize)]
pub struct ProjetoTela {
    /// Pasta raiz (a que contém `ENGVAULT_DATA/`).
    pub raiz: String,
    /// Identificador do projeto.
    pub id: Uuid,
    /// Nome do projeto.
    pub nome: String,
    /// Data de criação (RFC 3339, UTC).
    pub criado_em: String,
    /// Artefatos em ordem alfabética.
    pub artefatos: Vec<ArtefatoTela>,
    /// Melhorias em ordem alfabética de título.
    pub melhorias: Vec<MelhoriaTela>,
    /// Avisos de leitura (registros ilegíveis, cópias de conflito do Drive).
    pub avisos: Vec<String>,
}

/// Um artefato e as revisões dele.
#[derive(Serialize)]
pub struct ArtefatoTela {
    /// Identificador do artefato.
    pub id: Uuid,
    /// Nome do arquivo na revisão mais recente.
    pub nome: String,
    /// Há revisões paralelas (mesma base ou mesmo número).
    pub divergente: bool,
    /// Revisões em ordem crescente.
    pub revisoes: Vec<RevisaoTela>,
}

/// Uma revisão, com a informação de disponibilidade local.
#[derive(Serialize)]
pub struct RevisaoTela {
    /// O evento gravado, com os mesmos nomes de campo do JSON do disco.
    #[serde(flatten)]
    pub evento: RevisionEvent,
    /// O conteúdo já está na pasta (o Drive pode ainda não ter baixado).
    pub disponivel: bool,
}

/// Uma melhoria do Kaizen.
#[derive(Serialize)]
pub struct MelhoriaTela {
    /// Identificador da melhoria.
    pub id: Uuid,
    /// Duas atualizações partem do mesmo evento.
    pub divergente: bool,
    /// Etapas permitidas a partir da atual (a lista de escolha da tela).
    pub permitidas: Vec<ImprovementStatus>,
    /// Histórico completo, em ordem (o último é o atual).
    pub historico: Vec<ImprovementEvent>,
}

impl ProjetoTela {
    /// Converte o projeto carregado, conferindo no disco a presença de cada conteúdo.
    pub fn de(p: LoadedProject) -> Self {
        let artefatos = p
            .artifacts
            .iter()
            .map(|a| ArtefatoTela {
                id: a.id,
                nome: a.file_name.clone(),
                divergente: a.has_branch(),
                revisoes: a
                    .revisions
                    .iter()
                    .map(|r| RevisaoTela {
                        disponivel: projeto::object_exists(&p.root, r),
                        evento: r.clone(),
                    })
                    .collect(),
            })
            .collect();
        let melhorias = p
            .improvements
            .iter()
            .map(|m| MelhoriaTela {
                id: m.id,
                divergente: m.has_branch(),
                permitidas: m.current().status.allowed_next(),
                historico: m.history.clone(),
            })
            .collect();
        Self {
            raiz: p.root.display().to_string(),
            id: p.info.id,
            nome: p.info.name,
            criado_em: p.info.created_at.to_rfc3339(),
            artefatos,
            melhorias,
            avisos: p.warnings,
        }
    }
}
