use crate::{
    kaizen::{self, Improvement, ImprovementDraft, ImprovementStatus},
    project::{self, Artifact, LoadedProject, RecentProject, RevisionEvent},
};
use eframe::egui;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppPage {
    Artifacts,
    Improvements,
}

pub struct EngVaultApp {
    db: Option<Connection>,
    recents: Vec<RecentProject>,
    active_root: Option<PathBuf>,
    loaded: Option<LoadedProject>,
    page: AppPage,
    selected_artifact: Option<Uuid>,
    author: String,
    change_note: String,
    new_project_name: String,
    selected_improvement: Option<Uuid>,
    improvement_draft: ImprovementDraft,
    improvement_change_note: String,
    status: String,
    error: Option<String>,
}

impl EngVaultApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self {
            db: None,
            recents: Vec::new(),
            active_root: None,
            loaded: None,
            page: AppPage::Artifacts,
            selected_artifact: None,
            author: String::new(),
            change_note: String::new(),
            new_project_name: String::new(),
            selected_improvement: None,
            improvement_draft: ImprovementDraft::default(),
            improvement_change_note: String::new(),
            status: "Crie um projeto ou abra uma pasta EngVault existente.".to_owned(),
            error: None,
        };
        match project::local_db() {
            Ok(db) => {
                app.recents = project::recent_projects(&db).unwrap_or_default();
                app.db = Some(db);
            }
            Err(err) => app.error = Some(format!("Falha ao abrir o índice local: {err:#}")),
        }
        app
    }

    fn open_project(&mut self, root: PathBuf) {
        match project::open_project(&root) {
            Ok(loaded) => {
                if let Some(db) = &self.db {
                    if let Err(err) = project::remember_project(db, &root, &loaded.info.name) {
                        self.error = Some(format!(
                            "Projeto aberto, mas não foi possível atualizar o índice local: {err:#}"
                        ));
                    }
                    self.recents = project::recent_projects(db).unwrap_or_default();
                }
                self.selected_artifact = loaded.artifacts.first().map(|a| a.id);
                self.selected_improvement = None;
                self.page = AppPage::Artifacts;
                self.status = format!("Projeto aberto: {}", loaded.info.name);
                self.active_root = Some(root);
                self.loaded = Some(loaded);
            }
            Err(err) => self.error = Some(format!("Não foi possível abrir o projeto: {err:#}")),
        }
    }

    fn refresh(&mut self) {
        if let Some(root) = self.active_root.clone() {
            match project::open_project(&root) {
                Ok(loaded) => {
                    if self
                        .selected_artifact
                        .is_none_or(|id| !loaded.artifacts.iter().any(|a| a.id == id))
                    {
                        self.selected_artifact = loaded.artifacts.first().map(|a| a.id);
                    }
                    if self
                        .selected_improvement
                        .is_some_and(|id| !loaded.improvements.iter().any(|item| item.id == id))
                    {
                        self.selected_improvement = None;
                    }
                    self.loaded = Some(loaded);
                    self.status = "Dados atualizados a partir da pasta do projeto.".to_owned();
                }
                Err(err) => self.error = Some(format!("Falha ao atualizar: {err:#}")),
            }
        }
    }

    fn create_project(&mut self) {
        let Some(root) = rfd::FileDialog::new()
            .set_title("Escolha a pasta do projeto")
            .pick_folder()
        else {
            return;
        };
        match project::initialize_project(&root, &self.new_project_name) {
            Ok(info) => {
                self.new_project_name.clear();
                self.status = format!("Projeto '{}' criado.", info.name);
                self.open_project(root);
            }
            Err(err) => self.error = Some(format!("Não foi possível criar projeto: {err:#}")),
        }
    }

    fn browse_project(&mut self) {
        if let Some(root) = rfd::FileDialog::new()
            .set_title("Selecione a pasta que contém ENGVAULT_DATA")
            .pick_folder()
        {
            self.open_project(root);
        }
    }

    fn add_artifact(&mut self) {
        let Some(root) = self.active_root.clone() else {
            return;
        };
        if !self.check_change_fields() {
            return;
        }
        let Some(source) = rfd::FileDialog::new()
            .set_title("Selecione um arquivo de engenharia")
            .pick_file()
        else {
            return;
        };
        match project::add_artifact(&root, &source, &self.author, &self.change_note) {
            Ok(event) => {
                self.selected_artifact = Some(event.artifact_id);
                self.change_note.clear();
                self.status = format!("Artefato '{}' registrado como revisão 1.", event.file_name);
                self.refresh();
            }
            Err(err) => self.error = Some(format!("Falha ao registrar arquivo: {err:#}")),
        }
    }

    fn add_revision(&mut self) {
        let (Some(root), Some(id)) = (self.active_root.clone(), self.selected_artifact) else {
            return;
        };
        if !self.check_change_fields() {
            return;
        }
        let Some(source) = rfd::FileDialog::new()
            .set_title("Selecione o arquivo alterado para criar uma nova revisão")
            .pick_file()
        else {
            return;
        };
        match project::add_revision(&root, id, &source, &self.author, &self.change_note) {
            Ok(event) => {
                self.change_note.clear();
                self.status = format!(
                    "Revisão {} registrada para '{}'.",
                    event.revision_number, event.file_name
                );
                self.refresh();
            }
            Err(err) => self.error = Some(format!("Falha ao registrar revisão: {err:#}")),
        }
    }

    fn check_change_fields(&mut self) -> bool {
        if self.author.trim().is_empty() {
            self.error =
                Some("Preencha o campo Responsável antes de registrar alterações.".to_owned());
            return false;
        }
        if self.change_note.trim().is_empty() {
            self.error =
                Some("Preencha a justificativa da alteração antes de continuar.".to_owned());
            return false;
        }
        true
    }

    fn export(&mut self, root: &Path, revision: &RevisionEvent) {
        let Some(destination) = rfd::FileDialog::new()
            .set_title("Exportar esta revisão")
            .set_file_name(&revision.file_name)
            .save_file()
        else {
            return;
        };
        match project::export_revision(root, revision, &destination) {
            Ok(()) => self.status = format!("Revisão exportada para {}", destination.display()),
            Err(err) => self.error = Some(format!("Falha ao exportar revisão: {err:#}")),
        }
    }

    fn begin_new_improvement(&mut self) {
        self.selected_improvement = None;
        self.improvement_draft = ImprovementDraft {
            status: Some(ImprovementStatus::Idea),
            ..Default::default()
        };
        self.improvement_change_note.clear();
    }

    fn select_improvement(&mut self, improvement: &Improvement) {
        self.selected_improvement = Some(improvement.id);
        self.improvement_draft = ImprovementDraft::from_event(improvement.current());
        self.improvement_change_note.clear();
    }

    fn save_improvement(&mut self) {
        let Some(root) = self.active_root.clone() else {
            return;
        };
        if self.author.trim().is_empty() {
            self.error = Some("Informe quem está registrando esta melhoria.".to_owned());
            return;
        }
        if self.improvement_change_note.trim().is_empty() {
            self.error = Some("Informe o motivo desta atualização do ciclo Kaizen.".to_owned());
            return;
        }
        let prior_status = self.selected_improvement.and_then(|id| {
            self.loaded
                .as_ref()?
                .improvements
                .iter()
                .find(|improvement| improvement.id == id)
                .map(|improvement| improvement.current().status)
        });
        match kaizen::save_improvement(
            &root,
            self.selected_improvement,
            &self.improvement_draft,
            &self.author,
            &self.improvement_change_note,
        ) {
            Ok(event) => {
                self.selected_improvement = Some(event.improvement_id);
                self.improvement_change_note.clear();
                self.status = match prior_status {
                    Some(previous) if previous != event.status => format!(
                        "Melhoria atualizada: {} → {} (evento histórico {} registrado).",
                        previous.label(),
                        event.status.label(),
                        event.sequence
                    ),
                    Some(_) => format!(
                        "Atualização {} registrada no histórico Kaizen.",
                        event.sequence
                    ),
                    None => format!("Melhoria registrada como {}.", event.status.label()),
                };
                self.refresh();
            }
            Err(err) => {
                self.error = Some(format!("Não foi possível registrar a melhoria: {err:#}"))
            }
        }
    }
}

impl eframe::App for EngVaultApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("EngVault");
                ui.label("Gestão de revisões e melhoria contínua em engenharia");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Abrir pasta de projeto").clicked() {
                        self.browse_project();
                    }
                });
            });
        });

        egui::SidePanel::left("sidebar")
            .resizable(true)
            .default_width(265.0)
            .show(ctx, |ui| {
                ui.heading("Projetos");
                ui.add_space(6.0);
                ui.label("Criar projeto local ou dentro da pasta sincronizada pelo Google Drive for desktop:");
                ui.add(egui::TextEdit::singleline(&mut self.new_project_name).hint_text("Nome do novo projeto"));
                if ui.button("Criar na pasta escolhida…").clicked() {
                    self.create_project();
                }
                ui.separator();
                ui.label("Recentes neste computador");
                let recent_list = self.recents.clone();
                for recent in recent_list {
                    let selected = self.active_root.as_ref() == Some(&recent.path);
                    if ui
                        .selectable_label(
                            selected,
                            format!(
                                "{}\n{}\nÚltimo acesso: {}",
                                recent.name,
                                recent.path.display(),
                                recent.last_opened
                            ),
                        )
                        .clicked()
                    {
                        self.open_project(recent.path.clone());
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.separator();
                    ui.label("Rust · armazenamento local-first");
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(err) = self.error.clone() {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.colored_label(egui::Color32::from_rgb(180, 35, 35), err);
                        if ui.button("Fechar").clicked() {
                            self.error = None;
                        }
                    });
                });
                ui.add_space(8.0);
            }
            ui.label(&self.status);
            let Some(loaded) = self.loaded.clone() else {
                ui.add_space(24.0);
                ui.heading("Engenharia com histórico e melhoria contínua.");
                ui.label("Crie um projeto ou abra uma pasta EngVault. Registre arquivos de qualquer formato e acompanhe melhorias pelo ciclo PDCA.");
                ui.add_space(16.0);
                ui.label("Para compartilhamento, escolha uma pasta que o Google Drive for desktop sincronize. O programa funciona offline e grava registros imutáveis nessa pasta.");
                return;
            };

            ui.horizontal(|ui| {
                ui.heading(&loaded.info.name);
                ui.label(format!(
                    "· {} artefato(s) · {} melhoria(s)",
                    loaded.artifacts.len(),
                    loaded.improvements.len()
                ));
                if ui.button("Atualizar do disco").clicked() {
                    self.refresh();
                }
            });
            ui.small(format!("Pasta: {}", loaded.root.display()));
            ui.horizontal(|ui| {
                ui.label("Usuário da sessão:");
                ui.add(egui::TextEdit::singleline(&mut self.author).desired_width(260.0).hint_text("Nome / iniciais"));
                ui.small("Identifica quem registra alterações e melhorias neste computador.");
            });
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.page, AppPage::Artifacts, "Artefatos e revisões");
                ui.selectable_value(&mut self.page, AppPage::Improvements, "Kaizen / PDCA");
            });
            ui.separator();

            match self.page {
                AppPage::Artifacts => render_artifacts(ui, &loaded, self),
                AppPage::Improvements => render_improvements(ui, &loaded, self),
            }

            for warning in &loaded.warnings {
                ui.colored_label(egui::Color32::from_rgb(170, 100, 0), warning);
            }
            if !loaded.warnings.is_empty() {
                ui.small("Registros ilegíveis ou não suportados foram preservados, sem alteração automática.");
            }
        });
    }
}

fn render_artifacts(ui: &mut egui::Ui, loaded: &LoadedProject, app: &mut EngVaultApp) {
    egui::CollapsingHeader::new("Registrar alteração de arquivo")
        .default_open(true)
        .show(ui, |ui| {
            ui.label("Justificativa / descrição da mudança (obrigatória)");
            ui.add(
                egui::TextEdit::multiline(&mut app.change_note)
                    .desired_rows(2)
                    .hint_text("Ex.: ajuste de furação conforme revisão do requisito R-014"),
            );
            ui.horizontal(|ui| {
                if ui.button("Adicionar artefato…").clicked() {
                    app.add_artifact();
                }
                let can_rev = app.selected_artifact.is_some();
                if ui
                    .add_enabled(
                        can_rev,
                        egui::Button::new("Criar nova revisão do selecionado…"),
                    )
                    .clicked()
                {
                    app.add_revision();
                }
            });
        });
    ui.add_space(6.0);
    ui.columns(2, |columns| {
        columns[0].heading("Artefatos");
        egui::ScrollArea::vertical()
            .id_salt("artifact_list")
            .show(&mut columns[0], |ui| {
                if loaded.artifacts.is_empty() {
                    ui.label("Nenhum arquivo registrado ainda.");
                }
                for artifact in &loaded.artifacts {
                    let selected = app.selected_artifact == Some(artifact.id);
                    let label = format!(
                        "{}\n{} revisão(ões)",
                        artifact.file_name,
                        artifact.revisions.len()
                    );
                    if ui.selectable_label(selected, label).clicked() {
                        app.selected_artifact = Some(artifact.id);
                    }
                }
            });

        columns[1].heading("Histórico de revisões");
        let selected = app
            .selected_artifact
            .and_then(|id| loaded.artifacts.iter().find(|artifact| artifact.id == id));
        if let Some(artifact) = selected {
            render_history(&mut columns[1], loaded, artifact, app);
        } else {
            columns[1].label("Selecione um artefato para ver seu histórico.");
        }
    });
}

fn render_improvements(ui: &mut egui::Ui, loaded: &LoadedProject, app: &mut EngVaultApp) {
    ui.horizontal(|ui| {
        ui.heading("Registro de melhorias — ciclo PDCA");
        if ui.button("Nova melhoria").clicked() {
            app.begin_new_improvement();
        }
    });
    ui.label("Cada salvamento acrescenta um evento ao histórico; etapas e registros anteriores não são apagados.");
    ui.columns(2, |columns| {
        columns[0].heading("Melhorias registradas");
        egui::ScrollArea::vertical()
            .id_salt("improvement_list")
            .show(&mut columns[0], |ui| {
                if loaded.improvements.is_empty() {
                    ui.label("Ainda não há melhorias neste projeto.");
                    ui.small("Use uma melhoria para registrar problema, linha de base, meta, ação e aprendizado.");
                }
                for improvement in &loaded.improvements {
                    let current = improvement.current();
                    let selected = app.selected_improvement == Some(improvement.id);
                    let label = format!(
                        "{}\n{} · atualização {}",
                        current.title,
                        current.status.label(),
                        current.sequence
                    );
                    if ui.selectable_label(selected, label).clicked() {
                        app.select_improvement(improvement);
                    }
                }
            });

        egui::ScrollArea::vertical()
            .id_salt("improvement_form")
            .show(&mut columns[1], |ui| {
                let is_existing = app.selected_improvement.is_some();
                ui.heading(if is_existing { "Atualizar melhoria" } else { "Registrar oportunidade" });
                if is_existing {
                    if let Some(record) = loaded.improvements.iter().find(|item| Some(item.id) == app.selected_improvement) {
                        ui.small(format!("ID: {} · histórico com {} evento(s)", record.id, record.history.len()));
                        if record.has_branch() {
                            ui.colored_label(
                                egui::Color32::from_rgb(180, 90, 0),
                                "Divergência: há atualizações concorrentes partindo da mesma etapa. Compare o histórico antes de avançar.",
                            );
                        }
                    }
                } else {
                    ui.small("Uma oportunidade nova sempre começa na etapa Ideia.");
                }

                ui.separator();
                text_single(ui, "Título", &mut app.improvement_draft.title, "Ex.: reduzir retrabalho na revisão de desenhos");
                text_single(ui, "Responsável pela melhoria", &mut app.improvement_draft.owner, "Pessoa ou função responsável");
                text_single(ui, "Processo / conjunto / requisito afetado", &mut app.improvement_draft.scope, "Identifique o escopo técnico ou processo relacionado");
                text_multi(ui, "Problema ou oportunidade observada *", &mut app.improvement_draft.problem, 3, "O que ocorre hoje? Onde foi observado?");
                text_multi(ui, "Causa ou hipótese (opcional)", &mut app.improvement_draft.cause_hypothesis, 2, "Causa conhecida ou hipótese a verificar");
                text_multi(ui, "Evidência inicial", &mut app.improvement_draft.observation_evidence, 2, "Observações, ocorrências ou documentos que motivaram a melhoria");
                text_multi(ui, "Linha de base / condição atual *", &mut app.improvement_draft.baseline, 2, "Como o desempenho é hoje? Inclua período ou unidade se aplicável");
                text_multi(ui, "Resultado esperado / critério de sucesso *", &mut app.improvement_draft.success_criteria, 2, "Como será decidido se melhorou?");
                text_single(ui, "Métrica (opcional)", &mut app.improvement_draft.metric, "Ex.: horas de retrabalho por desenho / mês");
                text_multi(ui, "Ação proposta *", &mut app.improvement_draft.proposed_action, 3, "Mudança ou experimento planejado");
                text_multi(ui, "Riscos e impactos", &mut app.improvement_draft.risk_assessment, 2, "Segurança, função, fabricação, manutenção, custo ou conformidade");

                let status_value = app.improvement_draft.status.unwrap_or(ImprovementStatus::Idea);
                let mut selected_status = status_value;
                egui::ComboBox::from_label("Etapa PDCA")
                    .selected_text(selected_status.label())
                    .show_ui(ui, |ui| {
                        for status in [
                            ImprovementStatus::Idea,
                            ImprovementStatus::Evaluation,
                            ImprovementStatus::Planned,
                            ImprovementStatus::InProgress,
                            ImprovementStatus::Verification,
                            ImprovementStatus::Incorporated,
                            ImprovementStatus::NotAdopted,
                        ] {
                            ui.selectable_value(&mut selected_status, status, status.label());
                        }
                    });
                app.improvement_draft.status = Some(selected_status);
                text_multi(ui, "Resultado da verificação", &mut app.improvement_draft.verification_result, 3, "Obrigatório para Em verificação ou Incorporada");
                text_multi(ui, "Evidências da verificação", &mut app.improvement_draft.verification_evidence, 2, "Arquivo, cálculo, teste, medição ou observação que sustenta o resultado");
                text_multi(ui, "Lição aprendida / padronização", &mut app.improvement_draft.lessons_learned, 2, "O que deve ser mantido, ajustado ou evitado?");

                ui.collapsing("Artefatos relacionados", |ui| {
                    if loaded.artifacts.is_empty() {
                        ui.label("Cadastre artefatos na aba Artefatos e revisões para vinculá-los aqui.");
                    }
                    for artifact in &loaded.artifacts {
                        let mut included = app.improvement_draft.related_artifact_ids.contains(&artifact.id);
                        if ui.checkbox(&mut included, format!("{} · {}", artifact.file_name, artifact.id)).changed() {
                            if included {
                                if !app.improvement_draft.related_artifact_ids.contains(&artifact.id) {
                                    app.improvement_draft.related_artifact_ids.push(artifact.id);
                                }
                            } else {
                                app.improvement_draft.related_artifact_ids.retain(|id| *id != artifact.id);
                            }
                        }
                    }
                });
                text_multi(ui, "Justificativa desta atualização *", &mut app.improvement_change_note, 2, "O que está sendo registrado ou por que a etapa mudou?");

                ui.horizontal(|ui| {
                    let button = if is_existing { "Registrar nova atualização" } else { "Registrar melhoria" };
                    if ui.button(button).clicked() {
                        app.save_improvement();
                    }
                    if is_existing && ui.button("Limpar / nova melhoria").clicked() {
                        app.begin_new_improvement();
                    }
                });

                if let Some(record) = loaded.improvements.iter().find(|item| Some(item.id) == app.selected_improvement) {
                    ui.separator();
                    ui.heading("Histórico do ciclo");
                    for event in record.history.iter().rev() {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.strong(format!("Atualização {} · {}", event.sequence, event.status.label()));
                                ui.label(event.created_at.format("%d/%m/%Y %H:%M UTC").to_string());
                            });
                            ui.label(format!("Registrado por: {} · Responsável: {}", event.recorded_by, event.owner));
                            ui.label(format!("Justificativa: {}", event.change_note));
                            ui.small(format!("Evento: {} · Base: {}", event.event_id, event.parent_event_id.map(|id| id.to_string()).unwrap_or_else(|| "abertura".to_owned())));
                        });
                    }
                }
            });
    });
}

fn text_single(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str) {
    ui.label(label);
    ui.add(
        egui::TextEdit::singleline(value)
            .desired_width(f32::INFINITY)
            .hint_text(hint),
    );
}

fn text_multi(ui: &mut egui::Ui, label: &str, value: &mut String, rows: usize, hint: &str) {
    ui.label(label);
    ui.add(
        egui::TextEdit::multiline(value)
            .desired_rows(rows)
            .desired_width(f32::INFINITY)
            .hint_text(hint),
    );
}

fn render_history(
    ui: &mut egui::Ui,
    loaded: &LoadedProject,
    artifact: &Artifact,
    app: &mut EngVaultApp,
) {
    ui.label(format!("{} · ID {}", artifact.file_name, artifact.id));
    let mut parent_counts = std::collections::HashMap::<String, usize>::new();
    for revision in &artifact.revisions {
        if let Some(parent) = &revision.parent_sha256 {
            *parent_counts.entry(parent.clone()).or_default() += 1;
        }
    }
    if parent_counts.values().any(|count| *count > 1) {
        ui.colored_label(
            egui::Color32::from_rgb(180, 90, 0),
            "Possível divergência: mais de uma revisão parte da mesma versão. Nenhuma foi sobrescrita.",
        );
    }
    egui::ScrollArea::vertical()
        .id_salt("revision_list")
        .show(ui, |ui| {
            for revision in artifact.revisions.iter().rev() {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.strong(format!("R{}", revision.revision_number));
                        ui.label(revision.created_at.format("%d/%m/%Y %H:%M UTC").to_string());
                        if !project::object_exists(&loaded.root, revision) {
                            ui.colored_label(
                                egui::Color32::from_rgb(180, 90, 0),
                                "conteúdo ainda não sincronizado",
                            );
                        }
                    });
                    ui.label(format!("Responsável: {}", revision.author));
                    ui.label(format!("Alteração: {}", revision.change_note));
                    ui.small(format!("SHA-256: {}", revision.sha256));
                    if let Some(parent) = &revision.parent_sha256 {
                        ui.small(format!("Versão-base: {}", parent));
                    }
                    if ui.button("Exportar arquivo desta revisão…").clicked() {
                        app.export(&loaded.root, revision);
                    }
                });
                ui.add_space(4.0);
            }
        });
}
