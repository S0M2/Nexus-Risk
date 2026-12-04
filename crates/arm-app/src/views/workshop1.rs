use crate::app::{section_header, ArmApp};
use crate::i18n::Labels;
use crate::ui_kit::{draw_icon as ui_draw_icon, ArmIcon};
use arm_model::*;
use eframe::egui;
use std::collections::BTreeMap;

fn draw_icon(ui: &mut egui::Ui, icon: ArmIcon, _size: f32, color: egui::Color32) {
    ui_draw_icon(ui, icon, color);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum BaGroupBy {
    #[default]
    None,
    Nature,
    Owner,
}

#[derive(Debug, Clone)]
struct BaTableState {
    filter_name: String,
    filter_short: String,
    filter_nature: String,
    filter_owner: String,
    group_by: BaGroupBy,
    sort_col: Option<usize>,
    sort_dir: crate::ui_kit::SortDir,
}

impl Default for BaTableState {
    fn default() -> Self {
        Self {
            filter_name: String::new(),
            filter_short: String::new(),
            filter_nature: String::new(),
            filter_owner: String::new(),
            group_by: BaGroupBy::None,
            sort_col: None,
            sort_dir: crate::ui_kit::SortDir::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum SaGroupBy {
    #[default]
    None,
    Category,
    Owner,
}

#[derive(Debug, Clone)]
struct SaTableState {
    filter_name: String,
    filter_short: String,
    filter_category: String,
    filter_owner: String,
    group_by: SaGroupBy,
    selected_row: usize,
    sort_col: Option<usize>,
    sort_dir: crate::ui_kit::SortDir,
}

impl Default for SaTableState {
    fn default() -> Self {
        Self {
            filter_name: String::new(),
            filter_short: String::new(),
            filter_category: String::new(),
            filter_owner: String::new(),
            group_by: SaGroupBy::None,
            selected_row: 0,
            sort_col: None,
            sort_dir: crate::ui_kit::SortDir::None,
        }
    }
}

fn load_temp_state<T: Clone + Default + Send + Sync + 'static>(ui: &egui::Ui, id: &str) -> T {
    ui.data(|d| d.get_temp::<T>(egui::Id::new(id))).unwrap_or_default()
}

fn save_temp_state<T: Clone + Send + Sync + 'static>(ui: &egui::Ui, id: &str, state: T) {
    ui.data_mut(|d| d.insert_temp(egui::Id::new(id), state));
}

pub fn show(app: &mut ArmApp, ui: &mut egui::Ui) {
    let lbl = Labels::new(app.project.language, app.project.project_type);
    let sub_title = match app.ws1_subtab {
        0 => lbl.t("Objectifs et cadre temporel", "Objectives & Timeframe"),
        1 => lbl.t("Planifier les ateliers", "Workshop Planning"),
        2 => lbl.t("Missions de l'objet d'étude", "Study Missions"),
        3 => lbl.business_assets(),
        4 => lbl.t("Biens supports", "Supporting Assets"),
        5 => lbl.feared_events(),
        6 => lbl.t("Mesures de sécurité", "Security Measures"),
        7 => lbl.t("Critères de sécurité", "Security Criteria"),
        8 => lbl.t("Natures de valeur métier", "Business Asset Natures"),
        9 => lbl.t("Catégories de bien support", "Supporting Asset Categories"),
        10 => lbl.t("Responsables (Depositaries)", "Owners (Depositaries)"),
        11 => lbl.t("Impacts & Catégories", "Impacts & Categories"),
        _ => lbl.t("Synthèse des référentiels de sécurité", "Reference Standards Synthesis"),
    };
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(lbl.t("Atelier 1", "Workshop 1")).strong().color(crate::ui_kit::WS_COLORS[0]));
        ui.label(egui::RichText::new("›").color(crate::ui_kit::TEXT_MUTED));
        ui.label(egui::RichText::new(sub_title).strong());
    });
    ui.add_space(4.0);

    match app.ws1_subtab {
        0 => show_objectives_timeframe(app, ui, &lbl),
        1 => show_planning(app, ui, &lbl),
        2 => show_missions_table(app, ui, &lbl),
        3 => show_business_assets(app, ui, &lbl),
        4 => show_supporting_assets(app, ui, &lbl),
        5 => show_feared_events(app, ui, &lbl),
        6 => show_security_measures(app, ui, &lbl),
        7 => show_security_criteria_table(app, ui, &lbl),
        8 => show_natures_table(app, ui, &lbl),
        9 => show_sat_table(app, ui, &lbl),
        10 => show_depositaries_table(app, ui, &lbl),
        11 => show_impacts_table(app, ui, &lbl),
        _ => show_standards_synthesis(app, ui, &lbl),
    }
}

fn show_objectives_timeframe(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    section_header(ui, lbl.t("Objet de l'étude", "Studied Object"));
    ui.add(
        egui::TextEdit::multiline(&mut app.project.studied_object)
            .hint_text(lbl.t("Décrivez l'objet de l'étude ici...", "Describe the studied object here..."))
            .desired_rows(4)
            .desired_width(f32::INFINITY),
    );
    ui.add_space(8.0);

    section_header(ui, lbl.t("Objectifs de l'étude", "Study Objectives"));
    ui.add(
        egui::TextEdit::multiline(&mut app.project.study_objectives_text)
            .hint_text(lbl.t("Décrivez les objectifs de l'étude ici et sélectionnez les objectifs ci-dessous...", "Describe study objectives..."))
            .desired_rows(3)
            .desired_width(f32::INFINITY),
    );
    ui.add_space(6.0);

    // EBIOS RM Objectives x Workshops (1..5) matrix
    egui::Grid::new("obj_ws_matrix").striped(true).spacing([12.0, 4.0]).show(ui, |ui| {
        ui.strong(lbl.t("Objectifs de l'étude", "Study Objectives"));
        for (w, col) in [
            ("1", egui::Color32::from_rgb(216, 27, 96)),
            ("2", egui::Color32::from_rgb(106, 27, 154)),
            ("3", egui::Color32::from_rgb(0, 137, 123)),
            ("4", egui::Color32::from_rgb(184, 155, 40)),
            ("5", egui::Color32::from_rgb(229, 57, 53)),
        ] {
            egui::Frame::new().fill(col).inner_margin(egui::Margin::symmetric(10, 2)).show(ui, |ui| {
                ui.label(egui::RichText::new(w).color(egui::Color32::WHITE).strong());
            });
        }
        ui.end_row();

        let matrix: [(StudyObjective, [bool; 5]); 8] = [
            (StudyObjective::SecurityBase, [true, false, false, false, false]),
            (StudyObjective::StandardCompliance, [true, false, false, false, true]),
            (StudyObjective::DangerLevelEvaluation, [false, false, true, false, false]),
            (StudyObjective::IdentifyScenarios, [false, true, true, false, false]),
            (StudyObjective::PreliminaryStudy, [true, true, true, false, true]),
            (StudyObjective::RiskStudy, [true, true, true, true, true]),
            (StudyObjective::SecurityAudit, [false, false, true, true, false]),
            (StudyObjective::DetectionAndReactionSystems, [false, false, true, true, false]),
        ];

        for (obj, ws_flags) in matrix {
            let mut checked = app.project.study_objectives.contains(&obj);
            if ui.checkbox(&mut checked, obj.label(app.project.language)).changed() {
                if checked {
                    app.project.study_objectives.push(obj);
                } else {
                    app.project.study_objectives.retain(|x| *x != obj);
                }
            }
            for flag in ws_flags {
                ui.centered_and_justified(|ui| {
                    ui.label(if flag { "X" } else { "" });
                });
            }
            ui.end_row();
        }
    });

    ui.add_space(8.0);
    section_header(ui, lbl.t("Confidentialité & Langue", "Confidentiality & Language"));
    ui.horizontal(|ui| {
        ui.label(lbl.t("Niveau de confidentialité :", "Confidentiality level:"));
        let conf_items = app.project.scale(ScaleKind::ConfidentialityLevel).map(|s| s.items.clone()).unwrap_or_default();
        let cur = app.project.confidentiality_id.as_deref()
            .and_then(|id| conf_items.iter().find(|c| c.meta.uuid == id))
            .map(|c| c.meta.name.as_str()).unwrap_or("-");
        egui::ComboBox::from_id_salt("ws1_conf_cb").selected_text(cur).show_ui(ui, |ui| {
            for c in &conf_items {
                ui.selectable_value(&mut app.project.confidentiality_id, Some(c.meta.uuid.clone()), &c.meta.name);
            }
        });
    });

    ui.add_space(6.0);
    section_header(ui, lbl.t("Cadre temporel de l'étude", "Study Timeframe"));
    ui.horizontal(|ui| {
        ui.label(lbl.t("Durée des cycles stratégiques :", "Strategic cycles duration:"));
        ui.add(egui::TextEdit::singleline(&mut app.project.strategic_cycles_duration).desired_width(140.0));
        ui.label(lbl.t("Durée des cycles opérationnels :", "Operational cycles duration:"));
        ui.add(egui::TextEdit::singleline(&mut app.project.operational_cycles_duration).desired_width(140.0));
    });

    ui.add_space(6.0);
    section_header(ui, lbl.t("Contraintes", "Constraints"));
    ui.add(
        egui::TextEdit::multiline(&mut app.project.constraints)
            .hint_text(lbl.t("Décrivez les contraintes du projet", "Describe project constraints"))
            .desired_rows(3)
            .desired_width(f32::INFINITY),
    );
}

fn show_planning(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    section_header(ui, lbl.t("Identification des participants aux ateliers", "Workshop Participants"));
    ui.horizontal(|ui| {
        if ui.button(lbl.t("+ Ajouter un participant", "+ Add Participant")).clicked() {
            app.project.participants.push(Participant {
                meta: NamedItem::new(format!("Participant {}", app.project.participants.len() + 1)),
                ..Default::default()
            });
        }
        if ui.button(lbl.t("+ Ajouter un responsable (Propriétaire)", "+ Add Depositary (Owner)")).clicked() {
            app.project.depositaries.push(Depositary {
                meta: NamedItem::new(format!("Responsable {}", app.project.depositaries.len() + 1)),
                ..Default::default()
            });
        }
        if ui.button(lbl.t("+ Ajouter un rôle", "+ Add Role")).clicked() {
            app.project.roles.push(Role {
                meta: NamedItem::new(format!("Rôle {}", app.project.roles.len() + 1)),
            });
        }
    });
    ui.add_space(4.0);

    let roles = app.project.roles.clone();
    let mut del_p = None;
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "part_grid")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::initial(180.0).at_least(110.0).resizable(true))
            .column(egui_extras::Column::initial(105.0).at_least(70.0).resizable(true))
            .column(egui_extras::Column::initial(105.0).at_least(70.0).resizable(true))
            .column(egui_extras::Column::initial(105.0).at_least(70.0).resizable(true))
            .column(egui_extras::Column::initial(105.0).at_least(70.0).resizable(true))
            .column(egui_extras::Column::initial(105.0).at_least(70.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(75.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Participant");
                crate::ui_kit::table_header_cell(&mut header, "Atelier 1");
                crate::ui_kit::table_header_cell(&mut header, "Atelier 2");
                crate::ui_kit::table_header_cell(&mut header, "Atelier 3");
                crate::ui_kit::table_header_cell(&mut header, "Atelier 4");
                crate::ui_kit::table_header_cell(&mut header, "Atelier 5");
                crate::ui_kit::table_header_cell(&mut header, "");
            })
            .body(|mut body| {
                for (i, p) in app.project.participants.iter_mut().enumerate() {
                    body.row(28.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, i + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut p.meta.name, "");
                        });
                        let mut ws_lists = [
                            &mut p.workshop1_roles,
                            &mut p.workshop2_roles,
                            &mut p.workshop3_roles,
                            &mut p.workshop4_roles,
                            &mut p.workshop5_roles,
                        ];
                        for (w_idx, rlist) in ws_lists.iter_mut().enumerate() {
                            crate::ui_kit::table_cell(&mut row, false, |ui| {
                                let cur = rlist.first()
                                    .and_then(|rid| roles.iter().find(|r| &r.meta.uuid == rid))
                                    .map(|r| r.meta.name.as_str()).unwrap_or("-");
                                egui::ComboBox::from_id_salt(format!("part_{i}_w_{w_idx}"))
                                    .width((ui.available_width() - 8.0).max(55.0))
                                    .selected_text(cur)
                                    .show_ui(ui, |ui| {
                                        for r in &roles {
                                            let mut has = rlist.contains(&r.meta.uuid);
                                            if ui.checkbox(&mut has, &r.meta.name).changed() {
                                                if has { rlist.push(r.meta.uuid.clone()); }
                                                else { rlist.retain(|x| x != &r.meta.uuid); }
                                            }
                                        }
                                    });
                            });
                        }
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            if crate::ui_kit::delete_button(ui).clicked() { del_p = Some(i); }
                        });
                    });
                }
            });
    });
    if let Some(i) = del_p { app.project.participants.remove(i); }

    ui.add_space(10.0);
    section_header(ui, lbl.t("Planning des ateliers de l'étude", "Study Workshop Planning"));
    if ui.button(lbl.t("+ Ajouter une date", "+ Add Date")).clicked() {
        app.project.dates_workshops.push(DateWorkshop {
            uuid: new_id(),
            workshop_id: 1,
            name: String::new(),
            date: String::new(),
        });
    }
    ui.add_space(4.0);
    let mut del_dw = None;
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "ws_dates_grid")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::initial(130.0).at_least(90.0).resizable(true))
            .column(egui_extras::Column::initial(125.0).at_least(90.0).resizable(true))
            .column(egui_extras::Column::initial(280.0).at_least(140.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(75.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Atelier", "Workshop"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Date", "Date"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Description / Nom", "Description / Name"));
                crate::ui_kit::table_header_cell(&mut header, "");
            })
            .body(|mut body| {
                for (i, dw) in app.project.dates_workshops.iter_mut().enumerate() {
                    body.row(28.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, i + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            egui::ComboBox::from_id_salt(format!("dw_ws_{i}"))
                                .width((ui.available_width() - 8.0).max(75.0))
                                .selected_text(format!("{} {}", lbl.t("Atelier", "Workshop"), dw.workshop_id))
                                .show_ui(ui, |ui| {
                                    for w in 1..=5 {
                                        ui.selectable_value(
                                            &mut dw.workshop_id,
                                            w,
                                            format!("{} {w}", lbl.t("Atelier", "Workshop")),
                                        );
                                    }
                                });
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut dw.date, "YYYY-MM-DD");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut dw.name, lbl.t("Objet / description...", "Name / description..."));
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            if crate::ui_kit::delete_button(ui).clicked() { del_dw = Some(i); }
                        });
                    });
                }
            });
    });
    if let Some(i) = del_dw {
        app.project.dates_workshops.remove(i);
    }

    ui.add_space(10.0);
    section_header(ui, lbl.t("Responsables / Propriétaires (Depositaries)", "Depositaries / Owners"));
    let mut del_d = None;
    for (i, d) in app.project.depositaries.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label(format!("{}.", i + 1));
            ui.text_edit_singleline(&mut d.meta.name);
            if ui.button("Suppr.").clicked() { del_d = Some(i); }
        });
    }
    if let Some(i) = del_d { app.project.depositaries.remove(i); }
}

/// Grouped Mission -> Business Assets -> Supporting Assets table matching Screenshot 1 & 5, with full editing
fn show_missions_table(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    section_header(ui, lbl.t("Identification des missions de l'objet étudié", "Study Missions, Business & Supporting Assets"));
    ui.horizontal(|ui| {
        if ui.button(lbl.t("+ Ajouter une mission", "+ Add Mission")).clicked() {
            app.project.missions.push(Mission {
                meta: NamedItem::new(format!("Mission {}", app.project.missions.len() + 1)),
                ..Default::default()
            });
        }
        if ui.button(lbl.t("Synchroniser les liens", "Sync Links")).clicked() {
            app.refresh_checks();
        }
    });
    ui.add_space(4.0);

    // Editable Missions list with Business Asset linking
    let all_bas: Vec<(String, String)> = app.project.business_assets.iter().map(|b| {
        let label = if b.meta.short_name.is_empty() { b.meta.name.clone() } else { format!("{} - {}", b.meta.short_name, b.meta.name) };
        (b.meta.uuid.clone(), label)
    }).collect();

    let mut del_mission = None;
    for (m_idx, m) in app.project.missions.iter_mut().enumerate() {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.checkbox(&mut m.meta.retained, "");
                ui.label(lbl.t("Mission :", "Mission:"));
                ui.add(egui::TextEdit::singleline(&mut m.meta.name).desired_width(360.0));
                egui::ComboBox::from_id_salt(format!("m_ba_link_{m_idx}"))
                    .selected_text(format!("{} ({})", lbl.t("Lier valeurs métier", "Link Business Assets"), m.business_asset_ids.len()))
                    .show_ui(ui, |ui| {
                        for (ba_id, ba_lbl) in &all_bas {
                            let mut linked = m.business_asset_ids.contains(ba_id);
                            if ui.checkbox(&mut linked, ba_lbl).changed() {
                                if linked {
                                    m.business_asset_ids.push(ba_id.clone());
                                } else {
                                    m.business_asset_ids.retain(|x| x != ba_id);
                                }
                            }
                        }
                    });
                if ui.button("Suppr.").clicked() { del_mission = Some(m_idx); }
            });
        });
    }
    if let Some(i) = del_mission { app.project.missions.remove(i); }
    ui.add_space(6.0);

    let find_nature = |nid: Option<&str>| -> String {
        nid.and_then(|id| app.project.natures.iter().find(|n| n.meta.uuid == id))
            .map(|n| n.meta.name.clone())
            .unwrap_or_else(|| "-".into())
    };
    let find_deps = |ids: &[String]| -> String {
        let names: Vec<&str> = ids.iter()
            .filter_map(|id| app.project.depositaries.iter().find(|d| &d.meta.uuid == id).map(|d| d.meta.name.as_str()))
            .collect();
        if names.is_empty() { "-".into() } else { names.join(", ") }
    };
    let find_cats = |ids: &[String]| -> String {
        let names: Vec<&str> = ids.iter()
            .filter_map(|id| app.project.supporting_asset_types.iter().find(|t| &t.meta.uuid == id).map(|t| t.meta.name.as_str()))
            .collect();
        if names.is_empty() { "-".into() } else { names.join(", ") }
    };

    for (m_idx, m) in app.project.missions.iter().enumerate() {
        let mut rows_for_m: Vec<(String, String, String, Vec<String>, Vec<String>, Vec<String>)> = Vec::new();
        for ba_id in &m.business_asset_ids {
            let Some(ba) = app.project.business_assets.iter().find(|b| &b.meta.uuid == ba_id) else { continue };
            let ba_label = if ba.meta.short_name.is_empty() {
                ba.meta.name.clone()
            } else {
                format!("{} - {}", ba.meta.short_name, ba.meta.name)
            };
            let nat = find_nature(ba.nature_id.as_deref());
            let ba_own = find_deps(&ba.depositary_ids);
            let mut sa_labels = Vec::new();
            let mut sa_cats = Vec::new();
            let mut sa_owns = Vec::new();
            for sa_id in &ba.supporting_asset_ids {
                if let Some(sa) = app.project.supporting_assets.iter().find(|s| &s.meta.uuid == sa_id) {
                    let sa_label = if sa.meta.short_name.is_empty() {
                        sa.meta.name.clone()
                    } else {
                        format!("{} - {}", sa.meta.short_name, sa.meta.name)
                    };
                    sa_labels.push(sa_label);
                    sa_cats.push(find_cats(&sa.supporting_asset_type_ids));
                    sa_owns.push(find_deps(&sa.depositary_ids));
                }
            }
            rows_for_m.push((ba_label, nat, ba_own, sa_labels, sa_cats, sa_owns));
        }

        let hdr_lbl = format!(
            "Mission {} : {} ({} {})",
            m_idx + 1,
            m.meta.name,
            rows_for_m.len(),
            lbl.business_assets(),
        );
        crate::ui_kit::card(ui, |ui| {
            egui::CollapsingHeader::new(egui::RichText::new(hdr_lbl).strong())
                .id_salt(format!("mission_tree_{m_idx}"))
                .default_open(true)
                .show(ui, |ui| {
                    if rows_for_m.is_empty() {
                        ui.label(lbl.t("Aucune valeur métier liée à cette mission.", "No business assets linked to this mission."));
                        return;
                    }
                    let heights: Vec<f32> = rows_for_m
                        .iter()
                        .map(|(_, _, _, sas, _, _)| (sas.len().max(1) as f32 * 20.0 + 10.0).max(30.0))
                        .collect();
                    crate::ui_kit::data_table(ui, format!("missions_tree_table_{m_idx}"))
                        .column(egui_extras::Column::exact(34.0).resizable(false))
                        .column(egui_extras::Column::initial(180.0).at_least(100.0).resizable(true))
                        .column(egui_extras::Column::initial(95.0).at_least(65.0).resizable(true))
                        .column(egui_extras::Column::initial(145.0).at_least(80.0).resizable(true))
                        .column(egui_extras::Column::initial(220.0).at_least(110.0).resizable(true))
                        .column(egui_extras::Column::initial(140.0).at_least(80.0).resizable(true))
                        .column(egui_extras::Column::remainder().at_least(100.0))
                        .header(26.0, |mut header| {
                            crate::ui_kit::table_header_cell(&mut header, "#");
                            crate::ui_kit::table_header_cell(&mut header, lbl.t("Valeur métier", "Business Asset"));
                            crate::ui_kit::table_header_cell(&mut header, lbl.t("Nature", "Nature"));
                            crate::ui_kit::table_header_cell(&mut header, lbl.t("Propriétaires VM", "BA Owners"));
                            crate::ui_kit::table_header_cell(&mut header, lbl.t("Biens supports", "Supporting Assets"));
                            crate::ui_kit::table_header_cell(&mut header, lbl.t("Catégories", "Categories"));
                            crate::ui_kit::table_header_cell(&mut header, lbl.t("Propriétaires BS", "SA Owners"));
                        })
                        .body(|body| {
                            body.heterogeneous_rows(heights.into_iter(), |mut row| {
                                let idx = row.index();
                                let (ba_lbl, nat, ba_own, sa_lbls, cats_list, sa_owns) = &rows_for_m[idx];
                                crate::ui_kit::table_index_cell(&mut row, idx + 1, false);
                                crate::ui_kit::table_cell(&mut row, false, |ui| { ui.strong(ba_lbl); });
                                crate::ui_kit::table_cell(&mut row, false, |ui| { ui.label(nat); });
                                crate::ui_kit::table_cell(&mut row, false, |ui| { ui.label(ba_own); });
                                crate::ui_kit::table_cell(&mut row, false, |ui| {
                                    ui.vertical(|ui| {
                                        if sa_lbls.is_empty() { ui.label("-"); }
                                        else { for s in sa_lbls { ui.label(s); } }
                                    });
                                });
                                crate::ui_kit::table_cell(&mut row, false, |ui| {
                                    ui.vertical(|ui| {
                                        if cats_list.is_empty() { ui.label("-"); }
                                        else { for c in cats_list { ui.label(c); } }
                                    });
                                });
                                crate::ui_kit::table_cell(&mut row, false, |ui| {
                                    ui.vertical(|ui| {
                                        if sa_owns.is_empty() { ui.label("-"); }
                                        else { for o in sa_owns { ui.label(o); } }
                                    });
                                });
                            });
                        });
                });
        });
        ui.add_space(6.0);
    }
}

fn show_business_assets(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    let mut add_ba = false;
    crate::ui_kit::section_bar(ui, lbl.business_assets(), |ui| {
        if ui.button(lbl.t("+ Ajouter", "+ Add")).clicked() {
            add_ba = true;
        }
    });
    if add_ba {
        app.project.business_assets.push(BusinessAsset {
            meta: NamedItem::new(format!("VM {}", app.project.business_assets.len() + 1)),
            ..Default::default()
        });
        app.selected_w1_row = app.project.business_assets.len().saturating_sub(1);
    }

    let natures = app.project.natures.clone();
    let deps = app.project.depositaries.clone();
    let sas = app.project.supporting_assets.clone();
    let crits = app.project.security_criteria.clone();
    let sn_items = app.project.scale(ScaleKind::SecurityNeed).map(|s| s.items.clone()).unwrap_or_default();

    if app.project.business_assets.is_empty() {
        ui.label(lbl.t("Aucune valeur métier. Cliquez sur + Ajouter.", "No business assets yet."));
        return;
    }
    if app.selected_w1_row >= app.project.business_assets.len() {
        app.selected_w1_row = 0;
    }

    // Master table (DHTMLX-style: per-column filters, dynamic grouping, inline editing, vector icons)
    let mut st: BaTableState = load_temp_state(ui, "ws1_ba_table_state");
    let mut row_op: Option<(usize, crate::ui_kit::RowAction)> = None;
    if crate::ui_kit::delete_key_pressed(ui) && app.selected_w1_row < app.project.business_assets.len() {
        row_op = Some((app.selected_w1_row, crate::ui_kit::RowAction::Delete));
    }

    crate::ui_kit::card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(lbl.t("Regrouper par :", "Group by:")).strong());
            if crate::ui_kit::tab_pill(ui, st.group_by == BaGroupBy::None, lbl.t("Aucun", "None")).clicked() {
                st.group_by = BaGroupBy::None;
            }
            if crate::ui_kit::tab_pill(ui, st.group_by == BaGroupBy::Nature, "Nature").clicked() {
                st.group_by = BaGroupBy::Nature;
            }
            if crate::ui_kit::tab_pill(ui, st.group_by == BaGroupBy::Owner, lbl.t("Propriétaire", "Owner")).clicked() {
                st.group_by = BaGroupBy::Owner;
            }
            let has_filter = !st.filter_name.is_empty()
                || !st.filter_short.is_empty()
                || !st.filter_nature.is_empty()
                || !st.filter_owner.is_empty();
            if has_filter && ui.button(lbl.t("Réinitialiser filtres", "Clear filters")).clicked() {
                st.filter_name.clear();
                st.filter_short.clear();
                st.filter_nature.clear();
                st.filter_owner.clear();
            }
            if ui.small_button(lbl.t("Copier TSV", "Copy TSV")).clicked() {
                let mut tsv = String::from("Retenu\tNom\tAbrév\tDescription\n");
                for b in &app.project.business_assets {
                    tsv.push_str(&format!("{}\t{}\t{}\t{}\n", b.meta.retained, b.meta.name, b.meta.short_name, b.meta.description));
                }
                ui.ctx().copy_text(tsv);
                app.status_msg = lbl.t("Valeurs métier copiées (TSV)", "Business assets copied (TSV)").into();
            }
            if ui.small_button(lbl.t("Dupliquer sélection", "Duplicate Selected")).clicked() {
                if let Some(orig) = app.project.business_assets.get(app.selected_w1_row).cloned() {
                    let mut dup = orig;
                    dup.meta.uuid = new_id();
                    dup.meta.name = format!("{} (copie)", dup.meta.name);
                    app.project.business_assets.push(dup);
                    app.selected_w1_row = app.project.business_assets.len().saturating_sub(1);
                }
            }
            if app.selected_w1_row > 0 && ui.small_button("^").on_hover_text(lbl.t("Monter", "Move Up")).clicked() {
                app.project.business_assets.swap(app.selected_w1_row, app.selected_w1_row - 1);
                app.selected_w1_row -= 1;
            }
            if app.selected_w1_row + 1 < app.project.business_assets.len() && ui.small_button("v").on_hover_text(lbl.t("Descendre", "Move Down")).clicked() {
                app.project.business_assets.swap(app.selected_w1_row, app.selected_w1_row + 1);
                app.selected_w1_row += 1;
            }
        });
        ui.add_space(6.0);

        let name_q = st.filter_name.trim().to_lowercase();
        let short_q = st.filter_short.trim().to_lowercase();
        let nat_q = st.filter_nature.trim().to_lowercase();
        let own_q = st.filter_owner.trim().to_lowercase();

        let nature_name_for = |nature_id: Option<&str>| -> String {
            nature_id
                .and_then(|id| natures.iter().find(|n| n.meta.uuid == id))
                .map(|n| n.meta.name.clone())
                .unwrap_or_else(|| "-".to_string())
        };
        let owner_names_for = |depositary_ids: &[String]| -> Vec<String> {
            depositary_ids
                .iter()
                .filter_map(|did| deps.iter().find(|d| &d.meta.uuid == did).map(|d| d.meta.name.clone()))
                .collect()
        };

        let mut filtered_indices: Vec<usize> = Vec::new();
        for (idx, ba) in app.project.business_assets.iter().enumerate() {
            let nat_name = nature_name_for(ba.nature_id.as_deref());
            let owners = owner_names_for(&ba.depositary_ids);
            let match_name = name_q.is_empty() || ba.meta.name.to_lowercase().contains(&name_q);
            let match_short = short_q.is_empty() || ba.meta.short_name.to_lowercase().contains(&short_q);
            let match_nat = nat_q.is_empty() || nat_name.to_lowercase().contains(&nat_q);
            let match_own = own_q.is_empty() || owners.iter().any(|o| o.to_lowercase().contains(&own_q));
            if match_name && match_short && match_nat && match_own {
                filtered_indices.push(idx);
            }
        }

        // Apply sorting if active
        if let (Some(col), dir) = (st.sort_col, st.sort_dir) {
            if dir != crate::ui_kit::SortDir::None {
                filtered_indices.sort_by(|&a, &b| {
                    let ba_a = &app.project.business_assets[a];
                    let ba_b = &app.project.business_assets[b];
                    let ord = match col {
                        2 => ba_a.meta.name.to_lowercase().cmp(&ba_b.meta.name.to_lowercase()),
                        3 => ba_a.meta.short_name.to_lowercase().cmp(&ba_b.meta.short_name.to_lowercase()),
                        4 => nature_name_for(ba_a.nature_id.as_deref()).to_lowercase().cmp(&nature_name_for(ba_b.nature_id.as_deref()).to_lowercase()),
                        _ => a.cmp(&b),
                    };
                    if dir == crate::ui_kit::SortDir::Desc { ord.reverse() } else { ord }
                });
            }
        }

        fn ba_table_cols<'a>(table: egui_extras::TableBuilder<'a>) -> egui_extras::TableBuilder<'a> {
            table
                .column(egui_extras::Column::exact(38.0).resizable(false))
                .column(egui_extras::Column::exact(42.0).resizable(false))
                .column(egui_extras::Column::initial(220.0).at_least(120.0).resizable(true))
                .column(egui_extras::Column::initial(85.0).at_least(55.0).resizable(true))
                .column(egui_extras::Column::initial(120.0).at_least(70.0).resizable(true))
                .column(egui_extras::Column::initial(170.0).at_least(90.0).resizable(true))
                .column(egui_extras::Column::remainder().at_least(160.0))
        }

        let d2 = if st.sort_col == Some(2) { st.sort_dir } else { crate::ui_kit::SortDir::None };
        let d3 = if st.sort_col == Some(3) { st.sort_dir } else { crate::ui_kit::SortDir::None };
        let d4 = if st.sort_col == Some(4) { st.sort_dir } else { crate::ui_kit::SortDir::None };
        let mut clicked_sort: Option<usize> = None;
        let render_ba_headers = |header: &mut egui_extras::TableRow<'_, '_>, clicked_sort: &mut Option<usize>| {
            crate::ui_kit::table_header_cell(header, "#");
            crate::ui_kit::table_header_cell(header, "Ret.");
            if crate::ui_kit::table_sortable_header_cell(header, lbl.t("Nom", "Name"), d2) {
                *clicked_sort = Some(2);
            }
            if crate::ui_kit::table_sortable_header_cell(header, lbl.t("Abrév.", "Short"), d3) {
                *clicked_sort = Some(3);
            }
            if crate::ui_kit::table_sortable_header_cell(header, "Nature", d4) {
                *clicked_sort = Some(4);
            }
            crate::ui_kit::table_header_cell(header, lbl.t("Propriétaires", "Owners"));
            crate::ui_kit::table_header_cell(header, lbl.t("Biens supports", "Supporting Assets"));
        };

        let render_ba_filter_row = |row: &mut egui_extras::TableRow<'_, '_>, st: &mut BaTableState| {
            crate::ui_kit::table_filter_cell(row, |_ui| {});
            crate::ui_kit::table_filter_cell(row, |_ui| {});
            crate::ui_kit::table_filter_cell(row, |ui| {
                crate::ui_kit::table_text_edit(ui, &mut st.filter_name, lbl.t("Filtrer nom...", "Filter name..."));
            });
            crate::ui_kit::table_filter_cell(row, |ui| {
                crate::ui_kit::table_text_edit(ui, &mut st.filter_short, lbl.t("Abrév...", "Short..."));
            });
            crate::ui_kit::table_filter_cell(row, |ui| {
                crate::ui_kit::table_text_edit(ui, &mut st.filter_nature, lbl.t("Nature...", "Nature..."));
            });
            crate::ui_kit::table_filter_cell(row, |ui| {
                crate::ui_kit::table_text_edit(ui, &mut st.filter_owner, lbl.t("Propriétaire...", "Owner..."));
            });
            crate::ui_kit::table_filter_cell(row, |_ui| {});
        };

        if filtered_indices.is_empty() {
            ba_table_cols(crate::ui_kit::data_table(ui, "ba_master_empty"))
                .header(26.0, |mut h| render_ba_headers(&mut h, &mut clicked_sort))
                .body(|mut body| {
                    body.row(28.0, |mut row| render_ba_filter_row(&mut row, &mut st));
                });
            ui.add_space(6.0);
            ui.label(lbl.t("Aucune valeur métier ne correspond aux filtres.", "No business assets match the filters."));
        } else if st.group_by == BaGroupBy::None {
            let mut heights = Vec::with_capacity(filtered_indices.len() + 1);
            heights.push(28.0);
            for &idx in &filtered_indices {
                let ba = &app.project.business_assets[idx];
                let lines = ba.depositary_ids.len().max(ba.supporting_asset_ids.len()).max(1);
                heights.push((lines as f32 * 20.0 + 10.0).max(30.0));
            }
            ba_table_cols(crate::ui_kit::data_table(ui, "ba_master_table"))
                .header(26.0, |mut h| render_ba_headers(&mut h, &mut clicked_sort))
                .body(|body| {
                    body.heterogeneous_rows(heights.into_iter(), |mut row| {
                        let r_idx = row.index();
                        if r_idx == 0 {
                            render_ba_filter_row(&mut row, &mut st);
                        } else {
                            let idx = filtered_indices[r_idx - 1];
                            render_ba_table_row(
                                &mut row,
                                idx,
                                &mut app.project.business_assets[idx],
                                &mut app.selected_w1_row,
                                &mut row_op,
                                &natures,
                                &deps,
                                &sas,
                            );
                        }
                    });
                });
        } else {
            ba_table_cols(crate::ui_kit::data_table(ui, "ba_master_grouped_filters"))
                .header(26.0, |mut h| render_ba_headers(&mut h, &mut clicked_sort))
                .body(|mut body| {
                    body.row(28.0, |mut row| render_ba_filter_row(&mut row, &mut st));
                });
            ui.add_space(4.0);
            let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
            for idx in filtered_indices {
                let ba = &app.project.business_assets[idx];
                let key = match st.group_by {
                    BaGroupBy::Nature => {
                        let n = nature_name_for(ba.nature_id.as_deref());
                        if n == "-" {
                            lbl.t("Sans nature", "No Nature").to_string()
                        } else {
                            n
                        }
                    }
                    BaGroupBy::Owner => {
                        let owners = owner_names_for(&ba.depositary_ids);
                        if owners.is_empty() {
                            lbl.t("Sans propriétaire", "No Owner").to_string()
                        } else {
                            owners.join(", ")
                        }
                    }
                    BaGroupBy::None => String::new(),
                };
                groups.entry(key).or_default().push(idx);
            }
            for (group_key, indices) in groups {
                egui::CollapsingHeader::new(format!("{group_key} ({})", indices.len()))
                    .id_salt(format!("ba_grp_{group_key}"))
                    .default_open(true)
                    .show(ui, |ui| {
                        let heights: Vec<f32> = indices.iter().map(|&idx| {
                            let ba = &app.project.business_assets[idx];
                            let lines = ba.depositary_ids.len().max(ba.supporting_asset_ids.len()).max(1);
                            (lines as f32 * 20.0 + 10.0).max(30.0)
                        }).collect();
                        ba_table_cols(crate::ui_kit::data_table(ui, format!("ba_grp_grid_{group_key}")))
                            .header(26.0, |mut h| render_ba_headers(&mut h, &mut clicked_sort))
                            .body(|body| {
                                body.heterogeneous_rows(heights.into_iter(), |mut row| {
                                    let idx = indices[row.index()];
                                    render_ba_table_row(
                                        &mut row,
                                        idx,
                                        &mut app.project.business_assets[idx],
                                        &mut app.selected_w1_row,
                                        &mut row_op,
                                        &natures,
                                        &deps,
                                        &sas,
                                    );
                                });
                            });
                    });
            }
        }
        if let Some(col) = clicked_sort {
            if st.sort_col == Some(col) {
                st.sort_dir = st.sort_dir.next();
            } else {
                st.sort_col = Some(col);
                st.sort_dir = crate::ui_kit::SortDir::Asc;
            }
        }
    });
    save_temp_state(ui, "ws1_ba_table_state", st);

    if let Some((idx, op)) = row_op {
        match op {
            crate::ui_kit::RowAction::Select => app.selected_w1_row = idx,
            crate::ui_kit::RowAction::MoveUp if idx > 0 => {
                app.project.business_assets.swap(idx, idx - 1);
                app.selected_w1_row = idx - 1;
            }
            crate::ui_kit::RowAction::MoveDown if idx + 1 < app.project.business_assets.len() => {
                app.project.business_assets.swap(idx, idx + 1);
                app.selected_w1_row = idx + 1;
            }
            crate::ui_kit::RowAction::Duplicate => {
                if let Some(orig) = app.project.business_assets.get(idx).cloned() {
                    let mut dup = orig;
                    dup.meta.uuid = new_id();
                    dup.meta.name = format!("{} (copie)", dup.meta.name);
                    app.project.business_assets.push(dup);
                    app.selected_w1_row = app.project.business_assets.len().saturating_sub(1);
                }
            }
            crate::ui_kit::RowAction::ToggleRetained => {
                if let Some(b) = app.project.business_assets.get_mut(idx) {
                    b.meta.retained = !b.meta.retained;
                }
            }
            crate::ui_kit::RowAction::Delete => {
                app.project.business_assets.remove(idx);
                if app.selected_w1_row >= app.project.business_assets.len() {
                    app.selected_w1_row = app.project.business_assets.len().saturating_sub(1);
                }
                return;
            }
            _ => {}
        }
    }

    // Detail inspector for selected Business Asset
    ui.add_space(8.0);
    let idx = app.selected_w1_row;
    let ba = &mut app.project.business_assets[idx];
    crate::ui_kit::card(ui, |ui| {
        ui.strong(format!("{} : {}", lbl.t("Édition de la valeur métier", "Editing Business Asset"), ba.meta.name));
        ui.separator();
        ui.horizontal(|ui| {
            ui.checkbox(&mut ba.meta.retained, lbl.t("Retenue", "Retained"));
            ui.label(lbl.t("Nom :", "Name:"));
            ui.add(egui::TextEdit::singleline(&mut ba.meta.name).desired_width(240.0));
            ui.label(lbl.t("Abrév :", "Short:"));
            ui.add(egui::TextEdit::singleline(&mut ba.meta.short_name).desired_width(80.0));
        });
        ui.horizontal_wrapped(|ui| {
            let cur_nat = ba.nature_id.as_deref()
                .and_then(|id| natures.iter().find(|n| n.meta.uuid == id))
                .map(|n| n.meta.name.as_str()).unwrap_or("-");
            egui::ComboBox::from_id_salt(format!("ba_nat_{idx}")).selected_text(format!("Nature: {cur_nat}")).show_ui(ui, |ui| {
                for n in &natures {
                    ui.selectable_value(&mut ba.nature_id, Some(n.meta.uuid.clone()), &n.meta.name);
                }
            });

            egui::ComboBox::from_id_salt(format!("ba_dep_{idx}"))
                .selected_text(format!("{} ({})", lbl.t("Propriétaires", "Owners"), ba.depositary_ids.len()))
                .show_ui(ui, |ui| {
                    for d in &deps {
                        let mut has = ba.depositary_ids.contains(&d.meta.uuid);
                        if ui.checkbox(&mut has, &d.meta.name).changed() {
                            if has { ba.depositary_ids.push(d.meta.uuid.clone()); }
                            else { ba.depositary_ids.retain(|x| x != &d.meta.uuid); }
                        }
                    }
                });

            egui::ComboBox::from_id_salt(format!("ba_sa_{idx}"))
                .selected_text(format!("{} ({})", lbl.t("Biens supports", "Supporting Assets"), ba.supporting_asset_ids.len()))
                .show_ui(ui, |ui| {
                    for s in &sas {
                        let mut has = ba.supporting_asset_ids.contains(&s.meta.uuid);
                        let label = if s.meta.short_name.is_empty() { s.meta.name.clone() } else { format!("{} - {}", s.meta.short_name, s.meta.name) };
                        if ui.checkbox(&mut has, label).changed() {
                            if has { ba.supporting_asset_ids.push(s.meta.uuid.clone()); }
                            else { ba.supporting_asset_ids.retain(|x| x != &s.meta.uuid); }
                        }
                    }
                });

            egui::ComboBox::from_id_salt(format!("ba_sc_{idx}"))
                .selected_text(format!("{} ({})", lbl.t("Critères", "Criteria"), ba.security_criterion_ids.len()))
                .show_ui(ui, |ui| {
                    for c in &crits {
                        let mut has = ba.security_criterion_ids.contains(&c.meta.uuid);
                        if ui.checkbox(&mut has, &c.meta.name).changed() {
                            if has { ba.security_criterion_ids.push(c.meta.uuid.clone()); }
                            else { ba.security_criterion_ids.retain(|x| x != &c.meta.uuid); }
                        }
                    }
                });
        });

        if !ba.security_criterion_ids.is_empty() && !sn_items.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.label(lbl.t("Besoins de sécurité :", "Security Needs:"));
                for cid in &ba.security_criterion_ids {
                    let crit_name = crits.iter()
                        .find(|c| &c.meta.uuid == cid)
                        .map(|c| if c.meta.short_name.is_empty() { c.meta.name.as_str() } else { c.meta.short_name.as_str() })
                        .unwrap_or("?");
                    let prop_key = format!("security_need_{cid}");
                    let cur_sn_id = ba.meta.properties.get(&prop_key).cloned();
                    let cur_sn_name = cur_sn_id.as_deref()
                        .and_then(|sid| sn_items.iter().find(|s| s.meta.uuid == sid))
                        .map(|s| s.meta.name.as_str())
                        .unwrap_or("-");
                    egui::ComboBox::from_id_salt(format!("ba_{idx}_sn_{cid}"))
                        .selected_text(format!("{crit_name}: {cur_sn_name}"))
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(cur_sn_id.is_none(), "-").clicked() {
                                ba.meta.properties.remove(&prop_key);
                            }
                            for sn in &sn_items {
                                let selected = cur_sn_id.as_deref() == Some(sn.meta.uuid.as_str());
                                if ui.selectable_label(selected, &sn.meta.name).clicked() {
                                    ba.meta.properties.insert(prop_key.clone(), sn.meta.uuid.clone());
                                }
                            }
                        });
                }
            });
        }
        ui.label(lbl.t("Description :", "Description:"));
        ui.add(egui::TextEdit::multiline(&mut ba.meta.description).desired_rows(2).desired_width(f32::INFINITY));
    });
}

#[allow(clippy::too_many_arguments)]
fn render_ba_table_row(
    row: &mut egui_extras::TableRow<'_, '_>,
    idx: usize,
    ba: &mut BusinessAsset,
    selected_row: &mut usize,
    row_op: &mut Option<(usize, crate::ui_kit::RowAction)>,
    natures: &[SimpleCatalogItem],
    deps: &[Depositary],
    sas: &[SupportingAsset],
) {
    let selected = *selected_row == idx;
    row.set_selected(selected);
    let mut action = crate::ui_kit::RowAction::None;
    crate::ui_kit::table_index_cell_ctx(row, idx + 1, selected, &mut action);
    crate::ui_kit::table_cell_ctx(row, selected, &mut action, |ui| {
        ui.checkbox(&mut ba.meta.retained, "");
    });
    crate::ui_kit::table_cell_ctx(row, selected, &mut action, |ui| {
        draw_icon(ui, ArmIcon::Asset, 14.0, crate::ui_kit::WS_COLORS[0]);
        let r = crate::ui_kit::table_text_edit(ui, &mut ba.meta.name, "");
        if r.gained_focus() || r.clicked() {
            *selected_row = idx;
        }
    });
    crate::ui_kit::table_cell_ctx(row, selected, &mut action, |ui| {
        let r_short = crate::ui_kit::table_text_edit(ui, &mut ba.meta.short_name, "");
        if r_short.gained_focus() || r_short.clicked() {
            *selected_row = idx;
        }
    });
    crate::ui_kit::table_cell_ctx(row, selected, &mut action, |ui| {
        let nat_name = ba
            .nature_id
            .as_deref()
            .and_then(|id| natures.iter().find(|n| n.meta.uuid == id))
            .map(|n| n.meta.name.as_str())
            .unwrap_or("-");
        ui.label(nat_name);
    });
    crate::ui_kit::table_cell_ctx(row, selected, &mut action, |ui| {
        ui.vertical(|ui| {
            if ba.depositary_ids.is_empty() {
                ui.label("-");
            } else {
                for did in &ba.depositary_ids {
                    if let Some(d) = deps.iter().find(|d| &d.meta.uuid == did) {
                        ui.horizontal(|ui| {
                            draw_icon(ui, ArmIcon::Person, 12.0, crate::ui_kit::NAVY);
                            ui.label(&d.meta.name);
                        });
                    }
                }
            }
        });
    });
    crate::ui_kit::table_cell_ctx(row, selected, &mut action, |ui| {
        ui.vertical(|ui| {
            if ba.supporting_asset_ids.is_empty() {
                ui.label("-");
            } else {
                for sid in &ba.supporting_asset_ids {
                    if let Some(s) = sas.iter().find(|s| &s.meta.uuid == sid) {
                        let txt = if s.meta.short_name.is_empty() {
                            s.meta.name.clone()
                        } else {
                            format!("{} - {}", s.meta.short_name, s.meta.name)
                        };
                        ui.horizontal(|ui| {
                            draw_icon(ui, ArmIcon::Server, 12.0, crate::ui_kit::TEXT_MUTED);
                            ui.label(txt);
                        });
                    }
                }
            }
        });
    });
    if action != crate::ui_kit::RowAction::None {
        *row_op = Some((idx, action));
    }
}

fn show_supporting_assets(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    section_header(ui, lbl.t("Biens supports", "Supporting Assets"));
    egui::CollapsingHeader::new(lbl.t("Gérer les types / catégories de biens supports", "Manage Supporting Asset Types"))
        .id_salt("ws1_sat_hdr")
        .show(ui, |ui| {
            if ui.button(lbl.t("+ Ajouter un type de bien support", "+ Add Supporting Asset Type")).clicked() {
                app.project.supporting_asset_types.push(SupportingAssetType {
                    meta: NamedItem::new(format!("Type BS {}", app.project.supporting_asset_types.len() + 1)),
                    parent_type_id: None,
                    children_type_ids: Vec::new(),
                });
            }
            let sat_snapshot: Vec<(String, String)> = app.project.supporting_asset_types.iter()
                .map(|t| (t.meta.uuid.clone(), t.meta.name.clone()))
                .collect();
            let mut del_t = None;
            for (i, t) in app.project.supporting_asset_types.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut t.meta.retained, "");
                    ui.add(egui::TextEdit::singleline(&mut t.meta.name).desired_width(200.0));
                    ui.add(egui::TextEdit::singleline(&mut t.meta.short_name).desired_width(70.0).hint_text("Code"));
                    let cur_parent = t.parent_type_id.as_deref()
                        .and_then(|pid| sat_snapshot.iter().find(|(id, _)| id == pid))
                        .map(|(_, n)| n.as_str())
                        .unwrap_or("-");
                    egui::ComboBox::from_id_salt(format!("sat_parent_{i}"))
                        .selected_text(format!("{}: {cur_parent}", lbl.t("Parent", "Parent")))
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(t.parent_type_id.is_none(), "-").clicked() {
                                t.parent_type_id = None;
                            }
                            for (pid, pname) in &sat_snapshot {
                                if pid != &t.meta.uuid {
                                    ui.selectable_value(&mut t.parent_type_id, Some(pid.clone()), pname);
                                }
                            }
                        });
                    if ui.button("Suppr.").clicked() { del_t = Some(i); }
                });
            }
            if let Some(i) = del_t { app.project.supporting_asset_types.remove(i); }
        });

    ui.add_space(4.0);
    let mut add_sa = false;
    crate::ui_kit::section_bar(ui, lbl.t("Biens supports", "Supporting Assets"), |ui| {
        if ui.button(lbl.t("+ Ajouter", "+ Add")).clicked() {
            add_sa = true;
        }
    });
    let mut st: SaTableState = load_temp_state(ui, "ws1_sa_table_state");
    if add_sa {
        app.project.supporting_assets.push(SupportingAsset {
            meta: NamedItem::new(format!("BS {}", app.project.supporting_assets.len() + 1)),
            ..Default::default()
        });
        st.selected_row = app.project.supporting_assets.len().saturating_sub(1);
    }

    if app.project.supporting_assets.is_empty() {
        ui.label(lbl.t("Aucun bien support. Cliquez sur + Ajouter.", "No supporting assets yet."));
        save_temp_state(ui, "ws1_sa_table_state", st);
        return;
    }
    if st.selected_row >= app.project.supporting_assets.len() {
        st.selected_row = 0;
    }

    let cats = app.project.supporting_asset_types.clone();
    let deps = app.project.depositaries.clone();
    let sa_snapshot: Vec<(String, String)> = app.project.supporting_assets.iter()
        .map(|s| {
            let label = if s.meta.short_name.is_empty() {
                s.meta.name.clone()
            } else {
                format!("{} - {}", s.meta.short_name, s.meta.name)
            };
            (s.meta.uuid.clone(), label)
        })
        .collect();

    let mut sa_row_op: Option<(usize, crate::ui_kit::RowAction)> = None;
    if crate::ui_kit::delete_key_pressed(ui) && st.selected_row < app.project.supporting_assets.len() {
        sa_row_op = Some((st.selected_row, crate::ui_kit::RowAction::Delete));
    }
    crate::ui_kit::card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(lbl.t("Regrouper par :", "Group by:")).strong());
            if crate::ui_kit::tab_pill(ui, st.group_by == SaGroupBy::None, lbl.t("Aucun", "None")).clicked() {
                st.group_by = SaGroupBy::None;
            }
            if crate::ui_kit::tab_pill(ui, st.group_by == SaGroupBy::Category, lbl.t("Catégorie", "Category")).clicked() {
                st.group_by = SaGroupBy::Category;
            }
            if crate::ui_kit::tab_pill(ui, st.group_by == SaGroupBy::Owner, lbl.t("Propriétaire", "Owner")).clicked() {
                st.group_by = SaGroupBy::Owner;
            }
            let has_filter = !st.filter_name.is_empty()
                || !st.filter_short.is_empty()
                || !st.filter_category.is_empty()
                || !st.filter_owner.is_empty();
            if has_filter && ui.button(lbl.t("Réinitialiser filtres", "Clear filters")).clicked() {
                st.filter_name.clear();
                st.filter_short.clear();
                st.filter_category.clear();
                st.filter_owner.clear();
            }
            if ui.small_button(lbl.t("Copier TSV", "Copy TSV")).clicked() {
                let mut tsv = String::from("Retenu\tNom\tAbrév\tDescription\n");
                for s in &app.project.supporting_assets {
                    tsv.push_str(&format!("{}\t{}\t{}\t{}\n", s.meta.retained, s.meta.name, s.meta.short_name, s.meta.description));
                }
                ui.ctx().copy_text(tsv);
                app.status_msg = lbl.t("Biens supports copiés (TSV)", "Supporting assets copied (TSV)").into();
            }
            if ui.small_button(lbl.t("Dupliquer sélection", "Duplicate Selected")).clicked() {
                if let Some(orig) = app.project.supporting_assets.get(st.selected_row).cloned() {
                    let mut dup = orig;
                    dup.meta.uuid = new_id();
                    dup.meta.name = format!("{} (copie)", dup.meta.name);
                    app.project.supporting_assets.push(dup);
                    st.selected_row = app.project.supporting_assets.len().saturating_sub(1);
                }
            }
            if st.selected_row > 0 && ui.small_button("^").on_hover_text(lbl.t("Monter", "Move Up")).clicked() {
                app.project.supporting_assets.swap(st.selected_row, st.selected_row - 1);
                st.selected_row -= 1;
            }
            if st.selected_row + 1 < app.project.supporting_assets.len() && ui.small_button("v").on_hover_text(lbl.t("Descendre", "Move Down")).clicked() {
                app.project.supporting_assets.swap(st.selected_row, st.selected_row + 1);
                st.selected_row += 1;
            }
        });
        ui.add_space(6.0);

        let name_q = st.filter_name.trim().to_lowercase();
        let short_q = st.filter_short.trim().to_lowercase();
        let cat_q = st.filter_category.trim().to_lowercase();
        let own_q = st.filter_owner.trim().to_lowercase();

        let cat_names_for = |cat_ids: &[String]| -> Vec<String> {
            cat_ids
                .iter()
                .filter_map(|cid| cats.iter().find(|c| &c.meta.uuid == cid).map(|c| c.meta.name.clone()))
                .collect()
        };
        let owner_names_for = |depositary_ids: &[String]| -> Vec<String> {
            depositary_ids
                .iter()
                .filter_map(|did| deps.iter().find(|d| &d.meta.uuid == did).map(|d| d.meta.name.clone()))
                .collect()
        };

        let mut filtered_indices: Vec<usize> = Vec::new();
        for (idx, sa) in app.project.supporting_assets.iter().enumerate() {
            let cat_names = cat_names_for(&sa.supporting_asset_type_ids);
            let owners = owner_names_for(&sa.depositary_ids);
            let match_name = name_q.is_empty() || sa.meta.name.to_lowercase().contains(&name_q);
            let match_short = short_q.is_empty() || sa.meta.short_name.to_lowercase().contains(&short_q);
            let match_cat = cat_q.is_empty() || cat_names.iter().any(|c| c.to_lowercase().contains(&cat_q));
            let match_own = own_q.is_empty() || owners.iter().any(|o| o.to_lowercase().contains(&own_q));
            if match_name && match_short && match_cat && match_own {
                filtered_indices.push(idx);
            }
        }

        if let (Some(col), dir) = (st.sort_col, st.sort_dir) {
            if dir != crate::ui_kit::SortDir::None {
                filtered_indices.sort_by(|&a, &b| {
                    let sa_a = &app.project.supporting_assets[a];
                    let sa_b = &app.project.supporting_assets[b];
                    let ord = match col {
                        2 => sa_a.meta.name.to_lowercase().cmp(&sa_b.meta.name.to_lowercase()),
                        3 => sa_a.meta.short_name.to_lowercase().cmp(&sa_b.meta.short_name.to_lowercase()),
                        _ => a.cmp(&b),
                    };
                    if dir == crate::ui_kit::SortDir::Desc { ord.reverse() } else { ord }
                });
            }
        }

        fn sa_table_cols<'a>(table: egui_extras::TableBuilder<'a>) -> egui_extras::TableBuilder<'a> {
            table
                .column(egui_extras::Column::exact(38.0).resizable(false))
                .column(egui_extras::Column::exact(42.0).resizable(false))
                .column(egui_extras::Column::initial(220.0).at_least(120.0).resizable(true))
                .column(egui_extras::Column::initial(85.0).at_least(55.0).resizable(true))
                .column(egui_extras::Column::initial(150.0).at_least(85.0).resizable(true))
                .column(egui_extras::Column::initial(165.0).at_least(90.0).resizable(true))
                .column(egui_extras::Column::remainder().at_least(140.0))
        }

        let sd2 = if st.sort_col == Some(2) { st.sort_dir } else { crate::ui_kit::SortDir::None };
        let sd3 = if st.sort_col == Some(3) { st.sort_dir } else { crate::ui_kit::SortDir::None };
        let mut clicked_sa_sort: Option<usize> = None;
        let render_sa_headers = |header: &mut egui_extras::TableRow<'_, '_>, clicked: &mut Option<usize>| {
            crate::ui_kit::table_header_cell(header, "#");
            crate::ui_kit::table_header_cell(header, "Ret.");
            if crate::ui_kit::table_sortable_header_cell(header, lbl.t("Nom", "Name"), sd2) {
                *clicked = Some(2);
            }
            if crate::ui_kit::table_sortable_header_cell(header, lbl.t("Abrév.", "Short"), sd3) {
                *clicked = Some(3);
            }
            crate::ui_kit::table_header_cell(header, lbl.t("Bien support parent", "Parent Supporting Asset"));
            crate::ui_kit::table_header_cell(header, lbl.t("Catégories", "Categories"));
            crate::ui_kit::table_header_cell(header, lbl.t("Propriétaires", "Owners"));
        };

        let render_sa_filter_row = |row: &mut egui_extras::TableRow<'_, '_>, st: &mut SaTableState| {
            crate::ui_kit::table_filter_cell(row, |_ui| {});
            crate::ui_kit::table_filter_cell(row, |_ui| {});
            crate::ui_kit::table_filter_cell(row, |ui| {
                crate::ui_kit::table_text_edit(ui, &mut st.filter_name, lbl.t("Filtrer nom...", "Filter name..."));
            });
            crate::ui_kit::table_filter_cell(row, |ui| {
                crate::ui_kit::table_text_edit(ui, &mut st.filter_short, lbl.t("Abrév...", "Short..."));
            });
            crate::ui_kit::table_filter_cell(row, |_ui| {});
            crate::ui_kit::table_filter_cell(row, |ui| {
                crate::ui_kit::table_text_edit(ui, &mut st.filter_category, lbl.t("Catégorie...", "Category..."));
            });
            crate::ui_kit::table_filter_cell(row, |ui| {
                crate::ui_kit::table_text_edit(ui, &mut st.filter_owner, lbl.t("Propriétaire...", "Owner..."));
            });
        };

        if filtered_indices.is_empty() {
            sa_table_cols(crate::ui_kit::data_table(ui, "sa_master_empty"))
                .header(26.0, |mut h| render_sa_headers(&mut h, &mut clicked_sa_sort))
                .body(|mut body| {
                    body.row(28.0, |mut row| render_sa_filter_row(&mut row, &mut st));
                });
            ui.add_space(6.0);
            ui.label(lbl.t("Aucun bien support ne correspond aux filtres.", "No supporting assets match the filters."));
        } else if st.group_by == SaGroupBy::None {
            let mut heights = Vec::with_capacity(filtered_indices.len() + 1);
            heights.push(28.0);
            for &idx in &filtered_indices {
                let sa = &app.project.supporting_assets[idx];
                let lines = sa.supporting_asset_type_ids.len().max(sa.depositary_ids.len()).max(1);
                heights.push((lines as f32 * 20.0 + 10.0).max(30.0));
            }
            sa_table_cols(crate::ui_kit::data_table(ui, "sa_master_table"))
                .header(26.0, |mut h| render_sa_headers(&mut h, &mut clicked_sa_sort))
                .body(|body| {
                    body.heterogeneous_rows(heights.into_iter(), |mut row| {
                        let r_idx = row.index();
                        if r_idx == 0 {
                            render_sa_filter_row(&mut row, &mut st);
                        } else {
                            let idx = filtered_indices[r_idx - 1];
                            render_sa_table_row(
                                &mut row,
                                idx,
                                &mut app.project.supporting_assets[idx],
                                &mut st.selected_row,
                                &mut sa_row_op,
                                &sa_snapshot,
                                &cats,
                                &deps,
                            );
                        }
                    });
                });
        } else {
            sa_table_cols(crate::ui_kit::data_table(ui, "sa_master_grouped_filters"))
                .header(26.0, |mut h| render_sa_headers(&mut h, &mut clicked_sa_sort))
                .body(|mut body| {
                    body.row(28.0, |mut row| render_sa_filter_row(&mut row, &mut st));
                });
            ui.add_space(4.0);
            let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
            for idx in filtered_indices {
                let sa = &app.project.supporting_assets[idx];
                let key = match st.group_by {
                    SaGroupBy::Category => {
                        let cnames = cat_names_for(&sa.supporting_asset_type_ids);
                        if cnames.is_empty() {
                            lbl.t("Sans catégorie", "No Category").to_string()
                        } else {
                            cnames.join(", ")
                        }
                    }
                    SaGroupBy::Owner => {
                        let owners = owner_names_for(&sa.depositary_ids);
                        if owners.is_empty() {
                            lbl.t("Sans propriétaire", "No Owner").to_string()
                        } else {
                            owners.join(", ")
                        }
                    }
                    SaGroupBy::None => String::new(),
                };
                groups.entry(key).or_default().push(idx);
            }
            for (group_key, indices) in groups {
                egui::CollapsingHeader::new(format!("{group_key} ({})", indices.len()))
                    .id_salt(format!("sa_grp_{group_key}"))
                    .default_open(true)
                    .show(ui, |ui| {
                        let heights: Vec<f32> = indices.iter().map(|&idx| {
                            let sa = &app.project.supporting_assets[idx];
                            let lines = sa.supporting_asset_type_ids.len().max(sa.depositary_ids.len()).max(1);
                            (lines as f32 * 20.0 + 10.0).max(30.0)
                        }).collect();
                        sa_table_cols(crate::ui_kit::data_table(ui, format!("sa_grp_grid_{group_key}")))
                            .header(26.0, |mut h| render_sa_headers(&mut h, &mut clicked_sa_sort))
                            .body(|body| {
                                body.heterogeneous_rows(heights.into_iter(), |mut row| {
                                    let idx = indices[row.index()];
                                    render_sa_table_row(
                                        &mut row,
                                        idx,
                                        &mut app.project.supporting_assets[idx],
                                        &mut st.selected_row,
                                        &mut sa_row_op,
                                        &sa_snapshot,
                                        &cats,
                                        &deps,
                                    );
                                });
                            });
                    });
            }
        }
        if let Some(col) = clicked_sa_sort {
            if st.sort_col == Some(col) {
                st.sort_dir = st.sort_dir.next();
            } else {
                st.sort_col = Some(col);
                st.sort_dir = crate::ui_kit::SortDir::Asc;
            }
        }
    });

    if let Some((idx, op)) = sa_row_op {
        match op {
            crate::ui_kit::RowAction::Select => st.selected_row = idx,
            crate::ui_kit::RowAction::MoveUp if idx > 0 => {
                app.project.supporting_assets.swap(idx, idx - 1);
                st.selected_row = idx - 1;
            }
            crate::ui_kit::RowAction::MoveDown if idx + 1 < app.project.supporting_assets.len() => {
                app.project.supporting_assets.swap(idx, idx + 1);
                st.selected_row = idx + 1;
            }
            crate::ui_kit::RowAction::Duplicate => {
                if let Some(orig) = app.project.supporting_assets.get(idx).cloned() {
                    let mut dup = orig;
                    dup.meta.uuid = new_id();
                    dup.meta.name = format!("{} (copie)", dup.meta.name);
                    app.project.supporting_assets.push(dup);
                    st.selected_row = app.project.supporting_assets.len().saturating_sub(1);
                }
            }
            crate::ui_kit::RowAction::ToggleRetained => {
                if let Some(s) = app.project.supporting_assets.get_mut(idx) {
                    s.meta.retained = !s.meta.retained;
                }
            }
            crate::ui_kit::RowAction::Delete => {
                app.project.supporting_assets.remove(idx);
                if st.selected_row >= app.project.supporting_assets.len() {
                    st.selected_row = app.project.supporting_assets.len().saturating_sub(1);
                }
                save_temp_state(ui, "ws1_sa_table_state", st);
                return;
            }
            _ => {}
        }
    }

    // Detail Inspector for selected Supporting Asset
    ui.add_space(8.0);
    let sel_idx = st.selected_row.min(app.project.supporting_assets.len().saturating_sub(1));
    st.selected_row = sel_idx;
    save_temp_state(ui, "ws1_sa_table_state", st);

    let sa = &mut app.project.supporting_assets[sel_idx];
    crate::ui_kit::card(ui, |ui| {
        ui.horizontal(|ui| {
            draw_icon(ui, ArmIcon::Server, 15.0, crate::ui_kit::NAVY);
            ui.strong(format!("{} : {}", lbl.t("Édition du bien support", "Editing Supporting Asset"), sa.meta.name));
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.checkbox(&mut sa.meta.retained, lbl.t("Retenu", "Retained"));
            ui.label(lbl.t("Nom :", "Name:"));
            ui.add(egui::TextEdit::singleline(&mut sa.meta.name).desired_width(240.0));
            ui.label(lbl.t("Abrév :", "Short:"));
            ui.add(egui::TextEdit::singleline(&mut sa.meta.short_name).desired_width(80.0));
        });
        ui.horizontal_wrapped(|ui| {
            let cur_parent_id = sa.meta.properties.get("parent_sa_id").cloned();
            let cur_parent_lbl = cur_parent_id
                .as_deref()
                .and_then(|pid| sa_snapshot.iter().find(|(id, _)| id == pid))
                .map(|(_, name)| name.as_str())
                .unwrap_or("-");
            egui::ComboBox::from_id_salt(format!("sa_insp_parent_{sel_idx}"))
                .selected_text(format!("{}: {cur_parent_lbl}", lbl.t("Bien support parent", "Parent SA")))
                .show_ui(ui, |ui| {
                    if ui.selectable_label(cur_parent_id.is_none(), "-").clicked() {
                        sa.meta.properties.remove("parent_sa_id");
                    }
                    for (pid, pname) in &sa_snapshot {
                        if pid != &sa.meta.uuid {
                            let is_sel = cur_parent_id.as_deref() == Some(pid.as_str());
                            if ui.selectable_label(is_sel, pname).clicked() {
                                sa.meta.properties.insert("parent_sa_id".to_string(), pid.clone());
                            }
                        }
                    }
                });

            egui::ComboBox::from_id_salt(format!("sa_insp_cat_{sel_idx}"))
                .selected_text(format!("{} ({})", lbl.t("Catégories", "Categories"), sa.supporting_asset_type_ids.len()))
                .show_ui(ui, |ui| {
                    for c in &cats {
                        let mut has = sa.supporting_asset_type_ids.contains(&c.meta.uuid);
                        if ui.checkbox(&mut has, &c.meta.name).changed() {
                            if has {
                                sa.supporting_asset_type_ids.push(c.meta.uuid.clone());
                            } else {
                                sa.supporting_asset_type_ids.retain(|x| x != &c.meta.uuid);
                            }
                        }
                    }
                });

            egui::ComboBox::from_id_salt(format!("sa_insp_dep_{sel_idx}"))
                .selected_text(format!("{} ({})", lbl.t("Propriétaires", "Owners"), sa.depositary_ids.len()))
                .show_ui(ui, |ui| {
                    for d in &deps {
                        let mut has = sa.depositary_ids.contains(&d.meta.uuid);
                        if ui.checkbox(&mut has, &d.meta.name).changed() {
                            if has {
                                sa.depositary_ids.push(d.meta.uuid.clone());
                            } else {
                                sa.depositary_ids.retain(|x| x != &d.meta.uuid);
                            }
                        }
                    }
                });
        });
        ui.label(lbl.t("Description :", "Description:"));
        ui.add(egui::TextEdit::multiline(&mut sa.meta.description).desired_rows(2).desired_width(f32::INFINITY));
    });
}

#[allow(clippy::too_many_arguments)]
fn render_sa_table_row(
    row: &mut egui_extras::TableRow<'_, '_>,
    idx: usize,
    sa: &mut SupportingAsset,
    selected_row: &mut usize,
    sa_row_op: &mut Option<(usize, crate::ui_kit::RowAction)>,
    sa_snapshot: &[(String, String)],
    cats: &[SupportingAssetType],
    deps: &[Depositary],
) {
    let selected = *selected_row == idx;
    row.set_selected(selected);
    let mut action = crate::ui_kit::RowAction::None;
    crate::ui_kit::table_index_cell_ctx(row, idx + 1, selected, &mut action);
    crate::ui_kit::table_cell_ctx(row, selected, &mut action, |ui| {
        ui.checkbox(&mut sa.meta.retained, "");
    });
    crate::ui_kit::table_cell_ctx(row, selected, &mut action, |ui| {
        draw_icon(ui, ArmIcon::Server, 14.0, crate::ui_kit::NAVY);
        let r = crate::ui_kit::table_text_edit(ui, &mut sa.meta.name, "");
        if r.gained_focus() || r.clicked() {
            *selected_row = idx;
        }
    });
    crate::ui_kit::table_cell_ctx(row, selected, &mut action, |ui| {
        let r_short = crate::ui_kit::table_text_edit(ui, &mut sa.meta.short_name, "");
        if r_short.gained_focus() || r_short.clicked() {
            *selected_row = idx;
        }
    });
    crate::ui_kit::table_cell_ctx(row, selected, &mut action, |ui| {
        let cur_parent_id = sa.meta.properties.get("parent_sa_id").cloned();
        let cur_parent_lbl = cur_parent_id
            .as_deref()
            .and_then(|pid| sa_snapshot.iter().find(|(id, _)| id == pid))
            .map(|(_, name)| name.as_str())
            .unwrap_or("-");
        egui::ComboBox::from_id_salt(format!("sa_row_parent_{idx}"))
            .width((ui.available_width() - 8.0).max(80.0))
            .selected_text(cur_parent_lbl)
            .show_ui(ui, |ui| {
                if ui.selectable_label(cur_parent_id.is_none(), "-").clicked() {
                    sa.meta.properties.remove("parent_sa_id");
                }
                for (pid, pname) in sa_snapshot {
                    if pid != &sa.meta.uuid {
                        let is_sel = cur_parent_id.as_deref() == Some(pid.as_str());
                        if ui.selectable_label(is_sel, pname).clicked() {
                            sa.meta.properties.insert("parent_sa_id".to_string(), pid.clone());
                        }
                    }
                }
            });
    });
    crate::ui_kit::table_cell_ctx(row, selected, &mut action, |ui| {
        ui.vertical(|ui| {
            if sa.supporting_asset_type_ids.is_empty() {
                ui.label("-");
            } else {
                for cid in &sa.supporting_asset_type_ids {
                    if let Some(c) = cats.iter().find(|c| &c.meta.uuid == cid) {
                        ui.label(&c.meta.name);
                    }
                }
            }
        });
    });
    crate::ui_kit::table_cell_ctx(row, selected, &mut action, |ui| {
        ui.vertical(|ui| {
            if sa.depositary_ids.is_empty() {
                ui.label("-");
            } else {
                for did in &sa.depositary_ids {
                    if let Some(d) = deps.iter().find(|d| &d.meta.uuid == did) {
                        ui.horizontal(|ui| {
                            draw_icon(ui, ArmIcon::Person, 12.0, crate::ui_kit::NAVY);
                            ui.label(&d.meta.name);
                        });
                    }
                }
            }
        });
    });
    if action != crate::ui_kit::RowAction::None {
        *sa_row_op = Some((idx, action));
    }
}

fn show_feared_events(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    section_header(ui, lbl.feared_events());
    egui::CollapsingHeader::new(lbl.t("Gérer les types d'impacts", "Manage Impact Types"))
        .id_salt("ws1_impt_hdr")
        .show(ui, |ui| {
            if ui.button(lbl.t("+ Ajouter un type d'impact", "+ Add Impact Type")).clicked() {
                app.project.impact_types.push(ImpactType {
                    meta: NamedItem::new(format!("Type d'impact {}", app.project.impact_types.len() + 1)),
                    parent_type_id: None,
                });
            }
            let it_snapshot: Vec<(String, String)> = app.project.impact_types.iter()
                .map(|t| (t.meta.uuid.clone(), t.meta.name.clone()))
                .collect();
            let mut del_it = None;
            for (i, it) in app.project.impact_types.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut it.meta.retained, "");
                    ui.add(egui::TextEdit::singleline(&mut it.meta.name).desired_width(200.0));
                    ui.add(egui::TextEdit::singleline(&mut it.meta.short_name).desired_width(70.0).hint_text("Code"));
                    let cur_parent = it.parent_type_id.as_deref()
                        .and_then(|pid| it_snapshot.iter().find(|(id, _)| id == pid))
                        .map(|(_, n)| n.as_str())
                        .unwrap_or("-");
                    egui::ComboBox::from_id_salt(format!("it_parent_{i}"))
                        .selected_text(format!("{}: {cur_parent}", lbl.t("Parent", "Parent")))
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(it.parent_type_id.is_none(), "-").clicked() {
                                it.parent_type_id = None;
                            }
                            for (pid, pname) in &it_snapshot {
                                if pid != &it.meta.uuid {
                                    ui.selectable_value(&mut it.parent_type_id, Some(pid.clone()), pname);
                                }
                            }
                        });
                    if ui.button("Suppr.").clicked() { del_it = Some(i); }
                });
            }
            if let Some(i) = del_it { app.project.impact_types.remove(i); }
        });
    ui.add_space(4.0);
    let mut fe_filter: String = load_temp_state(ui, "ws1_fe_filter");
    ui.horizontal(|ui| {
        if ui.button(lbl.t("+ Ajouter un événement redouté", "+ Add Feared Event")).clicked() {
            app.project.feared_events.push(FearedEvent {
                meta: NamedItem::new(format!("ER {}", app.project.feared_events.len() + 1)),
                ..Default::default()
            });
        }
        ui.add_space(12.0);
        ui.label(lbl.t("Filtrer :", "Filter:"));
        ui.add(
            egui::TextEdit::singleline(&mut fe_filter)
                .desired_width(220.0)
                .hint_text(lbl.t("Nom d'événement redouté...", "Feared event name...")),
        );
        if !fe_filter.is_empty() && ui.small_button("X").clicked() {
            fe_filter.clear();
        }
    });
    save_temp_state(ui, "ws1_fe_filter", fe_filter.clone());
    let fe_q = fe_filter.trim().to_lowercase();

    let sev_items = app.project.scale(ScaleKind::Severity).map(|s| s.items.clone()).unwrap_or_default();
    let crit_items = app.project.security_criteria.clone();
    let bas = app.project.business_assets.clone();
    let imps = app.project.impacts.clone();

    for idx in 0..app.project.feared_events.len() {
        let prop = arm_calc::compute_feared_event_severity(&app.project, &app.project.feared_events[idx]);
        if prop.is_some() {
            app.project.feared_events[idx].proposed_severity_id = prop;
        }
    }

    let filtered_fe: Vec<usize> = app.project.feared_events.iter().enumerate()
        .filter(|(_, fe)| fe_q.is_empty() || fe.meta.name.to_lowercase().contains(&fe_q))
        .map(|(i, _)| i)
        .collect();

    let mut del = None;
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "fe_master_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(42.0).resizable(false))
            .column(egui_extras::Column::initial(260.0).at_least(130.0).resizable(true))
            .column(egui_extras::Column::initial(135.0).at_least(90.0).resizable(true))
            .column(egui_extras::Column::initial(110.0).at_least(80.0).resizable(true))
            .column(egui_extras::Column::initial(120.0).at_least(80.0).resizable(true))
            .column(egui_extras::Column::initial(110.0).at_least(80.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(75.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Ret.");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Événement redouté", "Feared Event"));
                crate::ui_kit::table_header_cell(&mut header, lbl.business_assets());
                crate::ui_kit::table_header_cell(&mut header, "Impacts");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Critère", "Criterion"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Gravité", "Severity"));
                crate::ui_kit::table_header_cell(&mut header, "");
            })
            .body(|mut body| {
                for idx in filtered_fe {
                    let fe = &mut app.project.feared_events[idx];
                    body.row(30.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, idx + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.checkbox(&mut fe.meta.retained, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            draw_icon(ui, ArmIcon::Bomb, 14.0, crate::ui_kit::WS_COLORS[0]);
                            crate::ui_kit::table_text_edit(ui, &mut fe.meta.name, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            egui::ComboBox::from_id_salt(format!("fe_ba_{idx}"))
                                .width((ui.available_width() - 8.0).max(70.0))
                                .selected_text(format!("{} ({})", lbl.t("Valeurs", "Assets"), fe.target_ids.len()))
                                .show_ui(ui, |ui| {
                                    for b in &bas {
                                        let mut has = fe.target_ids.contains(&b.meta.uuid);
                                        if ui.checkbox(&mut has, &b.meta.name).changed() {
                                            if has { fe.target_ids.push(b.meta.uuid.clone()); }
                                            else { fe.target_ids.retain(|x| x != &b.meta.uuid); }
                                        }
                                    }
                                });
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            egui::ComboBox::from_id_salt(format!("fe_imp_{idx}"))
                                .width((ui.available_width() - 8.0).max(65.0))
                                .selected_text(format!("Impacts ({})", fe.impact_ids.len()))
                                .show_ui(ui, |ui| {
                                    for imp in &imps {
                                        let mut has = fe.impact_ids.contains(&imp.meta.uuid);
                                        if ui.checkbox(&mut has, &imp.meta.name).changed() {
                                            if has { fe.impact_ids.push(imp.meta.uuid.clone()); }
                                            else { fe.impact_ids.retain(|x| x != &imp.meta.uuid); }
                                        }
                                    }
                                });
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            let cur_crit = fe.security_criterion_id.as_deref()
                                .and_then(|id| crit_items.iter().find(|c| c.meta.uuid == id))
                                .map(|c| c.meta.name.as_str()).unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("fe_crit_{idx}"))
                                .width((ui.available_width() - 8.0).max(65.0))
                                .selected_text(cur_crit)
                                .show_ui(ui, |ui| {
                                    for c in &crit_items {
                                        ui.selectable_value(&mut fe.security_criterion_id, Some(c.meta.uuid.clone()), &c.meta.name);
                                    }
                                });
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            let cur_sev = fe.retained_severity_id.as_deref()
                                .and_then(|id| sev_items.iter().find(|s| s.meta.uuid == id))
                                .map(|s| s.meta.name.as_str()).unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("fe_sev_{idx}"))
                                .width((ui.available_width() - 8.0).max(65.0))
                                .selected_text(cur_sev)
                                .show_ui(ui, |ui| {
                                    for s in &sev_items {
                                        ui.selectable_value(&mut fe.retained_severity_id, Some(s.meta.uuid.clone()), &s.meta.name);
                                    }
                                });
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            if crate::ui_kit::delete_button(ui).clicked() { del = Some(idx); }
                        });
                    });
                }
            });
    });
    if let Some(i) = del { app.project.feared_events.remove(i); }
}

fn show_security_measures(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    section_header(ui, lbl.t("Évaluation de l'état des référentiels de sécurité", "Security Baseline & Reference Standards"));
    let mut sm_filter: String = load_temp_state(ui, "ws1_sm_filter");
    ui.horizontal(|ui| {
        if ui.button(lbl.t("+ Ajouter une mesure de sécurité", "+ Add Security Measure")).clicked() {
            app.project.security_measures.push(SecurityMeasure {
                meta: NamedItem::new(format!("MS {}", app.project.security_measures.len() + 1)),
                ..Default::default()
            });
        }
        ui.add_space(12.0);
        ui.label(lbl.t("Filtrer :", "Filter:"));
        ui.add(
            egui::TextEdit::singleline(&mut sm_filter)
                .desired_width(220.0)
                .hint_text(lbl.t("Mesure, thème, écart...", "Measure, theme, gap...")),
        );
        if !sm_filter.is_empty() && ui.small_button("X").clicked() {
            sm_filter.clear();
        }
    });
    save_temp_state(ui, "ws1_sm_filter", sm_filter.clone());
    let sm_q = sm_filter.trim().to_lowercase();

    let statuses = app.project.scale(ScaleKind::Status).map(|s| s.items.clone()).unwrap_or_default();
    let mut sel_sm: usize = load_temp_state(ui, "ws1_sm_sel");
    let filtered_sm: Vec<usize> = app
        .project
        .security_measures
        .iter()
        .enumerate()
        .filter(|(_, sm)| {
            sm_q.is_empty()
                || sm.meta.name.to_lowercase().contains(&sm_q)
                || sm.theme.to_lowercase().contains(&sm_q)
                || sm.justification.to_lowercase().contains(&sm_q)
        })
        .map(|(i, _)| i)
        .collect();

    let mut row_op: Option<(usize, crate::ui_kit::RowAction)> = None;
    if crate::ui_kit::delete_key_pressed(ui) && sel_sm < app.project.security_measures.len() {
        row_op = Some((sel_sm, crate::ui_kit::RowAction::Delete));
    }

    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "ws1_sm_grid")
            .column(egui_extras::Column::exact(36.0).resizable(false))
            .column(egui_extras::Column::exact(40.0).resizable(false))
            .column(egui_extras::Column::initial(64.0).at_least(48.0).resizable(true))
            .column(egui_extras::Column::initial(220.0).at_least(120.0).resizable(true))
            .column(egui_extras::Column::initial(145.0).at_least(90.0).resizable(true))
            .column(egui_extras::Column::initial(145.0).at_least(95.0).resizable(true))
            .column(egui_extras::Column::exact(68.0).resizable(true))
            .column(egui_extras::Column::exact(68.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(160.0))
            .header(26.0, |mut h| {
                crate::ui_kit::table_header_cell(&mut h, "#");
                crate::ui_kit::table_header_cell(&mut h, "Ret.");
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Code", "Code"));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Mesure de sécurité", "Security Measure"));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Référentiel / Thème", "Standard / Theme"));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("État d'application", "Status"));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Réd. G%", "Red. S%"));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Réd. V%", "Red. L%"));
                crate::ui_kit::table_header_cell(&mut h, lbl.t("Écarts / Justification", "Gaps / Justification"));
            })
            .body(|mut body| {
                for &idx in &filtered_sm {
                    let sm = &mut app.project.security_measures[idx];
                    let selected = sel_sm == idx;
                    body.row(30.0, |mut row| {
                        let mut action = crate::ui_kit::RowAction::None;
                        crate::ui_kit::table_index_cell_ctx(&mut row, idx + 1, selected, &mut action);
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            ui.checkbox(&mut sm.meta.retained, "");
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            if crate::ui_kit::table_text_edit(ui, &mut sm.meta.short_name, "MS").gained_focus() {
                                sel_sm = idx;
                            }
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            if crate::ui_kit::table_text_edit(ui, &mut sm.meta.name, "").gained_focus() {
                                sel_sm = idx;
                            }
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            if crate::ui_kit::table_text_edit(ui, &mut sm.theme, lbl.t("Thème...", "Theme...")).gained_focus() {
                                sel_sm = idx;
                            }
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            let cur_st = sm
                                .status_id
                                .as_deref()
                                .and_then(|id| statuses.iter().find(|s| s.meta.uuid == id))
                                .map(|s| s.meta.name.as_str())
                                .unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("sm_st_{idx}"))
                                .width((ui.available_width() - 8.0).max(80.0))
                                .selected_text(cur_st)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut sm.status_id, None, "-");
                                    for s in &statuses {
                                        ui.selectable_value(&mut sm.status_id, Some(s.meta.uuid.clone()), &s.meta.name);
                                    }
                                });
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            ui.add(egui::DragValue::new(&mut sm.severity_reduction).range(0..=100).suffix("%"));
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            ui.add(egui::DragValue::new(&mut sm.likelihood_reduction).range(0..=100).suffix("%"));
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            if crate::ui_kit::table_text_edit(ui, &mut sm.justification, lbl.t("Justification...", "Justification...")).gained_focus() {
                                sel_sm = idx;
                            }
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
            crate::ui_kit::RowAction::Select => sel_sm = idx,
            crate::ui_kit::RowAction::MoveUp if idx > 0 => {
                app.project.security_measures.swap(idx, idx - 1);
                sel_sm = idx - 1;
            }
            crate::ui_kit::RowAction::MoveDown if idx + 1 < app.project.security_measures.len() => {
                app.project.security_measures.swap(idx, idx + 1);
                sel_sm = idx + 1;
            }
            crate::ui_kit::RowAction::Duplicate => {
                let mut copy = app.project.security_measures[idx].clone();
                copy.meta.uuid = new_id();
                copy.meta.name = format!("{} (copie)", copy.meta.name);
                app.project.security_measures.insert(idx + 1, copy);
                sel_sm = idx + 1;
            }
            crate::ui_kit::RowAction::ToggleRetained => {
                app.project.security_measures[idx].meta.retained = !app.project.security_measures[idx].meta.retained;
            }
            crate::ui_kit::RowAction::Delete => {
                app.project.security_measures.remove(idx);
                if sel_sm >= app.project.security_measures.len() && sel_sm > 0 {
                    sel_sm -= 1;
                }
            }
            _ => {}
        }
    }
    save_temp_state(ui, "ws1_sm_sel", sel_sm);

    ui.add_space(10.0);
    section_header(ui, lbl.t("Synthèse des référentiels de sécurité", "Reference Standards Synthesis"));
    // Clean ARM 3.4 Reference Standards table: 1 editable row per SecurityMeasuresBase (no giant 500px concatenated cell!)
    if !app.project.security_measures_bases.is_empty() {
        let mut sel_base: usize = load_temp_state(ui, "ws1_std_sel");
        let mut base_op: Option<(usize, crate::ui_kit::RowAction)> = None;
        if crate::ui_kit::delete_key_pressed(ui) && sel_base < app.project.security_measures_bases.len() {
            base_op = Some((sel_base, crate::ui_kit::RowAction::Delete));
        }
        let measures_snapshot: Vec<(Option<Id>, Option<Id>, bool)> = app
            .project
            .security_measures
            .iter()
            .map(|m| (m.base_id.clone(), m.status_id.clone(), !m.justification.trim().is_empty()))
            .collect();

        crate::ui_kit::card(ui, |ui| {
            crate::ui_kit::data_table(ui, "sm_dedicated_synthesis_grid")
                .column(egui_extras::Column::exact(36.0).resizable(false))
                .column(egui_extras::Column::exact(40.0).resizable(false))
                .column(egui_extras::Column::initial(230.0).at_least(120.0).resizable(true))
                .column(egui_extras::Column::exact(70.0).resizable(true))
                .column(egui_extras::Column::initial(165.0).at_least(110.0).resizable(true))
                .column(egui_extras::Column::initial(220.0).at_least(120.0).resizable(true))
                .column(egui_extras::Column::remainder().at_least(180.0))
                .header(26.0, |mut header| {
                    crate::ui_kit::table_header_cell(&mut header, "#");
                    crate::ui_kit::table_header_cell(&mut header, "Ret.");
                    crate::ui_kit::table_header_cell(&mut header, lbl.t("Nom du référentiel", "Reference Standard"));
                    crate::ui_kit::table_header_cell(&mut header, lbl.t("Mesures", "Measures"));
                    crate::ui_kit::table_header_cell(&mut header, lbl.t("État d'application", "Application Status"));
                    crate::ui_kit::table_header_cell(&mut header, lbl.t("Écarts", "Gaps"));
                    crate::ui_kit::table_header_cell(&mut header, lbl.t("Justification", "Justification"));
                })
                .body(|mut body| {
                    for (idx, base) in app.project.security_measures_bases.iter_mut().enumerate() {
                        let selected = sel_base == idx;
                        let count = measures_snapshot
                            .iter()
                            .filter(|(bid, _, _)| bid.as_deref() == Some(base.meta.uuid.as_str()))
                            .count();
                        let gap_count = measures_snapshot
                            .iter()
                            .filter(|(bid, _, has_gap)| bid.as_deref() == Some(base.meta.uuid.as_str()) && *has_gap)
                            .count();
                        body.row(32.0, |mut row| {
                            let mut action = crate::ui_kit::RowAction::None;
                            crate::ui_kit::table_index_cell_ctx(&mut row, idx + 1, selected, &mut action);
                            crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                                ui.checkbox(&mut base.meta.retained, "");
                            });
                            crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                                ui.horizontal(|ui| {
                                    draw_icon(ui, ArmIcon::Shield, 14.0, crate::ui_kit::NAVY);
                                    if crate::ui_kit::table_text_edit(ui, &mut base.meta.name, "").gained_focus() {
                                        sel_base = idx;
                                    }
                                });
                            });
                            crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                                ui.label(format!("{count} ({gap_count} écarts)"));
                            });
                            crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                                let cur_st = base
                                    .status_id
                                    .as_deref()
                                    .and_then(|id| statuses.iter().find(|s| s.meta.uuid == id))
                                    .map(|s| s.meta.name.as_str())
                                    .unwrap_or("-");
                                egui::ComboBox::from_id_salt(format!("std_base_st_{idx}"))
                                    .width((ui.available_width() - 8.0).max(90.0))
                                    .selected_text(cur_st)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut base.status_id, None, "-");
                                        for s in &statuses {
                                            ui.selectable_value(&mut base.status_id, Some(s.meta.uuid.clone()), &s.meta.name);
                                        }
                                    });
                            });
                            crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                                crate::ui_kit::table_text_edit(ui, &mut base.meta.description, lbl.t("Écarts constatés...", "Observed gaps..."));
                            });
                            crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                                crate::ui_kit::table_text_edit(ui, &mut base.justification, lbl.t("Justification globale...", "Global justification..."));
                            });
                            if action != crate::ui_kit::RowAction::None {
                                base_op = Some((idx, action));
                            }
                        });
                    }
                });
        });

        if let Some((idx, op)) = base_op {
            match op {
                crate::ui_kit::RowAction::Select => sel_base = idx,
                crate::ui_kit::RowAction::MoveUp if idx > 0 => {
                    app.project.security_measures_bases.swap(idx, idx - 1);
                    sel_base = idx - 1;
                }
                crate::ui_kit::RowAction::MoveDown if idx + 1 < app.project.security_measures_bases.len() => {
                    app.project.security_measures_bases.swap(idx, idx + 1);
                    sel_base = idx + 1;
                }
                crate::ui_kit::RowAction::ToggleRetained => {
                    app.project.security_measures_bases[idx].meta.retained =
                        !app.project.security_measures_bases[idx].meta.retained;
                }
                crate::ui_kit::RowAction::Delete => {
                    app.project.security_measures_bases.remove(idx);
                    if sel_base >= app.project.security_measures_bases.len() && sel_base > 0 {
                        sel_base -= 1;
                    }
                }
                _ => {}
            }
        }
        save_temp_state(ui, "ws1_std_sel", sel_base);
        return;
    }

    if app.project.security_measures.is_empty() {
        ui.label(lbl.t("Aucune mesure de sécurité définie.", "No security measures defined."));
    } else {
        let mut grouped: std::collections::BTreeMap<String, Vec<&SecurityMeasure>> = std::collections::BTreeMap::new();
        for sm in &app.project.security_measures {
            let key = if sm.theme.trim().is_empty() {
                lbl.t("Sans thème", "No Theme").to_string()
            } else {
                sm.theme.trim().to_string()
            };
            grouped.entry(key).or_default().push(sm);
        }
        egui::Grid::new("sm_synthesis_grid").striped(true).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.strong(lbl.t("Référentiel / Thème", "Reference Standard / Theme"));
            ui.strong(lbl.t("Mesures", "Measures"));
            ui.strong(lbl.t("Statut", "Status"));
            ui.strong(lbl.t("Écarts", "Gaps"));
            ui.strong(lbl.t("Justification des écarts", "Gap Justification"));
            ui.end_row();

            for (theme, measures) in grouped {
                let mut status_counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
                let mut gap_count = 0usize;
                let mut justifications: Vec<String> = Vec::new();
                for m in &measures {
                    let st_name = m.status_id.as_deref()
                        .and_then(|id| statuses.iter().find(|s| s.meta.uuid == id))
                        .map(|s| s.meta.name.clone())
                        .unwrap_or_else(|| lbl.t("Non défini", "Unset").to_string());
                    *status_counts.entry(st_name).or_insert(0) += 1;
                    if !m.meta.retained || !m.justification.trim().is_empty() {
                        gap_count += 1;
                    }
                    if !m.justification.trim().is_empty() {
                        justifications.push(format!("{}: {}", m.meta.name, m.justification.trim()));
                    }
                }
                let status_summary = status_counts
                    .into_iter()
                    .map(|(k, v)| format!("{k} ({v})"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let justif_summary = if justifications.is_empty() {
                    "-".to_string()
                } else {
                    justifications.join(" | ")
                };
                ui.label(theme);
                ui.label(format!("{}", measures.len()));
                ui.label(status_summary);
                ui.label(format!("{gap_count}"));
                ui.label(justif_summary);
                ui.end_row();
            }
        });
    }
}

fn show_security_criteria_table(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    let sn_scale_id = app.project.scale(ScaleKind::SecurityNeed).map(|s| s.uuid.clone());
    let mut add = false;
    crate::ui_kit::section_bar(ui, lbl.t("Contenu de la base de critères de sécurité", "Security Criteria Base"), |ui| {
        if ui.button(lbl.t("+ Ajouter", "+ Add")).clicked() { add = true; }
    });
    if add {
        app.project.security_criteria.push(SecurityCriterion {
            meta: NamedItem::new(format!("Critère {}", app.project.security_criteria.len() + 1)),
            security_need_scale_id: sn_scale_id,
        });
    }
    let mut del = None;
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "sc_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(42.0).resizable(false))
            .column(egui_extras::Column::initial(280.0).at_least(140.0).resizable(true))
            .column(egui_extras::Column::initial(110.0).at_least(60.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(75.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Ret.");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Nom", "Name"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Abrév.", "Short"));
                crate::ui_kit::table_header_cell(&mut header, "");
            })
            .body(|mut body| {
                for (i, c) in app.project.security_criteria.iter_mut().enumerate() {
                    body.row(28.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, i + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.checkbox(&mut c.meta.retained, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut c.meta.name, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut c.meta.short_name, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            if crate::ui_kit::delete_button(ui).clicked() { del = Some(i); }
                        });
                    });
                }
            });
    });
    if let Some(i) = del { app.project.security_criteria.remove(i); }
}

fn show_natures_table(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    let mut add = false;
    crate::ui_kit::section_bar(ui, lbl.t("Contenu de la base de natures de valeur métier", "Business Asset Natures Base"), |ui| {
        if ui.button(lbl.t("+ Ajouter", "+ Add")).clicked() { add = true; }
    });
    if add {
        app.project.natures.push(SimpleCatalogItem {
            meta: NamedItem::new(format!("Nature {}", app.project.natures.len() + 1)),
            parent_id: None,
        });
    }
    let mut del = None;
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "nat_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(42.0).resizable(false))
            .column(egui_extras::Column::initial(240.0).at_least(120.0).resizable(true))
            .column(egui_extras::Column::initial(360.0).at_least(140.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(75.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Ret.");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Nom", "Name"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Description", "Description"));
                crate::ui_kit::table_header_cell(&mut header, "");
            })
            .body(|mut body| {
                for (i, n) in app.project.natures.iter_mut().enumerate() {
                    body.row(28.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, i + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.checkbox(&mut n.meta.retained, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut n.meta.name, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut n.meta.description, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            if crate::ui_kit::delete_button(ui).clicked() { del = Some(i); }
                        });
                    });
                }
            });
    });
    if let Some(i) = del { app.project.natures.remove(i); }
}

fn show_sat_table(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    let mut add = false;
    crate::ui_kit::section_bar(ui, lbl.t("Contenu de la base de catégories de bien support", "Supporting Asset Categories Base"), |ui| {
        if ui.button(lbl.t("+ Ajouter", "+ Add")).clicked() { add = true; }
    });
    if add {
        app.project.supporting_asset_types.push(SupportingAssetType {
            meta: NamedItem::new(format!("Catégorie {}", app.project.supporting_asset_types.len() + 1)),
            parent_type_id: None,
            children_type_ids: Vec::new(),
        });
    }
    let mut del = None;
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "sat_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(42.0).resizable(false))
            .column(egui_extras::Column::initial(280.0).at_least(140.0).resizable(true))
            .column(egui_extras::Column::initial(110.0).at_least(60.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(75.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Ret.");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Nom", "Name"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Abrév.", "Short"));
                crate::ui_kit::table_header_cell(&mut header, "");
            })
            .body(|mut body| {
                for (i, t) in app.project.supporting_asset_types.iter_mut().enumerate() {
                    body.row(28.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, i + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.checkbox(&mut t.meta.retained, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut t.meta.name, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut t.meta.short_name, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            if crate::ui_kit::delete_button(ui).clicked() { del = Some(i); }
                        });
                    });
                }
            });
    });
    if let Some(i) = del { app.project.supporting_asset_types.remove(i); }
}

fn show_depositaries_table(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    let mut add = false;
    crate::ui_kit::section_bar(ui, lbl.t("Contenu de la base de responsables (Depositaries)", "Depositaries Base"), |ui| {
        if ui.button(lbl.t("+ Ajouter", "+ Add")).clicked() { add = true; }
    });
    if add {
        app.project.depositaries.push(Depositary {
            meta: NamedItem::new(format!("Responsable {}", app.project.depositaries.len() + 1)),
            ..Default::default()
        });
    }
    let bas = app.project.business_assets.clone();
    let sas = app.project.supporting_assets.clone();
    let mut dep_filter: String = load_temp_state(ui, "ws1_dep_filter");
    let mut del = None;
    crate::ui_kit::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(lbl.t("Filtrer :", "Filter:"));
            ui.add(
                egui::TextEdit::singleline(&mut dep_filter)
                    .desired_width(220.0)
                    .hint_text(lbl.t("Nom ou description...", "Name or description...")),
            );
            if !dep_filter.is_empty() && ui.small_button("X").clicked() {
                dep_filter.clear();
            }
        });
        ui.add_space(4.0);
        let dep_q = dep_filter.trim().to_lowercase();
        let filtered_dep_indices: Vec<usize> = app.project.depositaries.iter().enumerate()
            .filter(|(_, d)| {
                dep_q.is_empty()
                    || d.meta.name.to_lowercase().contains(&dep_q)
                    || d.meta.description.to_lowercase().contains(&dep_q)
            })
            .map(|(i, _)| i)
            .collect();
        let dep_heights: Vec<f32> = filtered_dep_indices.iter().map(|&idx| {
            let d = &app.project.depositaries[idx];
            let ba_count = bas.iter().filter(|b| b.depositary_ids.contains(&d.meta.uuid) || d.business_asset_ids.contains(&b.meta.uuid)).count();
            let sa_count = sas.iter().filter(|s| s.depositary_ids.contains(&d.meta.uuid) || d.supporting_asset_ids.contains(&s.meta.uuid)).count();
            let lines = ba_count.max(sa_count).max(1);
            (lines as f32 * 20.0 + 10.0).max(30.0)
        }).collect();
        crate::ui_kit::data_table(ui, "dep_master_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(42.0).resizable(false))
            .column(egui_extras::Column::initial(200.0).at_least(120.0).resizable(true))
            .column(egui_extras::Column::initial(200.0).at_least(110.0).resizable(true))
            .column(egui_extras::Column::initial(230.0).at_least(110.0).resizable(true))
            .column(egui_extras::Column::initial(200.0).at_least(100.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(75.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Ret.");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Nom", "Name"));
                crate::ui_kit::table_header_cell(&mut header, lbl.business_assets());
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Biens supports", "Supporting Assets"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Description", "Description"));
                crate::ui_kit::table_header_cell(&mut header, "");
            })
            .body(|body| {
                body.heterogeneous_rows(dep_heights.into_iter(), |mut row| {
                    let i = filtered_dep_indices[row.index()];
                    let d = &mut app.project.depositaries[i];
                    crate::ui_kit::table_index_cell(&mut row, i + 1, false);
                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                        ui.checkbox(&mut d.meta.retained, "");
                    });
                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                        draw_icon(ui, ArmIcon::Person, 14.0, crate::ui_kit::NAVY);
                        crate::ui_kit::table_text_edit(ui, &mut d.meta.name, "");
                    });
                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                        ui.vertical(|ui| {
                            let linked_ba: Vec<_> = bas.iter().filter(|b| b.depositary_ids.contains(&d.meta.uuid) || d.business_asset_ids.contains(&b.meta.uuid)).collect();
                            if linked_ba.is_empty() { ui.label("-"); } else {
                                for b in linked_ba {
                                    let txt = if b.meta.short_name.is_empty() { b.meta.name.clone() } else { format!("{} - {}", b.meta.short_name, b.meta.name) };
                                    ui.horizontal(|ui| {
                                        draw_icon(ui, ArmIcon::Asset, 12.0, crate::ui_kit::WS_COLORS[0]);
                                        ui.label(txt);
                                    });
                                }
                            }
                        });
                    });
                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                        ui.vertical(|ui| {
                            let linked_sa: Vec<_> = sas.iter().filter(|s| s.depositary_ids.contains(&d.meta.uuid) || d.supporting_asset_ids.contains(&s.meta.uuid)).collect();
                            if linked_sa.is_empty() { ui.label("-"); } else {
                                for s in linked_sa {
                                    let txt = if s.meta.short_name.is_empty() { s.meta.name.clone() } else { format!("{} - {}", s.meta.short_name, s.meta.name) };
                                    ui.horizontal(|ui| {
                                        draw_icon(ui, ArmIcon::Server, 12.0, crate::ui_kit::TEXT_MUTED);
                                        ui.label(txt);
                                    });
                                }
                            }
                        });
                    });
                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                        crate::ui_kit::table_text_edit(ui, &mut d.meta.description, "");
                    });
                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                        if crate::ui_kit::delete_button(ui).clicked() { del = Some(i); }
                    });
                });
            });
    });
    save_temp_state(ui, "ws1_dep_filter", dep_filter);
    if let Some(i) = del { app.project.depositaries.remove(i); }
}

fn show_impacts_table(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    let mut add = false;
    crate::ui_kit::section_bar(ui, lbl.t("Contenu de la base d'impacts", "Impacts Base"), |ui| {
        if ui.button(lbl.t("+ Ajouter", "+ Add")).clicked() { add = true; }
    });
    if add {
        app.project.impacts.push(Impact {
            meta: NamedItem::new(format!("Impact {}", app.project.impacts.len() + 1)),
            ..Default::default()
        });
    }
    let imp_levels = app.project.scale(ScaleKind::ImpactLevel).map(|s| s.items.clone()).unwrap_or_default();
    let mut del = None;
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "imp_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(42.0).resizable(false))
            .column(egui_extras::Column::initial(340.0).at_least(150.0).resizable(true))
            .column(egui_extras::Column::initial(170.0).at_least(100.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(75.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Ret.");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Nom", "Name"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Niveau", "Level"));
                crate::ui_kit::table_header_cell(&mut header, "");
            })
            .body(|mut body| {
                for (idx, imp) in app.project.impacts.iter_mut().enumerate() {
                    body.row(28.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, idx + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.checkbox(&mut imp.meta.retained, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut imp.meta.name, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            let cur = imp.impact_level_id.as_deref()
                                .and_then(|id| imp_levels.iter().find(|x| x.meta.uuid == id))
                                .map(|x| x.meta.name.as_str()).unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("imp_lvl_{idx}"))
                                .width((ui.available_width() - 8.0).max(80.0))
                                .selected_text(cur)
                                .show_ui(ui, |ui| {
                                    for l in &imp_levels {
                                        ui.selectable_value(&mut imp.impact_level_id, Some(l.meta.uuid.clone()), &l.meta.name);
                                    }
                                });
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            if crate::ui_kit::delete_button(ui).clicked() { del = Some(idx); }
                        });
                    });
                }
            });
    });
    if let Some(i) = del { app.project.impacts.remove(i); }
}

fn show_standards_synthesis(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    crate::ui_kit::section_bar(
        ui,
        lbl.t(
            "Évaluation de l'état d'application des référentiels de sécurité",
            "Reference Standards Application Synthesis",
        ),
        |_ui| {},
    );
    let statuses = app
        .project
        .scale(ScaleKind::Status)
        .map(|s| s.items.clone())
        .unwrap_or_default();

    // Clean ARM 3.4 Reference Standards table: 1 editable row per SecurityMeasuresBase (no giant 500px concatenated cell!)
    if !app.project.security_measures_bases.is_empty() {
        let mut sel_base: usize = load_temp_state(ui, "ws1_std_sel");
        let mut base_op: Option<(usize, crate::ui_kit::RowAction)> = None;
        if crate::ui_kit::delete_key_pressed(ui) && sel_base < app.project.security_measures_bases.len() {
            base_op = Some((sel_base, crate::ui_kit::RowAction::Delete));
        }
        let measures_snapshot: Vec<(Option<Id>, Option<Id>, bool)> = app
            .project
            .security_measures
            .iter()
            .map(|m| (m.base_id.clone(), m.status_id.clone(), !m.justification.trim().is_empty()))
            .collect();

        crate::ui_kit::card(ui, |ui| {
            crate::ui_kit::data_table(ui, "sm_dedicated_synthesis_grid")
                .column(egui_extras::Column::exact(36.0).resizable(false))
                .column(egui_extras::Column::exact(40.0).resizable(false))
                .column(egui_extras::Column::initial(230.0).at_least(120.0).resizable(true))
                .column(egui_extras::Column::exact(70.0).resizable(true))
                .column(egui_extras::Column::initial(165.0).at_least(110.0).resizable(true))
                .column(egui_extras::Column::initial(220.0).at_least(120.0).resizable(true))
                .column(egui_extras::Column::remainder().at_least(180.0))
                .header(26.0, |mut header| {
                    crate::ui_kit::table_header_cell(&mut header, "#");
                    crate::ui_kit::table_header_cell(&mut header, "Ret.");
                    crate::ui_kit::table_header_cell(&mut header, lbl.t("Nom du référentiel", "Reference Standard"));
                    crate::ui_kit::table_header_cell(&mut header, lbl.t("Mesures", "Measures"));
                    crate::ui_kit::table_header_cell(&mut header, lbl.t("État d'application", "Application Status"));
                    crate::ui_kit::table_header_cell(&mut header, lbl.t("Écarts", "Gaps"));
                    crate::ui_kit::table_header_cell(&mut header, lbl.t("Justification", "Justification"));
                })
                .body(|mut body| {
                    for (idx, base) in app.project.security_measures_bases.iter_mut().enumerate() {
                        let selected = sel_base == idx;
                        let count = measures_snapshot
                            .iter()
                            .filter(|(bid, _, _)| bid.as_deref() == Some(base.meta.uuid.as_str()))
                            .count();
                        let gap_count = measures_snapshot
                            .iter()
                            .filter(|(bid, _, has_gap)| bid.as_deref() == Some(base.meta.uuid.as_str()) && *has_gap)
                            .count();
                        body.row(32.0, |mut row| {
                            let mut action = crate::ui_kit::RowAction::None;
                            crate::ui_kit::table_index_cell_ctx(&mut row, idx + 1, selected, &mut action);
                            crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                                ui.checkbox(&mut base.meta.retained, "");
                            });
                            crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                                ui.horizontal(|ui| {
                                    draw_icon(ui, ArmIcon::Shield, 14.0, crate::ui_kit::NAVY);
                                    if crate::ui_kit::table_text_edit(ui, &mut base.meta.name, "").gained_focus() {
                                        sel_base = idx;
                                    }
                                });
                            });
                            crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                                ui.label(format!("{count} ({gap_count} écarts)"));
                            });
                            crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                                let cur_st = base
                                    .status_id
                                    .as_deref()
                                    .and_then(|id| statuses.iter().find(|s| s.meta.uuid == id))
                                    .map(|s| s.meta.name.as_str())
                                    .unwrap_or("-");
                                egui::ComboBox::from_id_salt(format!("std_base_st_{idx}"))
                                    .width((ui.available_width() - 8.0).max(90.0))
                                    .selected_text(cur_st)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut base.status_id, None, "-");
                                        for s in &statuses {
                                            ui.selectable_value(&mut base.status_id, Some(s.meta.uuid.clone()), &s.meta.name);
                                        }
                                    });
                            });
                            crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                                crate::ui_kit::table_text_edit(ui, &mut base.meta.description, lbl.t("Écarts constatés...", "Observed gaps..."));
                            });
                            crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                                crate::ui_kit::table_text_edit(ui, &mut base.justification, lbl.t("Justification globale...", "Global justification..."));
                            });
                            if action != crate::ui_kit::RowAction::None {
                                base_op = Some((idx, action));
                            }
                        });
                    }
                });
        });

        if let Some((idx, op)) = base_op {
            match op {
                crate::ui_kit::RowAction::Select => sel_base = idx,
                crate::ui_kit::RowAction::MoveUp if idx > 0 => {
                    app.project.security_measures_bases.swap(idx, idx - 1);
                    sel_base = idx - 1;
                }
                crate::ui_kit::RowAction::MoveDown if idx + 1 < app.project.security_measures_bases.len() => {
                    app.project.security_measures_bases.swap(idx, idx + 1);
                    sel_base = idx + 1;
                }
                crate::ui_kit::RowAction::ToggleRetained => {
                    app.project.security_measures_bases[idx].meta.retained =
                        !app.project.security_measures_bases[idx].meta.retained;
                }
                crate::ui_kit::RowAction::Delete => {
                    app.project.security_measures_bases.remove(idx);
                    if sel_base >= app.project.security_measures_bases.len() && sel_base > 0 {
                        sel_base -= 1;
                    }
                }
                _ => {}
            }
        }
        save_temp_state(ui, "ws1_std_sel", sel_base);
        return;
    }

    if app.project.security_measures.is_empty() {
        crate::ui_kit::card(ui, |ui| {
            ui.label(lbl.t(
                "Aucune mesure de sécurité définie. Ajoutez des mesures ou importez un référentiel depuis les Bibliothèques (.armlibraries).",
                "No security measures defined yet.",
            ));
        });
        return;
    }

    let mut grouped: BTreeMap<String, Vec<&SecurityMeasure>> = BTreeMap::new();
    for sm in &app.project.security_measures {
        let key = if sm.theme.trim().is_empty() {
            lbl.t("Sans thème", "No Theme").to_string()
        } else {
            sm.theme.trim().to_string()
        };
        grouped.entry(key).or_default().push(sm);
    }

    let mut rows: Vec<(String, usize, String, usize, String)> = Vec::new();
    let mut heights: Vec<f32> = Vec::new();
    for (theme, measures) in grouped {
        let mut status_counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut gap_count = 0usize;
        let mut justifications: Vec<String> = Vec::new();
        for m in &measures {
            let st_name = m
                .status_id
                .as_deref()
                .and_then(|id| statuses.iter().find(|s| s.meta.uuid == id))
                .map(|s| s.meta.name.clone())
                .unwrap_or_else(|| lbl.t("Non défini", "Unset").to_string());
            *status_counts.entry(st_name).or_insert(0) += 1;
            if !m.meta.retained || !m.justification.trim().is_empty() {
                gap_count += 1;
            }
            if !m.justification.trim().is_empty() {
                justifications.push(format!("{}: {}", m.meta.name, m.justification.trim()));
            }
        }
        let status_summary = status_counts
            .into_iter()
            .map(|(k, v)| format!("{k} ({v})"))
            .collect::<Vec<_>>()
            .join(", ");
        let justif_summary = if justifications.is_empty() {
            "-".to_string()
        } else {
            justifications.join(" | ")
        };
        let approx_lines = (justif_summary.len() / 55 + 1).max(status_summary.len() / 32 + 1);
        heights.push((approx_lines as f32 * 18.0 + 14.0).max(32.0));
        rows.push((theme, measures.len(), status_summary, gap_count, justif_summary));
    }

    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "sm_dedicated_synthesis_grid")
            .column(egui_extras::Column::initial(200.0).at_least(110.0).resizable(true))
            .column(egui_extras::Column::exact(75.0).resizable(true))
            .column(egui_extras::Column::initial(210.0).at_least(110.0).resizable(true))
            .column(egui_extras::Column::exact(65.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(180.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Nom du référentiel / Thème", "Reference Standard / Theme"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Mesures", "Measures"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("État d'application", "Application Status"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Écarts", "Gaps"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Justification des écarts", "Gap Justification"));
            })
            .body(|body| {
                body.heterogeneous_rows(heights.into_iter(), |mut row| {
                    let (theme, count, status_summary, gap_count, justif_summary) = &rows[row.index()];
                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                        draw_icon(ui, ArmIcon::Shield, 14.0, crate::ui_kit::NAVY);
                        ui.strong(theme);
                    });
                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                        ui.label(format!("{count}"));
                    });
                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                        ui.add(egui::Label::new(status_summary).wrap());
                    });
                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                        ui.label(format!("{gap_count}"));
                    });
                    crate::ui_kit::table_cell(&mut row, false, |ui| {
                        ui.add(egui::Label::new(justif_summary).wrap());
                    });
                });
            });
    });
}
