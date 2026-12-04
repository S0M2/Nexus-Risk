use crate::app::ArmApp;
use crate::i18n::Labels;
use arm_checker::CheckSeverity;
use arm_model::{
    AdvancedLikelihoodMatrixEntry, RelevanceMatrixEntry, RelevanceWithActivityEntry,
    RiskLevelMatrixEntry, ScaleItem, ScaleKind,
};
use eframe::egui;

fn edit_opt_text(ui: &mut egui::Ui, val: &mut Option<String>, hint: &str, width: f32) {
    let mut buf = val.clone().unwrap_or_default();
    if ui
        .add(
            egui::TextEdit::singleline(&mut buf)
                .desired_width(width)
                .hint_text(hint),
        )
        .changed()
    {
        *val = if buf.is_empty() { None } else { Some(buf) };
    }
}

fn render_matrix_editor<T>(
    ui: &mut egui::Ui,
    grid_id: &str,
    row_label: &str,
    col_label: &str,
    row_items: &[ScaleItem],
    col_items: &[ScaleItem],
    out_items: &[ScaleItem],
    rev_rows: bool,
    hint: &str,
    entries: &mut Vec<T>,
    match_fn: fn(&T, &str, &str) -> bool,
    get_out: fn(&T) -> &str,
    set_out: fn(&mut T, String),
    make_entry: fn(String, String, String) -> T,
) {
    if row_items.is_empty() || col_items.is_empty() || out_items.is_empty() {
        ui.label("-");
        return;
    }

    ui.label(egui::RichText::new(format!("{row_label} x {col_label}")).small().weak());
    let rows: Vec<&ScaleItem> = if rev_rows {
        row_items.iter().rev().collect()
    } else {
        row_items.iter().collect()
    };

    egui::ScrollArea::horizontal().id_salt(grid_id).show(ui, |ui| {
    egui::Grid::new(grid_id).spacing([4.0, 4.0]).show(ui, |ui| {
        ui.label("");
        for c in col_items {
            ui.label(egui::RichText::new(&c.meta.name).strong().small());
        }
        ui.end_row();

        for r in rows {
            ui.label(egui::RichText::new(&r.meta.name).strong().small());
            for c in col_items {
                let entry_pos = entries
                    .iter()
                    .position(|e| match_fn(e, &r.meta.uuid, &c.meta.uuid));
                let cur_id = entry_pos.map(|p| get_out(&entries[p]));
                let cur_idx = cur_id
                    .and_then(|id| out_items.iter().position(|o| o.meta.uuid == id));
                let cur_item = cur_idx.map(|i| &out_items[i]);
                let rgb = cur_item.and_then(|i| i.rgb()).unwrap_or([120, 120, 120]);
                let bg = egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                let brightness = rgb[0] as u16 + rgb[1] as u16 + rgb[2] as u16;
                let fg = if brightness < 380 {
                    egui::Color32::WHITE
                } else {
                    egui::Color32::BLACK
                };
                let text = cur_item.map(|i| i.meta.name.as_str()).unwrap_or("-");

                let btn = egui::Button::new(egui::RichText::new(text).color(fg).strong().small())
                    .fill(bg)
                    .min_size(egui::vec2(105.0, 30.0));
                if ui.add(btn).on_hover_text(hint).clicked() {
                    let next_idx = match cur_idx {
                        Some(i) => (i + 1) % out_items.len(),
                        None => 0,
                    };
                    let new_out = out_items[next_idx].meta.uuid.clone();
                    if let Some(p) = entry_pos {
                        set_out(&mut entries[p], new_out);
                    } else {
                        entries.push(make_entry(
                            r.meta.uuid.clone(),
                            c.meta.uuid.clone(),
                            new_out,
                        ));
                    }
                }
            }
            ui.end_row();
        }
    });
    });
}

fn scale_kind_label(kind: ScaleKind, lbl: &Labels) -> &'static str {
    match kind {
        ScaleKind::ConfidentialityLevel => lbl.t("Confidentialité", "Confidentiality"),
        ScaleKind::SecurityNeed => lbl.t("Besoins de sécurité", "Security Needs"),
        ScaleKind::ImpactLevel => lbl.t("Niveaux d'impact", "Impact Levels"),
        ScaleKind::Severity => lbl.t("Gravité", "Severity"),
        ScaleKind::Likelihood => lbl.t("Vraisemblance", "Likelihood"),
        ScaleKind::SuccessProbability => lbl.t("Prob. de succès", "Success Prob."),
        ScaleKind::TechnicalDifficulty => lbl.t("Diff. technique", "Tech. Difficulty"),
        ScaleKind::RiskLevel => lbl.t("Niveaux de risque", "Risk Levels"),
        ScaleKind::Motivation => lbl.t("Motivation", "Motivation"),
        ScaleKind::Resources => lbl.t("Ressources", "Resources"),
        ScaleKind::Activity => lbl.t("Activité", "Activity"),
        ScaleKind::Relevance => lbl.t("Pertinence", "Relevance"),
        ScaleKind::Exposure => lbl.t("Exposition", "Exposure"),
        ScaleKind::CyberReliability => lbl.t("Fiabilité cyber", "Cyber Reliability"),
        ScaleKind::Danger => lbl.t("Danger", "Danger"),
        ScaleKind::DangerQuotationCriteria => lbl.t("Critères de danger", "Danger Criteria"),
        ScaleKind::TreatmentChoice => lbl.t("Choix de traitement", "Treatment Choices"),
        ScaleKind::CostComplexity => lbl.t("Coût / Complexité", "Cost / Complexity"),
        ScaleKind::DueDate => lbl.t("Échéances", "Due Dates"),
        ScaleKind::CheckDate => lbl.t("Dates de contrôle", "Check Dates"),
        ScaleKind::Status => lbl.t("Statuts", "Statuses"),
    }
}

pub fn show_scales(app: &mut ArmApp, ui: &mut egui::Ui) {
    let lbl = Labels::new(app.project.language, app.project.project_type);
    crate::ui_kit::section_bar(ui, lbl.t("Échelles & Matrices de cotation", "Scales & Rating Matrices"), |ui| {
        if app.project.has_unconfigured_scales()
            && ui
                .button(
                    egui::RichText::new(lbl.t(
                        "Initialiser les échelles & matrices EBIOS RM (ANSSI)",
                        "Initialize EBIOS RM Scales & Matrices",
                    ))
                    .color(egui::Color32::WHITE)
                    .strong(),
                )
                .clicked()
        {
            app.push_undo();
            let n = arm_model::defaults::initialize_unconfigured_scales_and_matrices(&mut app.project);
            app.refresh_checks();
            app.status_msg = format!("{n} échelles EBIOS RM initialisées");
        }
    });

    if app.project.has_unconfigured_scales() {
        egui::Frame::new()
            .fill(if ui.visuals().dark_mode {
                egui::Color32::from_rgb(56, 44, 20)
            } else {
                egui::Color32::from_rgb(255, 248, 225)
            })
            .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(217, 155, 38)))
            .corner_radius(4.0)
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(lbl.t(
                        "Certaines échelles de ce projet .arm sont encore à l'état par défaut (1 niveau en anglais, ex. Likelihood / Risk level).",
                        "Some scales in this .arm project are still unconfigured 1-item placeholders.",
                    ));
                    if ui
                        .button(lbl.t(
                            "Initialiser avec le référentiel EBIOS RM (ANSSI)",
                            "Initialize with EBIOS RM Standard",
                        ))
                        .clicked()
                    {
                        app.push_undo();
                        let n = arm_model::defaults::initialize_unconfigured_scales_and_matrices(&mut app.project);
                        app.refresh_checks();
                        app.status_msg = format!("{n} échelles EBIOS RM initialisées");
                    }
                });
            });
        ui.add_space(6.0);
    }

    crate::ui_kit::card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            for kind in [
                ScaleKind::ConfidentialityLevel,
                ScaleKind::SecurityNeed,
                ScaleKind::ImpactLevel,
                ScaleKind::Severity,
                ScaleKind::Likelihood,
                ScaleKind::SuccessProbability,
                ScaleKind::TechnicalDifficulty,
                ScaleKind::RiskLevel,
                ScaleKind::Motivation,
                ScaleKind::Resources,
                ScaleKind::Activity,
                ScaleKind::Relevance,
                ScaleKind::Exposure,
                ScaleKind::CyberReliability,
                ScaleKind::Danger,
                ScaleKind::DangerQuotationCriteria,
                ScaleKind::TreatmentChoice,
                ScaleKind::CostComplexity,
                ScaleKind::DueDate,
                ScaleKind::CheckDate,
                ScaleKind::Status,
            ] {
                if crate::ui_kit::tab_pill(ui, app.selected_scale == kind, scale_kind_label(kind, &lbl)).clicked() {
                    app.selected_scale = kind;
                }
            }
        });
    });
    ui.add_space(6.0);

    if let Some(scale) = app.project.scales.get_mut(&app.selected_scale) {
        let heading_lbl = if arm_model::Project::is_placeholder_scale(scale) {
            format!(
                "{} ({})",
                scale_kind_label(app.selected_scale, &lbl),
                lbl.t("non configurée", "unconfigured")
            )
        } else {
            scale.name.clone()
        };
        ui.horizontal(|ui| {
            ui.heading(heading_lbl);
            if ui.button(lbl.t("+ Ajouter un niveau", "+ Add Level")).clicked() {
                let next_lvl = scale.items.iter().map(|i| i.level).max().unwrap_or(0) + 1;
                scale.items.push(
                    arm_model::ScaleItem::new(format!("Niveau {next_lvl}"), next_lvl)
                        .with_color("120,160,220"),
                );
            }
        });
        let mut del = None;
        for (idx, item) in scale.items.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut item.level).range(0..=100).prefix("Lvl "));
                ui.text_edit_singleline(&mut item.meta.name);
                if let Some(rgb) = item.rgb() {
                    let mut c = [rgb[0] as f32 / 255.0, rgb[1] as f32 / 255.0, rgb[2] as f32 / 255.0];
                    if ui.color_edit_button_rgb(&mut c).changed() {
                        item.color = Some(format!(
                            "{},{},{}",
                            (c[0] * 255.0) as u8,
                            (c[1] * 255.0) as u8,
                            (c[2] * 255.0) as u8
                        ));
                    }
                } else if ui.button("+ Couleur").clicked() {
                    item.color = Some("100,180,120".into());
                }
                if matches!(app.selected_scale, ScaleKind::Exposure | ScaleKind::CyberReliability) {
                    let mut lo = item.lower_value.unwrap_or(0.0);
                    let mut hi = item.upper_value.unwrap_or(0.0);
                    if ui.add(egui::DragValue::new(&mut lo).speed(0.5).prefix("Min: ")).changed() {
                        item.lower_value = Some(lo);
                    }
                    if ui.add(egui::DragValue::new(&mut hi).speed(0.5).prefix("Max: ")).changed() {
                        item.upper_value = Some(hi);
                    }
                }
                if app.selected_scale == ScaleKind::Danger {
                    let mut t = item.threshold.unwrap_or(1.0);
                    if ui.add(egui::DragValue::new(&mut t).speed(0.1).prefix("Seuil <= ")).changed() {
                        item.threshold = Some(t);
                    }
                }
                if app.selected_scale == ScaleKind::RiskLevel {
                    edit_opt_text(
                        ui,
                        &mut item.acceptability,
                        lbl.t("Acceptabilité...", "Acceptability..."),
                        180.0,
                    );
                }
                if ui.button("Suppr.").clicked() {
                    del = Some(idx);
                }
            });

            if app.selected_scale == ScaleKind::DangerQuotationCriteria {
                ui.indent(format!("dqc_crit_{idx}"), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(lbl.t("Dépendance:", "Dependency:"));
                        edit_opt_text(ui, &mut item.dependency, lbl.t("Texte dépendance...", "Dependency text..."), 160.0);
                        ui.label(lbl.t("Pénétration:", "Penetration:"));
                        edit_opt_text(ui, &mut item.penetration, lbl.t("Texte pénétration...", "Penetration text..."), 160.0);
                        ui.label(lbl.t("Maturité cyber:", "Cyber maturity:"));
                        edit_opt_text(ui, &mut item.cyber_maturity, lbl.t("Texte maturité...", "Maturity text..."), 160.0);
                        ui.label(lbl.t("Confiance:", "Trust:"));
                        edit_opt_text(ui, &mut item.trust, lbl.t("Texte confiance...", "Trust text..."), 160.0);
                    });
                });
            }
        }
        if let Some(i) = del {
            scale.items.remove(i);
        }
    }

    ui.separator();
    ui.heading(lbl.t("Éditeur interactif de matrices", "Interactive Matrix Editor"));
    let hint = lbl.t("Cliquer sur une cellule pour changer sa valeur", "Click a cell to cycle its value");

    let sev = app.project.scale(ScaleKind::Severity).map(|s| s.items.clone()).unwrap_or_default();
    let lik = app.project.scale(ScaleKind::Likelihood).map(|s| s.items.clone()).unwrap_or_default();
    let rl = app.project.scale(ScaleKind::RiskLevel).map(|s| s.items.clone()).unwrap_or_default();
    let mot = app.project.scale(ScaleKind::Motivation).map(|s| s.items.clone()).unwrap_or_default();
    let res = app.project.scale(ScaleKind::Resources).map(|s| s.items.clone()).unwrap_or_default();
    let rel = app.project.scale(ScaleKind::Relevance).map(|s| s.items.clone()).unwrap_or_default();
    let act = app.project.scale(ScaleKind::Activity).map(|s| s.items.clone()).unwrap_or_default();
    let sp = app.project.scale(ScaleKind::SuccessProbability).map(|s| s.items.clone()).unwrap_or_default();
    let td = app.project.scale(ScaleKind::TechnicalDifficulty).map(|s| s.items.clone()).unwrap_or_default();

    egui::CollapsingHeader::new(lbl.t("Matrice des niveaux de risque (Gravité x Vraisemblance)", "Risk Level Matrix (Severity x Likelihood)"))
        .default_open(true)
        .show(ui, |ui| {
            render_matrix_editor(
                ui,
                "edit_rl_matrix",
                lbl.t("Gravité", "Severity"),
                lbl.t("Vraisemblance", "Likelihood"),
                &sev,
                &lik,
                &rl,
                true,
                hint,
                &mut app.project.risk_level_matrix,
                |e, s_id, l_id| e.severity_id == s_id && e.likelihood_id == l_id,
                |e| e.risk_level_id.as_str(),
                |e, new_rl| e.risk_level_id = new_rl,
                |severity_id, likelihood_id, risk_level_id| RiskLevelMatrixEntry {
                    severity_id,
                    likelihood_id,
                    risk_level_id,
                },
            );
        });

    egui::CollapsingHeader::new(lbl.t("Matrice de pertinence (Motivation x Ressources)", "Relevance Matrix (Motivation x Resources)"))
        .show(ui, |ui| {
            render_matrix_editor(
                ui,
                "edit_rel_matrix",
                lbl.t("Motivation", "Motivation"),
                lbl.t("Ressources", "Resources"),
                &mot,
                &res,
                &rel,
                true,
                hint,
                &mut app.project.relevance_matrix,
                |e, m_id, r_id| e.motivation_id == m_id && e.resources_id == r_id,
                |e| e.relevance_id.as_str(),
                |e, new_rel| e.relevance_id = new_rel,
                |motivation_id, resources_id, relevance_id| RelevanceMatrixEntry {
                    motivation_id,
                    resources_id,
                    relevance_id,
                },
            );
        });

    egui::CollapsingHeader::new(lbl.t("Matrice de pertinence avec activité (Pertinence x Activité)", "Relevance With Activity Matrix (Relevance x Activity)"))
        .show(ui, |ui| {
            render_matrix_editor(
                ui,
                "edit_rel_act_matrix",
                lbl.t("Pertinence", "Relevance"),
                lbl.t("Activité", "Activity"),
                &rel,
                &act,
                &rel,
                true,
                hint,
                &mut app.project.relevance_with_activity_matrix,
                |e, rel_id, act_id| e.relevance_id == rel_id && e.activity_id == act_id,
                |e| e.relevance_with_activity_id.as_str(),
                |e, new_rel| e.relevance_with_activity_id = new_rel,
                |relevance_id, activity_id, relevance_with_activity_id| RelevanceWithActivityEntry {
                    relevance_id,
                    activity_id,
                    relevance_with_activity_id,
                },
            );
        });

    egui::CollapsingHeader::new(lbl.t("Matrice de vraisemblance avancée (Prob. succès x Diff. technique)", "Advanced Likelihood Matrix (Success Prob. x Tech. Difficulty)"))
        .show(ui, |ui| {
            render_matrix_editor(
                ui,
                "edit_adv_lik_matrix",
                lbl.t("Prob. succès", "Success Prob."),
                lbl.t("Diff. technique", "Tech. Difficulty"),
                &sp,
                &td,
                &lik,
                true,
                hint,
                &mut app.project.advanced_likelihood_matrix,
                |e, sp_id, td_id| e.success_probability_id == sp_id && e.technical_difficulty_id == td_id,
                |e| e.likelihood_id.as_str(),
                |e, new_lik| e.likelihood_id = new_lik,
                |success_probability_id, technical_difficulty_id, likelihood_id| AdvancedLikelihoodMatrixEntry {
                    success_probability_id,
                    technical_difficulty_id,
                    likelihood_id,
                },
            );
        });
}

pub fn show_checker(app: &mut ArmApp, ui: &mut egui::Ui) {
    let lbl = Labels::new(app.project.language, app.project.project_type);
    ui.horizontal(|ui| {
        ui.heading(lbl.t("Vérification de cohérence du projet", "Project Consistency Checker"));
        if ui.button(lbl.t("Relancer l'analyse", "Re-run Checks")).clicked() {
            app.refresh_checks();
        }
    });
    ui.separator();

    if app.checker_problems.is_empty() {
        crate::ui_kit::card(ui, |ui| {
            ui.horizontal(|ui| {
                crate::ui_kit::draw_icon(ui, crate::ui_kit::ArmIcon::Check, egui::Color32::from_rgb(46, 125, 50));
                ui.label(egui::RichText::new(lbl.t("Aucune anomalie détectée.", "No issues detected.")).color(egui::Color32::from_rgb(46, 125, 50)).strong());
            });
        });
        return;
    }

    let problems = app.checker_problems.clone();
    let mut jump_to: Option<u8> = None;
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "checker_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(85.0).resizable(false))
            .column(egui_extras::Column::exact(85.0).resizable(false))
            .column(egui_extras::Column::initial(190.0).at_least(100.0).resizable(true))
            .column(egui_extras::Column::initial(320.0).at_least(140.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(100.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Sévérité", "Severity"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Atelier", "Workshop"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Élément", "Target"));
                crate::ui_kit::table_header_cell(&mut header, "Message");
                crate::ui_kit::table_header_cell(&mut header, "Action");
            })
            .body(|mut body| {
                for (idx, prob) in problems.iter().enumerate() {
                    let (badge, col) = match prob.severity {
                        CheckSeverity::Error => ("ERROR", egui::Color32::from_rgb(211, 47, 47)),
                        CheckSeverity::Warning => ("WARN", egui::Color32::from_rgb(230, 126, 34)),
                        CheckSeverity::Info => ("INFO", crate::ui_kit::NAVY),
                    };
                    body.row(30.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, idx + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.label(egui::RichText::new(badge).color(col).strong());
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.label(format!("Atelier {}", prob.workshop));
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.strong(&prob.target_name);
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.label(&prob.message);
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            if ui.small_button(lbl.t("Corriger >", "Fix >")).clicked() {
                                jump_to = Some(prob.workshop);
                            }
                        });
                    });
                }
            });
    });

    if let Some(ws) = jump_to {
        let (title, tab) = match ws {
            1 => ("Atelier 1", crate::app::NavTab::Workshop1),
            2 => ("Atelier 2", crate::app::NavTab::Workshop2),
            3 => ("Atelier 3", crate::app::NavTab::Workshop3),
            4 => ("Atelier 4", crate::app::NavTab::Workshop4),
            5 => ("Atelier 5", crate::app::NavTab::Workshop5),
            _ => ("Vue d'ensemble", crate::app::NavTab::Overview),
        };
        app.open_or_focus_tab(title, tab, 0);
    }
}

pub fn show_reports(app: &mut ArmApp, ui: &mut egui::Ui) {
    let lbl = Labels::new(app.project.language, app.project.project_type);
    ui.heading(lbl.t("Génération & Aperçu des rapports", "Report Generation & Preview"));
    ui.horizontal(|ui| {
        if ui.button("Exporter HTML...").clicked() {
            if let Some(path) = rfd::FileDialog::new().set_file_name("rapport_arm.html").save_file() {
                if let Err(e) = arm_report::export_html(&app.project, &path) {
                    app.status_msg = format!("Erreur: {e}");
                } else {
                    app.status_msg = "Rapport HTML exporté".into();
                }
            }
        }
        if ui.button("Exporter Word (.docx)...").clicked() {
            if let Some(path) = rfd::FileDialog::new().set_file_name("rapport_arm.docx").save_file() {
                if let Err(e) = arm_report::export_docx(&app.project, &path) {
                    app.status_msg = format!("Erreur: {e}");
                } else {
                    app.status_msg = "Rapport DOCX exporté".into();
                }
            }
        }
        if ui.button("Exporter Excel (.xls)...").clicked() {
            if let Some(path) = rfd::FileDialog::new().set_file_name("registre_nexus_risk.xls").save_file() {
                if let Err(e) = arm_report::export_excel_xml(&app.project, &path) {
                    app.status_msg = format!("Erreur: {e}");
                } else {
                    app.status_msg = "Classeur Excel multi-onglets exporté".into();
                }
            }
        }
        if ui.button("Exporter Markdown (.md)...").clicked() {
            if let Some(path) = rfd::FileDialog::new().set_file_name("rapport_arm.md").save_file() {
                if let Err(e) = arm_report::export_markdown(&app.project, &path) {
                    app.status_msg = format!("Erreur: {e}");
                } else {
                    app.status_msg = "Rapport Markdown exporté".into();
                }
            }
        }
    });
    ui.separator();
    let md = arm_report::generate_markdown(&app.project);
    ui.add(egui::TextEdit::multiline(&mut md.as_str()).desired_width(f32::INFINITY).desired_rows(24));
}
