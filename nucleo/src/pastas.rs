//! Pastas e arquivamento (etapa 3 do `docs/roteiro-vault.md`).
//!
//! As pastas são **lógicas**: organizam os documentos na tela (como a árvore do Autodesk Vault)
//! sem mexer onde o conteúdo fica no disco — ele continua em `objects/`, pelo hash. Assim mover
//! uma pasta inteira é só um evento, e nada se perde no Drive.
//!
//! Eventos em `ENGVAULT_DATA/folders/<event_id>.json`, nunca editados. A organização atual sai de
//! reproduzir os eventos em ordem de data ([`organizacao`]):
//! - criar, renomear (leva junto subpastas e documentos) e remover pasta vazia;
//! - mover documentos;
//! - arquivar / desarquivar (só documentos **Obsoletos** são arquivados — saem da lista do dia a
//!   dia e da lista mestra, mas ficam guardados com todo o histórico).
//!
//! Caminhos usam "/" (ex.: `Desenhos/Canteiro`). A raiz do projeto é o caminho vazio.
//! Diferença do Vault: dois computadores offline mexendo na mesma pasta ficam com o resultado da
//! ordem de data dos eventos (o último vence), sem trava.

use crate::{ciclo, projeto};
use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    path::Path,
};
use uuid::Uuid;

/// O que o evento faz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "acao", rename_all = "snake_case")]
pub enum AcaoPasta {
    /// Cria uma pasta (e as de cima, se faltarem).
    Criar {
        /// Caminho completo da pasta nova.
        caminho: String,
    },
    /// Renomeia ou move uma pasta, com tudo o que está dentro.
    Renomear {
        /// Caminho atual.
        de: String,
        /// Caminho novo.
        para: String,
    },
    /// Remove uma pasta vazia.
    Remover {
        /// Caminho da pasta.
        caminho: String,
    },
    /// Move documentos para uma pasta (`""` = raiz do projeto).
    Mover {
        /// Documentos movidos.
        artefatos: Vec<Uuid>,
        /// Pasta de destino.
        para: String,
    },
    /// Arquiva (ou desarquiva) um documento.
    Arquivar {
        /// Documento.
        artefato: Uuid,
        /// `true` = arquivar; `false` = voltar para a lista.
        arquivado: bool,
    },
}

/// Um evento de pastas (imutável).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventoPasta {
    /// Versão do formato.
    pub schema_version: u32,
    /// Identificador do evento (nome do arquivo).
    pub event_id: Uuid,
    /// O que foi feito.
    #[serde(flatten)]
    pub acao: AcaoPasta,
    /// Quem fez.
    pub autor: String,
    /// Quando (UTC).
    pub created_at: DateTime<Utc>,
}

/// A organização atual do projeto.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Organizacao {
    /// Todas as pastas (em ordem alfabética; cada uma com as de cima também presentes).
    pub pastas: BTreeSet<String>,
    /// Pasta de cada documento (ausente = raiz).
    pub local: HashMap<Uuid, String>,
    /// Documentos arquivados.
    pub arquivados: HashSet<Uuid>,
}

impl Organizacao {
    /// Pasta do documento (`""` = raiz).
    pub fn pasta_de(&self, artefato: Uuid) -> &str {
        self.local.get(&artefato).map(String::as_str).unwrap_or("")
    }

    /// Põe a pasta e todas as de cima no conjunto.
    fn incluir(&mut self, caminho: &str) {
        let partes: Vec<&str> = caminho.split('/').collect();
        for i in 1..=partes.len() {
            self.pastas.insert(partes[..i].join("/"));
        }
    }
}

/// `true` se `caminho` é `pasta` ou está dentro dela.
fn dentro(caminho: &str, pasta: &str) -> bool {
    caminho == pasta || caminho.starts_with(&format!("{pasta}/"))
}

/// Reproduz os eventos em ordem de data e devolve a organização atual.
pub fn organizacao(eventos: &[EventoPasta]) -> Organizacao {
    let mut ordem: Vec<&EventoPasta> = eventos.iter().collect();
    ordem.sort_by(|a, b| {
        a.created_at
            .cmp(&b.created_at)
            .then(a.event_id.cmp(&b.event_id))
    });
    let mut o = Organizacao::default();
    for e in ordem {
        match &e.acao {
            AcaoPasta::Criar { caminho } => o.incluir(caminho),
            AcaoPasta::Renomear { de, para } => {
                let trocar = |c: &str| format!("{para}{}", &c[de.len()..]);
                let movidas: Vec<String> =
                    o.pastas.iter().filter(|c| dentro(c, de)).cloned().collect();
                for c in movidas {
                    o.pastas.remove(&c);
                    let nova = trocar(&c);
                    o.incluir(&nova);
                }
                for c in o.local.values_mut() {
                    if dentro(c, de) {
                        *c = trocar(c);
                    }
                }
            }
            AcaoPasta::Remover { caminho } => {
                o.pastas.retain(|c| !dentro(c, caminho));
            }
            AcaoPasta::Mover { artefatos, para } => {
                for a in artefatos {
                    if para.is_empty() {
                        o.local.remove(a);
                    } else {
                        o.local.insert(*a, para.clone());
                    }
                }
                if !para.is_empty() {
                    o.incluir(para);
                }
            }
            AcaoPasta::Arquivar {
                artefato,
                arquivado,
            } => {
                if *arquivado {
                    o.arquivados.insert(*artefato);
                } else {
                    o.arquivados.remove(artefato);
                }
            }
        }
    }
    o
}

/// Limpa e confere um caminho de pasta: partes sem espaços nas pontas, sem vazias, sem `\`,
/// sem `..`. Devolve o caminho normalizado (`A / B ` → `A/B`).
pub fn normalizar(caminho: &str) -> Result<String> {
    let partes: Vec<String> = caminho
        .replace('\\', "/")
        .split('/')
        .map(|p| p.trim().to_owned())
        .filter(|p| !p.is_empty())
        .collect();
    if partes.is_empty() {
        return Err(anyhow!("Informe o nome da pasta."));
    }
    for p in &partes {
        if p == "."
            || p == ".."
            || p.chars()
                .any(|c| matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        {
            return Err(anyhow!(
                "Nome de pasta inválido: \"{p}\". Evite : * ? \" < > |"
            ));
        }
        if p.chars().count() > 80 {
            return Err(anyhow!("Nome de pasta muito longo (máximo 80 letras)."));
        }
    }
    Ok(partes.join("/"))
}

/// Grava um evento e devolve-o.
fn gravar(root: &Path, acao: AcaoPasta, autor: &str) -> Result<EventoPasta> {
    if autor.trim().is_empty() {
        return Err(anyhow!("Informe o responsável."));
    }
    let e = EventoPasta {
        schema_version: projeto::SCHEMA_VERSION,
        event_id: Uuid::new_v4(),
        acao,
        autor: autor.trim().to_owned(),
        created_at: Utc::now(),
    };
    projeto::write_json_atomic(
        &projeto::data_root(root)
            .join("folders")
            .join(format!("{}.json", e.event_id)),
        &e,
    )?;
    Ok(e)
}

/// `true` se já existe uma pasta com o mesmo caminho, sem diferença de maiúsculas.
fn existe(o: &Organizacao, caminho: &str) -> bool {
    let c = caminho.to_lowercase();
    o.pastas.iter().any(|p| p.to_lowercase() == c)
}

/// Cria uma pasta.
pub fn criar_pasta(root: &Path, caminho: &str, autor: &str) -> Result<EventoPasta> {
    let caminho = normalizar(caminho)?;
    let p = projeto::open_project(root)?;
    if existe(&organizacao(&p.folders), &caminho) {
        return Err(anyhow!("A pasta \"{caminho}\" já existe."));
    }
    gravar(root, AcaoPasta::Criar { caminho }, autor)
}

/// Renomeia (ou move) uma pasta com tudo o que está dentro.
pub fn renomear_pasta(root: &Path, de: &str, para: &str, autor: &str) -> Result<EventoPasta> {
    let (de, para) = (normalizar(de)?, normalizar(para)?);
    let p = projeto::open_project(root)?;
    let o = organizacao(&p.folders);
    if !o.pastas.contains(&de) {
        return Err(anyhow!("A pasta \"{de}\" não existe."));
    }
    if dentro(&para, &de) {
        return Err(anyhow!(
            "Não dá para mover uma pasta para dentro dela mesma."
        ));
    }
    if existe(&o, &para) && para.to_lowercase() != de.to_lowercase() {
        return Err(anyhow!("Já existe a pasta \"{para}\"."));
    }
    gravar(root, AcaoPasta::Renomear { de, para }, autor)
}

/// Remove uma pasta vazia (sem documentos, arquivados inclusive, e sem subpastas).
pub fn remover_pasta(root: &Path, caminho: &str, autor: &str) -> Result<EventoPasta> {
    let caminho = normalizar(caminho)?;
    let p = projeto::open_project(root)?;
    let o = organizacao(&p.folders);
    if !o.pastas.contains(&caminho) {
        return Err(anyhow!("A pasta \"{caminho}\" não existe."));
    }
    if o.pastas
        .iter()
        .any(|c| c != &caminho && dentro(c, &caminho))
    {
        return Err(anyhow!(
            "A pasta \"{caminho}\" tem subpastas. Remova ou mova-as antes."
        ));
    }
    let n = o.local.values().filter(|c| dentro(c, &caminho)).count();
    if n > 0 {
        return Err(anyhow!(
            "A pasta \"{caminho}\" tem {n} documento(s). Mova-os antes de remover."
        ));
    }
    gravar(root, AcaoPasta::Remover { caminho }, autor)
}

/// Move documentos para uma pasta (`""` = raiz). A pasta é criada se não existir.
pub fn mover(root: &Path, artefatos: Vec<Uuid>, para: &str, autor: &str) -> Result<EventoPasta> {
    if artefatos.is_empty() {
        return Err(anyhow!("Escolha os documentos a mover."));
    }
    let para = if para.trim().is_empty() {
        String::new()
    } else {
        normalizar(para)?
    };
    let p = projeto::open_project(root)?;
    for id in &artefatos {
        if !p.artifacts.iter().any(|a| a.id == *id) {
            return Err(anyhow!("Documento não encontrado no projeto."));
        }
    }
    gravar(root, AcaoPasta::Mover { artefatos, para }, autor)
}

/// Arquiva um documento obsoleto, ou o tira do arquivo.
pub fn arquivar(root: &Path, artefato: Uuid, arquivado: bool, autor: &str) -> Result<EventoPasta> {
    let p = projeto::open_project(root)?;
    if !p.artifacts.iter().any(|a| a.id == artefato) {
        return Err(anyhow!("Documento não encontrado no projeto."));
    }
    let o = organizacao(&p.folders);
    if arquivado {
        if o.arquivados.contains(&artefato) {
            return Err(anyhow!("O documento já está arquivado."));
        }
        let estado = ciclo::ciclo_de(&p.lifecycle, artefato).estado;
        if estado != ciclo::Estado::Obsoleto {
            return Err(anyhow!(
                "Só documentos Obsoletos são arquivados (este está {}).",
                estado.rotulo()
            ));
        }
    } else if !o.arquivados.contains(&artefato) {
        return Err(anyhow!("O documento não está arquivado."));
    }
    gravar(
        root,
        AcaoPasta::Arquivar {
            artefato,
            arquivado,
        },
        autor,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ciclo::{mudar_estado, Estado},
        projeto::{add_artifact, initialize_project, open_project},
    };
    use std::fs;

    fn projeto() -> Result<(tempfile::TempDir, std::path::PathBuf, Uuid, Uuid)> {
        let t = tempfile::tempdir()?;
        let root = t.path().join("p");
        initialize_project(&root, "Teste")?;
        let (a, b) = (t.path().join("a.dwg"), t.path().join("b.pdf"));
        fs::write(&a, b"a")?;
        fs::write(&b, b"b")?;
        let ia = add_artifact(&root, &a, "DPG", "v1")?.artifact_id;
        let ib = add_artifact(&root, &b, "DPG", "v1")?.artifact_id;
        Ok((t, root, ia, ib))
    }

    fn org(root: &Path) -> Result<Organizacao> {
        Ok(organizacao(&open_project(root)?.folders))
    }

    #[test]
    fn criar_mover_renomear_remover() -> Result<()> {
        let (_t, root, a, b) = projeto()?;
        criar_pasta(&root, " Desenhos / Canteiro ", "DPG")?;
        assert!(
            criar_pasta(&root, "desenhos/canteiro", "DPG").is_err(),
            "repetida"
        );
        mover(&root, vec![a], "Desenhos/Canteiro", "DPG")?;
        mover(&root, vec![b], "Memoriais", "DPG")?; // cria a pasta ao mover
        let o = org(&root)?;
        assert_eq!(
            o.pastas.iter().cloned().collect::<Vec<_>>(),
            vec!["Desenhos", "Desenhos/Canteiro", "Memoriais"]
        );
        assert_eq!(o.pasta_de(a), "Desenhos/Canteiro");
        // renomear leva junto subpasta e documento
        renomear_pasta(&root, "Desenhos", "01 Desenhos", "DPG")?;
        assert!(renomear_pasta(&root, "01 Desenhos", "01 Desenhos/x", "DPG").is_err());
        let o = org(&root)?;
        assert_eq!(o.pasta_de(a), "01 Desenhos/Canteiro");
        assert!(!o.pastas.contains("Desenhos"));
        // remover: só vazia
        assert!(remover_pasta(&root, "Memoriais", "DPG").is_err());
        mover(&root, vec![b], "", "DPG")?;
        remover_pasta(&root, "Memoriais", "DPG")?;
        let o = org(&root)?;
        assert_eq!(o.pasta_de(b), "");
        assert!(!o.pastas.contains("Memoriais"));
        assert!(normalizar("a/../b").is_err() && normalizar("  ").is_err());
        Ok(())
    }

    #[test]
    fn arquivar_so_obsoletos() -> Result<()> {
        let (_t, root, a, _b) = projeto()?;
        assert!(arquivar(&root, a, true, "DPG").is_err());
        mudar_estado(&root, a, Estado::Obsoleto, "DPG", "Substituído")?;
        arquivar(&root, a, true, "DPG")?;
        assert!(org(&root)?.arquivados.contains(&a));
        arquivar(&root, a, false, "DPG")?;
        assert!(!org(&root)?.arquivados.contains(&a));
        Ok(())
    }
}
