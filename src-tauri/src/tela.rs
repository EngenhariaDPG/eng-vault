//! O projeto no formato que a tela recebe (JSON).
//!
//! Tudo que a tela mostra é calculado aqui, uma vez, ao carregar o projeto: se o conteúdo de
//! cada revisão já está no disco, se há divergência, quais etapas do Kaizen são permitidas.
//! Assim a tela não faz nenhum acesso ao disco enquanto desenha (antes, a versão egui conferia o
//! disco para cada revisão a cada quadro).

use engvault_nucleo::{
    ciclo::{self, Estado, EventoCiclo},
    config::{self, Configuracao},
    kaizen::{ImprovementEvent, ImprovementStatus},
    pastas,
    projeto::{self, LoadedProject, RevisionEvent},
    propriedades::{self, EventoPropriedades, Propriedades},
    reserva::{self, EventoReserva},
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
    /// Configuração em vigor (código, categorias, padrão de revisão).
    pub configuracao: Configuracao,
    /// Todas as pastas (em ordem; cada uma com as de cima também presentes).
    pub pastas: Vec<String>,
}

/// Um artefato e as revisões dele.
#[derive(Serialize)]
pub struct ArtefatoTela {
    /// Identificador do artefato.
    pub id: Uuid,
    /// Nome do arquivo na revisão mais recente.
    pub nome: String,
    /// Há versões paralelas (mesma base ou mesmo número).
    pub divergente: bool,
    /// Versões em ordem crescente (o nome `revisoes` ficou da 0.2).
    pub revisoes: Vec<RevisaoTela>,
    /// Estado no ciclo de vida.
    pub estado: Estado,
    /// Estados para onde pode ir (a tela só oferece estes).
    pub estados_permitidos: Vec<Estado>,
    /// Última revisão formal ("0", "1"…), se já foi liberado alguma vez.
    pub revisao_formal: Option<String>,
    /// Versão que recebeu a última revisão formal.
    pub versao_liberada: Option<Uuid>,
    /// Mudanças de estado concorrentes.
    pub ciclo_divergente: bool,
    /// Histórico de estados, em ordem.
    pub ciclo: Vec<EventoCiclo>,
    /// Reservas ativas (mais de uma = conflito entre computadores offline).
    pub reservas: Vec<EventoReserva>,
    /// Todos os eventos de reserva do artefato (para a aba Atividade).
    pub historico_reservas: Vec<EventoReserva>,
    /// Propriedades atuais (código, título, tipo…).
    pub propriedades: Propriedades,
    /// Histórico das propriedades (vazio = nunca preenchidas).
    pub historico_propriedades: Vec<EventoPropriedades>,
    /// O código deste documento também está em outro (gerado offline ao mesmo tempo).
    pub codigo_repetido: bool,
    /// Pasta do documento (`""` = raiz do projeto).
    pub pasta: String,
    /// Arquivado (obsoleto guardado fora da lista do dia a dia).
    pub arquivado: bool,
    /// A categoria do documento não tem ciclo de vida (só versões).
    pub sem_ciclo: bool,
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
        let repetidos = propriedades::codigos_repetidos(&p);
        let cfg = config::atual(&p.configuration);
        let org = pastas::organizacao(&p.folders);
        let artefatos = p
            .artifacts
            .iter()
            .map(|a| {
                let c = ciclo::ciclo_de(&p.lifecycle, a.id);
                let (props, historico_props) = propriedades::atuais(&p.properties, a.id);
                ArtefatoTela {
                    id: a.id,
                    nome: a.file_name.clone(),
                    divergente: a.has_branch(),
                    estado: c.estado,
                    // as regras da categoria valem aqui também (a tela só oferece o permitido)
                    estados_permitidos: c
                        .estado
                        .permitidos_na_categoria(cfg.ciclo_do_tipo(&props.tipo)),
                    sem_ciclo: cfg.ciclo_do_tipo(&props.tipo) == config::CicloCategoria::SemCiclo,
                    pasta: org.pasta_de(a.id).to_owned(),
                    arquivado: org.arquivados.contains(&a.id),
                    revisao_formal: c.revisao_formal,
                    versao_liberada: c.versao_liberada,
                    ciclo_divergente: c.divergente,
                    ciclo: c.historico,
                    reservas: reserva::ativas(&p.reservations, a.id)
                        .into_iter()
                        .cloned()
                        .collect(),
                    historico_reservas: p
                        .reservations
                        .iter()
                        .filter(|e| e.artifact_id == a.id)
                        .cloned()
                        .collect(),
                    codigo_repetido: props.codigo.as_ref().is_some_and(|c| repetidos.contains(c)),
                    propriedades: props,
                    historico_propriedades: historico_props,
                    revisoes: a
                        .revisions
                        .iter()
                        .map(|r| RevisaoTela {
                            disponivel: projeto::object_exists(&p.root, r),
                            evento: r.clone(),
                        })
                        .collect(),
                }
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
            avisos: p.warnings.clone(),
            configuracao: cfg,
            pastas: org.pastas.into_iter().collect(),
        }
    }
}
