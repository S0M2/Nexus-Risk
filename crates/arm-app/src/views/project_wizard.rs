use crate::app::{ArmApp, NavTab};
use crate::i18n::Labels;
use arm_model::*;
use eframe::egui;

pub struct ProjectWizardState {
    pub open: bool,
    pub step: u8, // 1 = Identity & Method, 2 = Objectives & Timeframe, 3 = Standard Knowledge Bases
    pub name: String,
    pub short_name: String,
    pub profile: ProjectProfile,
    pub likelihood_method: CalculationMethod,
    pub studied_object: String,
    pub strategic_cycles: String,
    pub operational_cycles: String,
    pub objectives: Vec<StudyObjective>,
    pub selected_lib_indices: Vec<usize>,
}

impl Default for ProjectWizardState {
    fn default() -> Self {
        Self {
            open: false,
            step: 1,
            name: "Nouvelle Étude EBIOS RM".into(),
            short_name: "ARM".into(),
            profile: ProjectProfile::EbiosRmFr,
            likelihood_method: CalculationMethod::Standard,
            studied_object: String::new(),
            strategic_cycles: "3 ans".into(),
            operational_cycles: "1 an".into(),
            objectives: vec![StudyObjective::RiskStudy],
            selected_lib_indices: Vec::new(),
        }
    }
}

impl ProjectWizardState {
    pub fn open_for(&mut self, profile: ProjectProfile, libraries: &[arm_xmi::KnowledgeLibrary]) {
        let is_en = matches!(profile, ProjectProfile::EbiosRmEn | ProjectProfile::Iso27005En);
        self.open = true;
        self.step = 1;
        self.profile = profile;
        self.name = match profile {
            ProjectProfile::EbiosRmFr => "Nouvelle Étude EBIOS RM".into(),
            ProjectProfile::EbiosRmEn => "New EBIOS RM Study".into(),
            ProjectProfile::Iso27005Fr => "Nouvelle Étude ISO 27005".into(),
            ProjectProfile::Iso27005En => "New ISO 27005 Study".into(),
            ProjectProfile::Custom => "Nouvelle Étude".into(),
        };
        self.short_name = "ARM".into();
        self.strategic_cycles = if is_en { "3 years" } else { "3 ans" }.into();
        self.operational_cycles = if is_en { "1 year" } else { "1 an" }.into();
        self.objectives = vec![StudyObjective::RiskStudy];

        // Pre-select matching standard libraries (like ProjectCreationStandardBasesSelectionPage)
        let suffix = if is_en { "_en.armlibraries" } else { "_fr.armlibraries" };
        self.selected_lib_indices = libraries
            .iter()
            .enumerate()
            .filter(|(_, lib)| {
                let f = lib.file_name.to_lowercase();
                f.ends_with(suffix)
                    && (f.contains("ebiosrm") || f.contains("additional") || f.contains("iso27005"))
            })
            .map(|(i, _)| i)
            .collect();
    }
}

pub fn show_modal(app: &mut ArmApp, ctx: &egui::Context) {
    if !app.wizard.open {
        return;
    }

    let is_en = matches!(app.wizard.profile, ProjectProfile::EbiosRmEn | ProjectProfile::Iso27005En);
    let lang = if is_en { Language::En } else { Language::Fr };
    let lbl = Labels::new(lang, ProjectType::EbiosRm);

    let title = lbl.t(
        "Assistant de création de projet — Nexus Risk",
        "Nexus Risk — Project Creation Wizard",
    );

    let mut close_now = false;
    let mut create_now = false;

    egui::Window::new(title)
        .collapsible(false)
        .resizable(true)
        .default_width(680.0)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            // Step indicator bar
            ui.horizontal(|ui| {
                for (s, label) in [
                    (1u8, lbl.t("1. Projet & Méthode", "1. Project & Method")),
                    (2u8, lbl.t("2. Objectifs & Cadre", "2. Objectives & Scope")),
                    (3u8, lbl.t("3. Bases de connaissances", "3. Knowledge Bases")),
                ] {
                    let active = app.wizard.step == s;
                    let text = if active {
                        egui::RichText::new(label)
                            .strong()
                            .color(crate::ui_kit::adaptive_title_color(ui.visuals().dark_mode))
                    } else {
                        egui::RichText::new(label).weak()
                    };
                    if ui.selectable_label(active, text).clicked() {
                        app.wizard.step = s;
                    }
                }
            });
            ui.separator();

            match app.wizard.step {
                1 => {
                    egui::Grid::new("wiz_step1").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
                        ui.label(lbl.t("Nom du projet :", "Project Name:"));
                        ui.add(egui::TextEdit::singleline(&mut app.wizard.name).desired_width(340.0));
                        ui.end_row();

                        ui.label(lbl.t("Abréviation :", "Short Name:"));
                        ui.add(egui::TextEdit::singleline(&mut app.wizard.short_name).desired_width(120.0));
                        ui.end_row();

                        ui.label(lbl.t("Profil / Méthode :", "Profile / Method:"));
                        egui::ComboBox::from_id_salt("wiz_prof_cb")
                            .selected_text(lbl.profile_label(app.wizard.profile))
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut app.wizard.profile, ProjectProfile::EbiosRmFr, "EBIOS RM (FR)");
                                ui.selectable_value(&mut app.wizard.profile, ProjectProfile::EbiosRmEn, "EBIOS RM (EN)");
                                ui.selectable_value(&mut app.wizard.profile, ProjectProfile::Iso27005Fr, "ISO 27005 (FR)");
                                ui.selectable_value(&mut app.wizard.profile, ProjectProfile::Iso27005En, "ISO 27005 (EN)");
                            });
                        ui.end_row();

                        ui.label(lbl.t("Calcul de vraisemblance :", "Likelihood Calculation:"));
                        egui::ComboBox::from_id_salt("wiz_calc_cb")
                            .selected_text(lbl.calc_method_label(app.wizard.likelihood_method))
                            .show_ui(ui, |ui| {
                                for m in [
                                    CalculationMethod::Standard,
                                    CalculationMethod::StandardMultiplicative,
                                    CalculationMethod::StandardAdditive,
                                    CalculationMethod::Advanced,
                                    CalculationMethod::Express,
                                ] {
                                    ui.selectable_value(
                                        &mut app.wizard.likelihood_method,
                                        m,
                                        lbl.calc_method_label(m),
                                    );
                                }
                            });
                        ui.end_row();
                    });
                }
                2 => {
                    ui.label(lbl.t("Objet de l'étude :", "Studied Object:"));
                    ui.add(egui::TextEdit::multiline(&mut app.wizard.studied_object).desired_rows(3).desired_width(f32::INFINITY));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(lbl.t("Cycles stratégiques :", "Strategic Cycles:"));
                        ui.add(egui::TextEdit::singleline(&mut app.wizard.strategic_cycles).desired_width(110.0));
                        ui.label(lbl.t("Cycles opérationnels :", "Operational Cycles:"));
                        ui.add(egui::TextEdit::singleline(&mut app.wizard.operational_cycles).desired_width(110.0));
                    });
                    ui.add_space(6.0);
                    ui.strong(lbl.t("Objectifs de l'étude :", "Study Objectives:"));
                    for obj in StudyObjective::all() {
                        let mut has = app.wizard.objectives.contains(obj);
                        if ui.checkbox(&mut has, obj.label(lang)).changed() {
                            if has {
                                app.wizard.objectives.push(*obj);
                            } else {
                                app.wizard.objectives.retain(|x| x != obj);
                            }
                        }
                    }
                }
                _ => {
                    ui.label(lbl.t(
                        "Sélectionnez les bases de connaissances standard (.armlibraries) à importer dans le projet :",
                        "Select standard knowledge libraries (.armlibraries) to import:",
                    ));
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                        for (i, lib) in app.libraries.iter().enumerate() {
                            let total: usize = lib.bases.iter().map(|b| b.items.len()).sum();
                            let mut checked = app.wizard.selected_lib_indices.contains(&i);
                            if ui.checkbox(&mut checked, format!("{} ({} bases, {} items)", lib.file_name, lib.bases.len(), total)).changed() {
                                if checked {
                                    app.wizard.selected_lib_indices.push(i);
                                } else {
                                    app.wizard.selected_lib_indices.retain(|x| *x != i);
                                }
                            }
                        }
                    });
                }
            }

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(lbl.t("Annuler", "Cancel")).clicked() {
                    close_now = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if app.wizard.step == 3 {
                        if ui.button(lbl.t("Créer le projet", "Create Project")).clicked() {
                            create_now = true;
                        }
                    } else if ui.button(lbl.t("Suivant >", "Next >")).clicked() {
                        app.wizard.step += 1;
                    }
                    if app.wizard.step > 1 && ui.button(lbl.t("< Précédent", "< Back")).clicked() {
                        app.wizard.step -= 1;
                    }
                });
            });
        });

    if close_now {
        app.wizard.open = false;
    }

    if create_now {
        app.push_undo();
        let mut proj = defaults::new_project(app.wizard.name.clone(), app.wizard.profile);
        proj.short_name = app.wizard.short_name.clone();
        proj.likelihood_calculation_method = app.wizard.likelihood_method;
        proj.studied_object = app.wizard.studied_object.clone();
        proj.strategic_cycles_duration = app.wizard.strategic_cycles.clone();
        proj.operational_cycles_duration = app.wizard.operational_cycles.clone();
        proj.study_objectives = app.wizard.objectives.clone();

        let mut imported = 0usize;
        for &lib_idx in &app.wizard.selected_lib_indices {
            if let Some(lib) = app.libraries.get(lib_idx) {
                for base in &lib.bases {
                    imported += arm_xmi::import_library_base_into_project(&mut proj, base);
                }
            }
        }

        app.project = proj;
        app.current_file = None;
        app.wizard.open = false;
        app.active_tab = NavTab::Workshop1;
        app.ws1_subtab = 0;
        app.refresh_checks();
        app.status_msg = format!(
            "Projet '{}' créé ({imported} éléments importés)",
            app.project.name
        );
    }
}
