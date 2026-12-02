use crate::app::{section_header, ArmApp};
use crate::i18n::Labels;
use arm_model::*;
use eframe::egui;

pub fn show(app: &mut ArmApp, ui: &mut egui::Ui) {
    let lbl = Labels::new(app.project.language, app.project.project_type);
    let sub = match app.ws2_subtab {
        0 => lbl.t("Couples SR/OV (ROTO)", "ROTO Pairs"),
        1 => lbl.t("Sources de risque (SR)", "Risk Origins"),
        2 => lbl.t("Objectifs visés (OV)", "Target Objectives"),
        3 => lbl.t("États finaux recherchés (EFR)", "Desired End States"),
        _ => lbl.t("Modes opératoires & Catalogues", "Operating Modes & Catalogs"),
    };
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(lbl.t("Atelier 2", "Workshop 2")).strong().color(crate::ui_kit::WS_COLORS[1]));
        ui.label(egui::RichText::new("›").color(crate::ui_kit::TEXT_MUTED));
        ui.label(egui::RichText::new(sub).strong());
    });
    ui.add_space(4.0);

    match app.ws2_subtab {
        0 => show_roto(app, ui, &lbl),
        1 => show_risk_origins(app, ui, &lbl),
        2 => show_target_objectives(app, ui, &lbl),
        3 => show_desired_end_states(app, ui, &lbl),
        _ => show_operating_modes_and_catalogs(app, ui, &lbl),
    }
}

fn show_roto(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    if ui.button(lbl.t("+ Ajouter un couple SR/OV", "+ Add ROTO Pair")).clicked() {
        app.project.roto_pairs.push(RiskOriginWithTargetObjective {
            meta: NamedItem::new(format!("Couple SR/OV {}", app.project.roto_pairs.len() + 1)),
            ..Default::default()
        });
    }

    let ros = app.project.risk_origins.clone();
    let tos = app.project.target_objectives.clone();
    let dess = app.project.desired_end_states.clone();
    let fes = app.project.feared_events.clone();
    let areas = app.project.activity_areas.clone();
    let tools = app.project.attack_tools.clone();
    let feats = app.project.arm_feats.clone();
    let mot = app.project.scale(ScaleKind::Motivation).map(|s| s.items.clone()).unwrap_or_default();
    let res = app.project.scale(ScaleKind::Resources).map(|s| s.items.clone()).unwrap_or_default();
    let act = app.project.scale(ScaleKind::Activity).map(|s| s.items.clone()).unwrap_or_default();
    let rel = app.project.scale(ScaleKind::Relevance).map(|s| s.items.clone()).unwrap_or_default();

    let mut need_sync = false;
    let mut del = None;
    for idx in 0..app.project.roto_pairs.len() {
        let prop = arm_calc::compute_roto_relevance(&app.project, &app.project.roto_pairs[idx]);
        if prop.is_some() {
            app.project.roto_pairs[idx].proposed_relevance_id = prop;
        }
        let roto = &mut app.project.roto_pairs[idx];
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.checkbox(&mut roto.meta.retained, lbl.t("Retenu", "Retained")).changed() {
                    need_sync = true;
                }
                ui.text_edit_singleline(&mut roto.meta.name);
                if ui.button("Suppr.").clicked() { del = Some(idx); }
            });
            ui.horizontal_wrapped(|ui| {
                let ro_name = roto.risk_origin_id.as_deref()
                    .and_then(|id| ros.iter().find(|r| r.meta.uuid == id))
                    .map(|r| r.meta.name.as_str()).unwrap_or("-");
                egui::ComboBox::from_id_salt(format!("roto_ro_{idx}")).selected_text(format!("SR: {ro_name}")).show_ui(ui, |ui| {
                    for r in &ros {
                        ui.selectable_value(&mut roto.risk_origin_id, Some(r.meta.uuid.clone()), &r.meta.name);
                    }
                });

                let to_name = roto.target_objective_id.as_deref()
                    .and_then(|id| tos.iter().find(|t| t.meta.uuid == id))
                    .map(|t| t.meta.name.as_str()).unwrap_or("-");
                egui::ComboBox::from_id_salt(format!("roto_to_{idx}")).selected_text(format!("OV: {to_name}")).show_ui(ui, |ui| {
                    for t in &tos {
                        ui.selectable_value(&mut roto.target_objective_id, Some(t.meta.uuid.clone()), &t.meta.name);
                    }
                });

                let des_name = roto.desired_end_state_id.as_deref()
                    .and_then(|id| dess.iter().find(|d| d.meta.uuid == id))
                    .map(|d| d.meta.name.as_str()).unwrap_or("-");
                egui::ComboBox::from_id_salt(format!("roto_des_{idx}"))
                    .selected_text(format!("EFR: {des_name}"))
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(roto.desired_end_state_id.is_none(), "-").clicked() {
                            roto.desired_end_state_id = None;
                        }
                        for d in &dess {
                            ui.selectable_value(&mut roto.desired_end_state_id, Some(d.meta.uuid.clone()), &d.meta.name);
                        }
                    });

                egui::ComboBox::from_id_salt(format!("roto_fe_{idx}"))
                    .selected_text(format!("{} ({})", lbl.feared_events(), roto.feared_event_ids.len()))
                    .show_ui(ui, |ui| {
                        for f in &fes {
                            let mut has = roto.feared_event_ids.contains(&f.meta.uuid);
                            if ui.checkbox(&mut has, &f.meta.name).changed() {
                                if has { roto.feared_event_ids.push(f.meta.uuid.clone()); }
                                else { roto.feared_event_ids.retain(|x| x != &f.meta.uuid); }
                                need_sync = true;
                            }
                        }
                    });

                let m_name = roto.motivation_id.as_deref().and_then(|id| mot.iter().find(|x| x.meta.uuid == id)).map(|x| x.meta.name.as_str()).unwrap_or("Motivation");
                egui::ComboBox::from_id_salt(format!("roto_m_{idx}")).selected_text(m_name).show_ui(ui, |ui| {
                    for x in &mot { ui.selectable_value(&mut roto.motivation_id, Some(x.meta.uuid.clone()), &x.meta.name); }
                });

                let r_name = roto.resources_id.as_deref().and_then(|id| res.iter().find(|x| x.meta.uuid == id)).map(|x| x.meta.name.as_str()).unwrap_or("Ressources");
                egui::ComboBox::from_id_salt(format!("roto_r_{idx}")).selected_text(r_name).show_ui(ui, |ui| {
                    for x in &res { ui.selectable_value(&mut roto.resources_id, Some(x.meta.uuid.clone()), &x.meta.name); }
                });

                let a_name = roto.activity_id.as_deref().and_then(|id| act.iter().find(|x| x.meta.uuid == id)).map(|x| x.meta.name.as_str()).unwrap_or("Activité");
                egui::ComboBox::from_id_salt(format!("roto_a_{idx}")).selected_text(a_name).show_ui(ui, |ui| {
                    for x in &act { ui.selectable_value(&mut roto.activity_id, Some(x.meta.uuid.clone()), &x.meta.name); }
                });
            });

            if !areas.is_empty() || !tools.is_empty() || !feats.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    multi_select_catalog(
                        ui,
                        &format!("roto_aa_{idx}"),
                        lbl.t("Domaines d'activité", "Activity Areas"),
                        &areas,
                        &mut roto.activity_area_ids,
                    );
                    multi_select_catalog(
                        ui,
                        &format!("roto_at_{idx}"),
                        lbl.t("Outils d'attaque", "Attack Tools"),
                        &tools,
                        &mut roto.attack_tool_ids,
                    );
                    multi_select_catalog(
                        ui,
                        &format!("roto_af_{idx}"),
                        lbl.t("Capacités (ARM Feats)", "ARM Feats"),
                        &feats,
                        &mut roto.arm_feat_ids,
                    );
                });
            }

            ui.horizontal(|ui| {
                let p_name = roto.proposed_relevance_id.as_deref().and_then(|id| rel.iter().find(|x| x.meta.uuid == id)).map(|x| x.meta.name.as_str()).unwrap_or("-");
                ui.label(format!("{} {p_name}", lbl.t("Pertinence proposée :", "Proposed Relevance:")));
                let ret_name = roto.retained_relevance_id.as_deref().and_then(|id| rel.iter().find(|x| x.meta.uuid == id)).map(|x| x.meta.name.as_str()).unwrap_or("-");
                egui::ComboBox::from_id_salt(format!("roto_rel_{idx}")).selected_text(format!("{} {ret_name}", lbl.t("Retenue:", "Retained:"))).show_ui(ui, |ui| {
                    for x in &rel { ui.selectable_value(&mut roto.retained_relevance_id, Some(x.meta.uuid.clone()), &x.meta.name); }
                });
            });
            ui.add(egui::TextEdit::singleline(&mut roto.justification).hint_text(lbl.t("Justification...", "Justification...")));
        });
    }
    if let Some(i) = del { app.project.roto_pairs.remove(i); need_sync = true; }
    if need_sync { app.refresh_checks(); }
}

fn multi_select_catalog(
    ui: &mut egui::Ui,
    salt: &str,
    label: &str,
    items: &[SimpleCatalogItem],
    selected_ids: &mut Vec<Id>,
) {
    if items.is_empty() {
        return;
    }
    egui::ComboBox::from_id_salt(salt)
        .selected_text(format!("{label} ({})", selected_ids.len()))
        .show_ui(ui, |ui| {
            for item in items {
                let mut has = selected_ids.contains(&item.meta.uuid);
                if ui.checkbox(&mut has, &item.meta.name).changed() {
                    if has {
                        selected_ids.push(item.meta.uuid.clone());
                    } else {
                        selected_ids.retain(|x| x != &item.meta.uuid);
                    }
                }
            }
        });
}

fn show_risk_origins(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    if ui.button(lbl.t("+ Ajouter une source de risque", "+ Add Risk Origin")).clicked() {
        app.project.risk_origins.push(RiskOrigin {
            meta: NamedItem::new(format!("SR {}", app.project.risk_origins.len() + 1)),
            risk_origin_type_id: None,
        });
    }
    let ro_types = app.project.risk_origin_types.clone();
    let mut del = None;
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "ws2_ro_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(42.0).resizable(false))
            .column(egui_extras::Column::initial(260.0).at_least(130.0).resizable(true))
            .column(egui_extras::Column::initial(180.0).at_least(100.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(75.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Ret.");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Source de risque", "Risk Origin"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Type", "Type"));
                crate::ui_kit::table_header_cell(&mut header, "");
            })
            .body(|mut body| {
                for (idx, ro) in app.project.risk_origins.iter_mut().enumerate() {
                    body.row(28.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, idx + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.checkbox(&mut ro.meta.retained, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut ro.meta.name, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            let t_name = ro.risk_origin_type_id.as_deref()
                                .and_then(|id| ro_types.iter().find(|t| t.meta.uuid == id))
                                .map(|t| t.meta.name.as_str()).unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("ro_type_{idx}"))
                                .width((ui.available_width() - 8.0).max(80.0))
                                .selected_text(t_name)
                                .show_ui(ui, |ui| {
                                    if ui.selectable_label(ro.risk_origin_type_id.is_none(), "-").clicked() {
                                        ro.risk_origin_type_id = None;
                                    }
                                    for t in &ro_types {
                                        ui.selectable_value(&mut ro.risk_origin_type_id, Some(t.meta.uuid.clone()), &t.meta.name);
                                    }
                                });
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            if ui.small_button("Suppr.").clicked() { del = Some(idx); }
                        });
                    });
                }
            });
    });
    if let Some(i) = del { app.project.risk_origins.remove(i); }
}

fn show_target_objectives(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    if ui.button(lbl.t("+ Ajouter un objectif visé", "+ Add Target Objective")).clicked() {
        app.project.target_objectives.push(TargetObjective {
            meta: NamedItem::new(format!("OV {}", app.project.target_objectives.len() + 1)),
            target_objective_type_id: None,
        });
    }
    let to_types = app.project.target_objective_types.clone();
    let mut del = None;
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "ws2_to_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(42.0).resizable(false))
            .column(egui_extras::Column::initial(260.0).at_least(130.0).resizable(true))
            .column(egui_extras::Column::initial(180.0).at_least(100.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(75.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Ret.");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Objectif visé", "Target Objective"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Type", "Type"));
                crate::ui_kit::table_header_cell(&mut header, "");
            })
            .body(|mut body| {
                for (idx, to) in app.project.target_objectives.iter_mut().enumerate() {
                    body.row(28.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, idx + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.checkbox(&mut to.meta.retained, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut to.meta.name, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            let t_name = to.target_objective_type_id.as_deref()
                                .and_then(|id| to_types.iter().find(|t| t.meta.uuid == id))
                                .map(|t| t.meta.name.as_str()).unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("to_type_{idx}"))
                                .width((ui.available_width() - 8.0).max(80.0))
                                .selected_text(t_name)
                                .show_ui(ui, |ui| {
                                    if ui.selectable_label(to.target_objective_type_id.is_none(), "-").clicked() {
                                        to.target_objective_type_id = None;
                                    }
                                    for t in &to_types {
                                        ui.selectable_value(&mut to.target_objective_type_id, Some(t.meta.uuid.clone()), &t.meta.name);
                                    }
                                });
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            if ui.small_button("Suppr.").clicked() { del = Some(idx); }
                        });
                    });
                }
            });
    });
    if let Some(i) = del { app.project.target_objectives.remove(i); }
}

fn show_desired_end_states(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    section_header(ui, lbl.t("États finaux recherchés (Desired End States)", "Desired End States"));
    if ui.button(lbl.t("+ Ajouter un état final recherché", "+ Add Desired End State")).clicked() {
        app.project.desired_end_states.push(DesiredEndState {
            meta: NamedItem::new(format!("EFR {}", app.project.desired_end_states.len() + 1)),
        });
    }
    ui.add_space(4.0);
    let mut del = None;
    for (idx, des) in app.project.desired_end_states.iter_mut().enumerate() {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.checkbox(&mut des.meta.retained, "");
                ui.add(egui::TextEdit::singleline(&mut des.meta.name).desired_width(260.0));
                ui.add(egui::TextEdit::singleline(&mut des.meta.short_name).desired_width(80.0).hint_text("Code"));
                if ui.button("Suppr.").clicked() { del = Some(idx); }
            });
            ui.add(
                egui::TextEdit::singleline(&mut des.meta.description)
                    .desired_width(f32::INFINITY)
                    .hint_text(lbl.t("Description de l'état final recherché...", "Description...")),
            );
        });
    }
    if let Some(i) = del { app.project.desired_end_states.remove(i); }
}

fn show_operating_modes_and_catalogs(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    show_simple_catalog(
        &mut app.project.activity_areas,
        ui,
        lbl.t("Domaines d'activité (Activity Areas)", "Activity Areas"),
        lbl.t("+ Ajouter un domaine d'activité", "+ Add Activity Area"),
        "Domaine",
    );
    ui.add_space(8.0);
    show_simple_catalog(
        &mut app.project.attack_tools,
        ui,
        lbl.t("Outils d'attaque (Attack Tools)", "Attack Tools"),
        lbl.t("+ Ajouter un outil d'attaque", "+ Add Attack Tool"),
        "Outil",
    );
    ui.add_space(8.0);
    show_simple_catalog(
        &mut app.project.arm_feats,
        ui,
        lbl.t("Capacités / Caractéristiques (ARM Feats)", "ARM Feats"),
        lbl.t("+ Ajouter une capacité", "+ Add Feat"),
        "Capacité",
    );
    ui.add_space(8.0);
    show_simple_catalog(
        &mut app.project.risk_origin_types,
        ui,
        lbl.t("Types de sources de risque (Risk Origin Types)", "Risk Origin Types"),
        lbl.t("+ Ajouter un type de SR", "+ Add Risk Origin Type"),
        "Type SR",
    );
    ui.add_space(8.0);
    show_simple_catalog(
        &mut app.project.target_objective_types,
        ui,
        lbl.t("Types d'objectifs visés (Target Objective Types)", "Target Objective Types"),
        lbl.t("+ Ajouter un type d'OV", "+ Add Target Objective Type"),
        "Type OV",
    );
}

fn show_simple_catalog(
    items: &mut Vec<SimpleCatalogItem>,
    ui: &mut egui::Ui,
    title: &str,
    add_label: &str,
    default_prefix: &str,
) {
    section_header(ui, title);
    if ui.button(add_label).clicked() {
        items.push(SimpleCatalogItem {
            meta: NamedItem::new(format!("{default_prefix} {}", items.len() + 1)),
            parent_id: None,
        });
    }
    let mut del = None;
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, format!("ws2_cat_{default_prefix}"))
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(42.0).resizable(false))
            .column(egui_extras::Column::initial(220.0).at_least(110.0).resizable(true))
            .column(egui_extras::Column::initial(85.0).at_least(55.0).resizable(true))
            .column(egui_extras::Column::initial(240.0).at_least(120.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(75.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Ret.");
                crate::ui_kit::table_header_cell(&mut header, "Nom");
                crate::ui_kit::table_header_cell(&mut header, "Code");
                crate::ui_kit::table_header_cell(&mut header, "Description");
                crate::ui_kit::table_header_cell(&mut header, "");
            })
            .body(|mut body| {
                for (idx, item) in items.iter_mut().enumerate() {
                    body.row(28.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, idx + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.checkbox(&mut item.meta.retained, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut item.meta.name, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut item.meta.short_name, "Code");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut item.meta.description, "Description...");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            if ui.small_button("Suppr.").clicked() { del = Some(idx); }
                        });
                    });
                }
            });
    });
    if let Some(i) = del { items.remove(i); }
}
