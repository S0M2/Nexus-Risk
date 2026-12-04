use crate::app::ArmApp;
use crate::i18n::Labels;
use arm_model::*;
use eframe::egui;

pub fn show(app: &mut ArmApp, ui: &mut egui::Ui) {
    let lbl = Labels::new(app.project.language, app.project.project_type);
    let sub = match app.ws3_subtab {
        0 => lbl.stakeholders(),
        1 => lbl.t("Radar Écosystème (Danger)", "Ecosystem Danger Radar"),
        _ => lbl.t("Scénarios stratégiques (Graphe)", "Strategic Scenarios (Canvas)"),
    };
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(lbl.t("Atelier 3", "Workshop 3")).strong().color(crate::ui_kit::WS_COLORS[2]));
        ui.label(egui::RichText::new("›").color(crate::ui_kit::TEXT_MUTED));
        ui.label(egui::RichText::new(sub).strong());
    });
    ui.add_space(4.0);

    match app.ws3_subtab {
        0 => show_stakeholders(app, ui, &lbl),
        1 => show_ecosystem_radar(app, ui, &lbl),
        _ => show_strategic_scenarios(app, ui, &lbl),
    }
}

fn danger_quotation_editor(
    ui: &mut egui::Ui,
    lbl: &Labels,
    q: &mut DangerQuotation,
    crit: &[ScaleItem],
    id_prefix: &str,
) {
    ui.horizontal_wrapped(|ui| {
        let mut combo = |label: &str, field: &mut Option<String>, salt: &str| {
            let cur = field
                .as_deref()
                .and_then(|id| crit.iter().find(|c| c.meta.uuid == id))
                .map(|c| c.meta.name.as_str())
                .unwrap_or("-");
            egui::ComboBox::from_id_salt(format!("{id_prefix}_{salt}"))
                .selected_text(format!("{label}: {cur}"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(field, None, "-");
                    for c in crit {
                        ui.selectable_value(field, Some(c.meta.uuid.clone()), &c.meta.name);
                    }
                });
        };
        combo(
            lbl.t("Dépendance", "Dependency"),
            &mut q.dependency_level_id,
            "dep",
        );
        combo(
            lbl.t("Pénétration", "Penetration"),
            &mut q.penetration_level_id,
            "pen",
        );
        combo(
            lbl.t("Maturité", "Maturity"),
            &mut q.cyber_maturity_level_id,
            "mat",
        );
        combo(lbl.t("Confiance", "Trust"), &mut q.trust_level_id, "tru");

        let mut has_custom_exp = q.custom_exposure.is_some();
        if ui
            .checkbox(
                &mut has_custom_exp,
                lbl.t("Exp. perso", "Custom Exp."),
            )
            .changed()
        {
            q.custom_exposure = if has_custom_exp { Some(4.0) } else { None };
        }
        if let Some(ref mut val) = q.custom_exposure {
            ui.add(
                egui::DragValue::new(val)
                    .range(0.0..=100.0)
                    .speed(0.1)
                    .prefix("Exp: "),
            );
        }

        let mut has_custom_rel = q.custom_cyber_reliability.is_some();
        if ui
            .checkbox(
                &mut has_custom_rel,
                lbl.t("Fiab. perso", "Custom Rel."),
            )
            .changed()
        {
            q.custom_cyber_reliability = if has_custom_rel { Some(4.0) } else { None };
        }
        if let Some(ref mut val) = q.custom_cyber_reliability {
            ui.add(
                egui::DragValue::new(val)
                    .range(0.0..=100.0)
                    .speed(0.1)
                    .prefix("Fiab: "),
            );
        }
    });
}

fn format_danger_summary(project: &Project, q: &DangerQuotation) -> String {
    let res = arm_calc::compute_danger(project, q);
    let label = res
        .as_ref()
        .and_then(|r| r.danger_item_id.as_deref())
        .and_then(|id| project.find_scale_item(ScaleKind::Danger, id))
        .map(|i| i.meta.name.clone())
        .unwrap_or_else(|| "-".into());
    let metrics = res
        .as_ref()
        .map(|r| {
            format!(
                "Exp={:.1} Fiab={:.1} Ratio={:.2}",
                r.exposure, r.cyber_reliability, r.threshold
            )
        })
        .unwrap_or_default();
    if metrics.is_empty() {
        label
    } else {
        format!("{label} ({metrics})")
    }
}

fn show_stakeholders(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    crate::ui_kit::section_bar(ui, lbl.stakeholders(), |ui| {
        if ui
            .button(lbl.t("+ Ajouter une partie prenante", "+ Add Stakeholder"))
            .clicked()
        {
            app.project.stakeholders.push(Stakeholder {
                meta: NamedItem::new(format!("PP {}", app.project.stakeholders.len() + 1)),
                ..Default::default()
            });
        }
    });

    let crit = app
        .project
        .scale(ScaleKind::DangerQuotationCriteria)
        .map(|s| s.items.clone())
        .unwrap_or_default();
    let st_types = app.project.stakeholder_types.clone();
    let bas = app.project.business_assets.clone();
    let ros = app.project.risk_origins.clone();
    let sms = app.project.security_measures.clone();

    let sel_id = ui.make_persistent_id("ws3_sel_stakeholder");
    let mut sel_idx: usize = ui.data_mut(|d| d.get_temp(sel_id)).unwrap_or(0);
    if sel_idx >= app.project.stakeholders.len() {
        sel_idx = app.project.stakeholders.len().saturating_sub(1);
    }

    let summaries: Vec<(String, String)> = app
        .project
        .stakeholders
        .iter()
        .map(|s| {
            (
                format_danger_summary(&app.project, &s.initial_danger),
                format_danger_summary(&app.project, &s.residual_danger),
            )
        })
        .collect();

    let mut row_op: Option<(usize, crate::ui_kit::RowAction)> = None;
    if crate::ui_kit::delete_key_pressed(ui) && sel_idx < app.project.stakeholders.len() {
        row_op = Some((sel_idx, crate::ui_kit::RowAction::Delete));
    }
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "ws3_stakeholders_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(42.0).resizable(false))
            .column(egui_extras::Column::exact(48.0).resizable(false))
            .column(egui_extras::Column::initial(220.0).at_least(120.0).resizable(true))
            .column(egui_extras::Column::initial(150.0).at_least(90.0).resizable(true))
            .column(egui_extras::Column::initial(165.0).at_least(90.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(120.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Ret.");
                crate::ui_kit::table_header_cell(&mut header, "Crit.");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Partie prenante", "Stakeholder"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Type", "Type"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Danger initial", "Initial Danger"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Danger résiduel", "Residual Danger"));
            })
            .body(|mut body| {
                for (idx, st) in app.project.stakeholders.iter_mut().enumerate() {
                    let selected = sel_idx == idx;
                    let (init_s, res_s) = &summaries[idx];
                    body.row(30.0, |mut row| {
                        row.set_selected(selected);
                        let mut action = crate::ui_kit::RowAction::None;
                        crate::ui_kit::table_index_cell_ctx(&mut row, idx + 1, selected, &mut action);
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            ui.checkbox(&mut st.meta.retained, "");
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            ui.checkbox(&mut st.critical, "");
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            let r = crate::ui_kit::table_text_edit(ui, &mut st.meta.name, "");
                            if r.gained_focus() || r.clicked() {
                                sel_idx = idx;
                            }
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            let cur_type = st
                                .stakeholder_type_id
                                .as_deref()
                                .and_then(|id| st_types.iter().find(|t| t.meta.uuid == id))
                                .map(|t| t.meta.name.as_str())
                                .unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("st_type_{idx}"))
                                .width((ui.available_width() - 8.0).max(70.0))
                                .selected_text(cur_type)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut st.stakeholder_type_id, None, "-");
                                    for t in &st_types {
                                        ui.selectable_value(
                                            &mut st.stakeholder_type_id,
                                            Some(t.meta.uuid.clone()),
                                            &t.meta.name,
                                        );
                                    }
                                });
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            ui.label(init_s);
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            ui.label(res_s);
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
                app.project.stakeholders.swap(idx, idx - 1);
                sel_idx = idx - 1;
            }
            crate::ui_kit::RowAction::MoveDown if idx + 1 < app.project.stakeholders.len() => {
                app.project.stakeholders.swap(idx, idx + 1);
                sel_idx = idx + 1;
            }
            crate::ui_kit::RowAction::Duplicate => {
                if let Some(orig) = app.project.stakeholders.get(idx).cloned() {
                    let mut dup = orig;
                    dup.meta.uuid = new_id();
                    dup.meta.name = format!("{} (copie)", dup.meta.name);
                    app.project.stakeholders.push(dup);
                    sel_idx = app.project.stakeholders.len().saturating_sub(1);
                }
            }
            crate::ui_kit::RowAction::ToggleRetained => {
                if let Some(s) = app.project.stakeholders.get_mut(idx) {
                    s.meta.retained = !s.meta.retained;
                }
            }
            crate::ui_kit::RowAction::Delete => {
                app.project.stakeholders.remove(idx);
                if sel_idx >= app.project.stakeholders.len() {
                    sel_idx = app.project.stakeholders.len().saturating_sub(1);
                }
                ui.data_mut(|d| d.insert_temp(sel_id, sel_idx));
                return;
            }
            _ => {}
        }
    }

    ui.data_mut(|d| d.insert_temp(sel_id, sel_idx));

    if let Some(st) = app.project.stakeholders.get_mut(sel_idx) {
        ui.add_space(8.0);
        let (init_summary, res_summary) = &summaries[sel_idx];
        crate::ui_kit::card(ui, |ui| {
            ui.strong(format!("{} : {}", lbl.t("Édition de la partie prenante", "Editing Stakeholder"), st.meta.name));
            ui.separator();
            ui.label(
                egui::RichText::new(format!("{}: {init_summary}", lbl.t("Danger initial", "Initial Danger"))).strong(),
            );
            danger_quotation_editor(ui, lbl, &mut st.initial_danger, &crit, &format!("st_init_{sel_idx}"));

            ui.label(
                egui::RichText::new(format!("{}: {res_summary}", lbl.t("Danger résiduel", "Residual Danger"))).strong(),
            );
            danger_quotation_editor(ui, lbl, &mut st.residual_danger, &crit, &format!("st_res_{sel_idx}"));

            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt(format!("st_ba_{sel_idx}"))
                    .selected_text(format!("{} ({})", lbl.business_assets(), st.business_asset_ids.len()))
                    .show_ui(ui, |ui| {
                        for b in &bas {
                            let mut has = st.business_asset_ids.contains(&b.meta.uuid);
                            if ui.checkbox(&mut has, &b.meta.name).changed() {
                                if has { st.business_asset_ids.push(b.meta.uuid.clone()); }
                                else { st.business_asset_ids.retain(|x| x != &b.meta.uuid); }
                            }
                        }
                    });
                egui::ComboBox::from_id_salt(format!("st_ro_{sel_idx}"))
                    .selected_text(format!("{} ({})", lbl.t("Sources de risque", "Risk Origins"), st.risk_origin_ids.len()))
                    .show_ui(ui, |ui| {
                        for r in &ros {
                            let mut has = st.risk_origin_ids.contains(&r.meta.uuid);
                            if ui.checkbox(&mut has, &r.meta.name).changed() {
                                if has { st.risk_origin_ids.push(r.meta.uuid.clone()); }
                                else { st.risk_origin_ids.retain(|x| x != &r.meta.uuid); }
                            }
                        }
                    });
                egui::ComboBox::from_id_salt(format!("st_sm_{sel_idx}"))
                    .selected_text(format!("{} ({})", lbl.t("Mesures", "Measures"), st.security_measure_ids.len()))
                    .show_ui(ui, |ui| {
                        for m in &sms {
                            let mut has = st.security_measure_ids.contains(&m.meta.uuid);
                            if ui.checkbox(&mut has, &m.meta.name).changed() {
                                if has { st.security_measure_ids.push(m.meta.uuid.clone()); }
                                else { st.security_measure_ids.retain(|x| x != &m.meta.uuid); }
                            }
                        }
                    });
            });
            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::singleline(&mut st.justification)
                    .desired_width(f32::INFINITY)
                    .hint_text(lbl.t("Justification...", "Justification...")),
            );
        });
    }
}

fn show_ecosystem_radar(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    let filter_key = egui::Id::new("ws3_radar_filter");
    let sel_key = egui::Id::new("ws3_radar_selected");
    let mut filter_mode: u8 = ui.ctx().data_mut(|d| d.get_temp::<u8>(filter_key).unwrap_or(0)); // 0=All, 1=Critical, 2=Non-critical
    let mut selected_st: Option<usize> = ui.ctx().data_mut(|d| d.get_temp::<Option<usize>>(sel_key).unwrap_or(None));

    ui.horizontal_wrapped(|ui| {
        ui.label(lbl.t("Filtre :", "Filter:"));
        if ui.selectable_label(filter_mode == 0, lbl.t("Toutes", "All")).clicked() { filter_mode = 0; }
        if ui.selectable_label(filter_mode == 1, lbl.t("Critiques", "Critical")).clicked() { filter_mode = 1; }
        if ui.selectable_label(filter_mode == 2, lbl.t("Non critiques", "Non-critical")).clicked() { filter_mode = 2; }
        ui.separator();
        if ui.small_button(lbl.t("Exporter SVG...", "Export SVG...")).clicked() {
            if let Some(path) = rfd::FileDialog::new().set_file_name("radar_ecosysteme.svg").save_file() {
                let svg = render_ecosystem_svg(&app.project);
                match std::fs::write(&path, svg) {
                    Ok(_) => app.status_msg = format!("SVG exporté: {}", path.display()),
                    Err(e) => app.status_msg = format!("Erreur SVG: {e}"),
                }
            }
        }
    });

    let dark = ui.visuals().dark_mode;
    let canvas_bg = if dark { egui::Color32::from_rgb(22, 26, 34) } else { egui::Color32::from_rgb(248, 250, 252) };
    let text_col = if dark { egui::Color32::from_rgb(226, 232, 240) } else { egui::Color32::from_rgb(24, 34, 48) };
    let stroke_col = if dark { egui::Color32::from_rgb(72, 86, 108) } else { egui::Color32::from_rgb(176, 190, 208) };

    let (response, painter) = ui.allocate_painter(
        egui::vec2(ui.available_width().clamp(420.0, 760.0), 440.0),
        egui::Sense::click(),
    );
    let rect = response.rect;
    painter.rect_filled(rect, 8.0, canvas_bg);
    painter.rect_stroke(rect, 8.0, egui::Stroke::new(1.0_f32, stroke_col), egui::StrokeKind::Inside);
    let center = rect.center();
    let max_r = rect.width().min(rect.height()) * 0.42;
    let core_r = max_r * 0.16;

    // ARM 3.4 Ecosystem Danger Zones: outer = Watch (green), middle = Control (orange), inner = Danger (red, closest to studied system!)
    let zones = [
        (1.00_f32, egui::Color32::from_rgba_unmultiplied(46, 180, 110, if dark { 42 } else { 52 }), lbl.t("Zone de veille", "Watch Zone")),
        (0.68_f32, egui::Color32::from_rgba_unmultiplied(245, 166, 35, if dark { 52 } else { 64 }), lbl.t("Zone de contrôle", "Control Zone")),
        (0.40_f32, egui::Color32::from_rgba_unmultiplied(229, 57, 53, if dark { 64 } else { 78 }), lbl.t("Zone de danger", "Danger Zone")),
    ];
    for (frac, col, zname) in zones {
        let r = max_r * frac;
        painter.circle_filled(center, r, col);
        painter.circle_stroke(center, r, egui::Stroke::new(1.0_f32, stroke_col));
        painter.text(
            center - egui::vec2(0.0, r - 11.0),
            egui::Align2::CENTER_CENTER,
            zname,
            egui::FontId::proportional(10.5),
            text_col,
        );
    }

    // Center "Objet de l'étude" core badge
    painter.circle_filled(center, core_r, crate::ui_kit::NAVY);
    painter.circle_stroke(center, core_r, egui::Stroke::new(1.5_f32, egui::Color32::WHITE));
    painter.text(
        center,
        egui::Align2::CENTER_CENTER,
        lbl.t("Objet\nd'étude", "Studied\nObject"),
        egui::FontId::proportional(10.0),
        egui::Color32::WHITE,
    );

    // Group stakeholders into angular sectors by StakeholderType
    let mut sector_groups: std::collections::BTreeMap<String, Vec<usize>> = std::collections::BTreeMap::new();
    for (idx, st) in app.project.stakeholders.iter().enumerate() {
        if (filter_mode == 1 && !st.critical) || (filter_mode == 2 && st.critical) {
            continue;
        }
        let tname = st
            .stakeholder_type_id
            .as_deref()
            .and_then(|tid| app.project.stakeholder_types.iter().find(|t| t.meta.uuid == tid))
            .map(|t| t.meta.name.clone())
            .unwrap_or_else(|| lbl.t("Autres", "Others").to_string());
        sector_groups.entry(tname).or_default().push(idx);
    }

    let max_danger_threshold = app
        .project
        .scale(ScaleKind::Danger)
        .and_then(|s| s.items.iter().filter_map(|i| i.threshold).fold(None, |a: Option<f64>, b| Some(a.map_or(b, |x| x.max(b)))))
        .unwrap_or(16.0)
        .max(4.0);

    let sector_count = sector_groups.len().max(1);
    let sector_span = std::f32::consts::TAU / (sector_count as f32);
    let mut clicked_hit: Option<usize> = None;

    for (s_idx, (sector_name, indices)) in sector_groups.iter().enumerate() {
        let a0 = (s_idx as f32) * sector_span - std::f32::consts::FRAC_PI_2;
        let a_mid = a0 + sector_span * 0.5;
        // Sector divider line
        if sector_count > 1 {
            painter.line_segment(
                [center + egui::vec2(a0.cos(), a0.sin()) * core_r, center + egui::vec2(a0.cos(), a0.sin()) * max_r],
                egui::Stroke::new(1.0_f32, stroke_col),
            );
        }
        // Perimeter sector label
        let lbl_pos = center + egui::vec2(a_mid.cos(), a_mid.sin()) * (max_r + 16.0);
        painter.text(lbl_pos, egui::Align2::CENTER_CENTER, sector_name, egui::FontId::proportional(11.0), text_col);

        let m = indices.len().max(1);
        for (k, &st_idx) in indices.iter().enumerate() {
            let st = &app.project.stakeholders[st_idx];
            let frac_a = (k as f32 + 0.5) / (m as f32);
            let angle = a0 + sector_span * (0.15 + 0.70 * frac_a);
            let dir = egui::vec2(angle.cos(), angle.sin());

            let init_res = arm_calc::compute_danger(&app.project, &st.initial_danger);
            let init_norm = init_res
                .as_ref()
                .map(|r| (r.threshold / max_danger_threshold).clamp(0.0, 1.0) as f32)
                .unwrap_or(0.5);
            // Higher danger => closer to center (ARM 3.4 convention)
            let init_r = core_r + 14.0 + (1.0 - init_norm) * (max_r - core_r - 22.0);
            let init_pos = center + dir * init_r;

            let res_res = arm_calc::compute_danger(&app.project, &st.residual_danger);
            if let Some(ref rr) = res_res {
                let res_norm = (rr.threshold / max_danger_threshold).clamp(0.0, 1.0) as f32;
                let res_r = core_r + 14.0 + (1.0 - res_norm) * (max_r - core_r - 22.0);
                let res_pos = center + dir * res_r;
                if (res_pos - init_pos).length() > 3.0 {
                    painter.line_segment([init_pos, res_pos], egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(34, 197, 94)));
                }
                painter.circle_filled(res_pos, 6.0, egui::Color32::from_rgb(34, 197, 94));
                painter.circle_stroke(res_pos, 6.0, egui::Stroke::new(1.2_f32, egui::Color32::WHITE));
            }

            let is_sel = selected_st == Some(st_idx);
            let col = if st.critical {
                egui::Color32::from_rgb(229, 57, 53)
            } else {
                egui::Color32::from_rgb(37, 99, 235)
            };
            painter.circle_filled(init_pos, if is_sel { 9.5 } else { 7.5 }, col);
            painter.circle_stroke(
                init_pos,
                if is_sel { 9.5 } else { 7.5 },
                egui::Stroke::new(if is_sel { 2.2_f32 } else { 1.2_f32 }, egui::Color32::WHITE),
            );
            let tag = if !st.meta.short_name.is_empty() { &st.meta.short_name } else { &st.meta.name };
            painter.text(
                init_pos + egui::vec2(10.0, -7.0),
                egui::Align2::LEFT_CENTER,
                tag,
                egui::FontId::proportional(11.5),
                text_col,
            );

            if response.clicked() {
                if let Some(ptr) = response.interact_pointer_pos() {
                    if ptr.distance(init_pos) <= 14.0 {
                        clicked_hit = Some(st_idx);
                    }
                }
            }
        }
    }

    if let Some(hit) = clicked_hit {
        selected_st = Some(hit);
    }
    ui.ctx().data_mut(|d| {
        d.insert_temp(filter_key, filter_mode);
        d.insert_temp(sel_key, selected_st);
    });

    ui.horizontal_wrapped(|ui| {
        ui.colored_label(egui::Color32::from_rgb(37, 99, 235), lbl.t("● Initial (standard)", "● Initial (standard)"));
        ui.label("|");
        ui.colored_label(egui::Color32::from_rgb(229, 57, 53), lbl.t("● Initial (critique)", "● Initial (critical)"));
        ui.label("|");
        ui.colored_label(egui::Color32::from_rgb(34, 197, 94), lbl.t("● Résiduel (après mesures)", "● Residual (after measures)"));
        ui.label(egui::RichText::new(lbl.t("— Cliquez un point pour inspecter", "— Click a point to inspect")).weak().small());
    });

    if let Some(st_idx) = selected_st {
        if let Some(st) = app.project.stakeholders.get_mut(st_idx) {
            ui.add_space(4.0);
            crate::ui_kit::card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(&st.meta.name);
                    ui.checkbox(&mut st.critical, lbl.t("Partie prenante critique", "Critical Stakeholder"));
                    ui.add(
                        egui::TextEdit::singleline(&mut st.justification)
                            .desired_width(300.0)
                            .hint_text(lbl.t("Justification...", "Justification...")),
                    );
                });
            });
        }
    }
}

fn ss_node_kind_label(kind: SSNodeKind, lbl: &Labels) -> &'static str {
    match kind {
        SSNodeKind::RiskOrigin => lbl.t("Source de risque", "Risk Origin"),
        SSNodeKind::Stakeholder => lbl.t("Partie prenante", "Stakeholder"),
        SSNodeKind::BusinessAsset => lbl.t("Valeur métier", "Business Asset"),
        SSNodeKind::TargetObjective => lbl.t("Objectif visé", "Target Objective"),
        SSNodeKind::IntermediateEvent => lbl.t("Événement intermédiaire", "Intermediate Event"),
        SSNodeKind::FearedEvent => lbl.t("Événement redouté", "Feared Event"),
    }
}

#[derive(Clone, Copy)]
struct Ws3CanvasView {
    zoom: f32,
    pan: egui::Vec2,
}

impl Default for Ws3CanvasView {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: egui::Vec2::ZERO,
        }
    }
}

#[derive(Clone)]
struct SSContainer {
    uuid: String,
    label: String,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: [u8; 3],
}

fn parse_containers(ss: &StrategicScenario) -> Vec<SSContainer> {
    let Some(raw) = ss.meta.properties.get("containers_json") else {
        return Vec::new();
    };
    let Ok(serde_json::Value::Array(arr)) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    arr.into_iter()
        .filter_map(|v| {
            let obj = v.as_object()?;
            let uuid = obj.get("uuid")?.as_str()?.to_string();
            let label = obj
                .get("label")
                .and_then(|x| x.as_str())
                .unwrap_or("Conteneur")
                .to_string();
            let x = obj.get("x").and_then(|x| x.as_f64()).unwrap_or(20.0) as f32;
            let y = obj.get("y").and_then(|x| x.as_f64()).unwrap_or(20.0) as f32;
            let w = obj.get("w").and_then(|x| x.as_f64()).unwrap_or(240.0) as f32;
            let h = obj.get("h").and_then(|x| x.as_f64()).unwrap_or(150.0) as f32;
            let color = obj
                .get("color")
                .and_then(|c| c.as_array())
                .filter(|a| a.len() == 3)
                .map(|a| {
                    [
                        a[0].as_u64().unwrap_or(60).min(255) as u8,
                        a[1].as_u64().unwrap_or(120).min(255) as u8,
                        a[2].as_u64().unwrap_or(200).min(255) as u8,
                    ]
                })
                .unwrap_or([60, 120, 200]);
            Some(SSContainer {
                uuid,
                label,
                x,
                y,
                w: w.max(80.0),
                h: h.max(60.0),
                color,
            })
        })
        .collect()
}

fn save_containers(ss: &mut StrategicScenario, containers: &[SSContainer]) {
    let arr: Vec<serde_json::Value> = containers
        .iter()
        .map(|c| {
            serde_json::json!({
                "uuid": c.uuid,
                "label": c.label,
                "x": c.x,
                "y": c.y,
                "w": c.w,
                "h": c.h,
                "color": [c.color[0], c.color[1], c.color[2]],
            })
        })
        .collect();
    if let Ok(json) = serde_json::to_string(&arr) {
        ss.meta
            .properties
            .insert("containers_json".to_string(), json);
    }
}

fn ws3_world_to_screen(origin: egui::Pos2, view: Ws3CanvasView, p: egui::Pos2) -> egui::Pos2 {
    origin + view.pan + p.to_vec2() * view.zoom
}

fn ws3_screen_to_world(origin: egui::Pos2, view: Ws3CanvasView, p: egui::Pos2) -> egui::Pos2 {
    ((p - origin - view.pan) / view.zoom).to_pos2()
}

fn draw_orthogonal_arrow(
    painter: &egui::Painter,
    src_rect: egui::Rect,
    dst_rect: egui::Rect,
    color: egui::Color32,
    zoom: f32,
    label: &str,
) {
    let sc = src_rect.center();
    let dc = dst_rect.center();
    let dx = dc.x - sc.x;
    let dy = dc.y - sc.y;

    let (pts, end_dir, label_pos) = if dx.abs() >= dy.abs() {
        let sx = if dx >= 0.0 { src_rect.max.x } else { src_rect.min.x };
        let ex = if dx >= 0.0 { dst_rect.min.x } else { dst_rect.max.x };
        let mid_x = (sx + ex) * 0.5;
        let p0 = egui::pos2(sx, sc.y);
        let p1 = egui::pos2(mid_x, sc.y);
        let p2 = egui::pos2(mid_x, dc.y);
        let p3 = egui::pos2(ex, dc.y);
        let dir = egui::vec2(if dx >= 0.0 { 1.0 } else { -1.0 }, 0.0);
        let lpos = egui::pos2(mid_x, (sc.y + dc.y) * 0.5);
        ([p0, p1, p2, p3], dir, lpos)
    } else {
        let sy = if dy >= 0.0 { src_rect.max.y } else { src_rect.min.y };
        let ey = if dy >= 0.0 { dst_rect.min.y } else { dst_rect.max.y };
        let mid_y = (sy + ey) * 0.5;
        let p0 = egui::pos2(sc.x, sy);
        let p1 = egui::pos2(sc.x, mid_y);
        let p2 = egui::pos2(dc.x, mid_y);
        let p3 = egui::pos2(dc.x, ey);
        let dir = egui::vec2(0.0, if dy >= 0.0 { 1.0 } else { -1.0 });
        let lpos = egui::pos2((sc.x + dc.x) * 0.5, mid_y);
        ([p0, p1, p2, p3], dir, lpos)
    };

    let stroke = egui::Stroke::new((2.0 * zoom).clamp(1.2, 4.0), color);
    for w in pts.windows(2) {
        painter.line_segment([w[0], w[1]], stroke);
    }

    let tip = pts[3];
    let arrow_len = (9.0 * zoom).clamp(6.0, 16.0);
    let arrow_w = (5.0 * zoom).clamp(3.5, 9.0);
    let perp = egui::vec2(-end_dir.y, end_dir.x);
    let base = tip - end_dir * arrow_len;
    painter.add(egui::Shape::convex_polygon(
        vec![tip, base + perp * arrow_w, base - perp * arrow_w],
        color,
        egui::Stroke::NONE,
    ));

    if !label.is_empty() {
        let font_sz = (10.0 * zoom).clamp(8.0, 16.0);
        let galley = painter.layout_no_wrap(
            label.to_string(),
            egui::FontId::proportional(font_sz),
            egui::Color32::WHITE,
        );
        let bg_rect = egui::Rect::from_center_size(
            label_pos,
            galley.size() + egui::vec2(8.0 * zoom, 4.0 * zoom),
        );
        painter.rect_filled(
            bg_rect,
            3.0 * zoom,
            egui::Color32::from_rgba_unmultiplied(15, 18, 24, 210),
        );
        painter.galley(
            label_pos - galley.size() * 0.5,
            galley,
            egui::Color32::LIGHT_GRAY,
        );
    }
}

fn draw_ss_node(
    painter: &egui::Painter,
    nrect: egui::Rect,
    node: &SSNode,
    border: egui::Stroke,
    zoom: f32,
) {
    let mut text_offset_x = 0.0;
    match node.kind {
        SSNodeKind::RiskOrigin => {
            // Hexagon / diamond (crimson)
            let fill = egui::Color32::from_rgb(175, 40, 55);
            let cx = nrect.center().x;
            let cy = nrect.center().y;
            let inset = (nrect.width() * 0.12).min(16.0 * zoom);
            let pts = vec![
                egui::pos2(nrect.min.x + inset, nrect.min.y),
                egui::pos2(nrect.max.x - inset, nrect.min.y),
                egui::pos2(nrect.max.x, cy),
                egui::pos2(nrect.max.x - inset, nrect.max.y),
                egui::pos2(nrect.min.x + inset, nrect.max.y),
                egui::pos2(nrect.min.x, cy),
            ];
            painter.add(egui::Shape::convex_polygon(pts, fill, border));
            let _ = cx;
        }
        SSNodeKind::Stakeholder => {
            // Rounded blue card with person icon
            let fill = egui::Color32::from_rgb(42, 92, 160);
            painter.rect_filled(nrect, 8.0 * zoom, fill);
            painter.rect_stroke(nrect, 8.0 * zoom, border, egui::StrokeKind::Inside);

            let ix = nrect.min.x + 14.0 * zoom;
            let iy = nrect.center().y;
            painter.circle_filled(
                egui::pos2(ix, iy - 5.0 * zoom),
                3.8 * zoom,
                egui::Color32::from_rgb(220, 235, 255),
            );
            painter.rect_filled(
                egui::Rect::from_center_size(
                    egui::pos2(ix, iy + 4.5 * zoom),
                    egui::vec2(10.0 * zoom, 6.5 * zoom),
                ),
                3.0 * zoom,
                egui::Color32::from_rgb(220, 235, 255),
            );
            text_offset_x = 8.0 * zoom;
        }
        SSNodeKind::BusinessAsset => {
            // Amber/gold card
            let fill = egui::Color32::from_rgb(175, 122, 28);
            painter.rect_filled(nrect, 4.0 * zoom, fill);
            painter.rect_stroke(nrect, 4.0 * zoom, border, egui::StrokeKind::Inside);
            let bar = egui::Rect::from_min_size(
                nrect.min,
                egui::vec2(5.0 * zoom, nrect.height()),
            );
            painter.rect_filled(bar, 2.0 * zoom, egui::Color32::from_rgb(245, 200, 75));
        }
        SSNodeKind::TargetObjective => {
            // Teal rounded pill with target circle
            let fill = egui::Color32::from_rgb(24, 130, 130);
            let r = nrect.height() * 0.48;
            painter.rect_filled(nrect, r, fill);
            painter.rect_stroke(nrect, r, border, egui::StrokeKind::Inside);

            let tc = egui::pos2(nrect.min.x + 15.0 * zoom, nrect.center().y);
            painter.circle_stroke(
                tc,
                6.5 * zoom,
                egui::Stroke::new(1.3 * zoom, egui::Color32::from_rgb(200, 250, 250)),
            );
            painter.circle_filled(tc, 2.5 * zoom, egui::Color32::from_rgb(200, 250, 250));
            text_offset_x = 8.0 * zoom;
        }
        SSNodeKind::IntermediateEvent => {
            // Orange pill
            let fill = egui::Color32::from_rgb(200, 100, 28);
            let r = nrect.height() * 0.5;
            painter.rect_filled(nrect, r, fill);
            painter.rect_stroke(nrect, r, border, egui::StrokeKind::Inside);
        }
        SSNodeKind::FearedEvent => {
            // Red octagon / warning box
            let fill = egui::Color32::from_rgb(185, 42, 42);
            let c = (nrect.height() * 0.25).min(10.0 * zoom);
            let pts = vec![
                egui::pos2(nrect.min.x + c, nrect.min.y),
                egui::pos2(nrect.max.x - c, nrect.min.y),
                egui::pos2(nrect.max.x, nrect.min.y + c),
                egui::pos2(nrect.max.x, nrect.max.y - c),
                egui::pos2(nrect.max.x - c, nrect.max.y),
                egui::pos2(nrect.min.x + c, nrect.max.y),
                egui::pos2(nrect.min.x, nrect.max.y - c),
                egui::pos2(nrect.min.x, nrect.min.y + c),
            ];
            painter.add(egui::Shape::convex_polygon(pts, fill, border));

            // Small warning triangle on the left
            let wx = nrect.min.x + 14.0 * zoom;
            let wy = nrect.center().y;
            let tri = vec![
                egui::pos2(wx, wy - 6.0 * zoom),
                egui::pos2(wx + 6.0 * zoom, wy + 5.0 * zoom),
                egui::pos2(wx - 6.0 * zoom, wy + 5.0 * zoom),
            ];
            painter.add(egui::Shape::convex_polygon(
                tri,
                egui::Color32::from_rgb(255, 215, 90),
                egui::Stroke::NONE,
            ));
            text_offset_x = 8.0 * zoom;
        }
    }

    let font_sz = (11.5 * zoom).clamp(7.5, 22.0);
    painter.text(
        nrect.center() + egui::vec2(text_offset_x, 0.0),
        egui::Align2::CENTER_CENTER,
        &node.label,
        egui::FontId::proportional(font_sz),
        egui::Color32::WHITE,
    );
}

fn show_strategic_scenarios(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(lbl.t("+ Nouveau scénario stratégique", "+ New Strategic Scenario"))
            .clicked()
        {
            app.project.strategic_scenarios.push(StrategicScenario {
                meta: NamedItem::new(format!(
                    "SS {}",
                    app.project.strategic_scenarios.len() + 1
                )),
                ..Default::default()
            });
            app.selected_strategic_idx = app.project.strategic_scenarios.len() - 1;
        }
        for (i, ss) in app.project.strategic_scenarios.iter().enumerate() {
            ui.selectable_value(&mut app.selected_strategic_idx, i, &ss.meta.name);
        }
    });

    if app.project.strategic_scenarios.is_empty() {
        ui.label(lbl.t(
            "Aucun scénario stratégique. Cliquez sur + pour en créer un.",
            "No strategic scenarios yet.",
        ));
        return;
    }
    if app.selected_strategic_idx >= app.project.strategic_scenarios.len() {
        app.selected_strategic_idx = 0;
    }

    let idx = app.selected_strategic_idx;

    // Recompute proposed_severity_id from ROTO feared events
    if let Some(prop_sev) =
        arm_calc::compute_strategic_scenario_severity(&app.project, &app.project.strategic_scenarios[idx])
    {
        app.project.strategic_scenarios[idx].proposed_severity_id = Some(prop_sev);
    }

    let rotos = app.project.roto_pairs.clone();
    let sev_items = app
        .project
        .scale(ScaleKind::Severity)
        .map(|s| s.items.clone())
        .unwrap_or_default();
    let risk_origins = app.project.risk_origins.clone();
    let stakeholders = app.project.stakeholders.clone();
    let business_assets = app.project.business_assets.clone();
    let target_objectives = app.project.target_objectives.clone();
    let feared_events = app.project.feared_events.clone();
    let intermediate_events = app.project.intermediate_events.clone();

    let ss = &mut app.project.strategic_scenarios[idx];

    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut ss.meta.retained, lbl.t("Retenu", "Retained"));
        ui.text_edit_singleline(&mut ss.meta.name);
        let cur_roto = ss
            .roto_id
            .as_deref()
            .and_then(|id| rotos.iter().find(|r| r.meta.uuid == id))
            .map(|r| r.meta.name.as_str())
            .unwrap_or("-");
        egui::ComboBox::from_id_salt("ss_roto_cb")
            .selected_text(format!("SR/OV: {cur_roto}"))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut ss.roto_id, None, "-");
                for r in &rotos {
                    ui.selectable_value(&mut ss.roto_id, Some(r.meta.uuid.clone()), &r.meta.name);
                }
            });

        let cur_sev = ss
            .proposed_severity_id
            .as_deref()
            .and_then(|id| sev_items.iter().find(|s| s.meta.uuid == id))
            .map(|s| s.meta.name.as_str())
            .unwrap_or("-");
        ui.label(
            egui::RichText::new(format!(
                "{}: {cur_sev}",
                lbl.t("Gravité proposée", "Proposed Severity")
            ))
            .strong(),
        );
    });

    ui.add(
        egui::TextEdit::singleline(&mut ss.justification)
            .desired_width(f32::INFINITY)
            .hint_text(lbl.t("Justification du scénario stratégique...", "Strategic scenario justification...")),
    );

    // Ephemeral picker state for adding a bound node
    let picker_kind_id = egui::Id::new("ws3_add_node_kind");
    let picker_elem_id = egui::Id::new("ws3_add_node_elem");
    let mut add_kind = ui
        .ctx()
        .data_mut(|d| d.get_temp::<SSNodeKind>(picker_kind_id))
        .unwrap_or(SSNodeKind::RiskOrigin);
    let mut add_elem = ui
        .ctx()
        .data_mut(|d| d.get_temp::<Option<String>>(picker_elem_id))
        .unwrap_or(None);

    let elements_for_kind = |kind: SSNodeKind| -> Vec<(String, String)> {
        match kind {
            SSNodeKind::RiskOrigin => risk_origins
                .iter()
                .map(|x| (x.meta.uuid.clone(), x.meta.name.clone()))
                .collect(),
            SSNodeKind::Stakeholder => stakeholders
                .iter()
                .map(|x| (x.meta.uuid.clone(), x.meta.name.clone()))
                .collect(),
            SSNodeKind::BusinessAsset => business_assets
                .iter()
                .map(|x| (x.meta.uuid.clone(), x.meta.name.clone()))
                .collect(),
            SSNodeKind::TargetObjective => target_objectives
                .iter()
                .map(|x| (x.meta.uuid.clone(), x.meta.name.clone()))
                .collect(),
            SSNodeKind::FearedEvent => feared_events
                .iter()
                .map(|x| (x.meta.uuid.clone(), x.meta.name.clone()))
                .collect(),
            SSNodeKind::IntermediateEvent => intermediate_events
                .iter()
                .map(|x| (x.meta.uuid.clone(), x.meta.name.clone()))
                .collect(),
        }
    };

    ui.horizontal_wrapped(|ui| {
        let all_kinds = [
            SSNodeKind::RiskOrigin,
            SSNodeKind::Stakeholder,
            SSNodeKind::BusinessAsset,
            SSNodeKind::TargetObjective,
            SSNodeKind::IntermediateEvent,
            SSNodeKind::FearedEvent,
        ];
        let prev_kind = add_kind;
        egui::ComboBox::from_id_salt("ss_add_kind_cb")
            .selected_text(ss_node_kind_label(add_kind, lbl))
            .show_ui(ui, |ui| {
                for k in all_kinds {
                    ui.selectable_value(&mut add_kind, k, ss_node_kind_label(k, lbl));
                }
            });
        if add_kind != prev_kind {
            add_elem = None;
        }

        let candidates = elements_for_kind(add_kind);
        let cur_el_name = add_elem
            .as_deref()
            .and_then(|id| candidates.iter().find(|(uid, _)| uid == id))
            .map(|(_, name)| name.as_str())
            .unwrap_or(lbl.t("(Libre)", "(Custom)"));
        egui::ComboBox::from_id_salt("ss_add_elem_cb")
            .selected_text(cur_el_name)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut add_elem, None, lbl.t("(Libre)", "(Custom)"));
                for (uid, name) in &candidates {
                    ui.selectable_value(&mut add_elem, Some(uid.clone()), name);
                }
            });

        if ui.button(lbl.t("+ Ajouter nœud", "+ Add Node")).clicked() {
            let label = add_elem
                .as_deref()
                .and_then(|id| candidates.iter().find(|(uid, _)| uid == id))
                .map(|(_, name)| name.clone())
                .unwrap_or_else(|| ss_node_kind_label(add_kind, lbl).to_string());
            let x = 40.0 + ((ss.nodes.len() % 5) as f32) * 125.0;
            let y = 40.0 + ((ss.nodes.len() / 5) as f32) * 70.0;
            ss.nodes.push(SSNode {
                uuid: new_id(),
                kind: add_kind,
                element_id: add_elem.clone(),
                label,
                x,
                y,
                ..Default::default()
            });
        }

        if ui
            .button(lbl.t("+ Scénario de risque (Atelier 4)", "+ Risk Scenario (W4)"))
            .clicked()
        {
            ss.risk_scenarios.push(RiskScenario {
                meta: NamedItem::new(format!("RS {}", ss.risk_scenarios.len() + 1)),
                ..Default::default()
            });
        }
    });

    ui.ctx().data_mut(|d| {
        d.insert_temp(picker_kind_id, add_kind);
        d.insert_temp(picker_elem_id, add_elem);
    });

    let view_id = egui::Id::new(("ws3_canvas_view", idx));
    let mut view = ui
        .ctx()
        .data_mut(|d| d.get_temp::<Ws3CanvasView>(view_id))
        .unwrap_or_default();
    let mut containers = parse_containers(ss);
    let mut containers_dirty = false;

    // Canvas Toolbar: Containers & Zoom/Pan controls
    ui.horizontal_wrapped(|ui| {
        if ui.button(lbl.t("+ Conteneur", "+ Container")).clicked() {
            let offset = (containers.len() as f32) * 28.0;
            let palette: [[u8; 3]; 5] = [
                [55, 115, 195],
                [45, 150, 110],
                [185, 125, 40],
                [160, 70, 155],
                [180, 65, 65],
            ];
            let col = palette[containers.len() % palette.len()];
            containers.push(SSContainer {
                uuid: new_id(),
                label: format!(
                    "{} {}",
                    lbl.t("Zone", "Zone"),
                    containers.len() + 1
                ),
                x: 20.0 + offset,
                y: 20.0 + offset,
                w: 240.0,
                h: 150.0,
                color: col,
            });
            containers_dirty = true;
        }
        ui.separator();
        if ui.button("Zoom +").clicked() {
            view.zoom = (view.zoom * 1.2).clamp(0.35, 3.0);
        }
        if ui.button("Zoom -").clicked() {
            view.zoom = (view.zoom / 1.2).clamp(0.35, 3.0);
        }
        if ui.button(lbl.t("Reset Vue", "Reset View")).clicked() {
            view = Ws3CanvasView::default();
        }
        ui.label(format!("{:.0}%", view.zoom * 100.0));
    });

    // Interactive Node Canvas
    let (response, raw_painter) =
        ui.allocate_painter(egui::vec2(ui.available_width(), 290.0), egui::Sense::click_and_drag());
    let rect = response.rect;
    raw_painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(20, 24, 32));
    let painter = raw_painter.with_clip_rect(rect);

    // Mouse-wheel zoom around cursor
    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.1 {
            let old_zoom = view.zoom;
            let factor = if scroll > 0.0 { 1.1 } else { 1.0 / 1.1 };
            view.zoom = (view.zoom * factor).clamp(0.35, 3.0);
            if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
                let world_p = (pointer - rect.min - view.pan) / old_zoom;
                view.pan = (pointer - rect.min) - world_p * view.zoom;
            }
        }
    }

    // 1. Render Colored Containers behind links & nodes
    let node_w = 130.0_f32;
    let node_h = 44.0_f32;
    for c in &containers {
        let tl = ws3_world_to_screen(rect.min, view, egui::pos2(c.x, c.y));
        let crect = egui::Rect::from_min_size(tl, egui::vec2(c.w * view.zoom, c.h * view.zoom));
        let fill = egui::Color32::from_rgba_unmultiplied(c.color[0], c.color[1], c.color[2], 36);
        let stroke_col = egui::Color32::from_rgb(c.color[0], c.color[1], c.color[2]);
        painter.rect_filled(crect, 8.0 * view.zoom, fill);
        painter.rect_stroke(
            crect,
            8.0 * view.zoom,
            egui::Stroke::new((1.5 * view.zoom).clamp(1.0, 3.0), stroke_col),
            egui::StrokeKind::Inside,
        );
        // Header label
        let font_sz = (12.0 * view.zoom).clamp(8.0, 20.0);
        painter.text(
            crect.min + egui::vec2(8.0 * view.zoom, 6.0 * view.zoom),
            egui::Align2::LEFT_TOP,
            &c.label,
            egui::FontId::proportional(font_sz),
            stroke_col,
        );
        // Bottom-right resize handle
        let hs = (10.0 * view.zoom).clamp(6.0, 16.0);
        let hrect = egui::Rect::from_min_max(crect.max - egui::vec2(hs, hs), crect.max);
        painter.rect_filled(hrect, 2.0, stroke_col);
    }

    // 2. Render Orthogonal Links
    for link in &ss.links {
        if let (Some(src), Some(dst)) = (
            ss.nodes.iter().find(|n| n.uuid == link.source_node_id),
            ss.nodes.iter().find(|n| n.uuid == link.target_node_id),
        ) {
            let src_rect = egui::Rect::from_min_size(
                ws3_world_to_screen(rect.min, view, egui::pos2(src.x, src.y)),
                egui::vec2(node_w * view.zoom, node_h * view.zoom),
            );
            let dst_rect = egui::Rect::from_min_size(
                ws3_world_to_screen(rect.min, view, egui::pos2(dst.x, dst.y)),
                egui::vec2(node_w * view.zoom, node_h * view.zoom),
            );
            draw_orthogonal_arrow(
                &painter,
                src_rect,
                dst_rect,
                egui::Color32::LIGHT_BLUE,
                view.zoom,
                &link.label,
            );
        }
    }

    // Drag & Pan state stored in egui temp data
    let drag_container_key = egui::Id::new(("ws3_drag_container", idx));
    let resize_container_key = egui::Id::new(("ws3_resize_container", idx));
    let panning_key = egui::Id::new(("ws3_panning", idx));
    let mut drag_container = ui
        .ctx()
        .data_mut(|d| d.get_temp::<Option<String>>(drag_container_key))
        .unwrap_or(None);
    let mut resize_container = ui
        .ctx()
        .data_mut(|d| d.get_temp::<Option<String>>(resize_container_key))
        .unwrap_or(None);
    let mut is_panning = ui
        .ctx()
        .data_mut(|d| d.get_temp::<bool>(panning_key))
        .unwrap_or(false);

    // Middle or right mouse drag always pans
    if response.dragged_by(egui::PointerButton::Middle)
        || response.dragged_by(egui::PointerButton::Secondary)
    {
        view.pan += response.drag_delta();
    }

    if let Some(pointer) = response.interact_pointer_pos() {
        let world_ptr = ws3_screen_to_world(rect.min, view, pointer);
        if response.drag_started() {
            let mut hit_something = false;
            // Priority 1: Nodes (topmost first)
            for node in ss.nodes.iter().rev() {
                let nrect = egui::Rect::from_min_size(
                    egui::pos2(node.x, node.y),
                    egui::vec2(node_w, node_h),
                );
                if nrect.contains(world_ptr) {
                    app.dragging_node_uuid = Some(node.uuid.clone());
                    hit_something = true;
                    break;
                }
            }
            // Priority 2: Container resize handle or body
            if !hit_something {
                let handle_world = (14.0 / view.zoom).max(10.0);
                for c in containers.iter().rev() {
                    let crect = egui::Rect::from_min_size(
                        egui::pos2(c.x, c.y),
                        egui::vec2(c.w, c.h),
                    );
                    let hrect = egui::Rect::from_min_max(
                        crect.max - egui::vec2(handle_world, handle_world),
                        crect.max,
                    );
                    if hrect.contains(world_ptr) {
                        resize_container = Some(c.uuid.clone());
                        hit_something = true;
                        break;
                    }
                    if crect.contains(world_ptr) {
                        drag_container = Some(c.uuid.clone());
                        hit_something = true;
                        break;
                    }
                }
            }
            // Priority 3: Background drag pan
            if !hit_something {
                is_panning = true;
            }
        }
        if response.dragged() && response.dragged_by(egui::PointerButton::Primary) {
            let world_delta = response.drag_delta() / view.zoom;
            if let Some(ref did) = app.dragging_node_uuid {
                if let Some(node) = ss.nodes.iter_mut().find(|n| &n.uuid == did) {
                    node.x += world_delta.x;
                    node.y += world_delta.y;
                }
            } else if let Some(ref cid) = resize_container {
                if let Some(c) = containers.iter_mut().find(|c| &c.uuid == cid) {
                    c.w = (c.w + world_delta.x).max(80.0);
                    c.h = (c.h + world_delta.y).max(60.0);
                    containers_dirty = true;
                }
            } else if let Some(ref cid) = drag_container {
                if let Some(c) = containers.iter_mut().find(|c| &c.uuid == cid) {
                    c.x += world_delta.x;
                    c.y += world_delta.y;
                    containers_dirty = true;
                }
            } else if is_panning {
                view.pan += response.drag_delta();
            }
        }
        if response.drag_stopped() {
            app.dragging_node_uuid = None;
            drag_container = None;
            resize_container = None;
            is_panning = false;
        }
        if response.clicked() {
            let mut hit = false;
            for node in ss.nodes.iter().rev() {
                let nrect = egui::Rect::from_min_size(
                    egui::pos2(node.x, node.y),
                    egui::vec2(node_w, node_h),
                );
                if nrect.contains(world_ptr) {
                    hit = true;
                    if let Some(from) = app.linking_from_uuid.take() {
                        if from != node.uuid {
                            ss.links.push(SSLink {
                                uuid: new_id(),
                                source_node_id: from,
                                target_node_id: node.uuid.clone(),
                                ..Default::default()
                            });
                        }
                    } else {
                        app.linking_from_uuid = Some(node.uuid.clone());
                    }
                    break;
                }
            }
            if !hit {
                app.linking_from_uuid = None;
            }
        }
    }

    ui.ctx().data_mut(|d| {
        d.insert_temp(view_id, view);
        d.insert_temp(drag_container_key, drag_container);
        d.insert_temp(resize_container_key, resize_container);
        d.insert_temp(panning_key, is_panning);
    });

    // 3. Render Nodes with distinct shapes per SSNodeKind
    for node in &ss.nodes {
        let nrect = egui::Rect::from_min_size(
            ws3_world_to_screen(rect.min, view, egui::pos2(node.x, node.y)),
            egui::vec2(node_w * view.zoom, node_h * view.zoom),
        );
        let border = if app.linking_from_uuid.as_deref() == Some(&node.uuid) {
            egui::Stroke::new((2.2 * view.zoom).clamp(1.5, 4.0), egui::Color32::YELLOW)
        } else {
            egui::Stroke::new((1.2 * view.zoom).clamp(0.8, 2.5), egui::Color32::WHITE)
        };
        draw_ss_node(&painter, nrect, node, border, view.zoom);
    }

    ui.label(lbl.t(
        "Astuce : glissez les nœuds/conteneurs, molette pour zoomer, glissez le fond pour déplacer la vue, cliquez 2 nœuds pour les relier.",
        "Tip: drag nodes/containers, scroll to zoom, drag background to pan, click 2 nodes to link.",
    ));

    // Containers, Nodes & Links editor below canvas
    egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
        if !containers.is_empty() {
            ui.label(egui::RichText::new(lbl.t("Conteneurs (Zones)", "Containers (Zones)")).strong());
            let mut del_c_id: Option<String> = None;
            for c in &mut containers {
                ui.horizontal(|ui| {
                    if ui.color_edit_button_srgb(&mut c.color).changed() {
                        containers_dirty = true;
                    }
                    if ui.text_edit_singleline(&mut c.label).changed() {
                        containers_dirty = true;
                    }
                    if ui.button(lbl.t("Suppr.", "Del.")).clicked() {
                        del_c_id = Some(c.uuid.clone());
                    }
                });
            }
            if let Some(cid) = del_c_id {
                containers.retain(|c| c.uuid != cid);
                containers_dirty = true;
            }
            ui.separator();
        }

        if !ss.nodes.is_empty() {
            ui.label(egui::RichText::new(lbl.t("Nœuds du graphe", "Graph Nodes")).strong());
            let mut del_node_id: Option<String> = None;
            for node in &mut ss.nodes {
                ui.horizontal(|ui| {
                    ui.label(format!("[{}]", ss_node_kind_label(node.kind, lbl)));
                    ui.text_edit_singleline(&mut node.label);
                    if ui.button(lbl.t("Suppr.", "Del.")).clicked() {
                        del_node_id = Some(node.uuid.clone());
                    }
                });
            }
            if let Some(nid) = del_node_id {
                ss.nodes.retain(|n| n.uuid != nid);
                ss.links
                    .retain(|l| l.source_node_id != nid && l.target_node_id != nid);
                if app.linking_from_uuid.as_deref() == Some(&nid) {
                    app.linking_from_uuid = None;
                }
            }
        }

        if !ss.links.is_empty() {
            ui.separator();
            ui.label(egui::RichText::new(lbl.t("Liens du graphe", "Graph Links")).strong());
            let node_labels: std::collections::HashMap<String, String> = ss
                .nodes
                .iter()
                .map(|n| (n.uuid.clone(), n.label.clone()))
                .collect();
            let mut del_link_id: Option<String> = None;
            for link in &mut ss.links {
                let s_lbl = node_labels
                    .get(&link.source_node_id)
                    .map(|s| s.as_str())
                    .unwrap_or("?");
                let t_lbl = node_labels
                    .get(&link.target_node_id)
                    .map(|s| s.as_str())
                    .unwrap_or("?");
                ui.horizontal(|ui| {
                    ui.label(format!("{s_lbl} -> {t_lbl}"));
                    ui.add(
                        egui::TextEdit::singleline(&mut link.label)
                            .desired_width(120.0)
                            .hint_text(lbl.t("Libellé...", "Label...")),
                    );
                    ui.checkbox(&mut link.one_way, lbl.t("Sens unique", "One-way"));
                    if ui.button(lbl.t("Suppr.", "Del.")).clicked() {
                        del_link_id = Some(link.uuid.clone());
                    }
                });
            }
            if let Some(lid) = del_link_id {
                ss.links.retain(|l| l.uuid != lid);
            }
        }
    });

    if containers_dirty {
        save_containers(ss, &containers);
    }
}

fn render_ecosystem_svg(project: &Project) -> String {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="680" height="440" viewBox="0 0 680 440">
<rect width="680" height="440" fill="#181c24" rx="8"/>
<text x="20" y="28" fill="#ffffff" font-family="sans-serif" font-size="14" font-weight="bold">Radar Écosystème — Nexus Risk</text>
"##,
    );
    let cx = 340.0_f32;
    let cy = 225.0_f32;
    let max_r = 165.0_f32;
    for (frac, col, lbl) in [
        (1.0_f32, "rgba(220,50,60,0.22)", "4"),
        (0.75, "rgba(255,140,40,0.22)", "3"),
        (0.50, "rgba(245,215,66,0.22)", "2"),
        (0.25, "rgba(0,200,120,0.25)", "1"),
    ] {
        let r = max_r * frac;
        svg.push_str(&format!(
            "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" fill=\"{col}\" stroke=\"#64748b\" stroke-width=\"1\"/>\n\
             <text x=\"{cx:.1}\" y=\"{:.1}\" fill=\"#cbd5e1\" font-family=\"sans-serif\" font-size=\"10\" text-anchor=\"middle\">{lbl}</text>\n",
            cy - r + 12.0
        ));
    }
    let n = project.stakeholders.len().max(1);
    for (i, st) in project.stakeholders.iter().enumerate() {
        let angle = (i as f32) * std::f32::consts::TAU / (n as f32) - std::f32::consts::FRAC_PI_2;
        let x2 = cx + angle.cos() * max_r;
        let y2 = cy + angle.sin() * max_r;
        svg.push_str(&format!(
            "<line x1=\"{cx:.1}\" y1=\"{cy:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\" stroke=\"#475569\" stroke-dasharray=\"3,3\"/>\n"
        ));
        let score = arm_calc::compute_danger(project, &st.initial_danger)
            .map(|r| r.exposure as f32)
            .unwrap_or(1.0);
        let frac = (score / 4.0).clamp(0.15, 1.0);
        let px = cx + angle.cos() * max_r * frac;
        let py = cy + angle.sin() * max_r * frac;
        let name = st.meta.name.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        svg.push_str(&format!(
            "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"6\" fill=\"#e11d48\" stroke=\"#ffffff\" stroke-width=\"1.5\"/>\n\
             <text x=\"{:.1}\" y=\"{:.1}\" fill=\"#f8fafc\" font-family=\"sans-serif\" font-size=\"11\">{name}</text>\n",
            px + 9.0, py + 4.0
        ));
    }
    svg.push_str("</svg>\n");
    svg
}
