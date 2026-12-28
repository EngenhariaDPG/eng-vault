//! Projeto EngVault: a pasta `ENGVAULT_DATA/`, os artefatos e as revisões deles.
//!
//! ## Como os dados ficam no disco
//!
//! ```text
//! MeuProjeto/ENGVAULT_DATA/
//! ├── project.json     identificação do projeto (gravado uma vez)
//! ├── objects/<sha256> conteúdo de cada revisão, com o nome igual ao hash (imutável)
//! ├── events/<id>.json um evento por revisão (imutável, nunca editado)
//! ├── improvements/    eventos do Kaizen (ver `kaizen.rs`)
//! ├── lifecycle/       mudanças de estado e revisões formais (ver `ciclo.rs`)
//! ├── reservations/    reservas para edição, o check-out (ver `reserva.rs`)
//! ├── properties/      código, título, tipo, cliente, obra… (ver `propriedades.rs`)
//! ├── config/          configuração do projeto: código, categorias, revisão (ver `config.rs`)
//! └── folders/         pastas lógicas e arquivamento (ver `pastas.rs`)
//! ```
//!
//! Tudo é só acrescentado: nenhum arquivo é reescrito depois de criado. Assim a pasta pode ficar
//! dentro do Google Drive for desktop e dois computadores podem gravar ao mesmo tempo sem que um
//! sobrescreva o outro.
//!
//! ## Cópias de conflito do Drive
//!
//! Quando o Drive acha duas versões do mesmo arquivo, ele cria uma cópia renomeada
//! (`<id> (1).json`). Ao carregar, os eventos repetidos (mesmo `revision_id`) são lidos uma vez só
//! e geram um aviso — antes apareciam como revisões duplicadas.

use crate::{
    ciclo::{self, EventoCiclo},
    config::Configuracao,
    kaizen::{self, Improvement},
    pastas::EventoPasta,
    propriedades::EventoPropriedades,
    reserva::{self, EventoReserva},
};
use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, Utc};
use directories::ProjectDirs;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File, OpenOptions},
    io::{BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
};
use uuid::Uuid;

/// Nome da pasta de dados criada na raiz do projeto.
pub const DATA_DIR: &str = "ENGVAULT_DATA";

/// Versão do formato dos arquivos JSON. Campos novos opcionais (`#[serde(default)]`) não mudam a
/// versão: versões antigas do programa ignoram o campo e continuam lendo o projeto.
pub const SCHEMA_VERSION: u32 = 1;

/// Tamanho do bloco lido de cada vez ao copiar e calcular o hash (1 MiB).
const BLOCO: usize = 1024 * 1024;

/// Identificação do projeto (`project.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInfo {
    /// Versão do formato com que o projeto foi criado.
    pub schema_version: u32,
    /// Identificador único do projeto.
    pub id: Uuid,
    /// Nome dado pelo usuário.
    pub name: String,
    /// Quando o projeto foi criado (UTC; a tela converte para a hora local).
    pub created_at: DateTime<Utc>,
}

/// Uma **versão** de um artefato (`events/<revision_id>.json`). Nunca é editada depois de gravada.
///
/// Os nomes dos campos ficaram do formato 0.1 (`revision_*`). Na tela isto é a "versão" (v1, v2…),
/// como no Autodesk Vault; a revisão formal (Rev. 0, Rev. 1…) é dada na liberação (`ciclo.rs`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevisionEvent {
    /// Versão do formato do evento.
    pub schema_version: u32,
    /// Identificador único desta revisão (também é o nome do arquivo do evento).
    pub revision_id: Uuid,
    /// Artefato a que a revisão pertence.
    pub artifact_id: Uuid,
    /// Nome do arquivo no momento da revisão (o artefato pode mudar de nome entre revisões).
    pub file_name: String,
    /// Hash SHA-256 do conteúdo, que também é o nome do arquivo em `objects/`.
    pub sha256: String,
    /// Número da versão (1, 2, 3…). Dois computadores offline podem gerar o mesmo número;
    /// nesse caso o artefato fica marcado como divergente (ver [`Artifact::has_branch`]).
    pub revision_number: u32,
    /// Hash da revisão-base. Mantido para os projetos antigos, que só tinham este campo.
    pub parent_sha256: Option<String>,
    /// Revisão-base escolhida pelo usuário (a versão que ele abriu para editar).
    /// `None` na primeira revisão e nos eventos gravados antes da versão 0.2.
    #[serde(default)]
    pub parent_revision_id: Option<Uuid>,
    /// Quem registrou a alteração.
    pub author: String,
    /// Justificativa da alteração (obrigatória).
    pub change_note: String,
    /// Quando a revisão foi registrada (UTC).
    pub created_at: DateTime<Utc>,
}

/// Um arquivo controlado, com todas as revisões dele em ordem.
#[derive(Debug, Clone, Serialize)]
pub struct Artifact {
    /// Identificador único do artefato.
    pub id: Uuid,
    /// Nome do arquivo na revisão mais recente.
    pub file_name: String,
    /// Revisões em ordem crescente de número (empate: data, depois id).
    pub revisions: Vec<RevisionEvent>,
}

impl Artifact {
    /// Revisão mais recente (a última da lista ordenada).
    pub fn latest(&self) -> Option<&RevisionEvent> {
        self.revisions.last()
    }

    /// `true` quando há **divergência em aberto**: a versão mais recente tem uma "irmã" (outra
    /// versão que parte da mesma base) ou repete o número de outra — sinal de trabalho
    /// concorrente (por exemplo, dois computadores offline). Nada foi sobrescrito.
    ///
    /// Registrar uma versão nova a partir de um dos caminhos (a que "une as duas") resolve a
    /// divergência: os caminhos paralelos continuam no histórico, mas não ficam mais em aberto.
    ///
    /// A base é o `parent_revision_id`; nos eventos antigos, sem esse campo, usa-se o hash.
    /// Comparar pelo id evita o falso alarme de quando um arquivo volta a um conteúdo anterior
    /// (mesmo hash em duas versões diferentes).
    pub fn has_branch(&self) -> bool {
        /// Chave da base de uma versão (id; nos eventos antigos, o hash).
        fn base(rev: &RevisionEvent) -> Option<String> {
            match (rev.parent_revision_id, &rev.parent_sha256) {
                (Some(id), _) => Some(format!("id:{id}")),
                (None, Some(sha)) => Some(format!("sha:{sha}")),
                (None, None) => None,
            }
        }
        let Some(ultima) = self.latest() else {
            return false;
        };
        let mesma_base = base(ultima).is_some_and(|b| {
            self.revisions
                .iter()
                .filter(|r| r.revision_id != ultima.revision_id)
                .any(|r| base(r).as_ref() == Some(&b))
        });
        let mesmo_numero = self.revisions.iter().any(|r| {
            r.revision_id != ultima.revision_id && r.revision_number == ultima.revision_number
        });
        mesma_base || mesmo_numero
    }
}

/// O projeto inteiro carregado do disco.
#[derive(Debug, Clone)]
pub struct LoadedProject {
    /// Pasta raiz escolhida pelo usuário (a que contém `ENGVAULT_DATA/`).
    pub root: PathBuf,
    /// Identificação do projeto.
    pub info: ProjectInfo,
    /// Artefatos em ordem alfabética.
    pub artifacts: Vec<Artifact>,
    /// Registros de melhoria (Kaizen/PDCA).
    pub improvements: Vec<Improvement>,
    /// Todos os eventos de ciclo de vida (use [`ciclo::ciclo_de`] para um artefato).
    pub lifecycle: Vec<EventoCiclo>,
    /// Todos os eventos de reserva (use [`reserva::ativas`] para um artefato).
    pub reservations: Vec<EventoReserva>,
    /// Todos os eventos de propriedades (use [`crate::propriedades::atuais`]).
    pub properties: Vec<EventoPropriedades>,
    /// Eventos de configuração (use [`crate::config::atual`]).
    pub configuration: Vec<Configuracao>,
    /// Eventos de pastas e arquivamento (use [`crate::pastas::organizacao`]).
    pub folders: Vec<EventoPasta>,
    /// Avisos de leitura (registro ilegível, cópia de conflito ignorada…). Nada é apagado.
    pub warnings: Vec<String>,
}

/// Um projeto da lista de recentes deste computador.
#[derive(Debug, Clone, Serialize)]
pub struct RecentProject {
    /// Pasta raiz do projeto.
    pub path: PathBuf,
    /// Nome do projeto quando foi aberto pela última vez.
    pub name: String,
    /// Último acesso (RFC 3339, UTC).
    pub last_opened: String,
}

/// Caminho de `ENGVAULT_DATA/` dentro da raiz do projeto.
pub fn data_root(root: &Path) -> PathBuf {
    root.join(DATA_DIR)
}

/// Cria um projeto novo na pasta `root` (a pasta pode já existir, mas não pode ter outro projeto).
pub fn initialize_project(root: &Path, name: &str) -> Result<ProjectInfo> {
    let clean_name = name.trim();
    if clean_name.is_empty() {
        return Err(anyhow!("Informe um nome para o projeto."));
    }
    fs::create_dir_all(root)
        .with_context(|| format!("Não foi possível criar {}", root.display()))?;
    let base = data_root(root);
    if base.join("project.json").exists() {
        return Err(anyhow!("Esta pasta já contém um projeto EngVault."));
    }
    for sub in [
        "objects",
        "events",
        "improvements",
        "lifecycle",
        "reservations",
        "properties",
        "config",
        "folders",
    ] {
        fs::create_dir_all(base.join(sub))?;
    }
    let info = ProjectInfo {
        schema_version: SCHEMA_VERSION,
        id: Uuid::new_v4(),
        name: clean_name.to_owned(),
        created_at: Utc::now(),
    };
    write_json_atomic(&base.join("project.json"), &info)?;
    Ok(info)
}

/// Lê o projeto inteiro da pasta: identificação, revisões e melhorias.
pub fn open_project(root: &Path) -> Result<LoadedProject> {
    let base = data_root(root);
    let info: ProjectInfo = read_json(&base.join("project.json")).with_context(|| {
        format!(
            "{} não é uma pasta de projeto EngVault válida",
            root.display()
        )
    })?;
    if info.schema_version > SCHEMA_VERSION {
        return Err(anyhow!(
            "O projeto foi criado por uma versão mais recente do EngVault."
        ));
    }
    let mut warnings = Vec::new();
    let events: Vec<RevisionEvent> = read_event_dir(
        &base.join("events"),
        "revisão",
        |e: &RevisionEvent| (e.schema_version, e.revision_id),
        &mut warnings,
    )?;

    // Agrupa as revisões por artefato e ordena cada grupo.
    let mut grouped: HashMap<Uuid, Vec<RevisionEvent>> = HashMap::new();
    for event in events {
        grouped.entry(event.artifact_id).or_default().push(event);
    }
    let mut artifacts: Vec<Artifact> = grouped
        .into_iter()
        .map(|(id, mut revisions)| {
            revisions.sort_by(|a, b| {
                a.revision_number
                    .cmp(&b.revision_number)
                    .then_with(|| a.created_at.cmp(&b.created_at))
                    .then_with(|| a.revision_id.cmp(&b.revision_id))
            });
            let file_name = revisions
                .last()
                .map(|r| r.file_name.clone())
                .unwrap_or_default();
            Artifact {
                id,
                file_name,
                revisions,
            }
        })
        .collect();
    artifacts.sort_by_key(|a| a.file_name.to_lowercase());

    let improvements = kaizen::load_improvements(&base, &mut warnings)?;
    let lifecycle: Vec<EventoCiclo> = read_event_dir(
        &base.join("lifecycle"),
        "ciclo de vida",
        |e: &EventoCiclo| (e.schema_version, e.event_id),
        &mut warnings,
    )?;
    let reservations: Vec<EventoReserva> = read_event_dir(
        &base.join("reservations"),
        "reserva",
        |e: &EventoReserva| (e.schema_version, e.event_id),
        &mut warnings,
    )?;
    let properties: Vec<EventoPropriedades> = read_event_dir(
        &base.join("properties"),
        "propriedades",
        |e: &EventoPropriedades| (e.schema_version, e.event_id),
        &mut warnings,
    )?;
    let configuration: Vec<Configuracao> = read_event_dir(
        &base.join("config"),
        "configuração",
        |e: &Configuracao| (e.schema_version, e.event_id),
        &mut warnings,
    )?;
    let folders: Vec<EventoPasta> = read_event_dir(
        &base.join("folders"),
        "pastas",
        |e: &EventoPasta| (e.schema_version, e.event_id),
        &mut warnings,
    )?;
    Ok(LoadedProject {
        root: root.to_path_buf(),
        info,
        artifacts,
        improvements,
        lifecycle,
        reservations,
        properties,
        configuration,
        folders,
        warnings,
    })
}

/// Lê todos os eventos JSON de uma pasta, comum às revisões e ao Kaizen.
///
/// - Arquivo ilegível ou de versão mais nova: vira aviso e fica intacto no disco.
/// - Evento repetido (mesmo id, típico das cópias de conflito do Drive): lido uma vez só.
///   Os arquivos são lidos em ordem de nome, então o original (`<id>.json`) vence a cópia
///   (`<id> (1).json`).
///
/// `chave` devolve a versão do formato e o id único do evento.
pub(crate) fn read_event_dir<T, F>(
    dir: &Path,
    tipo: &str,
    chave: F,
    warnings: &mut Vec<String>,
) -> Result<Vec<T>>
where
    T: for<'de> Deserialize<'de>,
    F: Fn(&T) -> (u32, Uuid),
{
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("Não foi possível ler {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|v| v.to_str()) == Some("json"))
        .collect();
    paths.sort();

    let mut vistos = HashSet::new();
    let mut repetidos = 0usize;
    let mut saida = Vec::new();
    for path in paths {
        let nome = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        match read_json::<T>(&path) {
            Ok(evento) => {
                let (versao, id) = chave(&evento);
                if versao > SCHEMA_VERSION {
                    warnings.push(format!(
                        "Registro de {tipo} de versão mais nova, ignorado: {nome}"
                    ));
                } else if vistos.insert(id) {
                    saida.push(evento);
                } else {
                    repetidos += 1;
                }
            }
            Err(err) => warnings.push(format!(
                "Registro de {tipo} ilegível, mantido sem alteração: {nome} ({err})"
            )),
        }
    }
    if repetidos > 0 {
        warnings.push(format!(
            "{repetidos} cópia(s) repetida(s) de registro de {tipo} (cópia de conflito do Drive) foram lidas uma vez só."
        ));
    }
    Ok(saida)
}

/// Registra um arquivo novo no projeto (revisão 1 de um artefato novo).
pub fn add_artifact(root: &Path, source: &Path, author: &str, note: &str) -> Result<RevisionEvent> {
    create_revision(root, None, source, author, note)
}

/// Registra uma nova revisão de um artefato existente.
///
/// `base_revision_id` é a revisão que o usuário abriu para editar. `None` = a mais recente.
pub fn add_revision(
    root: &Path,
    artifact_id: Uuid,
    base_revision_id: Option<Uuid>,
    source: &Path,
    author: &str,
    note: &str,
) -> Result<RevisionEvent> {
    create_revision(
        root,
        Some((artifact_id, base_revision_id)),
        source,
        author,
        note,
    )
}

/// Parte comum de [`add_artifact`] e [`add_revision`]: valida, guarda o conteúdo e grava o evento.
fn create_revision(
    root: &Path,
    existing: Option<(Uuid, Option<Uuid>)>,
    source: &Path,
    author: &str,
    note: &str,
) -> Result<RevisionEvent> {
    if author.trim().is_empty() {
        return Err(anyhow!("Informe o responsável pela alteração."));
    }
    if note.trim().is_empty() {
        return Err(anyhow!("Informe a justificativa da alteração."));
    }
    if !source.is_file() {
        return Err(anyhow!(
            "O arquivo selecionado não existe ou não é um arquivo regular."
        ));
    }
    let loaded = open_project(root)?;

    // Número da revisão e base: artefato novo começa em 1, sem base.
    // `reserva_aberta`: reserva do próprio autor, fechada (check-in) depois de gravar a versão.
    let mut reserva_aberta = None;
    let (artifact_id, revision_number, parent) = match existing {
        None => (Uuid::new_v4(), 1, None),
        Some((id, base_id)) => {
            // só "Em trabalho" aceita versão nova; reserva de outra pessoa bloqueia
            let estado = ciclo::ciclo_de(&loaded.lifecycle, id).estado;
            if !estado.aceita_versao() {
                return Err(anyhow!(
                    "O arquivo está {}: não aceita versão nova. Volte para Em trabalho (ou abra nova revisão) antes de registrar a alteração.",
                    estado.rotulo()
                ));
            }
            reserva_aberta = reserva::conferir_antes_de_versao(&loaded.reservations, id, author)?;
            let artifact = loaded
                .artifacts
                .iter()
                .find(|a| a.id == id)
                .ok_or_else(|| anyhow!("Artefato não encontrado no projeto."))?;
            let base = match base_id {
                Some(b) => artifact
                    .revisions
                    .iter()
                    .find(|r| r.revision_id == b)
                    .ok_or_else(|| anyhow!("A revisão-base não pertence a este artefato."))?,
                None => artifact
                    .latest()
                    .ok_or_else(|| anyhow!("O artefato não tem revisões."))?,
            };
            let max_number = artifact
                .revisions
                .iter()
                .map(|r| r.revision_number)
                .max()
                .unwrap_or(0);
            (id, max_number + 1, Some(base.clone()))
        }
    };

    let file_name = source
        .file_name()
        .ok_or_else(|| anyhow!("O arquivo precisa ter um nome."))?
        .to_string_lossy()
        .to_string();
    let base = data_root(root);
    let sha256 = store_blob(source, &base.join("objects"))?;
    let event = RevisionEvent {
        schema_version: SCHEMA_VERSION,
        revision_id: Uuid::new_v4(),
        artifact_id,
        file_name,
        sha256,
        revision_number,
        parent_sha256: parent.as_ref().map(|p| p.sha256.clone()),
        parent_revision_id: parent.as_ref().map(|p| p.revision_id),
        author: author.trim().to_owned(),
        change_note: note.trim().to_owned(),
        created_at: Utc::now(),
    };
    // Eventos têm nomes únicos e nunca são editados: a sincronização pode combinar
    // registros de usuários diferentes sem que um sobrescreva o outro.
    write_json_atomic(
        &base
            .join("events")
            .join(format!("{}.json", event.revision_id)),
        &event,
    )?;
    // check-in: devolve a reserva de quem registrou
    if let Some(reserva_id) = reserva_aberta {
        reserva::concluir(root, artifact_id, reserva_id, event.revision_id, author)?;
    }
    Ok(event)
}

/// Procura uma revisão pelo id em todos os artefatos.
pub fn find_revision(project: &LoadedProject, revision_id: Uuid) -> Option<&RevisionEvent> {
    project
        .artifacts
        .iter()
        .flat_map(|a| a.revisions.iter())
        .find(|r| r.revision_id == revision_id)
}

/// Copia o conteúdo de uma revisão para `destination`, conferindo o hash antes.
pub fn export_revision(root: &Path, revision: &RevisionEvent, destination: &Path) -> Result<()> {
    let object = data_root(root).join("objects").join(&revision.sha256);
    if !object.is_file() {
        return Err(anyhow!("O conteúdo desta revisão ainda não está disponível localmente. Verifique a sincronização da pasta do Drive."));
    }
    let actual = hash_file(&object)?;
    if actual != revision.sha256 {
        return Err(anyhow!(
            "Falha de integridade: o conteúdo armazenado não corresponde ao hash registrado."
        ));
    }
    fs::copy(&object, destination)
        .with_context(|| format!("Não foi possível exportar para {}", destination.display()))?;
    Ok(())
}

/// `true` se o conteúdo da revisão já está na pasta (o Drive pode ainda não ter baixado).
///
/// Faz um acesso ao disco por revisão: chame ao carregar o projeto, não a cada desenho da tela.
pub fn object_exists(root: &Path, revision: &RevisionEvent) -> bool {
    data_root(root)
        .join("objects")
        .join(&revision.sha256)
        .is_file()
}

/// Copia `source` para `objects/` com o nome igual ao hash do conteúdo.
///
/// Copia para um temporário calculando o hash ao mesmo tempo, depois renomeia. Se o conteúdo
/// já existe (mesmo hash), o temporário é descartado: conteúdo igual é guardado uma vez só.
fn store_blob(source: &Path, objects: &Path) -> Result<String> {
    fs::create_dir_all(objects)?;
    let temp = objects.join(format!(".upload-{}.tmp", Uuid::new_v4()));
    let result = (|| -> Result<String> {
        let input = File::open(source)
            .with_context(|| format!("Não foi possível abrir {}", source.display()))?;
        let mut reader = BufReader::new(input);
        let out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        let mut writer = BufWriter::new(out);
        let mut hasher = Sha256::new();
        let mut buffer = vec![0_u8; BLOCO];
        loop {
            let count = reader.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            hasher.update(&buffer[..count]);
            writer.write_all(&buffer[..count])?;
        }
        writer.flush()?;
        writer.get_ref().sync_all()?;
        drop(writer);
        let hash = hex::encode(hasher.finalize());
        let final_path = objects.join(&hash);
        if final_path.exists() {
            fs::remove_file(&temp)?;
        } else {
            fs::rename(&temp, &final_path)
                .with_context(|| "Não foi possível finalizar o armazenamento da revisão")?;
        }
        Ok(hash)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// SHA-256 de um arquivo, em hexadecimal.
fn hash_file(path: &Path) -> Result<String> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; BLOCO];
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Grava JSON de forma atômica: escreve num temporário, força a gravação e renomeia.
/// Quem lê nunca vê um arquivo pela metade.
pub(crate) fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| anyhow!("Caminho sem diretório pai"))?;
    fs::create_dir_all(parent)?;
    let temp = parent.join(format!(".write-{}.tmp", Uuid::new_v4()));
    let result = (|| -> Result<()> {
        let bytes = serde_json::to_vec_pretty(value)?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
            .with_context(|| format!("Não foi possível gravar {}", path.display()))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// Lê e interpreta um arquivo JSON.
pub(crate) fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    let bytes =
        fs::read(path).with_context(|| format!("Não foi possível ler {}", path.display()))?;
    Ok(serde_json::from_slice(&bytes)?)
}

// ---------------------------------------------------------------------------------------------
// Índice local (SQLite): só a lista de projetos recentes deste computador. Nunca vai para a
// pasta compartilhada, porque um banco SQLite sincronizado pelo Drive se corrompe.
// ---------------------------------------------------------------------------------------------

/// Abre (ou cria) o índice local em `%LOCALAPPDATA%\Engenharia\EngVault\data\index.sqlite3`.
pub fn local_db() -> Result<Connection> {
    let dirs = ProjectDirs::from("org", "Engenharia", "EngVault")
        .ok_or_else(|| anyhow!("Não foi possível localizar a pasta de dados do usuário."))?;
    fs::create_dir_all(dirs.data_local_dir())?;
    let connection = Connection::open(dirs.data_local_dir().join("index.sqlite3"))?;
    connection.execute_batch(
        "PRAGMA journal_mode=WAL;
         CREATE TABLE IF NOT EXISTS recent_projects (
            path TEXT PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            last_opened TEXT NOT NULL
         );",
    )?;
    Ok(connection)
}

/// Põe (ou atualiza) o projeto na lista de recentes.
pub fn remember_project(db: &Connection, root: &Path, name: &str) -> Result<()> {
    let path = root.to_string_lossy().to_string();
    db.execute(
        "INSERT INTO recent_projects(path, name, last_opened) VALUES (?1, ?2, ?3)
         ON CONFLICT(path) DO UPDATE SET name=excluded.name, last_opened=excluded.last_opened",
        params![path, name, Utc::now().to_rfc3339()],
    )?;
    Ok(())
}

/// Tira um projeto da lista de recentes (a pasta não é tocada).
pub fn forget_project(db: &Connection, root: &Path) -> Result<()> {
    db.execute(
        "DELETE FROM recent_projects WHERE path = ?1",
        params![root.to_string_lossy().to_string()],
    )?;
    Ok(())
}

/// Lista os projetos recentes, do mais novo para o mais antigo.
pub fn recent_projects(db: &Connection) -> Result<Vec<RecentProject>> {
    let mut statement = db
        .prepare("SELECT path, name, last_opened FROM recent_projects ORDER BY last_opened DESC")?;
    let rows = statement.query_map([], |row| {
        Ok(RecentProject {
            path: PathBuf::from(row.get::<_, String>(0)?),
            name: row.get(1)?,
            last_opened: row.get(2)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cria um projeto de teste com um artefato de duas revisões.
    fn projeto_com_duas_revisoes(
    ) -> Result<(tempfile::TempDir, PathBuf, RevisionEvent, RevisionEvent)> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("project");
        let source = temp.path().join("bracket.step");
        initialize_project(&root, "Suporte mecânico")?;
        fs::write(&source, b"modelo CAD revisao 1")?;
        let r1 = add_artifact(&root, &source, "AS", "Primeira emissão para revisão")?;
        fs::write(&source, b"modelo CAD revisao 2")?;
        let r2 = add_revision(
            &root,
            r1.artifact_id,
            None,
            &source,
            "AS",
            "Ajuste do furo de fixação",
        )?;
        Ok((temp, root, r1, r2))
    }

    #[test]
    fn revisions_are_immutable_and_exportable() -> Result<()> {
        let (temp, root, r1, r2) = projeto_com_duas_revisoes()?;
        let output_r1 = temp.path().join("export-r1.step");
        let output_r2 = temp.path().join("export-r2.step");

        assert_eq!(r1.revision_number, 1);
        assert_eq!(r2.revision_number, 2);
        assert_eq!(r2.parent_sha256.as_deref(), Some(r1.sha256.as_str()));
        assert_eq!(r2.parent_revision_id, Some(r1.revision_id));
        assert_ne!(r1.sha256, r2.sha256);

        export_revision(&root, &r1, &output_r1)?;
        export_revision(&root, &r2, &output_r2)?;
        assert_eq!(fs::read(output_r1)?, b"modelo CAD revisao 1");
        assert_eq!(fs::read(output_r2)?, b"modelo CAD revisao 2");

        let loaded = open_project(&root)?;
        assert_eq!(loaded.info.name, "Suporte mecânico");
        assert_eq!(loaded.artifacts.len(), 1);
        assert_eq!(loaded.artifacts[0].revisions.len(), 2);
        assert!(!loaded.artifacts[0].has_branch());
        assert!(loaded.warnings.is_empty());
        Ok(())
    }

    #[test]
    fn drive_conflict_copies_are_read_once() -> Result<()> {
        let (_temp, root, r1, _r2) = projeto_com_duas_revisoes()?;
        // Simula a cópia de conflito que o Google Drive cria.
        let events = data_root(&root).join("events");
        fs::copy(
            events.join(format!("{}.json", r1.revision_id)),
            events.join(format!("{} (1).json", r1.revision_id)),
        )?;
        let loaded = open_project(&root)?;
        assert_eq!(loaded.artifacts[0].revisions.len(), 2);
        assert!(!loaded.artifacts[0].has_branch());
        assert_eq!(loaded.warnings.len(), 1);
        assert!(loaded.warnings[0].contains("cópia"));
        Ok(())
    }

    #[test]
    fn chosen_base_revision_is_recorded_and_branch_detected() -> Result<()> {
        let (temp, root, r1, _r2) = projeto_com_duas_revisoes()?;
        // O usuário editou a R1 (não a R2, que é a mais recente).
        let source = temp.path().join("bracket.step");
        fs::write(&source, b"alternativa a partir da R1")?;
        let r3 = add_revision(
            &root,
            r1.artifact_id,
            Some(r1.revision_id),
            &source,
            "BC",
            "Alternativa",
        )?;
        assert_eq!(r3.parent_revision_id, Some(r1.revision_id));
        assert_eq!(r3.revision_number, 3);
        // R2 e R3 partem da R1: há divergência em aberto.
        assert!(open_project(&root)?.artifacts[0].has_branch());
        // a versão que une os dois caminhos resolve a divergência
        fs::write(&source, b"une as duas alternativas")?;
        add_revision(
            &root,
            r1.artifact_id,
            Some(r3.revision_id),
            &source,
            "BC",
            "Unifica",
        )?;
        assert!(!open_project(&root)?.artifacts[0].has_branch());
        Ok(())
    }

    #[test]
    fn reverting_to_old_content_is_not_a_branch() -> Result<()> {
        let (temp, root, r1, _r2) = projeto_com_duas_revisoes()?;
        // Volta ao conteúdo da R1: mesmo hash, mas é uma revisão nova em sequência.
        let source = temp.path().join("bracket.step");
        fs::write(&source, b"modelo CAD revisao 1")?;
        let r3 = add_revision(&root, r1.artifact_id, None, &source, "AS", "Volta à R1")?;
        assert_eq!(r3.sha256, r1.sha256);
        assert!(!open_project(&root)?.artifacts[0].has_branch());
        Ok(())
    }

    #[test]
    fn base_from_another_artifact_is_rejected() -> Result<()> {
        let (temp, root, r1, _r2) = projeto_com_duas_revisoes()?;
        let other = temp.path().join("outro.pdf");
        fs::write(&other, b"pdf")?;
        let o1 = add_artifact(&root, &other, "AS", "Outro")?;
        let err = add_revision(
            &root,
            r1.artifact_id,
            Some(o1.revision_id),
            &other,
            "AS",
            "x",
        )
        .unwrap_err();
        assert!(err.to_string().contains("revisão-base"));
        Ok(())
    }
}
