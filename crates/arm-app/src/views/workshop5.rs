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

    let sel_key = egui::Id::new("ws5_rtp_sel");
    let mut sel_idx: usize = ui.ctx().data_mut(|d| d.get_temp::<usize>(sel_key).unwrap_or(0));
    let mut row_op: Option<(usize, crate::ui_kit::RowAction)> = None;
    if crate::ui_kit::delete_key_pressed(ui) && sel_idx < app.project.rtp_items.len() {
        row_op = Some((sel_idx, crate::ui_kit::RowAction::Delete));
    }

    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "ws5_rtp_pacs_grid")
            .column(egui_extras::Column::exact(36.0).resizable(false))
            .column(egui_extras::Column::exact(40.0).resizable(false))
            .column(egui_extras::Column::initial(175.0).at_least(100.0).resizable(true))
            .column(egui_extras::Column::initial(155.0).at_least(90.0).resizable(true))
            .column(egui_extras::Column::initial(110.0).at_least(75.0).resizable(true))
            .column(egui_extras::Column::initial(110.0).at_least(75.0).resizable(true))
            .column(egui_extras::Column::initial(95.0).at_least(70.0).resizable(true))
            .column(egui_extras::Column::initial(95.0).at_least(70.0).resizable(true))
            .column(egui_extras::Column::initial(95.0).at_least(70.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(130.0))
            .header(26.0, |mut h| {
                crate::ui_kit::table_header_cell(&mut h, "#");
                crate::ui_kit::table_header_cell(&mut h, "Ret.");
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Action (PTR / PACS)", "Action (RTP)"));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Mesure de sécurité", "Security Measure"));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Scénarios", "Scenarios"));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Responsables", "Owners"));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Coût / Compl.", "Cost / Compl."));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Échéance", "Due Date"));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Éch. corrigée", "Corr. Due"));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Commentaire", "Comment"));
            })
            .body(|mut body| {
                for (idx, item) in app.project.rtp_items.iter_mut().enumerate() {
                    let selected = sel_idx == idx;
                    body.row(30.0, |mut row| {
                        let mut action = crate::ui_kit::RowAction::None;
                        crate::ui_kit::table_index_cell_ctx(&mut row, idx + 1, selected, &mut action);
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            ui.checkbox(&mut item.meta.retained, "");
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            if crate::ui_kit::table_text_edit(ui, &mut item.meta.name, "").gained_focus() {
                                sel_idx = idx;
                            }
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            let m_name = item.security_measure_id.as_deref()
                                .and_then(|id| measures.iter().find(|m| m.meta.uuid == id))
                                .map(|m| m.meta.name.as_str()).unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("rtp_sm_{idx}"))
                                .width((ui.available_width() - 8.0).max(75.0))
                                .selected_text(m_name)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut item.security_measure_id, None, "-");
                                    for m in &measures {
                                        ui.selectable_value(&mut item.security_measure_id, Some(m.meta.uuid.clone()), &m.meta.name);
                                    }
                                });
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            egui::ComboBox::from_id_salt(format!("rtp_rs_{idx}"))
                                .width((ui.available_width() - 8.0).max(65.0))
                                .selected_text(format!("{} ({})", lbl.t("Scén.", "Scen."), item.risk_scenario_ids.len()))
                                .show_ui(ui, |ui| {
                                    for (rs_id, rs_name) in &all_rs {
                                        let mut has = item.risk_scenario_ids.contains(rs_id);
                                        if ui.checkbox(&mut has, rs_name).changed() {
                                            if has { item.risk_scenario_ids.push(rs_id.clone()); }
                                            else { item.risk_scenario_ids.retain(|x| x != rs_id); }
                                        }
                                    }
                                });
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            egui::ComboBox::from_id_salt(format!("rtp_dep_{idx}"))
                                .width((ui.available_width() - 8.0).max(65.0))
                                .selected_text(format!("{} ({})", lbl.t("Resp.", "Own."), item.depositary_ids.len()))
                                .show_ui(ui, |ui| {
                                    for d in &deps {
                                        let mut has = item.depositary_ids.contains(&d.meta.uuid);
                                        if ui.checkbox(&mut has, &d.meta.name).changed() {
                                            if has { item.depositary_ids.push(d.meta.uuid.clone()); }
                                            else { item.depositary_ids.retain(|x| x != &d.meta.uuid); }
                                        }
                                    }
                                });
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            let c_name = item.cost_complexity_id.as_deref()
                                .and_then(|id| costs.iter().find(|c| c.meta.uuid == id))
                                .map(|c| c.meta.name.as_str()).unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("rtp_cost_{idx}"))
                                .width((ui.available_width() - 8.0).max(60.0))
                                .selected_text(c_name)
                                .show_ui(ui, |ui| {
                                    for c in &costs { ui.selectable_value(&mut item.cost_complexity_id, Some(c.meta.uuid.clone()), &c.meta.name); }
                                });
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            let d_name = item.due_date_id.as_deref()
                                .and_then(|id| dues.iter().find(|d| d.meta.uuid == id))
                                .map(|d| d.meta.name.as_str()).unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("rtp_due_{idx}"))
                                .width((ui.available_width() - 8.0).max(60.0))
                                .selected_text(d_name)
                                .show_ui(ui, |ui| {
                                    for d in &dues { ui.selectable_value(&mut item.due_date_id, Some(d.meta.uuid.clone()), &d.meta.name); }
                                });
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            let cd_name = item.corrected_due_date_id.as_deref()
                                .and_then(|id| dues.iter().find(|d| d.meta.uuid == id))
                                .map(|d| d.meta.name.as_str()).unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("rtp_cdue_{idx}"))
                                .width((ui.available_width() - 8.0).max(60.0))
                                .selected_text(cd_name)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut item.corrected_due_date_id, None, "-");
                                    for d in &dues { ui.selectable_value(&mut item.corrected_due_date_id, Some(d.meta.uuid.clone()), &d.meta.name); }
                                });
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut item.comment, lbl.t("Commentaire...", "Comment..."));
                        });
                        if action != crate::ui_kit::RowAction::None {
                            row_op = Some((idx, action));
                        }
                    });
                }
            });
    });

    if let Some((idx, op)) = row_op {
        match op {
            crate::ui_kit::RowAction::Select => sel_idx = idx,
            crate::ui_kit::RowAction::MoveUp if idx > 0 => {
                app.project.rtp_items.swap(idx, idx - 1);
                sel_idx = idx - 1;
            }
            crate::ui_kit::RowAction::MoveDown if idx + 1 < app.project.rtp_items.len() => {
                app.project.rtp_items.swap(idx, idx + 1);
                sel_idx = idx + 1;
            }
            crate::ui_kit::RowAction::Duplicate => {
                let mut copy = app.project.rtp_items[idx].clone();
                copy.meta.uuid = new_id();
                copy.meta.name = format!("{} (copie)", copy.meta.name);
                app.project.rtp_items.insert(idx + 1, copy);
                sel_idx = idx + 1;
            }
            crate::ui_kit::RowAction::ToggleRetained => {
                app.project.rtp_items[idx].meta.retained = !app.project.rtp_items[idx].meta.retained;
            }
            crate::ui_kit::RowAction::Delete => {
                app.project.rtp_items.remove(idx);
                if sel_idx >= app.project.rtp_items.len() && sel_idx > 0 {
                    sel_idx -= 1;
                }
            }
            _ => {}
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(sel_key, sel_idx));

    // Periodic checks inspector for the selected RTP action
    if let Some(item) = app.project.rtp_items.get_mut(sel_idx) {
        ui.add_space(6.0);
        crate::ui_kit::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(format!("{} — {} ({})", lbl.t("Suivi périodique", "Periodic Checks"), item.meta.name, item.checks.len()));
                if ui.button(lbl.t("+ Ajouter un contrôle", "+ Add Check")).clicked() {
                    item.checks.push(RTPItemCheck {
                        uuid: new_id(),
                        check_date_id: check_dates.first().map(|c| c.meta.uuid.clone()).unwrap_or_default(),
                        status_id: None,
                        comment: String::new(),
                    });
                }
            });
            let mut del_chk = None;
            for (c_idx, chk) in item.checks.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    let cd_label = check_dates
                        .iter()
                        .find(|d| d.meta.uuid == chk.check_date_id)
                        .map(|d| d.meta.name.as_str())
                        .unwrap_or("-");
                    egui::ComboBox::from_id_salt(format!("rtp_chk_date_{sel_idx}_{c_idx}"))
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
                    egui::ComboBox::from_id_salt(format!("rtp_chk_status_{sel_idx}_{c_idx}"))
                        .selected_text(format!("{}: {st_label}", lbl.t("Statut", "Status")))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut chk.status_id, None, "-");
                            for s in &statuses {
                                ui.selectable_value(&mut chk.status_id, Some(s.meta.uuid.clone()), &s.meta.name);
                            }
                        });
                    ui.add(
                        egui::TextEdit::singleline(&mut chk.comment)
                            .desired_width(240.0)
                            .hint_text(lbl.t("Observation...", "Observation...")),
                    );
                    if crate::ui_kit::delete_button(ui).clicked() {
                        del_chk = Some(c_idx);
                    }
                });
            }
            if let Some(ci) = del_chk {
                item.checks.remove(ci);
            }
        });
    }
}

type ResidualCalcCache = HashMap<(usize, usize), (Option<Id>, Option<Id>, Option<Id>)>;
type RiskTrajectory = (String, (usize, usize), (usize, usize));

fn render_risk_matrix(
    ui: &mut egui::Ui,
    project: &Project,
    title: &str,
    grid_id: &str,
    counts: &HashMap<(String, String), Vec<String>>,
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
                let fg = crate::ui_kit::contrast_text_color(bg);
                let tags = counts.get(&(s.meta.uuid.clone(), l.meta.uuid.clone()));
                let count = tags.map(|v| v.len()).unwrap_or(0);
                let chip_str = tags
                    .map(|v| v.iter().take(3).cloned().collect::<Vec<_>>().join(", "))
                    .unwrap_or_default();
                let text = if count > 0 {
                    format!("{}\n{chip_str}", r_item.map(|i| i.meta.name.as_str()).unwrap_or("-"))
                } else {
                    format!("{}\n(0)", r_item.map(|i| i.meta.name.as_str()).unwrap_or("-"))
                };

                egui::Frame::new().fill(bg).inner_margin(6.0).corner_radius(4.0).show(ui, |ui| {
                    ui.set_min_size(egui::vec2(92.0, 44.0));
                    ui.label(egui::RichText::new(text).color(fg).strong().small());
                });
            }
            ui.end_row();
        }
    });
}

/// Interactive Before -> After Risk Matrix with visual curved displacement arrows per scenario.
fn render_before_after_trajectory_matrix(
    ui: &mut egui::Ui,
    project: &Project,
    trajectories: &[RiskTrajectory],
    lbl: &Labels,
) {
    let sev = project.scale(ScaleKind::Severity).map(|s| s.items.clone()).unwrap_or_default();
    let lik = project.scale(ScaleKind::Likelihood).map(|s| s.items.clone()).unwrap_or_default();
    let rl = project.scale(ScaleKind::RiskLevel).map(|s| s.items.clone()).unwrap_or_default();
    if sev.is_empty() || lik.is_empty() {
        return;
    }

    let rows = sev.len();
    let cols = lik.len();
    let left_pad = 110.0_f32;
    let bottom_pad = 30.0_f32;
    let cell_w = ((ui.available_width() - left_pad - 20.0) / cols as f32).clamp(85.0, 150.0);
    let cell_h = 54.0_f32;
    let total_w = left_pad + cell_w * cols as f32 + 12.0;
    let total_h = cell_h * rows as f32 + bottom_pad + 12.0;

    let (_, painter) = ui.allocate_painter(egui::vec2(total_w, total_h), egui::Sense::hover());
    let origin = painter.clip_rect().min;
    let dark = ui.visuals().dark_mode;
    let axis_col = if dark { egui::Color32::from_rgb(220, 230, 242) } else { crate::ui_kit::NAVY };

    // Draw Farmer cells (severity bottom->top, likelihood left->right)
    let cell_center = |si: usize, li: usize| -> egui::Pos2 {
        let row_from_top = rows - 1 - si;
        egui::pos2(
            origin.x + left_pad + (li as f32 + 0.5) * cell_w,
            origin.y + (row_from_top as f32 + 0.5) * cell_h,
        )
    };

    for (si, s) in sev.iter().enumerate() {
        let row_from_top = rows - 1 - si;
        let y0 = origin.y + row_from_top as f32 * cell_h;
        painter.text(
            egui::pos2(origin.x + left_pad - 8.0, y0 + cell_h * 0.5),
            egui::Align2::RIGHT_CENTER,
            &s.meta.name,
            egui::FontId::proportional(11.0),
            axis_col,
        );
        for (li, l) in lik.iter().enumerate() {
            let x0 = origin.x + left_pad + li as f32 * cell_w;
            let crect = egui::Rect::from_min_size(egui::pos2(x0 + 2.0, y0 + 2.0), egui::vec2(cell_w - 4.0, cell_h - 4.0));
            let r_id = arm_calc::compute_risk_level(project, Some(&s.meta.uuid), Some(&l.meta.uuid));
            let r_item = r_id.as_deref().and_then(|id| rl.iter().find(|x| x.meta.uuid == id));
            let rgb = r_item.and_then(|i| i.rgb()).unwrap_or([110, 120, 135]);
            let bg = egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
            painter.rect_filled(crect, 4.0, bg);
            painter.rect_stroke(crect, 4.0, egui::Stroke::new(0.8_f32, egui::Color32::from_black_alpha(60)), egui::StrokeKind::Inside);
        }
    }
    for (li, l) in lik.iter().enumerate() {
        let cx = origin.x + left_pad + (li as f32 + 0.5) * cell_w;
        painter.text(
            egui::pos2(cx, origin.y + rows as f32 * cell_h + 14.0),
            egui::Align2::CENTER_CENTER,
            &l.meta.name,
            egui::FontId::proportional(11.0),
            axis_col,
        );
    }

    // Draw Initial -> Residual displacement arrows & badges
    for (idx, (tag, (is_i, il_i), (rs_i, rl_i))) in trajectories.iter().enumerate() {
        let jitter = egui::vec2(((idx % 3) as f32 - 1.0) * 16.0, (((idx / 3) % 2) as f32 - 0.5) * 14.0);
        let p0 = cell_center(*is_i, *il_i) + jitter;
        let p1 = cell_center(*rs_i, *rl_i) + jitter;
        if (p1 - p0).length() > 4.0 {
            // Ghost initial dot + solid residual badge + displacement arrow
            painter.circle_stroke(p0, 6.0, egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(30, 41, 59)));
            painter.line_segment([p0, p1], egui::Stroke::new(2.2_f32, egui::Color32::from_rgb(15, 23, 42)));
            let dir = (p1 - p0).normalized();
            let perp = egui::vec2(-dir.y, dir.x);
            let tip = p1 - dir * 8.0;
            painter.add(egui::Shape::convex_polygon(
                vec![tip, tip - dir * 7.0 + perp * 4.0, tip - dir * 7.0 - perp * 4.0],
                egui::Color32::from_rgb(15, 23, 42),
                egui::Stroke::NONE,
            ));
        }
        let badge_rect = egui::Rect::from_center_size(p1, egui::vec2(38.0, 18.0));
        painter.rect_filled(badge_rect, 9.0, egui::Color32::from_rgb(15, 23, 42));
        painter.rect_stroke(badge_rect, 9.0, egui::Stroke::new(1.2_f32, egui::Color32::WHITE), egui::StrokeKind::Inside);
        painter.text(p1, egui::Align2::CENTER_CENTER, tag, egui::FontId::proportional(10.0), egui::Color32::WHITE);
    }

    ui.label(
        egui::RichText::new(lbl.t(
            "Trajectoires Avant → Après : cercle creux = risque initial, flèche → pastille noire = risque résiduel.",
            "Before → After Trajectories: hollow circle = initial risk, arrow → badge = residual risk.",
        ))
        .small()
        .weak(),
    );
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

    let sev_items = app.project.scale(ScaleKind::Severity).map(|s| s.items.clone()).unwrap_or_default();
    let lik_items = app.project.scale(ScaleKind::Likelihood).map(|s| s.items.clone()).unwrap_or_default();

    // Precompute cell chips, trajectories and calculated residual values for all scenarios
    let mut init_counts: HashMap<(String, String), Vec<String>> = HashMap::new();
    let mut res_counts: HashMap<(String, String), Vec<String>> = HashMap::new();
    let mut trajectories: Vec<RiskTrajectory> = Vec::new();
    let mut calc_cache: ResidualCalcCache = HashMap::new();
    let mut seq = 1usize;

    for (ss_idx, ss) in app.project.strategic_scenarios.iter().enumerate() {
        for (rs_idx, rs) in ss.risk_scenarios.iter().enumerate() {
            let tag = if !rs.meta.short_name.is_empty() {
                rs.meta.short_name.clone()
            } else {
                format!("RS{seq:02}")
            };
            seq += 1;
            let init_sev = rs.retained_severity_id.as_deref().or(rs.proposed_severity_id.as_deref());
            let init_lik = rs.operational_scenario.retained_likelihood_id.as_deref().or(rs.operational_scenario.proposed_likelihood_id.as_deref());
            if let (Some(s), Some(l)) = (init_sev, init_lik) {
                init_counts.entry((s.to_string(), l.to_string())).or_default().push(tag.clone());
            }

            let (calc_sev, calc_lik, calc_rl) =
                arm_calc::compute_residual_risk(&app.project, init_sev, init_lik, &applied_measures);
            let eval = rs.residual_evaluations.get("default");
            let eff_sev = eval.and_then(|e| e.residual_severity_id.as_deref()).or(calc_sev.as_deref());
            let eff_lik = eval.and_then(|e| e.residual_likelihood_id.as_deref()).or(calc_lik.as_deref());
            if let (Some(s), Some(l)) = (eff_sev, eff_lik) {
                res_counts.entry((s.to_string(), l.to_string())).or_default().push(tag.clone());
            }
            if let (Some(is_id), Some(il_id), Some(rs_id), Some(rl_id)) = (init_sev, init_lik, eff_sev, eff_lik) {
                if let (Some(is_i), Some(il_i), Some(rs_i), Some(rl_i)) = (
                    sev_items.iter().position(|x| x.meta.uuid == is_id),
                    lik_items.iter().position(|x| x.meta.uuid == il_id),
                    sev_items.iter().position(|x| x.meta.uuid == rs_id),
                    lik_items.iter().position(|x| x.meta.uuid == rl_id),
                ) {
                    trajectories.push((tag, (is_i, il_i), (rs_i, rl_i)));
                }
            }
            calc_cache.insert((ss_idx, rs_idx), (calc_sev, calc_lik, calc_rl));
        }
    }

    crate::ui_kit::card(ui, |ui| {
        ui.strong(lbl.t("Matrice interactive Avant / Après traitement (Trajectoires)", "Interactive Before / After Risk Matrix (Trajectories)"));
        render_before_after_trajectory_matrix(ui, &app.project, &trajectories, lbl);
    });
    ui.add_space(6.0);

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
