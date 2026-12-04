//! Comandos que a tela chama (`invoke('<nome>', { ... })`).
//!
//! Cada comando faz uma coisa só e, quando muda o projeto, devolve o projeto inteiro recarregado
//! do disco — a tela nunca fica com uma cópia desatualizada. Os erros voltam como texto em
//! português, prontos para o aviso da tela.

use crate::tela::ProjetoTela;
use engvault_nucleo::{
    ciclo::{self, Estado},
    config::{self, DadosConfiguracao},
    kaizen::{self, ImprovementDraft},
    lista_mestra, pastas,
    projeto::{self, RecentProject},
    propriedades::{self, Propriedades},
    reserva,
};
use rusqlite::Connection;
use serde::Serialize;
use std::{path::PathBuf, sync::Mutex};
use tauri::{State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

/// Estado da janela: o índice local de projetos recentes.
pub struct Janela {
    /// Conexão com o índice local (`None` se não abriu).
    pub db: Mutex<Option<Connection>>,
    /// Motivo de o índice não ter aberto, para mostrar na tela.
    pub falha_db: Option<String>,
}

/// Resultado dos comandos: erro vira texto para a tela.
type Res<T> = Result<T, String>;

/// Converte um erro do núcleo em texto (com a cadeia de causas).
fn texto(e: anyhow::Error) -> String {
    format!("{e:#}")
}

impl Janela {
    /// Lista de recentes (vazia se o índice não abriu).
    fn recentes(&self) -> Vec<RecentProject> {
        let db = self.db.lock().expect("índice local travado");
        db.as_ref()
            .and_then(|db| projeto::recent_projects(db).ok())
            .unwrap_or_default()
    }

    /// Põe o projeto na lista de recentes. Falha aqui não impede abrir o projeto.
    fn lembrar(&self, raiz: &std::path::Path, nome: &str) {
        if let Some(db) = self.db.lock().expect("índice local travado").as_ref() {
            let _ = projeto::remember_project(db, raiz, nome);
        }
    }
}

/// O que a tela precisa ao abrir.
#[derive(Serialize)]
pub struct EstadoInicial {
    /// Versão do programa (rodapé).
    versao: &'static str,
    /// Projetos recentes deste computador.
    recentes: Vec<RecentProject>,
    /// Aviso se o índice local não abriu.
    aviso: Option<String>,
}

/// Versão, recentes e aviso do índice local.
#[tauri::command]
pub fn estado_inicial(estado: State<'_, Janela>) -> EstadoInicial {
    EstadoInicial {
        versao: env!("CARGO_PKG_VERSION"),
        recentes: estado.recentes(),
        aviso: estado
            .falha_db
            .as_ref()
            .map(|e| format!("A lista de projetos recentes não abriu: {e}")),
    }
}

/// Tira um projeto da lista de recentes (a pasta não é tocada) e devolve a lista nova.
#[tauri::command]
pub fn esquecer_recente(estado: State<'_, Janela>, pasta: String) -> Res<Vec<RecentProject>> {
    if let Some(db) = estado.db.lock().expect("índice local travado").as_ref() {
        projeto::forget_project(db, &PathBuf::from(&pasta)).map_err(texto)?;
    }
    Ok(estado.recentes())
}

// --- Caixas de diálogo do Windows (feitas no Rust, como no Eng CRM) -------------------------

/// Abre a caixa "escolher pasta". `None` = cancelou.
#[tauri::command]
pub async fn escolher_pasta(janela: WebviewWindow, titulo: String) -> Res<Option<String>> {
    let app = janela.clone();
    let r = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(titulo)
            .set_parent(&app)
            .blocking_pick_folder()
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(r.and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string()))
}

/// Abre a caixa "escolher arquivo". `None` = cancelou.
#[tauri::command]
pub async fn escolher_arquivo(janela: WebviewWindow, titulo: String) -> Res<Option<String>> {
    let app = janela.clone();
    let r = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(titulo)
            .set_parent(&app)
            .blocking_pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(r.and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string()))
}

/// Abre a caixa "salvar como", já com o nome do arquivo. `None` = cancelou.
#[tauri::command]
pub async fn escolher_destino(janela: WebviewWindow, nome: String) -> Res<Option<String>> {
    let app = janela.clone();
    let r = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title("Exportar esta revisão")
            .set_file_name(nome)
            .set_parent(&app)
            .blocking_save_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(r.and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string()))
}

// --- Projeto ----------------------------------------------------------------------------------

/// Carrega o projeto da pasta e o põe nos recentes.
fn carregar(estado: &Janela, pasta: &str) -> Res<ProjetoTela> {
    let raiz = PathBuf::from(pasta);
    let p = projeto::open_project(&raiz).map_err(texto)?;
    estado.lembrar(&raiz, &p.info.name);
    Ok(ProjetoTela::de(p))
}

/// Cria um projeto na pasta escolhida e já o abre.
#[tauri::command]
pub fn criar_projeto(estado: State<'_, Janela>, pasta: String, nome: String) -> Res<ProjetoTela> {
    projeto::initialize_project(&PathBuf::from(&pasta), &nome).map_err(texto)?;
    carregar(&estado, &pasta)
}

/// Abre (ou recarrega) o projeto da pasta.
#[tauri::command]
pub fn abrir_projeto(estado: State<'_, Janela>, pasta: String) -> Res<ProjetoTela> {
    carregar(&estado, &pasta)
}

/// Registra um arquivo novo como artefato (versão 1), já na pasta `local`, se informada.
#[tauri::command]
pub fn adicionar_artefato(
    estado: State<'_, Janela>,
    pasta: String,
    arquivo: String,
    autor: String,
    nota: String,
    local: Option<String>,
) -> Res<ProjetoTela> {
    let raiz = PathBuf::from(&pasta);
    let v = projeto::add_artifact(&raiz, &PathBuf::from(arquivo), &autor, &nota).map_err(texto)?;
    // `local` = pasta lógica onde o documento entra (etapa 3); vazio/ausente = raiz
    if let Some(local) = local.filter(|l| !l.trim().is_empty()) {
        pastas::mover(&raiz, vec![v.artifact_id], &local, &autor).map_err(texto)?;
    }
    carregar(&estado, &pasta)
}

/// Registra uma revisão nova de um artefato, a partir da revisão-base escolhida.
#[tauri::command]
pub fn adicionar_revisao(
    estado: State<'_, Janela>,
    pasta: String,
    artefato: Uuid,
    base: Option<Uuid>,
    arquivo: String,
    autor: String,
    nota: String,
) -> Res<ProjetoTela> {
    projeto::add_revision(
        &PathBuf::from(&pasta),
        artefato,
        base,
        &PathBuf::from(arquivo),
        &autor,
        &nota,
    )
    .map_err(texto)?;
    carregar(&estado, &pasta)
}

/// Copia o conteúdo de uma revisão para o destino escolhido (conferindo o hash).
#[tauri::command]
pub fn exportar_revisao(pasta: String, revisao: Uuid, destino: String) -> Res<()> {
    let raiz = PathBuf::from(&pasta);
    let p = projeto::open_project(&raiz).map_err(texto)?;
    let r = projeto::find_revision(&p, revisao).ok_or("Revisão não encontrada no projeto.")?;
    projeto::export_revision(&raiz, r, &PathBuf::from(destino)).map_err(texto)
}

/// Resposta de [`salvar_melhoria`]: o projeto recarregado e a melhoria gravada.
#[derive(Serialize)]
pub struct MelhoriaSalva {
    /// Projeto recarregado.
    projeto: ProjetoTela,
    /// Id da melhoria (nova ou existente).
    melhoria: Uuid,
    /// Número da atualização gravada.
    sequencia: u32,
}

/// Grava uma melhoria nova (`melhoria = null`) ou uma atualização.
#[tauri::command]
pub fn salvar_melhoria(
    estado: State<'_, Janela>,
    pasta: String,
    melhoria: Option<Uuid>,
    rascunho: ImprovementDraft,
    autor: String,
    nota: String,
) -> Res<MelhoriaSalva> {
    let ev = kaizen::save_improvement(&PathBuf::from(&pasta), melhoria, &rascunho, &autor, &nota)
        .map_err(texto)?;
    Ok(MelhoriaSalva {
        projeto: carregar(&estado, &pasta)?,
        melhoria: ev.improvement_id,
        sequencia: ev.sequence,
    })
}

// --- Reserva (check-out / check-in) e ciclo de vida -------------------------------------------

/// Reserva o artefato para edição (a tela exporta a versão antes, se o usuário quiser).
#[tauri::command]
pub fn reservar(
    estado: State<'_, Janela>,
    pasta: String,
    artefato: Uuid,
    autor: String,
    nota: String,
) -> Res<ProjetoTela> {
    reserva::reservar(&PathBuf::from(&pasta), artefato, &autor, &nota).map_err(texto)?;
    carregar(&estado, &pasta)
}

/// Cancela uma reserva (a própria; a de outra pessoa só com `forcar` e justificativa).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn cancelar_reserva(
    estado: State<'_, Janela>,
    pasta: String,
    artefato: Uuid,
    reserva: Uuid,
    autor: String,
    forcar: bool,
    nota: String,
) -> Res<ProjetoTela> {
    reserva::cancelar(
        &PathBuf::from(&pasta),
        artefato,
        reserva,
        &autor,
        forcar,
        &nota,
    )
    .map_err(texto)?;
    carregar(&estado, &pasta)
}

/// Muda o estado do artefato (Em trabalho, Em revisão, Liberado, Obsoleto).
#[tauri::command]
pub fn mudar_estado(
    estado: State<'_, Janela>,
    pasta: String,
    artefato: Uuid,
    para: Estado,
    autor: String,
    nota: String,
) -> Res<ProjetoTela> {
    ciclo::mudar_estado(&PathBuf::from(&pasta), artefato, para, &autor, &nota).map_err(texto)?;
    carregar(&estado, &pasta)
}

// --- Propriedades, configuração e lista mestra (etapa 2) --------------------------------------

/// Salva as propriedades do documento; `gerar_codigo` gera o código se ainda não tem.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn salvar_propriedades(
    estado: State<'_, Janela>,
    pasta: String,
    artefato: Uuid,
    propriedades: Propriedades,
    gerar_codigo: bool,
    autor: String,
    nota: String,
) -> Res<ProjetoTela> {
    propriedades::salvar(
        &PathBuf::from(&pasta),
        artefato,
        propriedades,
        gerar_codigo,
        &autor,
        &nota,
    )
    .map_err(texto)?;
    carregar(&estado, &pasta)
}

/// Salva a configuração do projeto (vira a que está em vigor).
#[tauri::command]
pub fn salvar_configuracao(
    estado: State<'_, Janela>,
    pasta: String,
    configuracao: DadosConfiguracao,
    autor: String,
) -> Res<ProjetoTela> {
    config::salvar(&PathBuf::from(&pasta), configuracao, &autor).map_err(texto)?;
    carregar(&estado, &pasta)
}

/// Gera a lista mestra (`formato` = "pdf" ou "xlsx") e grava em `destino`.
/// `ids` = só os documentos da busca atual; `None` = todos.
#[tauri::command]
pub fn exportar_lista_mestra(
    pasta: String,
    formato: String,
    destino: String,
    ids: Option<Vec<Uuid>>,
    incluir_obsoletos: bool,
    autor: String,
) -> Res<()> {
    let p = projeto::open_project(&PathBuf::from(&pasta)).map_err(texto)?;
    let filtro = lista_mestra::Filtro {
        ids,
        incluir_obsoletos,
    };
    let bytes = match formato.as_str() {
        "pdf" => lista_mestra::pdf(&p, &filtro, &autor),
        "xlsx" => lista_mestra::xlsx(&p, &filtro),
        outro => return Err(format!("Formato desconhecido: {outro}")),
    }
    .map_err(texto)?;
    std::fs::write(&destino, bytes).map_err(|e| format!("Não foi possível gravar {destino}: {e}"))
}

// --- Pastas e arquivamento (etapa 3) ------------------------------------------------------------

/// Cria uma pasta lógica.
#[tauri::command]
pub fn criar_pasta(
    estado: State<'_, Janela>,
    pasta: String,
    caminho: String,
    autor: String,
) -> Res<ProjetoTela> {
    pastas::criar_pasta(&PathBuf::from(&pasta), &caminho, &autor).map_err(texto)?;
    carregar(&estado, &pasta)
}

/// Renomeia (ou move) uma pasta com tudo o que está dentro.
#[tauri::command]
pub fn renomear_pasta(
    estado: State<'_, Janela>,
    pasta: String,
    de: String,
    para: String,
    autor: String,
) -> Res<ProjetoTela> {
    pastas::renomear_pasta(&PathBuf::from(&pasta), &de, &para, &autor).map_err(texto)?;
    carregar(&estado, &pasta)
}

/// Remove uma pasta vazia.
#[tauri::command]
pub fn remover_pasta(
    estado: State<'_, Janela>,
    pasta: String,
    caminho: String,
    autor: String,
) -> Res<ProjetoTela> {
    pastas::remover_pasta(&PathBuf::from(&pasta), &caminho, &autor).map_err(texto)?;
    carregar(&estado, &pasta)
}

/// Move documentos para uma pasta (`para` vazio = raiz).
#[tauri::command]
pub fn mover_artefatos(
    estado: State<'_, Janela>,
    pasta: String,
    artefatos: Vec<Uuid>,
    para: String,
    autor: String,
) -> Res<ProjetoTela> {
    pastas::mover(&PathBuf::from(&pasta), artefatos, &para, &autor).map_err(texto)?;
    carregar(&estado, &pasta)
}

/// Arquiva um documento obsoleto (`arquivado` = true) ou o devolve à lista.
#[tauri::command]
pub fn arquivar(
    estado: State<'_, Janela>,
    pasta: String,
    artefato: Uuid,
    arquivado: bool,
    autor: String,
) -> Res<ProjetoTela> {
    pastas::arquivar(&PathBuf::from(&pasta), artefato, arquivado, &autor).map_err(texto)?;
    carregar(&estado, &pasta)
}
