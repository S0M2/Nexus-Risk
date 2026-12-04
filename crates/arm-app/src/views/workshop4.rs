use crate::app::ArmApp;
use crate::i18n::Labels;
use arm_model::*;
use eframe::egui;

pub fn show(app: &mut ArmApp, ui: &mut egui::Ui) {
    let lbl = Labels::new(app.project.language, app.project.project_type);
    let sub = match app.ws4_subtab {
        0 => lbl.t("Scénarios opérationnels", "Operational Scenarios"),
        1 => lbl.t("Matrice des risques (G x V)", "Risk Matrix (S x L)"),
        2 => lbl.t("Actions élémentaires", "Elementary Actions"),
        _ => lbl.t("Vulnérabilités (CVE)", "Vulnerabilities"),
    };
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(lbl.t("Atelier 4", "Workshop 4")).strong().color(crate::ui_kit::WS_COLORS[3]));
        ui.label(egui::RichText::new("›").color(crate::ui_kit::TEXT_MUTED));
        ui.label(egui::RichText::new(sub).strong());
    });
    ui.add_space(4.0);

    match app.ws4_subtab {
        0 => show_operational(app, ui, &lbl),
        1 => show_risk_matrix(app, ui, &lbl),
        2 => show_elementary_actions(app, ui, &lbl),
        _ => show_vulnerabilities(app, ui, &lbl),
    }
}

fn os_node_kind_label(kind: OSNodeKind, lbl: &Labels) -> &'static str {
    match kind {
        OSNodeKind::ElementaryAction => lbl.t("Action élémentaire", "Elementary Action"),
        OSNodeKind::SupportingAsset => lbl.t("Bien support", "Supporting Asset"),
        OSNodeKind::Stakeholder => lbl.t("Partie prenante", "Stakeholder"),
        OSNodeKind::AndGroup => lbl.t("Porte ET", "AND Gate"),
        OSNodeKind::OrGroup => lbl.t("Porte OU", "OR Gate"),
    }
}

#[derive(Clone, Copy)]
struct Ws4CanvasView {
    zoom: f32,
    pan: egui::Vec2,
}

impl Default for Ws4CanvasView {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: egui::Vec2::ZERO,
        }
    }
}

fn ws4_world_to_screen(origin: egui::Pos2, view: Ws4CanvasView, p: egui::Pos2) -> egui::Pos2 {
    origin + view.pan + p.to_vec2() * view.zoom
}

fn ws4_screen_to_world(origin: egui::Pos2, view: Ws4CanvasView, p: egui::Pos2) -> egui::Pos2 {
    ((p - origin - view.pan) / view.zoom).to_pos2()
}

fn parse_hex_color(s: &str) -> Option<egui::Color32> {
    let hex = s.trim().strip_prefix('#').unwrap_or(s.trim());
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(egui::Color32::from_rgb(r, g, b))
}

fn os_path_color(paths: &[OSPath], path_id: Option<&str>) -> egui::Color32 {
    let Some(pid) = path_id else {
        return egui::Color32::LIGHT_BLUE;
    };
    if let Some((idx, path)) = paths.iter().enumerate().find(|(_, p)| p.meta.uuid == pid) {
        if let Some(ref c) = path.color {
            if let Some(parsed) = parse_hex_color(c) {
                return parsed;
            }
        }
        let palette = [
            egui::Color32::from_rgb(255, 195, 70),
            egui::Color32::from_rgb(80, 220, 175),
            egui::Color32::from_rgb(255, 110, 140),
            egui::Color32::from_rgb(175, 130, 255),
            egui::Color32::from_rgb(255, 145, 75),
            egui::Color32::from_rgb(130, 225, 90),
        ];
        return palette[idx % palette.len()];
    }
    egui::Color32::from_rgb(255, 200, 80)
}

fn draw_ws4_orthogonal_arrow(
    painter: &egui::Painter,
    src_rect: egui::Rect,
    dst_rect: egui::Rect,
    color: egui::Color32,
    zoom: f32,
) {
    let sc = src_rect.center();
    let dc = dst_rect.center();
    let dx = dc.x - sc.x;
    let dy = dc.y - sc.y;

    let (pts, end_dir) = if dx.abs() >= dy.abs() {
        let sx = if dx >= 0.0 { src_rect.max.x } else { src_rect.min.x };
        let ex = if dx >= 0.0 { dst_rect.min.x } else { dst_rect.max.x };
        let mid_x = (sx + ex) * 0.5;
        let p0 = egui::pos2(sx, sc.y);
        let p1 = egui::pos2(mid_x, sc.y);
        let p2 = egui::pos2(mid_x, dc.y);
        let p3 = egui::pos2(ex, dc.y);
        let dir = egui::vec2(if dx >= 0.0 { 1.0 } else { -1.0 }, 0.0);
        ([p0, p1, p2, p3], dir)
    } else {
        let sy = if dy >= 0.0 { src_rect.max.y } else { src_rect.min.y };
        let ey = if dy >= 0.0 { dst_rect.min.y } else { dst_rect.max.y };
        let mid_y = (sy + ey) * 0.5;
        let p0 = egui::pos2(sc.x, sy);
        let p1 = egui::pos2(sc.x, mid_y);
        let p2 = egui::pos2(dc.x, mid_y);
        let p3 = egui::pos2(dc.x, ey);
        let dir = egui::vec2(0.0, if dy >= 0.0 { 1.0 } else { -1.0 });
        ([p0, p1, p2, p3], dir)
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
}

fn draw_os_node(
    painter: &egui::Painter,
    nrect: egui::Rect,
    node: &OSNode,
    border: egui::Stroke,
    zoom: f32,
    lbl: &Labels,
) {
    let mut text_offset_x = 0.0;
    match node.kind {
        OSNodeKind::ElementaryAction => {
            // Teal rounded card with action chevron
            let fill = egui::Color32::from_rgb(38, 112, 134);
            painter.rect_filled(nrect, 6.0 * zoom, fill);
            painter.rect_stroke(nrect, 6.0 * zoom, border, egui::StrokeKind::Inside);

            let cx = nrect.min.x + 11.0 * zoom;
            let cy = nrect.center().y;
            let chev = vec![
                egui::pos2(cx - 3.0 * zoom, cy - 5.0 * zoom),
                egui::pos2(cx + 4.0 * zoom, cy),
                egui::pos2(cx - 3.0 * zoom, cy + 5.0 * zoom),
            ];
            painter.add(egui::Shape::convex_polygon(
                chev,
                egui::Color32::from_rgb(180, 240, 255),
                egui::Stroke::NONE,
            ));
            text_offset_x = 6.0 * zoom;
        }
        OSNodeKind::SupportingAsset => {
            // Crisp green rectangle with left accent bar
            let fill = egui::Color32::from_rgb(40, 122, 80);
            painter.rect_filled(nrect, 3.0 * zoom, fill);
            painter.rect_stroke(nrect, 3.0 * zoom, border, egui::StrokeKind::Inside);
            let bar = egui::Rect::from_min_size(nrect.min, egui::vec2(5.0 * zoom, nrect.height()));
            painter.rect_filled(bar, 1.5 * zoom, egui::Color32::from_rgb(130, 235, 165));
        }
        OSNodeKind::Stakeholder => {
            // Rounded blue card with person icon
            let fill = egui::Color32::from_rgb(45, 92, 152);
            painter.rect_filled(nrect, 8.0 * zoom, fill);
            painter.rect_stroke(nrect, 8.0 * zoom, border, egui::StrokeKind::Inside);

            let ix = nrect.min.x + 13.0 * zoom;
            let iy = nrect.center().y;
            painter.circle_filled(
                egui::pos2(ix, iy - 4.5 * zoom),
                3.5 * zoom,
                egui::Color32::from_rgb(220, 235, 255),
            );
            painter.rect_filled(
                egui::Rect::from_center_size(
                    egui::pos2(ix, iy + 4.5 * zoom),
                    egui::vec2(9.0 * zoom, 5.5 * zoom),
                ),
                2.5 * zoom,
                egui::Color32::from_rgb(220, 235, 255),
            );
            text_offset_x = 7.0 * zoom;
        }
        OSNodeKind::AndGroup => {
            // ET gate badge (indigo shield/pill)
            let fill = egui::Color32::from_rgb(92, 68, 148);
            let r = nrect.height() * 0.45;
            painter.rect_filled(nrect, r, fill);
            painter.rect_stroke(nrect, r, border, egui::StrokeKind::Inside);

            let badge = egui::Rect::from_center_size(
                egui::pos2(nrect.min.x + 17.0 * zoom, nrect.center().y),
                egui::vec2(22.0 * zoom, 18.0 * zoom),
            );
            painter.rect_filled(badge, 4.0 * zoom, egui::Color32::from_rgb(145, 115, 225));
            painter.text(
                badge.center(),
                egui::Align2::CENTER_CENTER,
                lbl.t("ET", "AND"),
                egui::FontId::proportional((9.5 * zoom).clamp(7.0, 16.0)),
                egui::Color32::WHITE,
            );
            text_offset_x = 12.0 * zoom;
        }
        OSNodeKind::OrGroup => {
            // OU gate badge (plum diamond-pill)
            let fill = egui::Color32::from_rgb(138, 68, 112);
            let r = nrect.height() * 0.45;
            painter.rect_filled(nrect, r, fill);
            painter.rect_stroke(nrect, r, border, egui::StrokeKind::Inside);

            let badge = egui::Rect::from_center_size(
                egui::pos2(nrect.min.x + 17.0 * zoom, nrect.center().y),
                egui::vec2(22.0 * zoom, 18.0 * zoom),
            );
            painter.rect_filled(badge, 9.0 * zoom, egui::Color32::from_rgb(215, 110, 175));
            painter.text(
                badge.center(),
                egui::Align2::CENTER_CENTER,
                lbl.t("OU", "OR"),
                egui::FontId::proportional((9.5 * zoom).clamp(7.0, 16.0)),
                egui::Color32::WHITE,
            );
            text_offset_x = 12.0 * zoom;
        }
    }

    let mut caption = node.label.clone();
    if node.detectable {
        caption.push_str(" [D]");
    }
    if !node.security_measures_to_apply.is_empty() {
        caption.push_str(&format!(" [M:{}]", node.security_measures_to_apply.len()));
    }
    let font_sz = (11.0 * zoom).clamp(7.5, 20.0);
    painter.text(
        nrect.center() + egui::vec2(text_offset_x, 0.0),
        egui::Align2::CENTER_CENTER,
        caption,
        egui::FontId::proportional(font_sz),
        egui::Color32::WHITE,
    );
}

fn show_operational(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    if app.project.strategic_scenarios.is_empty() {
        ui.label(lbl.t(
            "Créez d'abord un scénario stratégique et un scénario de risque en Atelier 3.",
            "Create a Strategic Scenario & Risk Scenario in Workshop 3 first.",
        ));
        return;
    }
    let s_idx = app
        .selected_strategic_idx
        .min(app.project.strategic_scenarios.len() - 1);
    let sev_items = app
        .project
        .scale(ScaleKind::Severity)
        .map(|s| s.items.clone())
        .unwrap_or_default();
    let lik_items = app
        .project
        .scale(ScaleKind::Likelihood)
        .map(|s| s.items.clone())
        .unwrap_or_default();
    let rl_items = app
        .project
        .scale(ScaleKind::RiskLevel)
        .map(|s| s.items.clone())
        .unwrap_or_default();
    let sp_items = app
        .project
        .scale(ScaleKind::SuccessProbability)
        .map(|s| s.items.clone())
        .unwrap_or_default();
    let td_items = app
        .project
        .scale(ScaleKind::TechnicalDifficulty)
        .map(|s| s.items.clone())
        .unwrap_or_default();

    let eas = app.project.elementary_actions.clone();
    let sas = app.project.supporting_assets.clone();
    let sts = app.project.stakeholders.clone();
    let sms = app.project.security_measures.clone();
    let phases = app.project.cyber_kill_chain_phases.clone();
    let is_advanced = app.project.likelihood_calculation_method == CalculationMethod::Advanced;
    let adv_matrix = app.project.advanced_likelihood_matrix.clone();

    let rs_count = app.project.strategic_scenarios[s_idx].risk_scenarios.len();
    if rs_count == 0 {
        if ui
            .button(lbl.t("+ Ajouter un scénario de risque", "+ Add Risk Scenario"))
            .clicked()
        {
            app.project.strategic_scenarios[s_idx]
                .risk_scenarios
                .push(RiskScenario {
                    meta: NamedItem::new("RS 1"),
                    ..Default::default()
                });
        }
        return;
    }

    ui.horizontal_wrapped(|ui| {
        for r_i in 0..rs_count {
            let name = app.project.strategic_scenarios[s_idx].risk_scenarios[r_i]
                .meta
                .name
                .clone();
            ui.selectable_value(&mut app.selected_risk_idx, r_i, name);
        }
        if ui.button("+ RS").clicked() {
            let n = rs_count + 1;
            app.project.strategic_scenarios[s_idx]
                .risk_scenarios
                .push(RiskScenario {
                    meta: NamedItem::new(format!("RS {n}")),
                    ..Default::default()
                });
            app.selected_risk_idx = n - 1;
        }
    });
    let r_idx = app
        .selected_risk_idx
        .min(app.project.strategic_scenarios[s_idx].risk_scenarios.len() - 1);

    // Recompute likelihood & risk level
    let os_clone = app.project.strategic_scenarios[s_idx].risk_scenarios[r_idx]
        .operational_scenario
        .clone();
    if let Some(prop_lik) =
        arm_calc::compute_operational_scenario_likelihood(&app.project, &os_clone)
    {
        app.project.strategic_scenarios[s_idx].risk_scenarios[r_idx]
            .operational_scenario
            .proposed_likelihood_id = Some(prop_lik);
    }
    let rs_ro = &app.project.strategic_scenarios[s_idx].risk_scenarios[r_idx];
    let eff_sev = rs_ro
        .retained_severity_id
        .clone()
        .or_else(|| rs_ro.proposed_severity_id.clone());
    let eff_lik = rs_ro
        .operational_scenario
        .retained_likelihood_id
        .clone()
        .or_else(|| rs_ro.operational_scenario.proposed_likelihood_id.clone());
    if let Some(rl_id) =
        arm_calc::compute_risk_level(&app.project, eff_sev.as_deref(), eff_lik.as_deref())
    {
        app.project.strategic_scenarios[s_idx].risk_scenarios[r_idx].retained_risk_level_id =
            Some(rl_id);
    }

    let phases_snapshot: Vec<(Option<String>, String)> = if app.project.cyber_kill_chain_phases.is_empty() {
        ["Connaître", "Rentrer", "Trouver", "Exploiter"]
            .iter()
            .map(|n| (None, (*n).to_string()))
            .collect()
    } else {
        app.project
            .cyber_kill_chain_phases
            .iter()
            .map(|p| (Some(p.meta.uuid.clone()), p.meta.name.clone()))
            .collect()
    };
    let rs = &mut app.project.strategic_scenarios[s_idx].risk_scenarios[r_idx];
    ui.horizontal_wrapped(|ui| {
        ui.text_edit_singleline(&mut rs.meta.name);
        let cur_sev = rs
            .retained_severity_id
            .as_deref()
            .and_then(|id| sev_items.iter().find(|s| s.meta.uuid == id))
            .map(|s| s.meta.name.as_str())
            .unwrap_or("-");
        egui::ComboBox::from_id_salt("rs_sev")
            .selected_text(format!("{}: {cur_sev}", lbl.t("Gravité", "Severity")))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut rs.retained_severity_id, None, "-");
                for s in &sev_items {
                    ui.selectable_value(
                        &mut rs.retained_severity_id,
                        Some(s.meta.uuid.clone()),
                        &s.meta.name,
                    );
                }
            });

        let prop_lik_name = rs
            .operational_scenario
            .proposed_likelihood_id
            .as_deref()
            .and_then(|id| lik_items.iter().find(|l| l.meta.uuid == id))
            .map(|l| l.meta.name.as_str())
            .unwrap_or("-");
        let cur_lik = rs
            .operational_scenario
            .retained_likelihood_id
            .as_deref()
            .and_then(|id| lik_items.iter().find(|l| l.meta.uuid == id))
            .map(|l| l.meta.name.as_str())
            .unwrap_or("-");
        egui::ComboBox::from_id_salt("rs_lik")
            .selected_text(format!(
                "{}: {cur_lik} ({}: {prop_lik_name})",
                lbl.t("Vraisemblance", "Likelihood"),
                lbl.t("Prop.", "Prop.")
            ))
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut rs.operational_scenario.retained_likelihood_id,
                    None,
                    "-",
                );
                for l in &lik_items {
                    ui.selectable_value(
                        &mut rs.operational_scenario.retained_likelihood_id,
                        Some(l.meta.uuid.clone()),
                        &l.meta.name,
                    );
                }
            });

        let cur_rl = rs
            .retained_risk_level_id
            .as_deref()
            .and_then(|id| rl_items.iter().find(|r| r.meta.uuid == id))
            .map(|r| r.meta.name.as_str())
            .unwrap_or("-");
        ui.label(
            egui::RichText::new(format!("{}: {cur_rl}", lbl.t("Risque", "Risk"))).strong(),
        );
    });

    // Active path selector for new links
    let active_path_key = egui::Id::new("ws4_active_path_id");
    let mut active_path_id = ui
        .ctx()
        .data_mut(|d| d.get_temp::<Option<String>>(active_path_key))
        .unwrap_or(None);
    if let Some(ref pid) = active_path_id {
        if !rs.operational_scenario.paths.iter().any(|p| &p.meta.uuid == pid) {
            active_path_id = None;
        }
    }

    ui.horizontal_wrapped(|ui| {
        if ui
            .button(lbl.t("+ Action élémentaire", "+ Elementary Action"))
            .clicked()
        {
            let x = 30.0 + ((rs.operational_scenario.nodes.len() % 4) as f32) * 150.0;
            let y = 45.0 + ((rs.operational_scenario.nodes.len() / 4) as f32) * 65.0;
            rs.operational_scenario.nodes.push(OSNode {
                uuid: new_id(),
                kind: OSNodeKind::ElementaryAction,
                label: format!("Action {}", rs.operational_scenario.nodes.len() + 1),
                x: x.min(600.0),
                y: y.min(190.0),
                ..Default::default()
            });
        }
        if ui
            .button(lbl.t("+ Bien support", "+ Supporting Asset"))
            .clicked()
        {
            let x = 40.0 + ((rs.operational_scenario.nodes.len() % 4) as f32) * 150.0;
            let y = 55.0 + ((rs.operational_scenario.nodes.len() / 4) as f32) * 65.0;
            rs.operational_scenario.nodes.push(OSNode {
                uuid: new_id(),
                kind: OSNodeKind::SupportingAsset,
                label: lbl.t("Bien support", "Supporting Asset").to_string(),
                x: x.min(600.0),
                y: y.min(190.0),
                ..Default::default()
            });
        }
        if ui
            .button(lbl.t("+ Partie prenante", "+ Stakeholder"))
            .clicked()
        {
            let x = 40.0 + ((rs.operational_scenario.nodes.len() % 4) as f32) * 150.0;
            let y = 55.0 + ((rs.operational_scenario.nodes.len() / 4) as f32) * 65.0;
            rs.operational_scenario.nodes.push(OSNode {
                uuid: new_id(),
                kind: OSNodeKind::Stakeholder,
                label: lbl.t("Partie prenante", "Stakeholder").to_string(),
                x: x.min(600.0),
                y: y.min(190.0),
                ..Default::default()
            });
        }
        if ui.button(lbl.t("+ Porte ET", "+ AND Gate")).clicked() {
            let x = 100.0 + ((rs.operational_scenario.nodes.len() % 4) as f32) * 120.0;
            rs.operational_scenario.nodes.push(OSNode {
                uuid: new_id(),
                kind: OSNodeKind::AndGroup,
                label: lbl.t("ET", "AND").to_string(),
                x: x.min(600.0),
                y: 160.0,
                ..Default::default()
            });
        }
        if ui.button(lbl.t("+ Porte OU", "+ OR Gate")).clicked() {
            let x = 100.0 + ((rs.operational_scenario.nodes.len() % 4) as f32) * 120.0;
            rs.operational_scenario.nodes.push(OSNode {
                uuid: new_id(),
                kind: OSNodeKind::OrGroup,
                label: lbl.t("OU", "OR").to_string(),
                x: x.min(600.0),
                y: 160.0,
                ..Default::default()
            });
        }
        if ui.button(lbl.t("+ Squelette Kill Chain", "+ Kill Chain Skeleton")).clicked() {
            let path_id = new_id();
            rs.operational_scenario.paths.push(OSPath {
                meta: NamedItem::new(format!("Chemin {}", rs.operational_scenario.paths.len() + 1)),
                ..Default::default()
            });
            if let Some(p) = rs.operational_scenario.paths.last_mut() {
                p.meta.uuid = path_id.clone();
            }
            let lane_w = 640.0 / (phases_snapshot.len().max(1) as f32);
            let mut prev_id: Option<String> = None;
            for (i, (ph_id, ph_name)) in phases_snapshot.iter().enumerate() {
                let nid = new_id();
                rs.operational_scenario.nodes.push(OSNode {
                    uuid: nid.clone(),
                    kind: OSNodeKind::ElementaryAction,
                    phase_id: ph_id.clone(),
                    label: format!("{} - Action", ph_name),
                    x: 15.0 + (i as f32) * lane_w,
                    y: 95.0,
                    ..Default::default()
                });
                if let Some(pid) = prev_id {
                    rs.operational_scenario.links.push(OSLink {
                        uuid: new_id(),
                        path_id: Some(path_id.clone()),
                        source_node_id: pid,
                        target_node_id: nid.clone(),
                    });
                }
                prev_id = Some(nid);
            }
            active_path_id = Some(path_id);
        }
        if ui.button(lbl.t("Aligner", "Auto-Layout")).clicked() {
            let lane_w = 640.0 / (phases_snapshot.len().max(1) as f32);
            let mut lane_counts: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
            for (idx, n) in rs.operational_scenario.nodes.iter_mut().enumerate() {
                let col_idx = phases_snapshot
                    .iter()
                    .position(|(pid, _)| pid == &n.phase_id)
                    .unwrap_or(idx % phases_snapshot.len().max(1));
                let row_in_col = *lane_counts.entry(col_idx).and_modify(|c| *c += 1).or_insert(0);
                n.x = 18.0 + (col_idx as f32) * lane_w;
                n.y = 45.0 + (row_in_col as f32) * 58.0;
            }
        }
        if ui.button(lbl.t("Exporter SVG...", "Export SVG...")).clicked() {
            if let Some(path) = rfd::FileDialog::new().set_file_name("graphe_attaque.svg").save_file() {
                let mut svg = format!(
                    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"300\" viewBox=\"0 0 720 300\">\n\
                     <rect width=\"720\" height=\"300\" fill=\"#f8fafc\" rx=\"6\"/>\n\
                     <text x=\"16\" y=\"24\" fill=\"#133859\" font-family=\"sans-serif\" font-size=\"13\" font-weight=\"bold\">{}</text>\n",
                    rs.meta.name.replace('&', "&amp;").replace('<', "&lt;")
                );
                for l in &rs.operational_scenario.links {
                    if let (Some(a), Some(b)) = (
                        rs.operational_scenario.nodes.iter().find(|n| n.uuid == l.source_node_id),
                        rs.operational_scenario.nodes.iter().find(|n| n.uuid == l.target_node_id),
                    ) {
                        svg.push_str(&format!(
                            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#475569\" stroke-width=\"1.8\"/>\n",
                            a.x + 60.0, a.y + 18.0, b.x + 60.0, b.y + 18.0
                        ));
                    }
                }
                for n in &rs.operational_scenario.nodes {
                    let lbl_txt = n.label.replace('&', "&amp;").replace('<', "&lt;");
                    svg.push_str(&format!(
                        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"120\" height=\"34\" rx=\"5\" fill=\"#133859\" stroke=\"#94a3b8\"/>\n\
                         <text x=\"{:.1}\" y=\"{:.1}\" fill=\"#ffffff\" font-family=\"sans-serif\" font-size=\"10\" text-anchor=\"middle\">{lbl_txt}</text>\n",
                        n.x, n.y, n.x + 60.0, n.y + 21.0
                    ));
                }
                svg.push_str("</svg>\n");
                let _ = std::fs::write(&path, svg);
            }
        }

        let cur_path_name = active_path_id
            .as_deref()
            .and_then(|id| {
                rs.operational_scenario
                    .paths
                    .iter()
                    .find(|p| p.meta.uuid == id)
            })
            .map(|p| p.meta.name.as_str())
            .unwrap_or("-");
        egui::ComboBox::from_id_salt("os_active_path_cb")
            .selected_text(format!(
                "{}: {cur_path_name}",
                lbl.t("Chemin actif", "Active Path")
            ))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut active_path_id, None, "-");
                for p in &rs.operational_scenario.paths {
                    ui.selectable_value(
                        &mut active_path_id,
                        Some(p.meta.uuid.clone()),
                        &p.meta.name,
                    );
                }
            });
    });

    ui.ctx()
        .data_mut(|d| d.insert_temp(active_path_key, active_path_id.clone()));

    // Zoom & Pan controls
    let view_id = egui::Id::new(("ws4_canvas_view", s_idx, r_idx));
    let mut view = ui
        .ctx()
        .data_mut(|d| d.get_temp::<Ws4CanvasView>(view_id))
        .unwrap_or_default();
    ui.horizontal_wrapped(|ui| {
        if ui.button("Zoom +").clicked() {
            view.zoom = (view.zoom * 1.2).clamp(0.35, 3.0);
        }
        if ui.button("Zoom -").clicked() {
            view.zoom = (view.zoom / 1.2).clamp(0.35, 3.0);
        }
        if ui.button(lbl.t("Reset Vue", "Reset View")).clicked() {
            view = Ws4CanvasView::default();
        }
        ui.label(format!("{:.0}%", view.zoom * 100.0));
    });

    // Cyber Kill Chain Swimlane Interactive Canvas
    let (response, raw_painter) = ui.allocate_painter(
        egui::vec2(ui.available_width(), 270.0),
        egui::Sense::click_and_drag(),
    );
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

    let default_phases_fr = ["Connaître", "Rentrer", "Trouver", "Exploiter"];
    let default_phases_en = ["Reconnaissance", "Entry", "Discovery", "Exploitation"];
    let lane_count = if !phases.is_empty() { phases.len() } else { 4 };
    let world_lane_w = (rect.width() / (lane_count as f32)).max(165.0);
    let world_h = 270.0_f32.max(rect.height());

    // 1. Render Dynamic Cyber Kill Chain Swimlanes
    for i in 0..lane_count {
        let wx0 = (i as f32) * world_lane_w;
        let wx1 = wx0 + world_lane_w;
        let p0 = ws4_world_to_screen(rect.min, view, egui::pos2(wx0, 0.0));
        let p1 = ws4_world_to_screen(rect.min, view, egui::pos2(wx1, world_h));
        let lane_rect = egui::Rect::from_min_max(p0, p1);
        if i % 2 == 1 {
            painter.rect_filled(
                lane_rect,
                0.0,
                egui::Color32::from_rgba_unmultiplied(255, 255, 255, 7),
            );
        }
        let header_h = 26.0 * view.zoom;
        let header_rect = egui::Rect::from_min_size(
            p0,
            egui::vec2(world_lane_w * view.zoom, header_h),
        );
        painter.rect_filled(
            header_rect,
            0.0,
            egui::Color32::from_rgba_unmultiplied(45, 55, 75, 160),
        );
        painter.line_segment(
            [p0, egui::pos2(p0.x, p1.y)],
            egui::Stroke::new(1.0_f32, egui::Color32::DARK_GRAY),
        );
        let title = if !phases.is_empty() && i < phases.len() {
            phases[i].meta.name.as_str()
        } else {
            lbl.t(default_phases_fr[i.min(3)], default_phases_en[i.min(3)])
        };
        let font_sz = (12.5 * view.zoom).clamp(8.0, 20.0);
        painter.text(
            header_rect.center(),
            egui::Align2::CENTER_CENTER,
            title,
            egui::FontId::proportional(font_sz),
            egui::Color32::LIGHT_GRAY,
        );
    }

    let node_w = 124.0_f32;
    let node_h = 40.0_f32;

    // 2. Draw Orthogonal OSLinks with OSPath colors
    for link in &rs.operational_scenario.links {
        if let (Some(src), Some(dst)) = (
            rs.operational_scenario
                .nodes
                .iter()
                .find(|n| n.uuid == link.source_node_id),
            rs.operational_scenario
                .nodes
                .iter()
                .find(|n| n.uuid == link.target_node_id),
        ) {
            let src_rect = egui::Rect::from_min_size(
                ws4_world_to_screen(rect.min, view, egui::pos2(src.x, src.y)),
                egui::vec2(node_w * view.zoom, node_h * view.zoom),
            );
            let dst_rect = egui::Rect::from_min_size(
                ws4_world_to_screen(rect.min, view, egui::pos2(dst.x, dst.y)),
                egui::vec2(node_w * view.zoom, node_h * view.zoom),
            );
            let col = os_path_color(&rs.operational_scenario.paths, link.path_id.as_deref());
            draw_ws4_orthogonal_arrow(&painter, src_rect, dst_rect, col, view.zoom);
        }
    }

    let sel_node_key = egui::Id::new("ws4_selected_node_uuid");
    let panning_key = egui::Id::new(("ws4_panning", s_idx, r_idx));
    let mut selected_node_uuid = ui
        .ctx()
        .data_mut(|d| d.get_temp::<Option<String>>(sel_node_key))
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

    // Handle drag & click on canvas
    if let Some(pointer) = response.interact_pointer_pos() {
        let world_ptr = ws4_screen_to_world(rect.min, view, pointer);
        if response.drag_started() {
            let mut hit_node = false;
            for node in rs.operational_scenario.nodes.iter().rev() {
                let nrect = egui::Rect::from_min_size(
                    egui::pos2(node.x, node.y),
                    egui::vec2(node_w, node_h),
                );
                if nrect.contains(world_ptr) {
                    app.dragging_node_uuid = Some(node.uuid.clone());
                    selected_node_uuid = Some(node.uuid.clone());
                    hit_node = true;
                    break;
                }
            }
            if !hit_node {
                is_panning = true;
            }
        }
        if response.dragged() && response.dragged_by(egui::PointerButton::Primary) {
            let world_delta = response.drag_delta() / view.zoom;
            if let Some(ref did) = app.dragging_node_uuid {
                if let Some(node) = rs
                    .operational_scenario
                    .nodes
                    .iter_mut()
                    .find(|n| &n.uuid == did)
                {
                    let total_w = world_lane_w * (lane_count as f32);
                    node.x = (node.x + world_delta.x).clamp(0.0, (total_w - node_w).max(0.0));
                    node.y = (node.y + world_delta.y).clamp(28.0, (world_h - node_h).max(28.0));
                    if !phases.is_empty() {
                        let lane = (((node.x + node_w * 0.5) / world_lane_w) as usize)
                            .min(phases.len() - 1);
                        node.phase_id = Some(phases[lane].meta.uuid.clone());
                    }
                }
            } else if is_panning {
                view.pan += response.drag_delta();
            }
        }
        if response.drag_stopped() {
            app.dragging_node_uuid = None;
            is_panning = false;
        }
        if response.clicked() {
            let shift_held = ui.input(|i| i.modifiers.shift);
            let mut hit = false;
            for node in rs.operational_scenario.nodes.iter().rev() {
                let nrect = egui::Rect::from_min_size(
                    egui::pos2(node.x, node.y),
                    egui::vec2(node_w, node_h),
                );
                if nrect.contains(world_ptr) {
                    hit = true;
                    selected_node_uuid = Some(node.uuid.clone());
                    // Only create links on Shift+Click or when explicitly in linking mode (normal click selects only!)
                    if let Some(from) = app.linking_from_uuid.take() {
                        if from != node.uuid {
                            rs.operational_scenario.links.push(OSLink {
                                uuid: new_id(),
                                path_id: active_path_id.clone(),
                                source_node_id: from,
                                target_node_id: node.uuid.clone(),
                            });
                        }
                    } else if shift_held {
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
        d.insert_temp(sel_node_key, selected_node_uuid.clone());
        d.insert_temp(view_id, view);
        d.insert_temp(panning_key, is_panning);
    });

    // 3. Draw OSNodes with distinct shapes
    for node in &rs.operational_scenario.nodes {
        let nrect = egui::Rect::from_min_size(
            ws4_world_to_screen(rect.min, view, egui::pos2(node.x, node.y)),
            egui::vec2(node_w * view.zoom, node_h * view.zoom),
        );
        let border = if app.linking_from_uuid.as_deref() == Some(&node.uuid) {
            egui::Stroke::new((2.2 * view.zoom).clamp(1.5, 4.0), egui::Color32::YELLOW)
        } else if selected_node_uuid.as_deref() == Some(&node.uuid) {
            egui::Stroke::new((2.0 * view.zoom).clamp(1.5, 3.5), egui::Color32::WHITE)
        } else {
            egui::Stroke::new((1.0 * view.zoom).clamp(0.8, 2.0), egui::Color32::GRAY)
        };
        draw_os_node(&painter, nrect, node, border, view.zoom, lbl);
    }

    ui.label(lbl.t(
        "Astuce : glissez les nœuds dans les phases, molette pour zoomer, glissez le fond pour déplacer la vue, cliquez 2 nœuds pour créer un OSLink.",
        "Tip: drag nodes across phases, scroll to zoom, drag background to pan, click 2 nodes to create an OSLink.",
    ));

    ui.separator();

    // Below canvas: Nodes, Links, and OSPaths editors
    egui::ScrollArea::vertical().show(ui, |ui| {
        // 1. OSPaths management
        egui::CollapsingHeader::new(lbl.t("Chemins d'attaque (OSPath)", "Attack Paths (OSPath)"))
            .default_open(true)
            .show(ui, |ui| {
                if ui
                    .button(lbl.t("+ Ajouter un chemin", "+ Add Path"))
                    .clicked()
                {
                    rs.operational_scenario.paths.push(OSPath {
                        meta: NamedItem::new(format!(
                            "Chemin {}",
                            rs.operational_scenario.paths.len() + 1
                        )),
                        ..Default::default()
                    });
                }

                let mut del_path_id: Option<String> = None;
                for (p_idx, path) in rs.operational_scenario.paths.iter_mut().enumerate() {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.text_edit_singleline(&mut path.meta.name);

                            let cur_lik = path
                                .retained_likelihood_id
                                .as_deref()
                                .and_then(|id| lik_items.iter().find(|l| l.meta.uuid == id))
                                .map(|l| l.meta.name.as_str())
                                .unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("os_path_lik_{p_idx}"))
                                .selected_text(format!(
                                    "{}: {cur_lik}",
                                    lbl.t("Vraisemblance", "Likelihood")
                                ))
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut path.retained_likelihood_id,
                                        None,
                                        "-",
                                    );
                                    for l in &lik_items {
                                        ui.selectable_value(
                                            &mut path.retained_likelihood_id,
                                            Some(l.meta.uuid.clone()),
                                            &l.meta.name,
                                        );
                                    }
                                });

                            if is_advanced {
                                let cur_sp = path
                                    .success_probability_id
                                    .as_deref()
                                    .and_then(|id| sp_items.iter().find(|s| s.meta.uuid == id))
                                    .map(|s| s.meta.name.as_str())
                                    .unwrap_or("-");
                                egui::ComboBox::from_id_salt(format!("os_path_sp_{p_idx}"))
                                    .selected_text(format!(
                                        "{}: {cur_sp}",
                                        lbl.t("Prob. succès", "Success Prob.")
                                    ))
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut path.success_probability_id,
                                            None,
                                            "-",
                                        );
                                        for s in &sp_items {
                                            ui.selectable_value(
                                                &mut path.success_probability_id,
                                                Some(s.meta.uuid.clone()),
                                                &s.meta.name,
                                            );
                                        }
                                    });

                                let cur_td = path
                                    .technical_difficulty_id
                                    .as_deref()
                                    .and_then(|id| td_items.iter().find(|t| t.meta.uuid == id))
                                    .map(|t| t.meta.name.as_str())
                                    .unwrap_or("-");
                                egui::ComboBox::from_id_salt(format!("os_path_td_{p_idx}"))
                                    .selected_text(format!(
                                        "{}: {cur_td}",
                                        lbl.t("Diff. tech.", "Tech. Diff.")
                                    ))
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut path.technical_difficulty_id,
                                            None,
                                            "-",
                                        );
                                        for t in &td_items {
                                            ui.selectable_value(
                                                &mut path.technical_difficulty_id,
                                                Some(t.meta.uuid.clone()),
                                                &t.meta.name,
                                            );
                                        }
                                    });

                                if let (Some(sp), Some(td)) = (
                                    path.success_probability_id.as_deref(),
                                    path.technical_difficulty_id.as_deref(),
                                ) {
                                    if let Some(entry) = adv_matrix.iter().find(|e| {
                                        e.success_probability_id == sp
                                            && e.technical_difficulty_id == td
                                    }) {
                                        let calc_name = lik_items
                                            .iter()
                                            .find(|l| l.meta.uuid == entry.likelihood_id)
                                            .map(|l| l.meta.name.as_str())
                                            .unwrap_or("-");
                                        ui.label(format!("=> {calc_name}"));
                                    }
                                }
                            }

                            if ui.button(lbl.t("Suppr.", "Del.")).clicked() {
                                del_path_id = Some(path.meta.uuid.clone());
                            }
                        });
                        ui.add(
                            egui::TextEdit::singleline(&mut path.likelihood_justification)
                                .hint_text(lbl.t("Justification...", "Justification...")),
                        );
                    });
                }
                if let Some(pid) = del_path_id {
                    rs.operational_scenario
                        .paths
                        .retain(|p| p.meta.uuid != pid);
                    for link in &mut rs.operational_scenario.links {
                        if link.path_id.as_deref() == Some(&pid) {
                            link.path_id = None;
                        }
                    }
                }
            });

        // 2. Nodes inspector
        egui::CollapsingHeader::new(format!(
            "{} ({})",
            lbl.t("Nœuds du scénario", "Scenario Nodes"),
            rs.operational_scenario.nodes.len()
        ))
        .default_open(true)
        .show(ui, |ui| {
            let mut del_node_id: Option<String> = None;
            for (n_idx, node) in rs.operational_scenario.nodes.iter_mut().enumerate() {
                let is_sel = selected_node_uuid.as_deref() == Some(&node.uuid);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let tag = os_node_kind_label(node.kind, lbl);
                        if is_sel {
                            ui.label(egui::RichText::new(format!("[{tag}]")).strong());
                        } else {
                            ui.label(format!("[{tag}]"));
                        }
                        ui.text_edit_singleline(&mut node.label);

                        // Toggle AND / OR group
                        if node.kind == OSNodeKind::AndGroup || node.kind == OSNodeKind::OrGroup {
                            let toggle_lbl = if node.kind == OSNodeKind::AndGroup {
                                lbl.t("Basculer vers OU", "Switch to OR")
                            } else {
                                lbl.t("Basculer vers ET", "Switch to AND")
                            };
                            if ui.button(toggle_lbl).clicked() {
                                if node.kind == OSNodeKind::AndGroup {
                                    node.kind = OSNodeKind::OrGroup;
                                    if node.label == "ET" || node.label == "AND" {
                                        node.label = lbl.t("OU", "OR").to_string();
                                    }
                                } else {
                                    node.kind = OSNodeKind::AndGroup;
                                    if node.label == "OU" || node.label == "OR" {
                                        node.label = lbl.t("ET", "AND").to_string();
                                    }
                                }
                            }
                        }

                        // Bind to real project element
                        match node.kind {
                            OSNodeKind::ElementaryAction => {
                                let cur_ea = node
                                    .element_id
                                    .as_deref()
                                    .and_then(|id| eas.iter().find(|e| e.meta.uuid == id))
                                    .map(|e| e.meta.name.as_str())
                                    .unwrap_or("-");
                                egui::ComboBox::from_id_salt(format!("os_node_ea_{n_idx}"))
                                    .selected_text(format!("AE: {cur_ea}"))
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut node.element_id, None, "-");
                                        for e in &eas {
                                            if ui
                                                .selectable_value(
                                                    &mut node.element_id,
                                                    Some(e.meta.uuid.clone()),
                                                    &e.meta.name,
                                                )
                                                .clicked()
                                            {
                                                node.label = e.meta.name.clone();
                                                node.detectable = e.detectable;
                                                if node.likelihood_id.is_none() {
                                                    node.likelihood_id = e.likelihood_id.clone();
                                                }
                                            }
                                        }
                                    });
                            }
                            OSNodeKind::SupportingAsset => {
                                let cur_sa = node
                                    .element_id
                                    .as_deref()
                                    .and_then(|id| sas.iter().find(|s| s.meta.uuid == id))
                                    .map(|s| s.meta.name.as_str())
                                    .unwrap_or("-");
                                egui::ComboBox::from_id_salt(format!("os_node_sa_{n_idx}"))
                                    .selected_text(format!("BS: {cur_sa}"))
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut node.element_id, None, "-");
                                        for s in &sas {
                                            if ui
                                                .selectable_value(
                                                    &mut node.element_id,
                                                    Some(s.meta.uuid.clone()),
                                                    &s.meta.name,
                                                )
                                                .clicked()
                                            {
                                                node.label = s.meta.name.clone();
                                            }
                                        }
                                    });
                            }
                            OSNodeKind::Stakeholder => {
                                let cur_st = node
                                    .element_id
                                    .as_deref()
                                    .and_then(|id| sts.iter().find(|s| s.meta.uuid == id))
                                    .map(|s| s.meta.name.as_str())
                                    .unwrap_or("-");
                                egui::ComboBox::from_id_salt(format!("os_node_st_{n_idx}"))
                                    .selected_text(format!("PP: {cur_st}"))
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut node.element_id, None, "-");
                                        for s in &sts {
                                            if ui
                                                .selectable_value(
                                                    &mut node.element_id,
                                                    Some(s.meta.uuid.clone()),
                                                    &s.meta.name,
                                                )
                                                .clicked()
                                            {
                                                node.label = s.meta.name.clone();
                                            }
                                        }
                                    });
                            }
                            _ => {}
                        }

                        // Node likelihood
                        if node.kind == OSNodeKind::ElementaryAction {
                            let cur_nlik = node
                                .likelihood_id
                                .as_deref()
                                .and_then(|id| lik_items.iter().find(|l| l.meta.uuid == id))
                                .map(|l| l.meta.name.as_str())
                                .unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("os_node_lik_{n_idx}"))
                                .selected_text(format!("V: {cur_nlik}"))
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut node.likelihood_id, None, "-");
                                    for l in &lik_items {
                                        ui.selectable_value(
                                            &mut node.likelihood_id,
                                            Some(l.meta.uuid.clone()),
                                            &l.meta.name,
                                        );
                                    }
                                });

                            ui.checkbox(&mut node.detectable, lbl.t("Détectable", "Detectable"));
                        }

                        // SecurityMeasures per node
                        egui::ComboBox::from_id_salt(format!("os_node_sm_{n_idx}"))
                            .selected_text(format!(
                                "{} ({})",
                                lbl.t("Mesures", "Measures"),
                                node.security_measures_to_apply.len()
                            ))
                            .show_ui(ui, |ui| {
                                for m in &sms {
                                    let mut has =
                                        node.security_measures_to_apply.contains(&m.meta.uuid);
                                    if ui.checkbox(&mut has, &m.meta.name).changed() {
                                        if has {
                                            node.security_measures_to_apply
                                                .push(m.meta.uuid.clone());
                                        } else {
                                            node.security_measures_to_apply
                                                .retain(|x| x != &m.meta.uuid);
                                        }
                                    }
                                }
                            });

                        if ui.button(lbl.t("Suppr.", "Del.")).clicked() {
                            del_node_id = Some(node.uuid.clone());
                        }
                    });
                });
            }
            if let Some(nid) = del_node_id {
                rs.operational_scenario.nodes.retain(|n| n.uuid != nid);
                rs.operational_scenario
                    .links
                    .retain(|l| l.source_node_id != nid && l.target_node_id != nid);
                if app.linking_from_uuid.as_deref() == Some(&nid) {
                    app.linking_from_uuid = None;
                }
            }
        });

        // 3. Links inspector
        if !rs.operational_scenario.links.is_empty() {
            egui::CollapsingHeader::new(format!(
                "{} ({})",
                lbl.t("Liens (OSLink)", "Links (OSLink)"),
                rs.operational_scenario.links.len()
            ))
            .default_open(false)
            .show(ui, |ui| {
                let node_labels: std::collections::HashMap<String, String> = rs
                    .operational_scenario
                    .nodes
                    .iter()
                    .map(|n| (n.uuid.clone(), n.label.clone()))
                    .collect();
                let paths_snapshot = rs.operational_scenario.paths.clone();
                let mut del_link_id: Option<String> = None;
                for (l_idx, link) in rs.operational_scenario.links.iter_mut().enumerate() {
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
                        let cur_p = link
                            .path_id
                            .as_deref()
                            .and_then(|id| paths_snapshot.iter().find(|p| p.meta.uuid == id))
                            .map(|p| p.meta.name.as_str())
                            .unwrap_or("-");
                        egui::ComboBox::from_id_salt(format!("os_link_path_{l_idx}"))
                            .selected_text(format!("{}: {cur_p}", lbl.t("Chemin", "Path")))
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut link.path_id, None, "-");
                                for p in &paths_snapshot {
                                    ui.selectable_value(
                                        &mut link.path_id,
                                        Some(p.meta.uuid.clone()),
                                        &p.meta.name,
                                    );
                                }
                            });
                        if ui.button(lbl.t("Suppr.", "Del.")).clicked() {
                            del_link_id = Some(link.uuid.clone());
                        }
                    });
                }
                if let Some(lid) = del_link_id {
                    rs.operational_scenario.links.retain(|l| l.uuid != lid);
                }
            });
        }
    });
}

fn show_risk_matrix(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    ui.heading(lbl.t(
        "Matrice des niveaux de risque (Gravité x Vraisemblance)",
        "Risk Level Matrix (Severity x Likelihood)",
    ));
    let sev = app
        .project
        .scale(ScaleKind::Severity)
        .map(|s| s.items.clone())
        .unwrap_or_default();
    let lik = app
        .project
        .scale(ScaleKind::Likelihood)
        .map(|s| s.items.clone())
        .unwrap_or_default();
    let rl = app
        .project
        .scale(ScaleKind::RiskLevel)
        .map(|s| s.items.clone())
        .unwrap_or_default();

    let filter_id = ui.make_persistent_id("ws4_matrix_filter");
    let mut selected_cell: Option<(String, String)> = ui.data_mut(|d| d.get_temp(filter_id)).unwrap_or(None);

    ui.horizontal(|ui| {
        ui.label(lbl.t(
            "Cliquez sur une case de la matrice pour filtrer les scénarios correspondants :",
            "Click any matrix cell to filter matching scenarios:",
        ));
        if selected_cell.is_some() && ui.small_button(lbl.t("Tout afficher", "Show All")).clicked() {
            selected_cell = None;
        }
    });
    ui.add_space(4.0);

    egui::Grid::new("risk_heatmap")
        .spacing([4.0, 4.0])
        .show(ui, |ui| {
            ui.label("");
            for l in &lik {
                ui.label(egui::RichText::new(&l.meta.name).strong());
            }
            ui.end_row();

            for s in sev.iter().rev() {
                ui.label(egui::RichText::new(&s.meta.name).strong());
                for l in &lik {
                    let r_id = arm_calc::compute_risk_level(
                        &app.project,
                        Some(&s.meta.uuid),
                        Some(&l.meta.uuid),
                    );
                    let r_item = r_id
                        .as_deref()
                        .and_then(|id| rl.iter().find(|x| x.meta.uuid == id));
                    let rgb = r_item.and_then(|i| i.rgb()).unwrap_or([100, 100, 100]);
                    let bg = egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);

                    let mut count = 0;
                    for ss in &app.project.strategic_scenarios {
                        for rs in &ss.risk_scenarios {
                            let rs_s = rs
                                .retained_severity_id
                                .as_deref()
                                .or(rs.proposed_severity_id.as_deref());
                            let rs_l = rs
                                .operational_scenario
                                .retained_likelihood_id
                                .as_deref()
                                .or(rs.operational_scenario.proposed_likelihood_id.as_deref());
                            if rs_s == Some(s.meta.uuid.as_str())
                                && rs_l == Some(l.meta.uuid.as_str())
                            {
                                count += 1;
                            }
                        }
                    }

                    let is_cell_selected = selected_cell.as_ref().is_some_and(|(fs, fl)| fs == &s.meta.uuid && fl == &l.meta.uuid);
                    let text = format!(
                        "{}\n({count})",
                        r_item.map(|i| i.meta.name.as_str()).unwrap_or("-")
                    );
                    let btn = egui::Button::new(
                        egui::RichText::new(text)
                            .color(crate::ui_kit::contrast_text_color(bg))
                            .strong(),
                    )
                    .fill(bg)
                    .stroke(if is_cell_selected {
                        egui::Stroke::new(2.5_f32, crate::ui_kit::NAVY)
                    } else {
                        egui::Stroke::new(1.0_f32, crate::ui_kit::TABLE_BORDER)
                    })
                    .min_size(egui::vec2(115.0, 46.0));
                    if ui.add(btn).clicked() {
                        if is_cell_selected {
                            selected_cell = None;
                        } else {
                            selected_cell = Some((s.meta.uuid.clone(), l.meta.uuid.clone()));
                        }
                    }
                }
                ui.end_row();
            }
        });

    ui.data_mut(|d| d.insert_temp(filter_id, selected_cell.clone()));
    ui.add_space(10.0);

    // Filtered scenario table beneath the heatmap
    let mut matching_rows: Vec<(String, String, String, String, String)> = Vec::new();
    for ss in &app.project.strategic_scenarios {
        for rs in &ss.risk_scenarios {
            let rs_s = rs.retained_severity_id.as_deref().or(rs.proposed_severity_id.as_deref());
            let rs_l = rs.operational_scenario.retained_likelihood_id.as_deref().or(rs.operational_scenario.proposed_likelihood_id.as_deref());
            if let Some((ref fs, ref fl)) = selected_cell {
                if rs_s != Some(fs.as_str()) || rs_l != Some(fl.as_str()) {
                    continue;
                }
            }
            let s_lbl = rs_s.and_then(|id| sev.iter().find(|x| x.meta.uuid == id)).map(|x| x.meta.name.clone()).unwrap_or_else(|| "-".into());
            let l_lbl = rs_l.and_then(|id| lik.iter().find(|x| x.meta.uuid == id)).map(|x| x.meta.name.clone()).unwrap_or_else(|| "-".into());
            let rl_id = arm_calc::compute_risk_level(&app.project, rs_s, rs_l);
            let rl_lbl = rl_id.as_deref().and_then(|id| rl.iter().find(|x| x.meta.uuid == id)).map(|x| x.meta.name.clone()).unwrap_or_else(|| "-".into());
            matching_rows.push((ss.meta.name.clone(), rs.meta.name.clone(), s_lbl, l_lbl, rl_lbl));
        }
    }

    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "ws4_matrix_filtered_scenarios")
            .column(egui_extras::Column::exact(36.0).resizable(false))
            .column(egui_extras::Column::initial(200.0).at_least(100.0).resizable(true))
            .column(egui_extras::Column::initial(240.0).at_least(120.0).resizable(true))
            .column(egui_extras::Column::initial(120.0).at_least(70.0).resizable(true))
            .column(egui_extras::Column::initial(120.0).at_least(70.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(90.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Scénario stratégique", "Strategic Scenario"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Scénario de risque", "Risk Scenario"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Gravité", "Severity"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Vraisemblance", "Likelihood"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Niveau de risque", "Risk Level"));
            })
            .body(|mut body| {
                for (idx, (ss_n, rs_n, s_l, l_l, rl_l)) in matching_rows.iter().enumerate() {
                    body.row(28.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, idx + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| { ui.label(ss_n); });
                        crate::ui_kit::table_cell(&mut row, false, |ui| { ui.strong(rs_n); });
                        crate::ui_kit::table_cell(&mut row, false, |ui| { ui.label(s_l); });
                        crate::ui_kit::table_cell(&mut row, false, |ui| { ui.label(l_l); });
                        crate::ui_kit::table_cell(&mut row, false, |ui| { ui.strong(rl_l); });
                    });
                }
            });
    });
}

fn show_elementary_actions(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    if ui
        .button(lbl.t(
            "+ Ajouter une action élémentaire",
            "+ Add Elementary Action",
        ))
        .clicked()
    {
        app.project.elementary_actions.push(ElementaryAction {
            meta: NamedItem::new(format!("AE {}", app.project.elementary_actions.len() + 1)),
            ..Default::default()
        });
    }
    let is_advanced = app.project.likelihood_calculation_method == CalculationMethod::Advanced;
    let lik_items = app
        .project
        .scale(ScaleKind::Likelihood)
        .map(|s| s.items.clone())
        .unwrap_or_default();
    let sp_items = app
        .project
        .scale(ScaleKind::SuccessProbability)
        .map(|s| s.items.clone())
        .unwrap_or_default();
    let td_items = app
        .project
        .scale(ScaleKind::TechnicalDifficulty)
        .map(|s| s.items.clone())
        .unwrap_or_default();

    let mut del = None;
    crate::ui_kit::card(ui, |ui| {
        let mut tbl = crate::ui_kit::data_table(ui, "ws4_ea_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(42.0).resizable(false))
            .column(egui_extras::Column::exact(85.0).resizable(false))
            .column(egui_extras::Column::initial(260.0).at_least(130.0).resizable(true))
            .column(egui_extras::Column::initial(130.0).at_least(80.0).resizable(true));
        if is_advanced {
            tbl = tbl
                .column(egui_extras::Column::initial(120.0).at_least(75.0).resizable(true))
                .column(egui_extras::Column::initial(120.0).at_least(75.0).resizable(true));
        }
        tbl.column(egui_extras::Column::remainder().at_least(75.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Ret.");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Détect.", "Detect."));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Action élémentaire", "Elementary Action"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Vraisemblance", "Likelihood"));
                if is_advanced {
                    crate::ui_kit::table_header_cell(&mut header, lbl.t("Prob. succès", "Success Prob."));
                    crate::ui_kit::table_header_cell(&mut header, lbl.t("Diff. tech.", "Tech. Diff."));
                }
                crate::ui_kit::table_header_cell(&mut header, "");
            })
            .body(|mut body| {
                for (idx, ea) in app.project.elementary_actions.iter_mut().enumerate() {
                    body.row(28.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, idx + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.checkbox(&mut ea.meta.retained, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.checkbox(&mut ea.detectable, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut ea.meta.name, "");
                        });
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            let cur_lik = ea
                                .likelihood_id
                                .as_deref()
                                .and_then(|id| lik_items.iter().find(|l| l.meta.uuid == id))
                                .map(|l| l.meta.name.as_str())
                                .unwrap_or("-");
                            egui::ComboBox::from_id_salt(format!("ea_lik_{idx}"))
                                .width((ui.available_width() - 8.0).max(65.0))
                                .selected_text(cur_lik)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut ea.likelihood_id, None, "-");
                                    for l in &lik_items {
                                        ui.selectable_value(&mut ea.likelihood_id, Some(l.meta.uuid.clone()), &l.meta.name);
                                    }
                                });
                        });
                        if is_advanced {
                            crate::ui_kit::table_cell(&mut row, false, |ui| {
                                let cur_sp = ea
                                    .success_probability_id
                                    .as_deref()
                                    .and_then(|id| sp_items.iter().find(|s| s.meta.uuid == id))
                                    .map(|s| s.meta.name.as_str())
                                    .unwrap_or("-");
                                egui::ComboBox::from_id_salt(format!("ea_sp_{idx}"))
                                    .width((ui.available_width() - 8.0).max(65.0))
                                    .selected_text(cur_sp)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut ea.success_probability_id, None, "-");
                                        for s in &sp_items {
                                            ui.selectable_value(&mut ea.success_probability_id, Some(s.meta.uuid.clone()), &s.meta.name);
                                        }
                                    });
                            });
                            crate::ui_kit::table_cell(&mut row, false, |ui| {
                                let cur_td = ea
                                    .technical_difficulty_id
                                    .as_deref()
                                    .and_then(|id| td_items.iter().find(|t| t.meta.uuid == id))
                                    .map(|t| t.meta.name.as_str())
                                    .unwrap_or("-");
                                egui::ComboBox::from_id_salt(format!("ea_td_{idx}"))
                                    .width((ui.available_width() - 8.0).max(65.0))
                                    .selected_text(cur_td)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut ea.technical_difficulty_id, None, "-");
                                        for t in &td_items {
                                            ui.selectable_value(&mut ea.technical_difficulty_id, Some(t.meta.uuid.clone()), &t.meta.name);
                                        }
                                    });
                            });
                        }
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            if ui.small_button(lbl.t("Suppr.", "Del.")).clicked() {
                                del = Some(idx);
                            }
                        });
                    });
                }
            });
    });
    if let Some(i) = del {
        app.project.elementary_actions.remove(i);
    }
}

fn cvss_combo(
    ui: &mut egui::Ui,
    id: String,
    label: &str,
    value: &mut String,
    options: &[(&str, &str)],
) {
    let cur_disp = options
        .iter()
        .find(|(code, _)| *code == value.as_str())
        .map(|(_, desc)| *desc)
        .unwrap_or(if value.is_empty() { "-" } else { value.as_str() });
    egui::ComboBox::from_id_salt(id)
        .selected_text(format!("{label}: {cur_disp}"))
        .show_ui(ui, |ui| {
            ui.selectable_value(value, String::new(), "-");
            for (code, desc) in options {
                ui.selectable_value(value, (*code).to_string(), format!("{code} ({desc})"));
            }
        });
}

fn show_vulnerabilities(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    crate::ui_kit::section_bar(ui, lbl.t("Vulnérabilités", "Vulnerabilities"), |ui| {
        if ui
            .button(lbl.t("+ Ajouter une vulnérabilité", "+ Add Vulnerability"))
            .clicked()
        {
            app.project.vulnerabilities.push(Vulnerability {
                meta: NamedItem::new(format!("CVE-2026-{}", 1000 + app.project.vulnerabilities.len())),
                cvss: Some(7.5),
                status: "Open".into(),
                ..Default::default()
            });
        }
    });

    let sas = app.project.supporting_assets.clone();
    let sel_id = ui.make_persistent_id("ws4_sel_vuln");
    let mut sel_idx: usize = ui.data_mut(|d| d.get_temp(sel_id)).unwrap_or(0);
    if sel_idx >= app.project.vulnerabilities.len() {
        sel_idx = app.project.vulnerabilities.len().saturating_sub(1);
    }
    let mut row_op: Option<(usize, crate::ui_kit::RowAction)> = None;
    if crate::ui_kit::delete_key_pressed(ui) && sel_idx < app.project.vulnerabilities.len() {
        row_op = Some((sel_idx, crate::ui_kit::RowAction::Delete));
    }

    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "ws4_vuln_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::exact(42.0).resizable(false))
            .column(egui_extras::Column::initial(240.0).at_least(120.0).resizable(true))
            .column(egui_extras::Column::exact(85.0).resizable(true))
            .column(egui_extras::Column::initial(100.0).at_least(65.0).resizable(true))
            .column(egui_extras::Column::initial(110.0).at_least(75.0).resizable(true))
            .column(egui_extras::Column::remainder().at_least(120.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, "Ret.");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Vulnérabilité / CVE", "Vulnerability / CVE"));
                crate::ui_kit::table_header_cell(&mut header, "CVSS");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Statut", "Status"));
                crate::ui_kit::table_header_cell(&mut header, "Date");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Biens supports", "Supporting Assets"));
            })
            .body(|mut body| {
                for (idx, v) in app.project.vulnerabilities.iter_mut().enumerate() {
                    let selected = sel_idx == idx;
                    body.row(30.0, |mut row| {
                        row.set_selected(selected);
                        let mut action = crate::ui_kit::RowAction::None;
                        crate::ui_kit::table_index_cell_ctx(&mut row, idx + 1, selected, &mut action);
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            ui.checkbox(&mut v.meta.retained, "");
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            let r = crate::ui_kit::table_text_edit(ui, &mut v.meta.name, "");
                            if r.gained_focus() || r.clicked() {
                                sel_idx = idx;
                            }
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            let mut cvss = v.cvss.unwrap_or(0.0);
                            if ui.add(egui::DragValue::new(&mut cvss).range(0.0..=10.0).speed(0.1)).changed() {
                                v.cvss = Some(cvss);
                            }
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut v.status, lbl.t("Statut", "Status"));
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            crate::ui_kit::table_text_edit(ui, &mut v.date, "YYYY-MM-DD");
                        });
                        crate::ui_kit::table_cell_ctx(&mut row, selected, &mut action, |ui| {
                            ui.label(format!("{} ({})", lbl.t("Actifs", "Assets"), v.supporting_asset_ids.len()));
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
                app.project.vulnerabilities.swap(idx, idx - 1);
                sel_idx = idx - 1;
            }
            crate::ui_kit::RowAction::MoveDown if idx + 1 < app.project.vulnerabilities.len() => {
                app.project.vulnerabilities.swap(idx, idx + 1);
                sel_idx = idx + 1;
            }
            crate::ui_kit::RowAction::Duplicate => {
                if let Some(orig) = app.project.vulnerabilities.get(idx).cloned() {
                    let mut dup = orig;
                    dup.meta.uuid = new_id();
                    dup.meta.name = format!("{} (copie)", dup.meta.name);
                    app.project.vulnerabilities.push(dup);
                    sel_idx = app.project.vulnerabilities.len().saturating_sub(1);
                }
            }
            crate::ui_kit::RowAction::ToggleRetained => {
                if let Some(v) = app.project.vulnerabilities.get_mut(idx) {
                    v.meta.retained = !v.meta.retained;
                }
            }
            crate::ui_kit::RowAction::Delete => {
                app.project.vulnerabilities.remove(idx);
                if sel_idx >= app.project.vulnerabilities.len() {
                    sel_idx = app.project.vulnerabilities.len().saturating_sub(1);
                }
                ui.data_mut(|d| d.insert_temp(sel_id, sel_idx));
                return;
            }
            _ => {}
        }
    }

    ui.data_mut(|d| d.insert_temp(sel_id, sel_idx));

    if let Some(v) = app.project.vulnerabilities.get_mut(sel_idx) {
        ui.add_space(8.0);
        crate::ui_kit::card(ui, |ui| {
            ui.strong(format!("{} : {}", lbl.t("Vecteur CVSS & Liens", "CVSS Vector & Links"), v.meta.name));
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                cvss_combo(ui, format!("vuln_av_{sel_idx}"), "AV", &mut v.attack_vector, &[("N", "Network"), ("A", "Adjacent"), ("L", "Local"), ("P", "Physical")]);
                cvss_combo(ui, format!("vuln_ac_{sel_idx}"), "AC", &mut v.attack_complexity, &[("L", "Low"), ("H", "High")]);
                cvss_combo(ui, format!("vuln_pr_{sel_idx}"), "PR", &mut v.privileges_required, &[("N", "None"), ("L", "Low"), ("H", "High")]);
                cvss_combo(ui, format!("vuln_ui_{sel_idx}"), "UI", &mut v.user_interaction, &[("N", "None"), ("R", "Required")]);
                cvss_combo(ui, format!("vuln_s_{sel_idx}"), "S", &mut v.scope, &[("U", "Unchanged"), ("C", "Changed")]);
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut v.references)
                        .desired_width(280.0)
                        .hint_text(lbl.t("Références / URL...", "References / URL...")),
                );
                egui::ComboBox::from_id_salt(format!("vuln_sa_{sel_idx}"))
                    .selected_text(format!("{} ({})", lbl.t("Biens supports", "Supporting Assets"), v.supporting_asset_ids.len()))
                    .show_ui(ui, |ui| {
                        for sa in &sas {
                            let mut has = v.supporting_asset_ids.contains(&sa.meta.uuid);
                            if ui.checkbox(&mut has, &sa.meta.name).changed() {
                                if has { v.supporting_asset_ids.push(sa.meta.uuid.clone()); }
                                else { v.supporting_asset_ids.retain(|x| x != &sa.meta.uuid); }
                            }
                        }
                    });
            });
        });
    }
}
