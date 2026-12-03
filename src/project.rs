use crate::kaizen::{self, Improvement};
use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, Utc};
use directories::ProjectDirs;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub(crate) const DATA_DIR: &str = "ENGVAULT_DATA";
pub(crate) const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub schema_version: u32,
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevisionEvent {
    pub schema_version: u32,
    pub revision_id: Uuid,
    pub artifact_id: Uuid,
    pub file_name: String,
    pub sha256: String,
    pub revision_number: u32,
    pub parent_sha256: Option<String>,
    pub author: String,
    pub change_note: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Artifact {
    pub id: Uuid,
    pub file_name: String,
    pub revisions: Vec<RevisionEvent>,
}

#[derive(Debug, Clone)]
pub struct LoadedProject {
    pub root: PathBuf,
    pub info: ProjectInfo,
    pub artifacts: Vec<Artifact>,
    pub improvements: Vec<Improvement>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct RecentProject {
    pub path: PathBuf,
    pub name: String,
    pub last_opened: String,
}

pub(crate) fn data_root(root: &Path) -> PathBuf {
    root.join(DATA_DIR)
}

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
    fs::create_dir_all(base.join("objects"))?;
    fs::create_dir_all(base.join("events"))?;
    fs::create_dir_all(base.join("improvements"))?;
    let info = ProjectInfo {
        schema_version: SCHEMA_VERSION,
        id: Uuid::new_v4(),
        name: clean_name.to_owned(),
        created_at: Utc::now(),
    };
    write_json_atomic(&base.join("project.json"), &info)?;
    Ok(info)
}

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
    let events_dir = base.join("events");
    let mut warnings = Vec::new();
    let mut grouped: std::collections::HashMap<Uuid, Vec<RevisionEvent>> =
        std::collections::HashMap::new();
    if events_dir.exists() {
        for entry in
            fs::read_dir(&events_dir).context("Não foi possível ler o histórico do projeto")?
        {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|v| v.to_str()) != Some("json") {
                continue;
            }
            match read_json::<RevisionEvent>(&path) {
                Ok(event) if event.schema_version <= SCHEMA_VERSION => {
                    grouped.entry(event.artifact_id).or_default().push(event);
                }
                Ok(_) => warnings.push(format!(
                    "Versão de evento não suportada: {}",
                    path.display()
                )),
                Err(err) => warnings.push(format!(
                    "Registro ilegível mantido sem alteração: {} ({err})",
                    path.file_name().unwrap_or_default().to_string_lossy()
                )),
            }
        }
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
    artifacts.sort_by(|a, b| a.file_name.to_lowercase().cmp(&b.file_name.to_lowercase()));
    let improvements = kaizen::load_improvements(&base, &mut warnings)?;
    Ok(LoadedProject {
        root: root.to_path_buf(),
        info,
        artifacts,
        improvements,
        warnings,
    })
}

pub fn add_artifact(root: &Path, source: &Path, author: &str, note: &str) -> Result<RevisionEvent> {
    create_revision(root, None, source, author, note)
}

pub fn add_revision(
    root: &Path,
    artifact_id: Uuid,
    source: &Path,
    author: &str,
    note: &str,
) -> Result<RevisionEvent> {
    create_revision(root, Some(artifact_id), source, author, note)
}

fn create_revision(
    root: &Path,
    artifact_id: Option<Uuid>,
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
    let (artifact_id, revision_number, parent_sha256) = match artifact_id {
        Some(id) => {
            let artifact = loaded
                .artifacts
                .iter()
                .find(|a| a.id == id)
                .ok_or_else(|| anyhow!("Artefato não encontrado no projeto."))?;
            let parent = artifact.revisions.iter().max_by(|a, b| {
                a.created_at
                    .cmp(&b.created_at)
                    .then(a.revision_id.cmp(&b.revision_id))
            });
            let max_number = artifact
                .revisions
                .iter()
                .map(|r| r.revision_number)
                .max()
                .unwrap_or(0);
            (id, max_number + 1, parent.map(|r| r.sha256.clone()))
        }
        None => (Uuid::new_v4(), 1, None),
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
        parent_sha256,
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
    Ok(event)
}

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

pub fn object_exists(root: &Path, revision: &RevisionEvent) -> bool {
    data_root(root)
        .join("objects")
        .join(&revision.sha256)
        .is_file()
}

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
        let mut buffer = [0_u8; 1024 * 1024];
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

fn hash_file(path: &Path) -> Result<String> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 1024 * 1024];
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(hex::encode(hasher.finalize()))
}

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

pub(crate) fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    let bytes =
        fs::read(path).with_context(|| format!("Não foi possível ler {}", path.display()))?;
    Ok(serde_json::from_slice(&bytes)?)
}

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

pub fn remember_project(db: &Connection, root: &Path, name: &str) -> Result<()> {
    let path = root.to_string_lossy().to_string();
    db.execute(
        "INSERT INTO recent_projects(path, name, last_opened) VALUES (?1, ?2, ?3)
         ON CONFLICT(path) DO UPDATE SET name=excluded.name, last_opened=excluded.last_opened",
        params![path, name, Utc::now().to_rfc3339()],
    )?;
    Ok(())
}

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

    #[test]
    fn revisions_are_immutable_and_exportable() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("project");
        let source = temp.path().join("bracket.step");
        let output_r1 = temp.path().join("export-r1.step");
        let output_r2 = temp.path().join("export-r2.step");

        initialize_project(&root, "Suporte mecânico")?;
        fs::write(&source, b"modelo CAD revisao 1")?;
        let r1 = add_artifact(&root, &source, "AS", "Primeira emissão para revisão")?;

        fs::write(&source, b"modelo CAD revisao 2")?;
        let r2 = add_revision(
            &root,
            r1.artifact_id,
            &source,
            "AS",
            "Ajuste do furo de fixação",
        )?;

        assert_eq!(r1.revision_number, 1);
        assert_eq!(r2.revision_number, 2);
        assert_eq!(r2.parent_sha256.as_deref(), Some(r1.sha256.as_str()));
        assert_ne!(r1.sha256, r2.sha256);

        export_revision(&root, &r1, &output_r1)?;
        export_revision(&root, &r2, &output_r2)?;
        assert_eq!(fs::read(output_r1)?, b"modelo CAD revisao 1");
        assert_eq!(fs::read(output_r2)?, b"modelo CAD revisao 2");

        let loaded = open_project(&root)?;
        assert_eq!(loaded.info.name, "Suporte mecânico");
        assert_eq!(loaded.artifacts.len(), 1);
        assert_eq!(loaded.artifacts[0].revisions.len(), 2);
        assert!(loaded.warnings.is_empty());
        Ok(())
    }
}
