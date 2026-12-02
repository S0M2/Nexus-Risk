use crate::app::ArmApp;
use crate::i18n::Labels;
use arm_model::*;
use eframe::egui;
use std::collections::HashMap;

pub fn show(app: &mut ArmApp, ui: &mut egui::Ui) {
    let lbl = Labels::new(app.project.language, app.project.project_type);
    let sub = match app.ws5_subtab {
        0 => lbl.t("Plan d'action (PACS / RTP)", "Action Plan (RTP)"),
        _ => lbl.t("Évaluation du risque résiduel", "Residual Risk Evaluation"),
    };
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(lbl.t("Atelier 5", "Workshop 5")).strong().color(crate::ui_kit::WS_COLORS[4]));
        ui.label(egui::RichText::new("›").color(crate::ui_kit::TEXT_MUTED));
        ui.label(egui::RichText::new(sub).strong());
    });
    ui.add_space(4.0);

    match app.ws5_subtab {
        0 => show_rtp(app, ui, &lbl),
        _ => show_residual(app, ui, &lbl),
    }
}

fn show_rtp(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    let treatment_choices = app.project.scale(ScaleKind::TreatmentChoice).map(|s| s.items.clone()).unwrap_or_default();
    let risk_levels = app.project.scale(ScaleKind::RiskLevel).map(|s| s.items.clone()).unwrap_or_default();
    let deps = app.project.depositaries.clone();

    egui::CollapsingHeader::new(lbl.t("Traitement des scénarios de risque", "Risk Scenarios Treatment"))
        .default_open(true)
        .show(ui, |ui| {
            crate::ui_kit::card(ui, |ui| {
                crate::ui_kit::data_table(ui, "ws5_rs_treatment_grid")
                    .column(egui_extras::Column::exact(36.0).resizable(false))
                    .column(egui_extras::Column::initial(220.0).at_least(120.0).resizable(true))
                    .column(egui_extras::Column::initial(110.0).at_least(70.0).resizable(true))
                    .column(egui_extras::Column::initial(150.0).at_least(90.0).resizable(true))
                    .column(egui_extras::Column::initial(145.0).at_least(90.0).resizable(true))
                    .column(egui_extras::Column::remainder().at_least(140.0))
                    .header(26.0, |mut header| {
                        crate::ui_kit::table_header_cell(&mut header, "#");
                        crate::ui_kit::table_header_cell(&mut header, lbl.t("Scénario de risque", "Risk Scenario"));
                        crate::ui_kit::table_header_cell(&mut header, lbl.t("Niveau initial", "Initial Level"));
                        crate::ui_kit::table_header_cell(&mut header, lbl.t("Choix de traitement", "Treatment Choice"));
                        crate::ui_kit::table_header_cell(&mut header, lbl.t("Responsables", "Owners"));
                        crate::ui_kit::table_header_cell(&mut header, lbl.t("Commentaire", "Comment"));
                    })
                    .body(|mut body| {
                        let mut row_num = 1usize;
                        for (ss_idx, ss) in app.project.strategic_scenarios.iter_mut().enumerate() {
                            for (rs_idx, rs) in ss.risk_scenarios.iter_mut().enumerate() {
                                let rl_name = rs
                                    .retained_risk_level_id
                                    .as_deref()
                                    .and_then(|id| risk_levels.iter().find(|r| r.meta.uuid == id))
                                    .map(|r| r.meta.name.as_str())
                                    .unwrap_or("-");
                                let tc_name = rs
                                    .treatment_choice_id
                                    .as_deref()
                                    .and_then(|id| treatment_choices.iter().find(|t| t.meta.uuid == id))
                                    .map(|t| t.meta.name.as_str())
                                    .unwrap_or("-");

                                body.row(30.0, |mut row| {
                                    crate::ui_kit::table_index_cell(&mut row, row_num, false);
                                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                                        ui.label(&rs.meta.name);
                                    });
                                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                                        ui.strong(rl_name);
                                    });
                                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                                        egui::ComboBox::from_id_salt(format!("ws5_rs_tc_{ss_idx}_{rs_idx}"))
                                            .width((ui.available_width() - 8.0).max(75.0))
                                            .selected_text(tc_name)
                                            .show_ui(ui, |ui| {
                                                ui.selectable_value(&mut rs.treatment_choice_id, None, "-");
                                                for tc in &treatment_choices {
                                                    ui.selectable_value(
                                                        &mut rs.treatment_choice_id,
                                                        Some(tc.meta.uuid.clone()),
                                                        &tc.meta.name,
                                                    );
                                                }
                                            });
                                    });
                                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                                        egui::ComboBox::from_id_salt(format!("ws5_rs_dep_{ss_idx}_{rs_idx}"))
                                            .width((ui.available_width() - 8.0).max(75.0))
                                            .selected_text(format!("{} ({})", lbl.t("Responsables", "Owners"), rs.depositary_ids.len()))
                                            .show_ui(ui, |ui| {
                                                for d in &deps {
                                                    let mut has = rs.depositary_ids.contains(&d.meta.uuid);
                                                    if ui.checkbox(&mut has, &d.meta.name).changed() {
                                                        if has {
                                                            rs.depositary_ids.push(d.meta.uuid.clone());
                                                        } else {
                                                            rs.depositary_ids.retain(|x| x != &d.meta.uuid);
                                                        }
                                                    }
                                                }
                                            });
                                    });
                                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                                        crate::ui_kit::table_text_edit(ui, &mut rs.comment, lbl.t("Commentaire...", "Comment..."));
                                    });
                                });
                                row_num += 1;
                            }
                        }
                    });
            });
        });

    ui.separator();

    ui.horizontal(|ui| {
        if ui.button(lbl.t("+ Ajouter une action au PACS / RTP", "+ Add RTP Item")).clicked() {
            app.project.rtp_items.push(RTPItem {
                meta: NamedItem::new(format!("Action PACS {}", app.project.rtp_items.len() + 1)),
                ..Default::default()
            });
        }
        if ui.button(lbl.t("+ Générer PACS (risques élevés/critiques)", "+ Auto-Generate RTP (High/Critical)")).clicked() {
            let high_risks: Vec<(String, String, Vec<String>)> = app
                .project
                .strategic_scenarios
                .iter()
                .flat_map(|ss| ss.risk_scenarios.iter())
                .filter(|rs| {
                    let lvl = rs
                        .retained_risk_level_id
                        .as_deref()
                        .and_then(|id| risk_levels.iter().find(|r| r.meta.uuid == id))
                        .map(|r| r.level)
                        .unwrap_or(0);
                    lvl >= 3
                })
                .map(|rs| (rs.meta.uuid.clone(), rs.meta.name.clone(), rs.depositary_ids.clone()))
                .collect();

            for (rs_id, rs_name, dep_ids) in high_risks {
                let already = app.project.rtp_items.iter().any(|r| r.risk_scenario_ids.contains(&rs_id));
                if !already {
                    app.project.rtp_items.push(RTPItem {
                        meta: NamedItem::new(format!("Traitement - {rs_name}")),
                        risk_scenario_ids: vec![rs_id],
                        depositary_ids: dep_ids,
                        ..Default::default()
                    });
                }
            }
        }
    });

    let measures = app.project.security_measures.clone();
    let costs = app.project.scale(ScaleKind::CostComplexity).map(|s| s.items.clone()).unwrap_or_default();
    let dues = app.project.scale(ScaleKind::DueDate).map(|s| s.items.clone()).unwrap_or_default();
    let check_dates = app.project.scale(ScaleKind::CheckDate).map(|s| s.items.clone()).unwrap_or_default();
    let statuses = app.project.scale(ScaleKind::Status).map(|s| s.items.clone()).unwrap_or_default();
    let all_rs: Vec<(String, String)> = app.project.strategic_scenarios.iter()
        .flat_map(|ss| ss.risk_scenarios.iter().map(|rs| (rs.meta.uuid.clone(), rs.meta.name.clone())))
        .collect();

    let mut del = None;
    for (idx, item) in app.project.rtp_items.iter_mut().enumerate() {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.checkbox(&mut item.meta.retained, "");
                ui.text_edit_singleline(&mut item.meta.name);
                if ui.button("Suppr.").clicked() { del = Some(idx); }
            });
            ui.horizontal_wrapped(|ui| {
                let m_name = item.security_measure_id.as_deref()
                    .and_then(|id| measures.iter().find(|m| m.meta.uuid == id))
                    .map(|m| m.meta.name.as_str()).unwrap_or("-");
                egui::ComboBox::from_id_salt(format!("rtp_sm_{idx}")).selected_text(format!("MS: {m_name}")).show_ui(ui, |ui| {
                    for m in &measures { ui.selectable_value(&mut item.security_measure_id, Some(m.meta.uuid.clone()), &m.meta.name); }
                });

                egui::ComboBox::from_id_salt(format!("rtp_rs_{idx}"))
                    .selected_text(format!("{} ({})", lbl.t("Scénarios de risque", "Risk Scenarios"), item.risk_scenario_ids.len()))
                    .show_ui(ui, |ui| {
                        for (rs_id, rs_name) in &all_rs {
                            let mut has = item.risk_scenario_ids.contains(rs_id);
                            if ui.checkbox(&mut has, rs_name).changed() {
                                if has { item.risk_scenario_ids.push(rs_id.clone()); }
                                else { item.risk_scenario_ids.retain(|x| x != rs_id); }
                            }
                        }
                    });

                egui::ComboBox::from_id_salt(format!("rtp_dep_{idx}"))
                    .selected_text(format!("{} ({})", lbl.t("Responsables", "Owners"), item.depositary_ids.len()))
                    .show_ui(ui, |ui| {
                        for d in &deps {
                            let mut has = item.depositary_ids.contains(&d.meta.uuid);
                            if ui.checkbox(&mut has, &d.meta.name).changed() {
                                if has { item.depositary_ids.push(d.meta.uuid.clone()); }
                                else { item.depositary_ids.retain(|x| x != &d.meta.uuid); }
                            }
                        }
                    });

                let c_name = item.cost_complexity_id.as_deref()
                    .and_then(|id| costs.iter().find(|c| c.meta.uuid == id))
                    .map(|c| c.meta.name.as_str()).unwrap_or("-");
                egui::ComboBox::from_id_salt(format!("rtp_cost_{idx}")).selected_text(format!("Coût: {c_name}")).show_ui(ui, |ui| {
                    for c in &costs { ui.selectable_value(&mut item.cost_complexity_id, Some(c.meta.uuid.clone()), &c.meta.name); }
                });

                let d_name = item.due_date_id.as_deref()
                    .and_then(|id| dues.iter().find(|d| d.meta.uuid == id))
                    .map(|d| d.meta.name.as_str()).unwrap_or("-");
                egui::ComboBox::from_id_salt(format!("rtp_due_{idx}")).selected_text(format!("Échéance: {d_name}")).show_ui(ui, |ui| {
                    for d in &dues { ui.selectable_value(&mut item.due_date_id, Some(d.meta.uuid.clone()), &d.meta.name); }
                });

                let cd_name = item.corrected_due_date_id.as_deref()
                    .and_then(|id| dues.iter().find(|d| d.meta.uuid == id))
                    .map(|d| d.meta.name.as_str()).unwrap_or("-");
                egui::ComboBox::from_id_salt(format!("rtp_cdue_{idx}"))
                    .selected_text(format!("{}: {cd_name}", lbl.t("Éch. corrigée", "Corrected Due")))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut item.corrected_due_date_id, None, "-");
                        for d in &dues { ui.selectable_value(&mut item.corrected_due_date_id, Some(d.meta.uuid.clone()), &d.meta.name); }
                    });
            });
            ui.add(egui::TextEdit::singleline(&mut item.comment).hint_text(lbl.t("Commentaire...", "Comment...")));

            egui::CollapsingHeader::new(format!("{} ({})", lbl.t("Suivi périodique", "Periodic Checks"), item.checks.len()))
                .id_salt(format!("rtp_checks_hdr_{idx}"))
                .show(ui, |ui| {
                    if ui.button(lbl.t("+ Ajouter un contrôle", "+ Add Check")).clicked() {
                        item.checks.push(RTPItemCheck {
                            uuid: new_id(),
                            check_date_id: check_dates.first().map(|c| c.meta.uuid.clone()).unwrap_or_default(),
                            status_id: None,
                            comment: String::new(),
                        });
                    }
                    let mut del_chk = None;
                    for (c_idx, chk) in item.checks.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            let cd_label = check_dates
                                .iter()
                                .find(|d| d.meta.uuid == chk.check_date_id)
                                .map(|d| d.meta.name.as_str())
                                .unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("rtp_chk_date_{idx}_{c_idx}"))
                                .selected_text(format!("{}: {cd_label}", lbl.t("Date", "Date")))
                                .show_ui(ui, |ui| {
                                    for d in &check_dates {
                                        ui.selectable_value(&mut chk.check_date_id, d.meta.uuid.clone(), &d.meta.name);
                                    }
                                });

                            let st_label = chk
                                .status_id
                                .as_deref()
                                .and_then(|id| statuses.iter().find(|s| s.meta.uuid == id))
                                .map(|s| s.meta.name.as_str())
                                .unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("rtp_chk_status_{idx}_{c_idx}"))
                                .selected_text(format!("{}: {st_label}", lbl.t("Statut", "Status")))
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut chk.status_id, None, "-");
                                    for s in &statuses {
                                        ui.selectable_value(&mut chk.status_id, Some(s.meta.uuid.clone()), &s.meta.name);
                                    }
                                });

                            ui.add(
                                egui::TextEdit::singleline(&mut chk.comment)
                                    .desired_width(220.0)
                                    .hint_text(lbl.t("Commentaire...", "Comment...")),
                            );
                            if ui.button("Suppr.").clicked() {
                                del_chk = Some(c_idx);
                            }
                        });
                    }
                    if let Some(ci) = del_chk {
                        item.checks.remove(ci);
                    }
                });
        });
    }
    if let Some(i) = del { app.project.rtp_items.remove(i); }
}

fn render_risk_matrix(
    ui: &mut egui::Ui,
    project: &Project,
    title: &str,
    grid_id: &str,
    counts: &HashMap<(String, String), usize>,
) {
    ui.strong(title);
    let sev = project.scale(ScaleKind::Severity).map(|s| s.items.clone()).unwrap_or_default();
    let lik = project.scale(ScaleKind::Likelihood).map(|s| s.items.clone()).unwrap_or_default();
    let rl = project.scale(ScaleKind::RiskLevel).map(|s| s.items.clone()).unwrap_or_default();

    egui::Grid::new(grid_id).spacing([4.0, 4.0]).show(ui, |ui| {
        ui.label("");
        for l in &lik {
            ui.label(egui::RichText::new(&l.meta.name).strong().small());
        }
        ui.end_row();

        for s in sev.iter().rev() {
            ui.label(egui::RichText::new(&s.meta.name).strong().small());
            for l in &lik {
                let r_id = arm_calc::compute_risk_level(project, Some(&s.meta.uuid), Some(&l.meta.uuid));
                let r_item = r_id.as_deref().and_then(|id| rl.iter().find(|x| x.meta.uuid == id));
                let rgb = r_item.and_then(|i| i.rgb()).unwrap_or([100, 100, 100]);
                let bg = egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                let count = counts.get(&(s.meta.uuid.clone(), l.meta.uuid.clone())).copied().unwrap_or(0);
                let text = format!("{}\n({count})", r_item.map(|i| i.meta.name.as_str()).unwrap_or("-"));

                egui::Frame::new().fill(bg).inner_margin(6.0).corner_radius(4.0).show(ui, |ui| {
                    ui.set_min_size(egui::vec2(82.0, 38.0));
                    ui.label(egui::RichText::new(text).color(egui::Color32::BLACK).strong().small());
                });
            }
            ui.end_row();
        }
    });
}

fn show_residual(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    ui.label(lbl.t(
        "Synthèse des risques initiaux vs résiduels (après application des mesures de sécurité)",
        "Initial vs Residual Risk Summary (after applying security measures)",
    ));
    let applied_measures: Vec<Id> = app
        .project
        .rtp_items
        .iter()
        .filter(|r| r.meta.retained)
        .filter_map(|r| r.security_measure_id.clone())
        .collect();

    // Precompute cell counts and calculated residual values for all scenarios
    let mut init_counts: HashMap<(String, String), usize> = HashMap::new();
    let mut res_counts: HashMap<(String, String), usize> = HashMap::new();
    let mut calc_cache: HashMap<(usize, usize), (Option<Id>, Option<Id>, Option<Id>)> = HashMap::new();

    for (ss_idx, ss) in app.project.strategic_scenarios.iter().enumerate() {
        for (rs_idx, rs) in ss.risk_scenarios.iter().enumerate() {
            let init_sev = rs.retained_severity_id.as_deref().or(rs.proposed_severity_id.as_deref());
            let init_lik = rs.operational_scenario.retained_likelihood_id.as_deref().or(rs.operational_scenario.proposed_likelihood_id.as_deref());
            if let (Some(s), Some(l)) = (init_sev, init_lik) {
                *init_counts.entry((s.to_string(), l.to_string())).or_insert(0) += 1;
            }

            let (calc_sev, calc_lik, calc_rl) =
                arm_calc::compute_residual_risk(&app.project, init_sev, init_lik, &applied_measures);
            let eval = rs.residual_evaluations.get("default");
            let eff_sev = eval.and_then(|e| e.residual_severity_id.as_deref()).or(calc_sev.as_deref());
            let eff_lik = eval.and_then(|e| e.residual_likelihood_id.as_deref()).or(calc_lik.as_deref());
            if let (Some(s), Some(l)) = (eff_sev, eff_lik) {
                *res_counts.entry((s.to_string(), l.to_string())).or_insert(0) += 1;
            }
            calc_cache.insert((ss_idx, rs_idx), (calc_sev, calc_lik, calc_rl));
        }
    }

    ui.columns(2, |cols| {
        render_risk_matrix(
            &mut cols[0],
            &app.project,
            lbl.t("Matrice des risques initiaux (4x4)", "Initial Risk Matrix (4x4)"),
            "ws5_init_matrix",
            &init_counts,
        );
        render_risk_matrix(
            &mut cols[1],
            &app.project,
            lbl.t("Matrice des risques résiduels (4x4)", "Residual Risk Matrix (4x4)"),
            "ws5_res_matrix",
            &res_counts,
        );
    });

    ui.separator();

    let sevs = app.project.scale(ScaleKind::Severity).map(|s| s.items.clone()).unwrap_or_default();
    let liks = app.project.scale(ScaleKind::Likelihood).map(|s| s.items.clone()).unwrap_or_default();
    let rls = app.project.scale(ScaleKind::RiskLevel).map(|s| s.items.clone()).unwrap_or_default();
    let rl_matrix = app.project.risk_level_matrix.clone();

    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "res_grid")
            .column(egui_extras::Column::exact(36.0).resizable(false))
            .column(egui_extras::Column::initial(200.0).at_least(110.0).resizable(true))
            .column(egui_extras::Column::initial(95.0).at_least(65.0).resizable(true))
            .column(egui_extras::Column::initial(95.0).at_least(65.0).resizable(true))
            .column(egui_extras::Column::initial(120.0).at_least(80.0).resizable(true))
            .column(egui_extras::Column::initial(120.0).at_least(80.0).resizable(true))
            .column(egui_extras::Column::initial(105.0).at_least(70.0).resizable(true))
            .column(egui_extras::Column::initial(180.0).at_least(100.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(120.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Scénario de risque", "Risk Scenario"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Initial", "Initial"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Calculé", "Calculated"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Gravité rés.", "Res. Sev."));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Vraisembl. rés.", "Res. Lik."));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Niveau rés.", "Res. Level"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Description", "Description"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Gestion", "Management"));
            })
            .body(|mut body| {
                let mut row_num = 1usize;
                for (ss_idx, ss) in app.project.strategic_scenarios.iter_mut().enumerate() {
                    for (rs_idx, rs) in ss.risk_scenarios.iter_mut().enumerate() {
                        let init_rl = rs.retained_risk_level_id.as_deref()
                            .and_then(|id| rls.iter().find(|i| i.meta.uuid == id))
                            .map(|i| i.meta.name.as_str()).unwrap_or("-");

                        let (calc_sev, calc_lik, calc_rl_id) = calc_cache
                            .get(&(ss_idx, rs_idx))
                            .cloned()
                            .unwrap_or((None, None, None));
                        let calc_rl = calc_rl_id.as_deref()
                            .and_then(|id| rls.iter().find(|i| i.meta.uuid == id))
                            .map(|i| i.meta.name.as_str()).unwrap_or("-");

                        let eval = rs.residual_evaluations.entry("default".into()).or_insert_with(|| ResidualRiskEvaluation {
                            uuid: "default".into(),
                            ..Default::default()
                        });

                        let cur_sev_label = eval
                            .residual_severity_id
                            .as_deref()
                            .and_then(|id| sevs.iter().find(|s| s.meta.uuid == id))
                            .map(|s| s.meta.name.as_str())
                            .unwrap_or(lbl.t("Auto", "Auto"));

                        let cur_lik_label = eval
                            .residual_likelihood_id
                            .as_deref()
                            .and_then(|id| liks.iter().find(|l| l.meta.uuid == id))
                            .map(|l| l.meta.name.as_str())
                            .unwrap_or(lbl.t("Auto", "Auto"));

                        let eff_sev = eval.residual_severity_id.as_deref().or(calc_sev.as_deref());
                        let eff_lik = eval.residual_likelihood_id.as_deref().or(calc_lik.as_deref());
                        let eff_rl_id = eff_sev.and_then(|s| {
                            eff_lik.and_then(|l| {
                                rl_matrix
                                    .iter()
                                    .find(|e| e.severity_id == s && e.likelihood_id == l)
                                    .map(|e| e.risk_level_id.clone())
                            })
                        });
                        eval.residual_risk_level_id = eff_rl_id.clone();

                        let eff_rl_name = eff_rl_id
                            .as_deref()
                            .and_then(|id| rls.iter().find(|r| r.meta.uuid == id))
                            .map(|r| r.meta.name.as_str())
                            .unwrap_or("-");

                        body.row(30.0, |mut row| {
                            crate::ui_kit::table_index_cell(&mut row, row_num, false);
                            crate::ui_kit::table_cell(&mut row, false, |ui| {
                                ui.label(&rs.meta.name);
                            });
                            crate::ui_kit::table_cell(&mut row, false, |ui| {
                                ui.label(init_rl);
                            });
                            crate::ui_kit::table_cell(&mut row, false, |ui| {
                                ui.label(calc_rl);
                            });
                            crate::ui_kit::table_cell(&mut row, false, |ui| {
                                egui::ComboBox::from_id_salt(format!("ws5_res_sev_{ss_idx}_{rs_idx}"))
                                    .width((ui.available_width() - 8.0).max(70.0))
                                    .selected_text(cur_sev_label)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut eval.residual_severity_id, None, lbl.t("Auto (calculé)", "Auto (calculated)"));
                                        for s in &sevs {
                                            ui.selectable_value(&mut eval.residual_severity_id, Some(s.meta.uuid.clone()), &s.meta.name);
                                        }
                                    });
                            });
                            crate::ui_kit::table_cell(&mut row, false, |ui| {
                                egui::ComboBox::from_id_salt(format!("ws5_res_lik_{ss_idx}_{rs_idx}"))
                                    .width((ui.available_width() - 8.0).max(70.0))
                                    .selected_text(cur_lik_label)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut eval.residual_likelihood_id, None, lbl.t("Auto (calculé)", "Auto (calculated)"));
                                        for l in &liks {
                                            ui.selectable_value(&mut eval.residual_likelihood_id, Some(l.meta.uuid.clone()), &l.meta.name);
                                        }
                                    });
                            });
                            crate::ui_kit::table_cell(&mut row, false, |ui| {
                                let delta_txt = if init_rl != "-" && eff_rl_name != "-" && init_rl != eff_rl_name {
                                    format!("{init_rl} -> {eff_rl_name}")
                                } else {
                                    eff_rl_name.to_string()
                                };
                                ui.label(egui::RichText::new(delta_txt).strong());
                            });
                            crate::ui_kit::table_cell(&mut row, false, |ui| {
                                crate::ui_kit::table_text_edit(ui, &mut eval.description, lbl.t("Description...", "Description..."));
                            });
                            crate::ui_kit::table_cell(&mut row, false, |ui| {
                                crate::ui_kit::table_text_edit(ui, &mut eval.residual_risk_management, lbl.t("Gestion...", "Management..."));
                            });
                        });
                        row_num += 1;
                    }
                }
            });
    });
}
