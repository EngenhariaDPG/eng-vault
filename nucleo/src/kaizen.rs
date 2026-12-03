//! Registro de melhorias (Kaizen / ciclo PDCA) ligado aos artefatos do projeto.
//!
//! Cada melhoria é uma sequência de eventos em `ENGVAULT_DATA/improvements/<event_id>.json`.
//! Salvar nunca edita um evento: acrescenta um novo, que aponta para o anterior
//! (`parent_event_id`). O estado atual é o último evento da sequência.
//!
//! As etapas seguem um caminho controlado ([`ImprovementStatus::allowed_next`]) e não se chega a
//! "Em verificação" ou "Incorporada" sem o resultado da verificação.

use crate::projeto as project;
use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::Path};
use uuid::Uuid;

/// Etapa da melhoria no ciclo PDCA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImprovementStatus {
    /// Ideia registrada, ainda não avaliada.
    Idea,
    /// Em avaliação (causa, esforço, risco).
    Evaluation,
    /// Plano definido (Planejar).
    Planned,
    /// Ação em execução (Fazer).
    InProgress,
    /// Resultado sendo conferido (Verificar).
    Verification,
    /// Adotada como padrão (Agir).
    Incorporated,
    /// Encerrada sem adoção, com justificativa.
    NotAdopted,
}

impl ImprovementStatus {
    /// Todas as etapas, na ordem do caminho normal.
    pub const ALL: [Self; 7] = [
        Self::Idea,
        Self::Evaluation,
        Self::Planned,
        Self::InProgress,
        Self::Verification,
        Self::Incorporated,
        Self::NotAdopted,
    ];

    /// Etapas para onde se pode ir a partir desta (inclui ficar na mesma).
    /// A tela usa esta lista para só oferecer as opções válidas.
    pub fn allowed_next(self) -> Vec<Self> {
        Self::ALL
            .into_iter()
            .filter(|next| self.can_transition_to(*next))
            .collect()
    }

    /// Nome da etapa em português, como aparece na tela.
    pub fn label(self) -> &'static str {
        match self {
            Self::Idea => "Ideia",
            Self::Evaluation => "Em avaliação",
            Self::Planned => "Planejada",
            Self::InProgress => "Em execução",
            Self::Verification => "Em verificação",
            Self::Incorporated => "Incorporada",
            Self::NotAdopted => "Não adotada",
        }
    }

    /// Regra de transição entre etapas. Ficar na mesma etapa é sempre permitido (atualizar dados).
    fn can_transition_to(self, next: Self) -> bool {
        if self == next {
            return true;
        }
        matches!(
            (self, next),
            (Self::Idea, Self::Evaluation | Self::NotAdopted)
                | (
                    Self::Evaluation,
                    Self::Idea | Self::Planned | Self::NotAdopted
                )
                | (
                    Self::Planned,
                    Self::Evaluation | Self::InProgress | Self::NotAdopted
                )
                | (
                    Self::InProgress,
                    Self::Planned | Self::Verification | Self::NotAdopted
                )
                | (
                    Self::Verification,
                    Self::InProgress | Self::Planned | Self::Incorporated | Self::NotAdopted
                )
                | (Self::Incorporated, Self::InProgress)
        )
    }
}

/// Os campos que o usuário preenche na tela (o que vira um evento ao salvar).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ImprovementDraft {
    /// Título curto da melhoria (obrigatório).
    pub title: String,
    /// Pessoa ou função responsável pela melhoria (obrigatório).
    pub owner: String,
    /// Processo, conjunto, requisito ou artefato afetado.
    pub scope: String,
    /// Problema ou oportunidade observada (obrigatório).
    pub problem: String,
    /// Causa conhecida ou hipótese (opcional).
    pub cause_hypothesis: String,
    /// Evidência inicial que motivou a melhoria.
    pub observation_evidence: String,
    /// Linha de base: como o desempenho é hoje (obrigatório).
    pub baseline: String,
    /// Resultado esperado / critério de sucesso (obrigatório).
    pub success_criteria: String,
    /// Ação proposta (obrigatório).
    pub proposed_action: String,
    /// Riscos e impactos (segurança, função, fabricação, custo, conformidade).
    pub risk_assessment: String,
    /// Métrica usada para medir (opcional).
    pub metric: String,
    /// Resultado da verificação (obrigatório para Em verificação e Incorporada).
    pub verification_result: String,
    /// Evidências da verificação (arquivo, cálculo, teste, medição).
    pub verification_evidence: String,
    /// Lição aprendida / o que vira padrão.
    pub lessons_learned: String,
    /// Artefatos do projeto ligados à melhoria.
    pub related_artifact_ids: Vec<Uuid>,
    /// Etapa pedida (`None` = Ideia).
    pub status: Option<ImprovementStatus>,
}

impl ImprovementDraft {
    /// Rascunho preenchido com os dados de um evento (para continuar editando).
    pub fn from_event(event: &ImprovementEvent) -> Self {
        Self {
            title: event.title.clone(),
            owner: event.owner.clone(),
            scope: event.scope.clone(),
            problem: event.problem.clone(),
            cause_hypothesis: event.cause_hypothesis.clone(),
            observation_evidence: event.observation_evidence.clone(),
            baseline: event.baseline.clone(),
            success_criteria: event.success_criteria.clone(),
            proposed_action: event.proposed_action.clone(),
            risk_assessment: event.risk_assessment.clone(),
            metric: event.metric.clone(),
            verification_result: event.verification_result.clone(),
            verification_evidence: event.verification_evidence.clone(),
            lessons_learned: event.lessons_learned.clone(),
            related_artifact_ids: event.related_artifact_ids.clone(),
            status: Some(event.status),
        }
    }
}

/// Um evento do histórico de uma melhoria (imutável).
#[allow(missing_docs)] // os campos repetem os do rascunho, documentados na tela
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImprovementEvent {
    pub schema_version: u32,
    pub event_id: Uuid,
    pub improvement_id: Uuid,
    pub sequence: u32,
    pub parent_event_id: Option<Uuid>,
    pub status: ImprovementStatus,
    pub title: String,
    pub owner: String,
    pub scope: String,
    pub recorded_by: String,
    pub problem: String,
    pub cause_hypothesis: String,
    pub observation_evidence: String,
    pub baseline: String,
    pub success_criteria: String,
    pub proposed_action: String,
    pub risk_assessment: String,
    pub metric: String,
    pub verification_result: String,
    pub verification_evidence: String,
    pub lessons_learned: String,
    pub related_artifact_ids: Vec<Uuid>,
    pub change_note: String,
    pub created_at: DateTime<Utc>,
}

/// Uma melhoria com todo o histórico dela, em ordem.
#[derive(Debug, Clone, Serialize)]
pub struct Improvement {
    /// Identificador da melhoria.
    pub id: Uuid,
    /// Eventos em ordem de sequência (o último é o estado atual).
    pub history: Vec<ImprovementEvent>,
}

impl Improvement {
    /// Estado atual (último evento).
    pub fn current(&self) -> &ImprovementEvent {
        self.history
            .last()
            .expect("a loaded improvement always contains at least one event")
    }

    /// `true` se duas atualizações partem do mesmo evento (trabalho concorrente).
    pub fn has_branch(&self) -> bool {
        let mut parent_counts = HashMap::<Uuid, usize>::new();
        for event in &self.history {
            if let Some(parent) = event.parent_event_id {
                *parent_counts.entry(parent).or_default() += 1;
            }
        }
        parent_counts.values().any(|count| *count > 1)
    }
}

/// Lê todas as melhorias de `ENGVAULT_DATA/improvements/`.
/// Cópias de conflito do Drive (mesmo `event_id`) são lidas uma vez só.
pub(crate) fn load_improvements(
    base: &Path,
    warnings: &mut Vec<String>,
) -> Result<Vec<Improvement>> {
    let events: Vec<ImprovementEvent> = project::read_event_dir(
        &base.join("improvements"),
        "melhoria",
        |e: &ImprovementEvent| (e.schema_version, e.event_id),
        warnings,
    )?;
    let mut grouped: HashMap<Uuid, Vec<ImprovementEvent>> = HashMap::new();
    for event in events {
        grouped.entry(event.improvement_id).or_default().push(event);
    }
    let mut improvements: Vec<Improvement> = grouped
        .into_iter()
        .map(|(id, mut history)| {
            history.sort_by(|a, b| {
                a.sequence
                    .cmp(&b.sequence)
                    .then_with(|| a.created_at.cmp(&b.created_at))
                    .then_with(|| a.event_id.cmp(&b.event_id))
            });
            Improvement { id, history }
        })
        .collect();
    improvements.sort_by(|a, b| {
        a.current()
            .title
            .to_lowercase()
            .cmp(&b.current().title.to_lowercase())
    });
    Ok(improvements)
}

/// Grava uma melhoria nova (`improvement_id = None`) ou uma atualização de uma existente.
///
/// Confere campos obrigatórios, artefatos vinculados, transição de etapa e resultado da
/// verificação; depois acrescenta um evento novo ao histórico.
pub fn save_improvement(
    root: &Path,
    improvement_id: Option<Uuid>,
    draft: &ImprovementDraft,
    recorded_by: &str,
    change_note: &str,
) -> Result<ImprovementEvent> {
    validate_draft(draft, recorded_by, change_note)?;
    let loaded = project::open_project(root)?;
    for artifact_id in &draft.related_artifact_ids {
        if !loaded
            .artifacts
            .iter()
            .any(|artifact| artifact.id == *artifact_id)
        {
            return Err(anyhow!(
                "Um artefato relacionado não pertence a este projeto."
            ));
        }
    }

    let requested_status = draft.status.unwrap_or(ImprovementStatus::Idea);
    let (id, sequence, parent_event_id) = match improvement_id {
        Some(id) => {
            let improvement = loaded
                .improvements
                .iter()
                .find(|improvement| improvement.id == id)
                .ok_or_else(|| anyhow!("Registro de melhoria não encontrado."))?;
            let current = improvement.current();
            if !current.status.can_transition_to(requested_status) {
                return Err(anyhow!(
                    "Transição não permitida de '{}' para '{}'. Revise a etapa PDCA.",
                    current.status.label(),
                    requested_status.label()
                ));
            }
            (
                id,
                improvement
                    .history
                    .iter()
                    .map(|event| event.sequence)
                    .max()
                    .unwrap_or(0)
                    + 1,
                Some(current.event_id),
            )
        }
        None => {
            if requested_status != ImprovementStatus::Idea {
                return Err(anyhow!("Uma nova melhoria deve iniciar na etapa Ideia."));
            }
            (Uuid::new_v4(), 1, None)
        }
    };

    if matches!(
        requested_status,
        ImprovementStatus::Verification | ImprovementStatus::Incorporated
    ) && draft.verification_result.trim().is_empty()
    {
        return Err(anyhow!(
            "Registre o resultado da verificação antes de avançar para esta etapa."
        ));
    }

    let event = ImprovementEvent {
        schema_version: project::SCHEMA_VERSION,
        event_id: Uuid::new_v4(),
        improvement_id: id,
        sequence,
        parent_event_id,
        status: requested_status,
        title: draft.title.trim().to_owned(),
        owner: draft.owner.trim().to_owned(),
        scope: draft.scope.trim().to_owned(),
        recorded_by: recorded_by.trim().to_owned(),
        problem: draft.problem.trim().to_owned(),
        cause_hypothesis: draft.cause_hypothesis.trim().to_owned(),
        observation_evidence: draft.observation_evidence.trim().to_owned(),
        baseline: draft.baseline.trim().to_owned(),
        success_criteria: draft.success_criteria.trim().to_owned(),
        proposed_action: draft.proposed_action.trim().to_owned(),
        risk_assessment: draft.risk_assessment.trim().to_owned(),
        metric: draft.metric.trim().to_owned(),
        verification_result: draft.verification_result.trim().to_owned(),
        verification_evidence: draft.verification_evidence.trim().to_owned(),
        lessons_learned: draft.lessons_learned.trim().to_owned(),
        related_artifact_ids: draft.related_artifact_ids.clone(),
        change_note: change_note.trim().to_owned(),
        created_at: Utc::now(),
    };

    // Cada atualização é um evento JSON novo: nenhuma etapa anterior é sobrescrita.
    let event_path = project::data_root(root)
        .join("improvements")
        .join(format!("{}.json", event.event_id));
    project::write_json_atomic(&event_path, &event)?;
    Ok(event)
}

/// Campos obrigatórios em toda gravação.
fn validate_draft(draft: &ImprovementDraft, recorded_by: &str, change_note: &str) -> Result<()> {
    for (label, value) in [
        ("título", draft.title.as_str()),
        ("responsável", draft.owner.as_str()),
        ("problema observado", draft.problem.as_str()),
        ("linha de base", draft.baseline.as_str()),
        (
            "resultado esperado / critério de sucesso",
            draft.success_criteria.as_str(),
        ),
        ("ação proposta", draft.proposed_action.as_str()),
        ("autor do registro", recorded_by),
        ("justificativa da atualização", change_note),
    ] {
        if value.trim().is_empty() {
            return Err(anyhow!("Preencha o campo obrigatório: {label}."));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn allowed_next_matches_rules() {
        use ImprovementStatus::*;
        assert_eq!(Idea.allowed_next(), vec![Idea, Evaluation, NotAdopted]);
        assert!(NotAdopted.allowed_next() == vec![NotAdopted]);
        assert!(Verification.allowed_next().contains(&Incorporated));
    }

    fn valid_draft() -> ImprovementDraft {
        ImprovementDraft {
            title: "Reduzir retrabalho na revisão de desenhos".to_owned(),
            owner: "Engenharia".to_owned(),
            scope: "Processo de emissão de desenhos mecânicos".to_owned(),
            problem: "Dimensões críticas são verificadas tardiamente".to_owned(),
            cause_hypothesis: "Não existe ponto de checagem padronizado antes da emissão"
                .to_owned(),
            observation_evidence: "Duas devoluções no último conjunto".to_owned(),
            baseline: "2 ciclos médios de correção por desenho".to_owned(),
            success_criteria: "No máximo 1 ciclo de correção em 90% dos desenhos".to_owned(),
            proposed_action: "Adicionar checklist de dimensões críticas antes da emissão"
                .to_owned(),
            status: Some(ImprovementStatus::Idea),
            ..Default::default()
        }
    }

    #[test]
    fn improvement_updates_are_append_only_and_linked_to_artifacts() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("project");
        let source = temp.path().join("drawing.pdf");
        fs::write(&source, b"drawing")?;
        project::initialize_project(&root, "Projeto de teste")?;
        let artifact = project::add_artifact(&root, &source, "ENG", "Emissão inicial")?;

        let mut draft = valid_draft();
        draft.related_artifact_ids.push(artifact.artifact_id);
        let created = save_improvement(
            &root,
            None,
            &draft,
            "ENG",
            "Registro inicial da oportunidade",
        )?;
        assert_eq!(created.sequence, 1);
        assert_eq!(created.status, ImprovementStatus::Idea);

        draft.status = Some(ImprovementStatus::Evaluation);
        let updated = save_improvement(
            &root,
            Some(created.improvement_id),
            &draft,
            "REV",
            "Iniciada avaliação da causa e do esforço",
        )?;
        assert_eq!(updated.sequence, 2);
        assert_eq!(updated.parent_event_id, Some(created.event_id));

        let loaded = project::open_project(&root)?;
        assert_eq!(loaded.improvements.len(), 1);
        assert_eq!(loaded.improvements[0].history.len(), 2);
        assert_eq!(
            loaded.improvements[0].current().status,
            ImprovementStatus::Evaluation
        );
        assert_eq!(loaded.improvements[0].current().recorded_by, "REV");
        assert_eq!(
            loaded.improvements[0].current().related_artifact_ids,
            vec![artifact.artifact_id]
        );
        Ok(())
    }

    #[test]
    fn improvement_rejects_invalid_transitions_and_unverified_closure() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("project");
        project::initialize_project(&root, "Projeto de teste")?;
        let mut draft = valid_draft();
        let created = save_improvement(&root, None, &draft, "ENG", "Registro inicial")?;

        draft.status = Some(ImprovementStatus::Incorporated);
        assert!(save_improvement(
            &root,
            Some(created.improvement_id),
            &draft,
            "ENG",
            "Tentativa de avançar"
        )
        .unwrap_err()
        .to_string()
        .contains("Transição não permitida"));

        draft.status = Some(ImprovementStatus::Evaluation);
        let evaluated = save_improvement(
            &root,
            Some(created.improvement_id),
            &draft,
            "ENG",
            "Avaliação concluída",
        )?;
        draft.status = Some(ImprovementStatus::Planned);
        let planned = save_improvement(
            &root,
            Some(created.improvement_id),
            &draft,
            "ENG",
            "Plano aprovado",
        )?;
        draft.status = Some(ImprovementStatus::InProgress);
        let started = save_improvement(
            &root,
            Some(created.improvement_id),
            &draft,
            "ENG",
            "Execução iniciada",
        )?;
        draft.status = Some(ImprovementStatus::Verification);
        assert!(save_improvement(
            &root,
            Some(created.improvement_id),
            &draft,
            "ENG",
            "Verificação sem resultado"
        )
        .unwrap_err()
        .to_string()
        .contains("resultado da verificação"));
        draft.verification_result = "Checklist revisado e aplicado em um lote piloto".to_owned();
        let verified = save_improvement(
            &root,
            Some(created.improvement_id),
            &draft,
            "ENG",
            "Resultado do piloto registrado",
        )?;
        assert_eq!(verified.status, ImprovementStatus::Verification);
        assert_eq!(verified.sequence, 5);
        assert_eq!(evaluated.sequence, 2);
        assert_eq!(planned.sequence, 3);
        assert_eq!(started.sequence, 4);
        Ok(())
    }
}
