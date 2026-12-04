use crate::app::{ArmApp, NavTab};
use crate::i18n::Labels;
use arm_model::*;
use eframe::egui;

pub fn show(app: &mut ArmApp, ui: &mut egui::Ui) {
    let lbl = Labels::new(app.project.language, app.project.project_type);
    crate::ui_kit::section_bar(ui, lbl.t("Vue d'ensemble & Cadrage du projet", "Project Overview & Scope"), |_ui| {});

    crate::ui_kit::card(ui, |ui| {
        egui::Grid::new("proj_meta_grid")
            .num_columns(2)
            .spacing([16.0, 8.0])
            .show(ui, |ui| {
                ui.label(lbl.t("Nom du projet :", "Project Name:"));
                ui.add(egui::TextEdit::singleline(&mut app.project.name).desired_width(320.0));
                ui.end_row();

                ui.label(lbl.t("Abréviation :", "Short Name:"));
                ui.add(egui::TextEdit::singleline(&mut app.project.short_name).desired_width(140.0));
                ui.end_row();

                ui.label(lbl.t("Date :", "Date:"));
                ui.add(egui::TextEdit::singleline(&mut app.project.date).desired_width(140.0));
                ui.end_row();

                ui.label(lbl.t("Méthode :", "Method:"));
                egui::ComboBox::from_id_salt("proj_type_cb")
                    .selected_text(lbl.project_type_label(app.project.project_type))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut app.project.project_type, ProjectType::EbiosRm, "EBIOS RM");
                        ui.selectable_value(&mut app.project.project_type, ProjectType::Iso27005, "ISO 27005");
                    });
                ui.end_row();

                ui.label(lbl.t("Calcul de vraisemblance :", "Likelihood Calculation:"));
                egui::ComboBox::from_id_salt("lik_calc_cb")
                    .selected_text(lbl.calc_method_label(app.project.likelihood_calculation_method))
                    .show_ui(ui, |ui| {
                        for m in [
                            CalculationMethod::Standard,
                            CalculationMethod::StandardMultiplicative,
                            CalculationMethod::StandardAdditive,
                            CalculationMethod::Advanced,
                            CalculationMethod::Express,
                        ] {
                            ui.selectable_value(
                                &mut app.project.likelihood_calculation_method,
                                m,
                                lbl.calc_method_label(m),
                            );
                        }
                    });
                ui.end_row();

                ui.label(lbl.t("Cycles stratégiques :", "Strategic Cycles:"));
                ui.add(egui::TextEdit::singleline(&mut app.project.strategic_cycles_duration).desired_width(140.0));
                ui.end_row();

                ui.label(lbl.t("Cycles opérationnels :", "Operational Cycles:"));
                ui.add(egui::TextEdit::singleline(&mut app.project.operational_cycles_duration).desired_width(140.0));
                ui.end_row();
            });

        ui.add_space(8.0);
        ui.label(lbl.t("Objet de l'étude :", "Studied Object:"));
        ui.add(egui::TextEdit::multiline(&mut app.project.studied_object).desired_rows(3).desired_width(f32::INFINITY));

        ui.add_space(6.0);
        ui.label(lbl.t("Description / Contraintes :", "Description / Constraints:"));
        ui.add(egui::TextEdit::multiline(&mut app.project.constraints).desired_rows(3).desired_width(f32::INFINITY));
    });

    ui.add_space(10.0);
    crate::ui_kit::section_bar(ui, lbl.t("Objectifs de l'étude", "Study Objectives"), |_ui| {});
    crate::ui_kit::card(ui, |ui| {
        for obj in StudyObjective::all() {
            let mut checked = app.project.study_objectives.contains(obj);
            if ui.checkbox(&mut checked, obj.label(app.project.language)).changed() {
                if checked {
                    app.project.study_objectives.push(*obj);
                } else {
                    app.project.study_objectives.retain(|x| x != obj);
                }
            }
        }
    });

    ui.add_space(10.0);
    crate::ui_kit::section_bar(ui, lbl.t("Tableau de bord", "Dashboard"), |_ui| {});
    ui.horizontal_wrapped(|ui| {
        let cards = [
            (lbl.business_assets(), app.project.business_assets.len()),
            (lbl.t("Biens supports", "Supporting Assets"), app.project.supporting_assets.len()),
            (lbl.feared_events(), app.project.feared_events.len()),
            (lbl.t("Mesures de sécurité", "Security Measures"), app.project.security_measures.len()),
            (lbl.t("Couples SR/OV", "ROTO Pairs"), app.project.roto_pairs.len()),
            (lbl.stakeholders(), app.project.stakeholders.len()),
            (lbl.t("Scénarios strat.", "Strategic Scenarios"), app.project.strategic_scenarios.len()),
            (lbl.t("PACS / RTP", "RTP Items"), app.project.rtp_items.len()),
        ];
        for (title, count) in cards {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(135.0);
                ui.vertical_centered(|ui| {
                    ui.heading(format!("{count}"));
                    ui.label(title);
                });
            });
        }
    });

    ui.add_space(12.0);
    ui.heading(lbl.t("Progression des ateliers & Accès rapide", "Workshop Progress & Quick Jump"));
    let workshops = [
        (1_u8, NavTab::Workshop1, lbl.t("Atelier 1 — Cadrage et socle", "Workshop 1 — Scope & Baseline")),
        (2_u8, NavTab::Workshop2, lbl.t("Atelier 2 — Sources de risque", "Workshop 2 — Risk Origins")),
        (3_u8, NavTab::Workshop3, lbl.t("Atelier 3 — Scénarios stratégiques", "Workshop 3 — Strategic Scenarios")),
        (4_u8, NavTab::Workshop4, lbl.t("Atelier 4 — Scénarios opérationnels", "Workshop 4 — Operational Scenarios")),
        (5_u8, NavTab::Workshop5, lbl.t("Atelier 5 — Traitement du risque", "Workshop 5 — Risk Treatment")),
    ];
    egui::Grid::new("overview_ws_progress")
        .num_columns(3)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            for (ws_num, tab, title) in workshops {
                let pct = app.workshop_progress_pct(ws_num);
                ui.label(title);
                ui.add(
                    egui::ProgressBar::new(pct / 100.0)
                        .desired_width(220.0)
                        .text(format!("{pct:.0}%")),
                );
                if ui.button(lbl.t("Ouvrir", "Open")).clicked() {
                    app.active_tab = tab;
                }
                ui.end_row();
            }
        });

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.heading(lbl.t("Versions récentes", "Recent Versions"));
        if ui
            .button(lbl.t("Gérer les versions & Aide", "Manage Versions & Help"))
            .clicked()
        {
            app.active_tab = NavTab::VersionsHelp;
        }
    });
    if app.project.versions.is_empty() {
        ui.label(lbl.t(
            "Aucune version enregistrée. Utilisez 'Versions & Aide' pour créer une version.",
            "No versions recorded yet. Use 'Versions & Help' to create a version.",
        ));
    } else {
        for ver in app.project.versions.iter().rev().take(5) {
            let vtype = match ver.version_type {
                VersionType::IntermediateVersion => lbl.t("Intermédiaire", "Intermediate"),
                VersionType::OperationalCycle => lbl.t("Cycle opérationnel", "Operational Cycle"),
                VersionType::StrategicCycle => lbl.t("Cycle stratégique", "Strategic Cycle"),
            };
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(&ver.name);
                    ui.label(format!("[{vtype}]"));
                    if !ver.creation_date.is_empty() {
                        ui.label(format!("({})", ver.creation_date));
                    }
                    if !ver.description.is_empty() {
                        ui.label(format!("- {}", ver.description));
                    }
                });
            });
        }
    }
}
