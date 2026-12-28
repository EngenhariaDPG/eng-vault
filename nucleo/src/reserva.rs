//! Reserva de arquivos para edição — o "check-out" do Autodesk Vault (etapa 1 do roteiro).
//!
//! Reservar diz aos outros computadores "estou editando este arquivo". Registrar uma versão nova
//! devolve a reserva automaticamente (o "check-in"). A reserva também pode ser cancelada; a de
//! outra pessoa só forçando, e isso fica registrado.
//!
//! **Diferença do Vault:** sem servidor não há trava rígida. Dois computadores offline podem
//! reservar o mesmo arquivo; quando o Drive sincroniza, aparecem duas reservas ativas e a tela
//! mostra o conflito. Nada é perdido: cada um registra a sua versão e a divergência fica visível.
//!
//! Eventos em `ENGVAULT_DATA/reservations/<event_id>.json`, nunca editados.

use crate::{ciclo, projeto};
use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};
use uuid::Uuid;

/// O que o evento faz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acao {
    /// Abre uma reserva.
    Reservar,
    /// Fecha porque a versão nova foi registrada (check-in).
    Concluir,
    /// Fecha sem registrar versão (desistiu da edição).
    Cancelar,
    /// Fecha a reserva de outra pessoa (por exemplo, esqueceu reservado e está de férias).
    Forcar,
}

/// Um evento de reserva (imutável).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventoReserva {
    /// Versão do formato.
    pub schema_version: u32,
    /// Identificador do evento (nome do arquivo).
    pub event_id: Uuid,
    /// Artefato reservado.
    pub artifact_id: Uuid,
    /// O que o evento faz.
    pub acao: Acao,
    /// Nos eventos que fecham: a reserva fechada. `None` em `Reservar`.
    pub reserva_id: Option<Uuid>,
    /// Em `Reservar`: a versão exportada para editar (vira a versão-base sugerida).
    /// Em `Concluir`: a versão registrada.
    pub revision_id: Option<Uuid>,
    /// Quem fez.
    pub autor: String,
    /// Nome do computador (ajuda a achar onde o arquivo está aberto).
    pub computador: String,
    /// Observação (opcional ao reservar; obrigatória ao forçar).
    pub nota: String,
    /// Quando (UTC).
    pub created_at: DateTime<Utc>,
}

/// Reservas ainda abertas de um artefato (as `Reservar` sem evento que as feche).
/// Mais de uma = conflito (reservas feitas offline em computadores diferentes).
pub fn ativas(eventos: &[EventoReserva], artifact_id: Uuid) -> Vec<&EventoReserva> {
    let fechadas: HashSet<Uuid> = eventos
        .iter()
        .filter(|e| e.artifact_id == artifact_id && e.acao != Acao::Reservar)
        .filter_map(|e| e.reserva_id)
        .collect();
    let mut abertas: Vec<&EventoReserva> = eventos
        .iter()
        .filter(|e| e.artifact_id == artifact_id && e.acao == Acao::Reservar)
        .filter(|e| !fechadas.contains(&e.event_id))
        .collect();
    abertas.sort_by_key(|e| e.created_at);
    abertas
}

/// Compara responsáveis ignorando espaços e maiúsculas ("dpg" = "DPG ").
pub fn mesmo_autor(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Nome deste computador (Windows: `COMPUTERNAME`; Linux: `HOSTNAME`).
pub fn computador() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "computador desconhecido".into())
}

/// Grava um evento de reserva.
fn gravar(root: &Path, e: &EventoReserva) -> Result<()> {
    projeto::write_json_atomic(
        &projeto::data_root(root)
            .join("reservations")
            .join(format!("{}.json", e.event_id)),
        e,
    )
}

/// Monta um evento com os campos comuns preenchidos.
fn evento(artifact_id: Uuid, acao: Acao, autor: &str, nota: &str) -> EventoReserva {
    EventoReserva {
        schema_version: projeto::SCHEMA_VERSION,
        event_id: Uuid::new_v4(),
        artifact_id,
        acao,
        reserva_id: None,
        revision_id: None,
        autor: autor.trim().to_owned(),
        computador: computador(),
        nota: nota.trim().to_owned(),
        created_at: Utc::now(),
    }
}

/// Reserva um artefato para edição, a partir da versão mais recente.
///
/// Recusa se o estado não aceita versão nova (como o Vault, que não deixa reservar um arquivo
/// liberado) ou se já há reserva ativa.
pub fn reservar(root: &Path, artifact_id: Uuid, autor: &str, nota: &str) -> Result<EventoReserva> {
    if autor.trim().is_empty() {
        return Err(anyhow!("Informe o responsável antes de reservar."));
    }
    let p = projeto::open_project(root)?;
    let artefato = p
        .artifacts
        .iter()
        .find(|a| a.id == artifact_id)
        .ok_or_else(|| anyhow!("Artefato não encontrado no projeto."))?;
    let estado = ciclo::ciclo_de(&p.lifecycle, artifact_id).estado;
    if !estado.aceita_versao() {
        return Err(anyhow!(
            "O arquivo está {}. Volte para Em trabalho (ou abra nova revisão) antes de reservar.",
            estado.rotulo()
        ));
    }
    if let Some(r) = ativas(&p.reservations, artifact_id).first() {
        return Err(if mesmo_autor(&r.autor, autor) {
            anyhow!("Você já reservou este arquivo (em {}).", r.computador)
        } else {
            anyhow!(
                "O arquivo já está reservado por {} (em {}).",
                r.autor,
                r.computador
            )
        });
    }
    let mut e = evento(artifact_id, Acao::Reservar, autor, nota);
    e.revision_id = artefato.latest().map(|v| v.revision_id);
    gravar(root, &e)?;
    Ok(e)
}

/// Cancela uma reserva. A própria: normal. A de outra pessoa: só com `forcar` e justificativa.
pub fn cancelar(
    root: &Path,
    artifact_id: Uuid,
    reserva_id: Uuid,
    autor: &str,
    forcar: bool,
    nota: &str,
) -> Result<EventoReserva> {
    if autor.trim().is_empty() {
        return Err(anyhow!("Informe o responsável."));
    }
    let p = projeto::open_project(root)?;
    let r = ativas(&p.reservations, artifact_id)
        .into_iter()
        .find(|r| r.event_id == reserva_id)
        .ok_or_else(|| anyhow!("Esta reserva não está mais ativa."))?;
    let propria = mesmo_autor(&r.autor, autor);
    if !propria && !forcar {
        return Err(anyhow!(
            "A reserva é de {}. Para liberar a reserva de outra pessoa, use \"Forçar\".",
            r.autor
        ));
    }
    if !propria && nota.trim().is_empty() {
        return Err(anyhow!(
            "Explique por que a reserva de {} está sendo forçada.",
            r.autor
        ));
    }
    let acao = if propria {
        Acao::Cancelar
    } else {
        Acao::Forcar
    };
    let mut e = evento(artifact_id, acao, autor, nota);
    e.reserva_id = Some(reserva_id);
    gravar(root, &e)?;
    Ok(e)
}

/// Check-in: chamado ao registrar uma versão nova. Confere as reservas e, se a reserva é do
/// próprio autor, devolve-a depois de gravar a versão.
///
/// - Reserva de outra pessoa: recusa (ela está editando).
/// - Sem reserva: aceita (a reserva é opcional, como "aviso").
pub(crate) fn conferir_antes_de_versao(
    eventos: &[EventoReserva],
    artifact_id: Uuid,
    autor: &str,
) -> Result<Option<Uuid>> {
    let abertas = ativas(eventos, artifact_id);
    if let Some(outra) = abertas.iter().find(|r| !mesmo_autor(&r.autor, autor)) {
        return Err(anyhow!(
            "O arquivo está reservado por {} (em {}). Peça para registrar ou cancelar a reserva, ou force a liberação.",
            outra.autor,
            outra.computador
        ));
    }
    Ok(abertas.first().map(|r| r.event_id))
}

/// Fecha a reserva `reserva_id` com a versão registrada.
pub(crate) fn concluir(
    root: &Path,
    artifact_id: Uuid,
    reserva_id: Uuid,
    revision_id: Uuid,
    autor: &str,
) -> Result<()> {
    let mut e = evento(artifact_id, Acao::Concluir, autor, "Versão registrada");
    e.reserva_id = Some(reserva_id);
    e.revision_id = Some(revision_id);
    gravar(root, &e)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projeto::{add_artifact, add_revision, initialize_project, open_project};
    use std::fs;

    fn projeto() -> Result<(
        tempfile::TempDir,
        std::path::PathBuf,
        std::path::PathBuf,
        Uuid,
    )> {
        let t = tempfile::tempdir()?;
        let root = t.path().join("p");
        let arq = t.path().join("memorial.xlsx");
        initialize_project(&root, "Teste")?;
        fs::write(&arq, b"v1")?;
        let v1 = add_artifact(&root, &arq, "DPG", "Primeira versão")?;
        Ok((t, root, arq, v1.artifact_id))
    }

    #[test]
    fn check_out_e_check_in() -> Result<()> {
        let (_t, root, arq, id) = projeto()?;
        let r = reservar(&root, id, "DPG", "")?;
        // outra pessoa não registra versão nem reserva
        fs::write(&arq, b"v2")?;
        assert!(add_revision(&root, id, None, &arq, "BV", "x").is_err());
        assert!(reservar(&root, id, "BV", "").is_err());
        // quem reservou registra, e a reserva fecha sozinha
        add_revision(&root, id, None, &arq, "dpg", "Ajuste")?;
        let p = open_project(&root)?;
        assert!(ativas(&p.reservations, id).is_empty());
        let fecho = p
            .reservations
            .iter()
            .find(|e| e.acao == Acao::Concluir)
            .unwrap();
        assert_eq!(fecho.reserva_id, Some(r.event_id));
        Ok(())
    }

    #[test]
    fn cancelar_e_forcar() -> Result<()> {
        let (_t, root, _arq, id) = projeto()?;
        let r = reservar(&root, id, "DPG", "")?;
        assert!(cancelar(&root, id, r.event_id, "BV", false, "").is_err());
        assert!(cancelar(&root, id, r.event_id, "BV", true, "").is_err()); // sem justificativa
        let e = cancelar(&root, id, r.event_id, "BV", true, "DPG de férias")?;
        assert_eq!(e.acao, Acao::Forcar);
        assert!(ativas(&open_project(&root)?.reservations, id).is_empty());
        Ok(())
    }

    #[test]
    fn reserva_trava_mudanca_de_estado_e_liberado_nao_reserva() -> Result<()> {
        let (_t, root, _arq, id) = projeto()?;
        let r = reservar(&root, id, "DPG", "")?;
        assert!(ciclo::mudar_estado(&root, id, ciclo::Estado::Liberado, "DPG", "x").is_err());
        cancelar(&root, id, r.event_id, "DPG", false, "")?;
        ciclo::mudar_estado(&root, id, ciclo::Estado::Liberado, "DPG", "Emitido")?;
        assert!(reservar(&root, id, "DPG", "").is_err());
        Ok(())
    }

    #[test]
    fn reservas_offline_concorrentes_aparecem_como_conflito() -> Result<()> {
        let (_t, root, _arq, id) = projeto()?;
        reservar(&root, id, "DPG", "")?;
        // simula a reserva feita em outro computador, offline, que o Drive trouxe depois
        let mut outra = evento(id, Acao::Reservar, "BV", "");
        outra.computador = "NOTEBOOK-OBRA".into();
        gravar(&root, &outra)?;
        assert_eq!(ativas(&open_project(&root)?.reservations, id).len(), 2);
        Ok(())
    }
}
