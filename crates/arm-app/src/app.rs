use crate::i18n::Labels;
use crate::views;
use arm_checker::CheckProblem;
use arm_model::*;
use arm_xmi::KnowledgeLibrary;
use eframe::egui;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    Overview,
    Workshop1,
    Workshop2,
    Workshop3,
    Workshop4,
    Workshop5,
    KnowledgeBases,
    ScalesMatrices,
    Checker,
    Reports,
    VersionsHelp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenEditorTab {
    pub title: String,
    pub tab: NavTab,
    pub subtab: usize,
}

pub struct ArmApp {
    pub project: Project,
    pub active_tab: NavTab,
    pub ws1_subtab: usize,
    pub ws2_subtab: usize,
    pub ws3_subtab: usize,
    pub ws4_subtab: usize,
    pub ws5_subtab: usize,
    pub selected_scale: ScaleKind,
    pub selected_strategic_idx: usize,
    pub selected_risk_idx: usize,
    pub libraries: Vec<KnowledgeLibrary>,
    pub selected_lib_idx: usize,
    pub lib_search: String,
    pub checker_problems: Vec<CheckProblem>,
    pub status_msg: String,
    pub current_file: Option<PathBuf>,
    pub dark_mode: bool,
    pub dragging_node_uuid: Option<String>,
    pub linking_from_uuid: Option<String>,
    pub undo_stack: Vec<Project>,
    pub redo_stack: Vec<Project>,
    pub global_search: String,
    pub wizard: views::project_wizard::ProjectWizardState,
    pub selected_w1_row: usize,
    pub ws1_accordion: usize,
    pub ws2_accordion: usize,
    pub ws3_accordion: usize,
    pub ws4_accordion: usize,
    pub ws5_accordion: usize,
    pub open_tabs: Vec<OpenEditorTab>,
    pub active_open_tab: usize,
    pub last_undo_json: String,
    pub cmd_palette_open: bool,
    pub cmd_palette_query: String,
    pub sidebar_visible: bool,
    pub sidebar_width: f32,
    pub ui_zoom: f32,
    pub audit_log: Vec<String>,
    pub last_saved_json: String,
    pub last_autosave: std::time::Instant,
    pub recent_files: Vec<String>,
    pub last_window_title: String,
    pub alert_popover_open: bool,
    pub highlight_element_uuid: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
struct UserPrefs {
    sidebar_width: f32,
    dark_mode: bool,
    ui_zoom: f32,
    recent_files: Vec<String>,
}

impl Default for UserPrefs {
    fn default() -> Self {
        Self {
            sidebar_width: 290.0,
            dark_mode: false,
            ui_zoom: 1.0,
            recent_files: Vec::new(),
        }
    }
}

fn prefs_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("nexus-risk"))
}

fn load_prefs() -> UserPrefs {
    prefs_dir()
        .map(|d| d.join("prefs.json"))
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str::<UserPrefs>(&s).ok())
        .unwrap_or_default()
}

fn save_prefs(prefs: &UserPrefs) {
    if let Some(dir) = prefs_dir() {
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(json) = serde_json::to_string_pretty(prefs) {
            let _ = std::fs::write(dir.join("prefs.json"), json);
        }
    }
}

fn find_libraries_dir() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("AgileRiskManager_Student_2026/plugins/com.all4tec.arm.core.metamodel.common_3.4.0.202610080813/resources"),
        PathBuf::from("/Users/houlock/Documents/PROJETS/APP/AGILE-RISK-MANAGER/AgileRiskManager_Student_2026/plugins/com.all4tec.arm.core.metamodel.common_3.4.0.202610080813/resources"),
    ];
    candidates.into_iter().find(|p| p.exists())
}

pub fn apply_arm_light_theme(ctx: &egui::Context) {
    crate::ui_kit::apply_theme(ctx, false);
}

impl ArmApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let prefs = load_prefs();
        crate::ui_kit::apply_theme(&cc.egui_ctx, prefs.dark_mode);

        let libraries = find_libraries_dir()
            .map(|d| arm_xmi::load_libraries_dir(&d))
            .unwrap_or_default();

        let project = defaults::new_project("Nouvelle Étude EBIOS RM", ProjectProfile::EbiosRmFr);
        let checker_problems = arm_checker::run_all_checks(&project);

        let last_undo_json = serde_json::to_string(&project).unwrap_or_default();
        let last_saved_json = last_undo_json.clone();
        Self {
            project,
            active_tab: NavTab::Workshop1,
            ws1_subtab: 0,
            ws2_subtab: 0,
            ws3_subtab: 0,
            ws4_subtab: 0,
            ws5_subtab: 0,
            selected_scale: ScaleKind::Severity,
            selected_strategic_idx: 0,
            selected_risk_idx: 0,
            libraries,
            selected_lib_idx: 0,
            lib_search: String::new(),
            checker_problems,
            status_msg: "Prêt — Nexus Risk (EBIOS RM)".into(),
            current_file: None,
            dark_mode: prefs.dark_mode,
            dragging_node_uuid: None,
            linking_from_uuid: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            global_search: String::new(),
            wizard: views::project_wizard::ProjectWizardState::default(),
            selected_w1_row: 0,
            ws1_accordion: 1,
            ws2_accordion: 0,
            ws3_accordion: 0,
            ws4_accordion: 0,
            ws5_accordion: 0,
            open_tabs: vec![OpenEditorTab {
                title: "Objectifs et cadre temporel".into(),
                tab: NavTab::Workshop1,
                subtab: 0,
            }],
            active_open_tab: 0,
            last_undo_json,
            cmd_palette_open: false,
            cmd_palette_query: String::new(),
            sidebar_visible: true,
            sidebar_width: prefs.sidebar_width.clamp(220.0, 480.0),
            ui_zoom: prefs.ui_zoom.clamp(0.85, 1.35),
            audit_log: vec!["Session Nexus Risk démarrée".into()],
            last_saved_json,
            last_autosave: std::time::Instant::now(),
            recent_files: prefs.recent_files,
            last_window_title: String::new(),
            alert_popover_open: false,
            highlight_element_uuid: None,
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.last_undo_json != self.last_saved_json
    }

    pub fn mark_saved(&mut self) {
        if let Ok(json) = serde_json::to_string(&self.project) {
            self.last_saved_json = json.clone();
            self.last_undo_json = json;
        }
    }

    pub fn push_recent_file(&mut self, path: &std::path::Path) {
        let s = path.display().to_string();
        self.recent_files.retain(|x| x != &s);
        self.recent_files.insert(0, s);
        self.recent_files.truncate(8);
        self.persist_prefs();
    }

    pub fn persist_prefs(&self) {
        save_prefs(&UserPrefs {
            sidebar_width: self.sidebar_width,
            dark_mode: self.dark_mode,
            ui_zoom: self.ui_zoom,
            recent_files: self.recent_files.clone(),
        });
    }

    pub fn open_path(&mut self, path: PathBuf) {
        let res = if path.extension().and_then(|e| e.to_str()) == Some("arm") {
            arm_xmi::load_project_xmi(&path)
        } else {
            arm_xmi::load_project_json(&path)
        };
        match res {
            Ok(p) => {
                self.push_undo();
                self.project = p;
                self.current_file = Some(path.clone());
                self.push_recent_file(&path);
                self.refresh_checks();
                self.mark_saved();
                self.status_msg = format!("Projet '{}' chargé", self.project.name);
            }
            Err(e) => self.status_msg = format!("Erreur: {e}"),
        }
    }

    pub fn open_or_focus_tab(&mut self, title: &str, tab: NavTab, subtab: usize) {
        if tab != self.active_tab {
            arm_calc::sync_project_links(&mut self.project);
            self.checker_problems = arm_checker::run_all_checks(&self.project);
        }
        self.active_tab = tab;
        match tab {
            NavTab::Workshop1 => {
                self.ws1_subtab = subtab;
                self.selected_w1_row = 0;
            }
            NavTab::Workshop2 => self.ws2_subtab = subtab,
            NavTab::Workshop3 => self.ws3_subtab = subtab,
            NavTab::Workshop4 => self.ws4_subtab = subtab,
            NavTab::Workshop5 => self.ws5_subtab = subtab,
            _ => {}
        }
        if let Some(idx) = self
            .open_tabs
            .iter()
            .position(|t| t.tab == tab && t.subtab == subtab)
        {
            self.open_tabs[idx].title = title.to_string();
            self.active_open_tab = idx;
        } else {
            self.open_tabs.push(OpenEditorTab {
                title: title.to_string(),
                tab,
                subtab,
            });
            self.active_open_tab = self.open_tabs.len() - 1;
        }
    }

    fn activate_open_tab(&mut self, idx: usize) {
        if let Some(t) = self.open_tabs.get(idx).cloned() {
            self.active_open_tab = idx;
            self.active_tab = t.tab;
            match t.tab {
                NavTab::Workshop1 => {
                    self.ws1_subtab = t.subtab;
                    self.selected_w1_row = 0;
                }
                NavTab::Workshop2 => self.ws2_subtab = t.subtab,
                NavTab::Workshop3 => self.ws3_subtab = t.subtab,
                NavTab::Workshop4 => self.ws4_subtab = t.subtab,
                NavTab::Workshop5 => self.ws5_subtab = t.subtab,
                _ => {}
            }
        }
    }

    pub fn push_undo(&mut self) {
        if self.undo_stack.len() >= 50 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(self.project.clone());
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.project.clone());
            self.project = prev;
            self.refresh_checks();
            let lbl = Labels::new(self.project.language, self.project.project_type);
            self.status_msg = lbl.t("Action annulée", "Undid last action").into();
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.project.clone());
            self.project = next;
            self.refresh_checks();
            let lbl = Labels::new(self.project.language, self.project.project_type);
            self.status_msg = lbl.t("Action rétablie", "Redid action").into();
        }
    }

    pub fn workshop_progress_pct(&self, ws: u8) -> f32 {
        let p = &self.project;
        let ratio = |done: usize, total: usize| -> f32 {
            if total == 0 {
                0.0
            } else {
                (done as f32 / total as f32) * 100.0
            }
        };
        match ws {
            1 => {
                let checks = [
                    !p.missions.is_empty(),
                    !p.business_assets.is_empty(),
                    !p.supporting_assets.is_empty(),
                    !p.feared_events.is_empty(),
                    !p.security_measures.is_empty(),
                ];
                ratio(checks.into_iter().filter(|&b| b).count(), checks.len())
            }
            2 => {
                let checks = [
                    !p.risk_origins.is_empty(),
                    !p.target_objectives.is_empty(),
                    !p.roto_pairs.is_empty(),
                    p.roto_pairs
                        .iter()
                        .any(|r| r.retained_relevance_id.is_some() || r.proposed_relevance_id.is_some()),
                ];
                ratio(checks.into_iter().filter(|&b| b).count(), checks.len())
            }
            3 => {
                let checks = [
                    !p.stakeholders.is_empty(),
                    p.stakeholders
                        .iter()
                        .any(|s| s.initial_danger.dependency_level_id.is_some()),
                    !p.strategic_scenarios.is_empty(),
                ];
                ratio(checks.into_iter().filter(|&b| b).count(), checks.len())
            }
            4 => {
                let has_rs = p.strategic_scenarios.iter().any(|ss| !ss.risk_scenarios.is_empty());
                let has_os = !p.elementary_actions.is_empty()
                    || p.strategic_scenarios
                        .iter()
                        .any(|ss| ss.risk_scenarios.iter().any(|rs| !rs.operational_scenario.nodes.is_empty()));
                let has_rl = p.strategic_scenarios
                    .iter()
                    .any(|ss| ss.risk_scenarios.iter().any(|rs| rs.retained_risk_level_id.is_some()));
                let checks = [has_rs, has_os, has_rl];
                ratio(checks.into_iter().filter(|&b| b).count(), checks.len())
            }
            5 => {
                let has_rtp = !p.rtp_items.is_empty();
                let has_plan = p
                    .rtp_items
                    .iter()
                    .any(|r| r.due_date_id.is_some() || r.cost_complexity_id.is_some());
                let has_res = p.strategic_scenarios.iter().any(|ss| {
                    ss.risk_scenarios
                        .iter()
                        .any(|rs| rs.treatment_choice_id.is_some() || !rs.residual_evaluations.is_empty())
                });
                let checks = [has_rtp, has_plan, has_res];
                ratio(checks.into_iter().filter(|&b| b).count(), checks.len())
            }
            _ => 0.0,
        }
    }

    fn open_project_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("ARM Project", &["arm", "json"])
            .pick_file()
        {
            self.open_path(path);
        }
    }

    fn save_project_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("project.arm.json")
            .save_file()
        {
            match arm_xmi::save_project_json(&self.project, &path) {
                Ok(_) => {
                    self.current_file = Some(path.clone());
                    self.push_recent_file(&path);
                    self.mark_saved();
                    self.status_msg = "Enregistré (JSON)".into();
                }
                Err(e) => self.status_msg = format!("Erreur: {e}"),
            }
        }
    }

    fn quick_save(&mut self) {
        if let Some(path) = self.current_file.clone() {
            let res = if path.extension().and_then(|e| e.to_str()) == Some("arm") {
                arm_xmi::save_project_xmi(&self.project, &path)
            } else {
                arm_xmi::save_project_json(&self.project, &path)
            };
            match res {
                Ok(_) => {
                    self.mark_saved();
                    self.status_msg = format!("Enregistré: {}", path.display());
                }
                Err(e) => self.status_msg = format!("Erreur: {e}"),
            }
        } else {
            self.save_project_dialog();
        }
    }

    fn export_docx_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("rapport_arm.docx")
            .save_file()
        {
            match arm_report::export_docx(&self.project, &path) {
                Ok(_) => self.status_msg = "Rapport DOCX exporté".into(),
                Err(e) => self.status_msg = format!("Erreur: {e}"),
            }
        }
    }

    pub fn refresh_checks(&mut self) {
        arm_calc::sync_project_links(&mut self.project);
        self.checker_problems = arm_checker::run_all_checks(&self.project);
    }

    fn draw_diamond_nav(&mut self, ui: &mut egui::Ui, max_w: f32) {
        let avail_w = max_w.max(180.0);
        let (response, painter) = ui.allocate_painter(egui::vec2(avail_w, 96.0), egui::Sense::click());
        let rect = response.rect;
        let cy = rect.center().y;
        let r = (avail_w * 0.095).clamp(18.0, 26.0);

        let c1 = egui::pos2(rect.min.x + avail_w * 0.14, cy);
        let c2 = egui::pos2(rect.min.x + avail_w * 0.36, cy);
        let c34 = egui::pos2(rect.min.x + avail_w * 0.61, cy);
        let c5 = egui::pos2(rect.min.x + avail_w * 0.86, cy);

        let col1 = egui::Color32::from_rgb(216, 27, 96);
        let col2 = egui::Color32::from_rgb(106, 27, 154);
        let col3 = egui::Color32::from_rgb(0, 137, 123);
        let col4 = egui::Color32::from_rgb(184, 155, 40);
        let col5 = egui::Color32::from_rgb(229, 57, 53);

        let diamond = |c: egui::Pos2, rx: f32, ry: f32| -> Vec<egui::Pos2> {
            vec![
                egui::pos2(c.x, c.y - ry),
                egui::pos2(c.x + rx, c.y),
                egui::pos2(c.x, c.y + ry),
                egui::pos2(c.x - rx, c.y),
            ]
        };

        let active_stroke = egui::Stroke::new(2.5_f32, egui::Color32::from_rgb(20, 58, 92));
        let normal_stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);

        painter.add(egui::Shape::convex_polygon(
            diamond(c1, r, r),
            col1,
            if self.active_tab == NavTab::Workshop1 { active_stroke } else { normal_stroke },
        ));
        painter.text(c1, egui::Align2::CENTER_CENTER, "1", egui::FontId::proportional(16.0), egui::Color32::WHITE);

        painter.add(egui::Shape::convex_polygon(
            diamond(c2, r, r),
            col2,
            if self.active_tab == NavTab::Workshop2 { active_stroke } else { normal_stroke },
        ));
        painter.text(c2, egui::Align2::CENTER_CENTER, "2", egui::FontId::proportional(16.0), egui::Color32::WHITE);

        let rx34 = 32.0_f32;
        let ry34 = 34.0_f32;
        let top3 = vec![
            egui::pos2(c34.x, c34.y - ry34),
            egui::pos2(c34.x + rx34, c34.y - 2.0),
            egui::pos2(c34.x - rx34, c34.y - 2.0),
        ];
        let bot4 = vec![
            egui::pos2(c34.x - rx34, c34.y + 2.0),
            egui::pos2(c34.x + rx34, c34.y + 2.0),
            egui::pos2(c34.x, c34.y + ry34),
        ];
        painter.add(egui::Shape::convex_polygon(
            top3,
            col3,
            if self.active_tab == NavTab::Workshop3 { active_stroke } else { normal_stroke },
        ));
        painter.text(egui::pos2(c34.x, c34.y - 13.0), egui::Align2::CENTER_CENTER, "3", egui::FontId::proportional(15.0), egui::Color32::WHITE);

        painter.add(egui::Shape::convex_polygon(
            bot4,
            col4,
            if self.active_tab == NavTab::Workshop4 { active_stroke } else { normal_stroke },
        ));
        painter.text(egui::pos2(c34.x, c34.y + 13.0), egui::Align2::CENTER_CENTER, "4", egui::FontId::proportional(15.0), egui::Color32::WHITE);

        painter.add(egui::Shape::convex_polygon(
            diamond(c5, r, r),
            col5,
            if self.active_tab == NavTab::Workshop5 { active_stroke } else { normal_stroke },
        ));
        painter.text(c5, egui::Align2::CENTER_CENTER, "5", egui::FontId::proportional(16.0), egui::Color32::WHITE);

        if response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                if pos.distance(c1) < r {
                    self.active_tab = NavTab::Workshop1;
                } else if pos.distance(c2) < r {
                    self.active_tab = NavTab::Workshop2;
                } else if (pos.x - c34.x).abs() < rx34 && (pos.y - c34.y).abs() < ry34 {
                    if pos.y < c34.y {
                        self.active_tab = NavTab::Workshop3;
                    } else {
                        self.active_tab = NavTab::Workshop4;
                    }
                } else if pos.distance(c5) < r {
                    self.active_tab = NavTab::Workshop5;
                }
            }
        }

        // Workshop completion progress % bars under the 5-diamond navigator
        ui.add_space(4.0);
        let ws_colors = [
            (1_u8, "A1", col1),
            (2_u8, "A2", col2),
            (3_u8, "A3", col3),
            (4_u8, "A4", col4),
            (5_u8, "A5", col5),
        ];
        ui.columns(5, |cols| {
            for (i, (ws, tag, col)) in ws_colors.iter().enumerate() {
                let pct = self.workshop_progress_pct(*ws);
                cols[i].vertical_centered(|ui| {
                    ui.label(egui::RichText::new(format!("{tag} {pct:.0}%")).size(10.0));
                    ui.add(
                        egui::ProgressBar::new(pct / 100.0)
                            .desired_height(5.0)
                            .fill(*col),
                    );
                });
            }
        });
    }

    fn top_bar(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let lbl = Labels::new(self.project.language, self.project.project_type);
        egui::menu::bar(ui, |ui| {
            ui.menu_button(lbl.t("Fichier", "File"), |ui| {
                if ui.button(lbl.t("Nouveau (EBIOS RM FR)", "New (EBIOS RM FR)")).clicked() {
                    self.push_undo();
                    self.project = defaults::new_project("Étude EBIOS RM", ProjectProfile::EbiosRmFr);
                    self.current_file = None;
                    self.refresh_checks();
                    self.status_msg = "Nouveau projet EBIOS RM (FR)".into();
                    ui.close_menu();
                }
                if ui.button(lbl.t("Nouveau (EBIOS RM EN)", "New (EBIOS RM EN)")).clicked() {
                    self.push_undo();
                    self.project = defaults::new_project("EBIOS RM Study", ProjectProfile::EbiosRmEn);
                    self.current_file = None;
                    self.refresh_checks();
                    self.status_msg = "New EBIOS RM Project (EN)".into();
                    ui.close_menu();
                }
                if ui.button(lbl.t("Nouveau (ISO 27005 FR)", "New (ISO 27005 FR)")).clicked() {
                    self.push_undo();
                    self.project = defaults::new_project("Étude ISO 27005", ProjectProfile::Iso27005Fr);
                    self.current_file = None;
                    self.refresh_checks();
                    self.status_msg = "Nouveau projet ISO 27005 (FR)".into();
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(lbl.t("Ouvrir (.arm / .arm.json)...", "Open (.arm / .arm.json)...")).clicked() {
                    self.open_project_dialog();
                    ui.close_menu();
                }
                if !self.recent_files.is_empty() {
                    let recents = self.recent_files.clone();
                    let mut open_recent: Option<PathBuf> = None;
                    ui.menu_button(lbl.t("Fichiers récents", "Recent Files"), |ui| {
                        for r in &recents {
                            let label = std::path::Path::new(r)
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| r.clone());
                            if ui.button(label).on_hover_text(r).clicked() {
                                open_recent = Some(PathBuf::from(r));
                                ui.close_menu();
                            }
                        }
                    });
                    if let Some(p) = open_recent {
                        self.open_path(p);
                        ui.close_menu();
                    }
                }
                if let Some(auto_p) = prefs_dir().map(|d| d.join("autosave.arm.json")).filter(|p| p.exists()) {
                    if ui.button(lbl.t("Récupérer auto-sauvegarde...", "Recover Autosave...")).clicked() {
                        self.open_path(auto_p);
                        ui.close_menu();
                    }
                }
                if ui.button(lbl.t("Enregistrer JSON...", "Save JSON...")).clicked() {
                    self.save_project_dialog();
                    ui.close_menu();
                }
                if ui.button(lbl.t("Exporter XMI (.arm)...", "Export XMI (.arm)...")).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("project.arm")
                        .save_file()
                    {
                        match arm_xmi::save_project_xmi(&self.project, &path) {
                            Ok(_) => self.status_msg = "Exporté (.arm XMI)".into(),
                            Err(e) => self.status_msg = format!("Erreur: {e}"),
                        }
                    }
                    ui.close_menu();
                }
            });

            ui.menu_button(lbl.t("Importer", "Import"), |ui| {
                if ui.button("STIX 2.x JSON...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                        match arm_parsers::import_stix_json(&mut self.project, &path) {
                            Ok(st) => {
                                self.refresh_checks();
                                self.status_msg = format!("STIX importé: {:?}", st);
                            }
                            Err(e) => self.status_msg = format!("Erreur STIX: {e}"),
                        }
                    }
                    ui.close_menu();
                }
                if ui.button("Attack Flow JSON...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                        match arm_parsers::import_attack_flow_json(&mut self.project, &path) {
                            Ok(st) => {
                                self.refresh_checks();
                                self.status_msg = format!("AttackFlow importé: {:?}", st);
                            }
                            Err(e) => self.status_msg = format!("Erreur AttackFlow: {e}"),
                        }
                    }
                    ui.close_menu();
                }
                if ui.button("CSV (Type;Name;Short;Desc)...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter("CSV", &["csv", "tsv"]).pick_file() {
                        match arm_parsers::import_csv(&mut self.project, &path) {
                            Ok(st) => {
                                self.refresh_checks();
                                self.status_msg = format!("CSV importé: {:?}", st);
                            }
                            Err(e) => self.status_msg = format!("Erreur CSV: {e}"),
                        }
                    }
                    ui.close_menu();
                }
                if ui.button(lbl.t("Dossier .armlibraries...", "Load .armlibraries folder...")).clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        self.libraries = arm_xmi::load_libraries_dir(&dir);
                        self.status_msg = format!("{} bibliothèques chargées", self.libraries.len());
                    }
                    ui.close_menu();
                }
            });

            ui.menu_button(lbl.t("Exporter", "Export"), |ui| {
                if ui.button("Rapport HTML...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().set_file_name("rapport_arm.html").save_file() {
                        match arm_report::export_html(&self.project, &path) {
                            Ok(_) => self.status_msg = "Rapport HTML exporté".into(),
                            Err(e) => self.status_msg = format!("Erreur: {e}"),
                        }
                    }
                    ui.close_menu();
                }
                if ui.button("Rapport Word (.docx)...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().set_file_name("rapport_arm.docx").save_file() {
                        match arm_report::export_docx(&self.project, &path) {
                            Ok(_) => self.status_msg = "Rapport DOCX exporté".into(),
                            Err(e) => self.status_msg = format!("Erreur: {e}"),
                        }
                    }
                    ui.close_menu();
                }
                if ui.button("Rapport Markdown (.md)...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().set_file_name("rapport_arm.md").save_file() {
                        match arm_report::export_markdown(&self.project, &path) {
                            Ok(_) => self.status_msg = "Rapport Markdown exporté".into(),
                            Err(e) => self.status_msg = format!("Erreur: {e}"),
                        }
                    }
                    ui.close_menu();
                }
                if ui.button("Registre des risques (CSV)...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().set_file_name("registre_risques.csv").save_file() {
                        match arm_parsers::export_risk_register_csv(&self.project, &path) {
                            Ok(_) => self.status_msg = "CSV exporté".into(),
                            Err(e) => self.status_msg = format!("Erreur: {e}"),
                        }
                    }
                    ui.close_menu();
                }
            });

            ui.separator();
            if ui.button("FR / EN").clicked() {
                self.project.language = if self.project.language == Language::En {
                    Language::Fr
                } else {
                    Language::En
                };
                self.refresh_checks();
            }
            if ui.button(if self.dark_mode { "Clair" } else { "Sombre" }).clicked() {
                self.dark_mode = !self.dark_mode;
                self.persist_prefs();
                if self.dark_mode {
                    crate::ui_kit::apply_theme(ctx, true);
                } else {
                    apply_arm_light_theme(ctx);
                }
            }
        });
    }

    fn quick_toolbar(&mut self, ui: &mut egui::Ui) {
        let lbl = Labels::new(self.project.language, self.project.project_type);
        ui.horizontal_wrapped(|ui| {
            if ui.button(lbl.t("Nouveau...", "New...")).clicked() {
                self.wizard.open_for(self.project.profile, &self.libraries);
            }
            if ui.button(lbl.t("Ouvrir", "Open")).clicked() {
                self.open_project_dialog();
            }
            if ui.button(lbl.t("Enregistrer", "Save")).clicked() {
                self.quick_save();
            }
            ui.separator();
            if ui
                .add_enabled(!self.undo_stack.is_empty(), egui::Button::new(lbl.t("Annuler", "Undo")))
                .clicked()
            {
                self.undo();
            }
            if ui
                .add_enabled(!self.redo_stack.is_empty(), egui::Button::new(lbl.t("Rétablir", "Redo")))
                .clicked()
            {
                self.redo();
            }
            ui.separator();
            if ui.button(lbl.t("Propager liens", "Sync Links")).clicked() {
                self.push_undo();
                self.refresh_checks();
                self.status_msg = lbl.t("Liens et calculs propagés", "Links & calculations propagated").into();
            }
            if ui.button(lbl.t("Vérifier", "Check")).clicked() {
                self.refresh_checks();
                self.active_tab = NavTab::Checker;
            }
            if ui.button("Export DOCX").clicked() {
                self.export_docx_dialog();
            }
            ui.separator();
            ui.label(lbl.t("Recherche :", "Search:"));
            ui.add(
                egui::TextEdit::singleline(&mut self.global_search)
                    .hint_text(lbl.t("Rechercher dans le projet...", "Search project..."))
                    .desired_width(180.0),
            );
            if !self.global_search.is_empty() && ui.button("X").clicked() {
                self.global_search.clear();
            }
            ui.separator();
            if ui.button("Ctrl+K").on_hover_text(lbl.t("Palette de commandes (Ctrl/Cmd+K)", "Command Palette (Ctrl/Cmd+K)")).clicked() {
                self.cmd_palette_open = !self.cmd_palette_open;
                self.cmd_palette_query.clear();
            }
            let focus_lbl = if self.sidebar_visible {
                lbl.t("Focus", "Focus")
            } else {
                lbl.t("Afficher menu", "Show Sidebar")
            };
            if ui.selectable_label(!self.sidebar_visible, focus_lbl)
                .on_hover_text(lbl.t("Masquer/Afficher le panneau gauche (Ctrl/Cmd+B)", "Toggle Sidebar (Ctrl/Cmd+B)"))
                .clicked()
            {
                self.sidebar_visible = !self.sidebar_visible;
            }
        });
    }

    fn show_global_search_results(&mut self, ui: &mut egui::Ui) {
        let q = self.global_search.trim().to_lowercase();
        if q.is_empty() {
            return;
        }
        let lbl = Labels::new(self.project.language, self.project.project_type);
        let matches = |name: &str, short: &str, desc: &str| -> bool {
            name.to_lowercase().contains(&q)
                || short.to_lowercase().contains(&q)
                || desc.to_lowercase().contains(&q)
        };

        let mut hits: Vec<(String, String, NavTab, usize)> = Vec::new();
        for m in &self.project.missions {
            if matches(&m.meta.name, &m.meta.short_name, &m.meta.description) {
                hits.push((lbl.t("Mission (A1)", "Mission (W1)").into(), m.meta.name.clone(), NavTab::Workshop1, 2));
            }
        }
        for b in &self.project.business_assets {
            if matches(&b.meta.name, &b.meta.short_name, &b.meta.description) {
                hits.push((lbl.business_assets().into(), b.meta.name.clone(), NavTab::Workshop1, 3));
            }
        }
        for s in &self.project.supporting_assets {
            if matches(&s.meta.name, &s.meta.short_name, &s.meta.description) {
                hits.push((lbl.t("Bien support (A1)", "Supporting Asset (W1)").into(), s.meta.name.clone(), NavTab::Workshop1, 4));
            }
        }
        for f in &self.project.feared_events {
            if matches(&f.meta.name, &f.meta.short_name, &f.meta.description) {
                hits.push((lbl.feared_events().into(), f.meta.name.clone(), NavTab::Workshop1, 5));
            }
        }
        for sm in &self.project.security_measures {
            if matches(&sm.meta.name, &sm.meta.short_name, &sm.meta.description) {
                hits.push((lbl.t("Mesure (A1)", "Measure (W1)").into(), sm.meta.name.clone(), NavTab::Workshop1, 6));
            }
        }
        for r in &self.project.roto_pairs {
            if matches(&r.meta.name, &r.meta.short_name, &r.justification) {
                hits.push((lbl.t("Couple SR/OV (A2)", "ROTO (W2)").into(), r.meta.name.clone(), NavTab::Workshop2, 0));
            }
        }
        for ro in &self.project.risk_origins {
            if matches(&ro.meta.name, &ro.meta.short_name, &ro.meta.description) {
                hits.push((lbl.t("Source de risque (A2)", "Risk Origin (W2)").into(), ro.meta.name.clone(), NavTab::Workshop2, 1));
            }
        }
        for to in &self.project.target_objectives {
            if matches(&to.meta.name, &to.meta.short_name, &to.meta.description) {
                hits.push((lbl.t("Objectif visé (A2)", "Target Objective (W2)").into(), to.meta.name.clone(), NavTab::Workshop2, 2));
            }
        }
        for st in &self.project.stakeholders {
            if matches(&st.meta.name, &st.meta.short_name, &st.meta.description) {
                hits.push((lbl.stakeholders().into(), st.meta.name.clone(), NavTab::Workshop3, 0));
            }
        }
        for ss in &self.project.strategic_scenarios {
            if matches(&ss.meta.name, &ss.meta.short_name, &ss.meta.description) {
                hits.push((lbl.t("Scénario strat. (A3)", "Strategic Scenario (W3)").into(), ss.meta.name.clone(), NavTab::Workshop3, 2));
            }
            for rs in &ss.risk_scenarios {
                if matches(&rs.meta.name, &rs.meta.short_name, &rs.comment) {
                    hits.push((lbl.t("Scénario risque (A4)", "Risk Scenario (W4)").into(), rs.meta.name.clone(), NavTab::Workshop4, 0));
                }
            }
        }
        for ea in &self.project.elementary_actions {
            if matches(&ea.meta.name, &ea.meta.short_name, &ea.meta.description) {
                hits.push((lbl.t("Action élém. (A4)", "Elem. Action (W4)").into(), ea.meta.name.clone(), NavTab::Workshop4, 2));
            }
        }
        for v in &self.project.vulnerabilities {
            if matches(&v.meta.name, &v.meta.short_name, &v.meta.description) {
                hits.push((lbl.t("Vulnérabilité (A4)", "Vulnerability (W4)").into(), v.meta.name.clone(), NavTab::Workshop4, 3));
            }
        }
        for rtp in &self.project.rtp_items {
            if matches(&rtp.meta.name, &rtp.meta.short_name, &rtp.comment) {
                hits.push((lbl.t("PACS / RTP (A5)", "RTP Item (W5)").into(), rtp.meta.name.clone(), NavTab::Workshop5, 0));
            }
        }
        for ver in &self.project.versions {
            if matches(&ver.name, &ver.creation_date, &ver.description) {
                hits.push((lbl.t("Version", "Version").into(), ver.name.clone(), NavTab::VersionsHelp, 0));
            }
        }

        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(format!(
                    "{} ({})",
                    lbl.t("Résultats de recherche", "Search Results"),
                    hits.len()
                ));
                if ui.button(lbl.t("Fermer", "Close")).clicked() {
                    self.global_search.clear();
                }
            });
            if hits.is_empty() {
                ui.label(lbl.t("Aucun élément correspondant.", "No matching items found."));
            } else {
                egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                    for (cat, name, tab, sub) in hits.into_iter().take(40) {
                        if ui.selectable_label(false, format!("[{cat}] {name}")).clicked() {
                            self.open_or_focus_tab(&name, tab, sub);
                        }
                    }
                });
            }
        });
        ui.add_space(6.0);
    }
}

pub fn section_header(ui: &mut egui::Ui, title: &str) {
    let rect = ui.allocate_space(egui::vec2(ui.available_width(), 24.0)).1;
    ui.painter().rect_filled(rect, 2.0, egui::Color32::from_rgb(18, 56, 92));
    ui.painter().text(
        egui::pos2(rect.min.x + 10.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(13.0),
        egui::Color32::WHITE,
    );
    ui.add_space(4.0);
}

impl eframe::App for ArmApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_zoom_factor(self.ui_zoom);

        let dirty = self.is_dirty();
        let wanted_title = if dirty {
            format!("* Nexus Risk 3.4.0 — {}", self.project.name)
        } else {
            format!("Nexus Risk 3.4.0 — {}", self.project.name)
        };
        if wanted_title != self.last_window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(wanted_title.clone()));
            self.last_window_title = wanted_title;
        }
        if dirty && self.last_autosave.elapsed().as_secs() >= 60 {
            if let Some(dir) = prefs_dir() {
                let _ = std::fs::create_dir_all(&dir);
                let _ = arm_xmi::save_project_json(&self.project, &dir.join("autosave.arm.json"));
            }
            self.last_autosave = std::time::Instant::now();
        }

        // Global keyboard shortcuts (Cmd/Ctrl + K, B, S, Z, Shift+Z)
        let (k_pressed, b_pressed, s_pressed, z_pressed, shift_z_pressed) = ctx.input(|i| {
            let cmd = i.modifiers.command || i.modifiers.ctrl;
            (
                cmd && i.key_pressed(egui::Key::K),
                cmd && i.key_pressed(egui::Key::B),
                cmd && i.key_pressed(egui::Key::S),
                cmd && !i.modifiers.shift && i.key_pressed(egui::Key::Z),
                cmd && i.modifiers.shift && i.key_pressed(egui::Key::Z),
            )
        });
        if k_pressed {
            self.cmd_palette_open = !self.cmd_palette_open;
            self.cmd_palette_query.clear();
        }
        if b_pressed {
            self.sidebar_visible = !self.sidebar_visible;
        }
        if s_pressed {
            self.quick_save();
            self.audit_log.push(format!("Enregistrement du projet '{}'", self.project.name));
        }
        if shift_z_pressed {
            self.redo();
        } else if z_pressed {
            self.undo();
        }

        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            self.top_bar(ctx, ui);
            ui.separator();
            self.quick_toolbar(ui);
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let dirty_tag = if self.is_dirty() { " *" } else { "" };
                ui.label(format!("Projet: {}{}", self.project.name, dirty_tag));
                ui.separator();
                let alert_rgb = if self.checker_problems.is_empty() {
                    [46, 125, 50]
                } else {
                    [229, 57, 53]
                };
                if ui.add(egui::Button::new(
                    egui::RichText::new(format!("{} alertes", self.checker_problems.len()))
                        .size(11.5)
                        .color(egui::Color32::WHITE)
                        .strong(),
                ).fill(egui::Color32::from_rgb(alert_rgb[0], alert_rgb[1], alert_rgb[2]))).clicked() {
                    self.refresh_checks();
                    self.alert_popover_open = !self.alert_popover_open;
                }
                ui.separator();
                ui.label(format!("{} bibliothèques", self.libraries.len()));
                ui.separator();
                ui.label("Zoom:");
                for &(z, z_lbl) in &[(0.90_f32, "90%"), (1.0_f32, "100%"), (1.15_f32, "115%"), (1.30_f32, "130%")] {
                    if ui.selectable_label((self.ui_zoom - z).abs() < 0.02, z_lbl).clicked() {
                        self.ui_zoom = z;
                        self.persist_prefs();
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(&self.status_msg);
                });
            });
        });

        let lbl = Labels::new(self.project.language, self.project.project_type);
        if self.sidebar_visible {
            let panel_resp = egui::SidePanel::left("nav_panel")
                .resizable(true)
                .default_width(self.sidebar_width)
                .width_range(230.0..=440.0)
                .show(ctx, |ui| {
                let inner_w = (ui.available_width() - 4.0).max(200.0);
                // Pinned static header (never scrolls away under the toolbar!)
                ui.horizontal(|ui| {
                    if crate::ui_kit::tab_pill(ui, self.active_tab == NavTab::Overview, lbl.t("Projets", "Projects")).clicked() {
                        self.open_or_focus_tab(lbl.t("Vue d'ensemble", "Overview"), NavTab::Overview, 0);
                    }
                    let in_ws = matches!(
                        self.active_tab,
                        NavTab::Workshop1 | NavTab::Workshop2 | NavTab::Workshop3 | NavTab::Workshop4 | NavTab::Workshop5
                    );
                    if crate::ui_kit::tab_pill(ui, in_ws, lbl.t("Ateliers", "Workshops")).clicked() && !in_ws {
                        self.open_or_focus_tab(lbl.t("Objectifs et cadre temporel", "Objectives & Timeframe"), NavTab::Workshop1, 0);
                    }
                    if crate::ui_kit::tab_pill(ui, self.active_tab == NavTab::Reports, lbl.t("Rapports", "Reports")).clicked() {
                        self.open_or_focus_tab(lbl.t("Rapports & Exports", "Reports & Exports"), NavTab::Reports, 0);
                    }
                });
                ui.separator();

                self.draw_diamond_nav(ui, inner_w);
                if ui.add_sized(
                    egui::vec2(inner_w, 24.0),
                    egui::Button::new(lbl.t("Gérer les versions", "Manage Versions")).truncate(),
                ).clicked() {
                    self.open_or_focus_tab(lbl.t("Versions & Aide", "Versions & Help"), NavTab::VersionsHelp, 0);
                }
                ui.separator();

                let (ws_title, ws_col) = match self.active_tab {
                    NavTab::Workshop1 => (lbl.t("1 - Cadrage et socle de sécurité", "1 - Scope & Security Base"), crate::ui_kit::WS_COLORS[0]),
                    NavTab::Workshop2 => (lbl.t("2 - Sources de risque", "2 - Risk Origins"), crate::ui_kit::WS_COLORS[1]),
                    NavTab::Workshop3 => (lbl.t("3 - Scénarios stratégiques", "3 - Strategic Scenarios"), crate::ui_kit::WS_COLORS[2]),
                    NavTab::Workshop4 => (lbl.t("4 - Scénarios opérationnels", "4 - Operational Scenarios"), crate::ui_kit::WS_COLORS[3]),
                    NavTab::Workshop5 => (lbl.t("5 - Traitement du risque", "5 - Risk Treatment"), crate::ui_kit::WS_COLORS[4]),
                    _ => (lbl.t("Navigation ARM", "ARM Navigation"), crate::ui_kit::NAVY),
                };
                let rect = ui.allocate_space(egui::vec2(inner_w, 24.0)).1;
                ui.painter().rect_filled(rect, 3.0, ws_col);
                ui.painter().text(
                    egui::pos2(rect.min.x + 8.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    ws_title,
                    egui::FontId::proportional(12.5),
                    egui::Color32::WHITE,
                );
                ui.add_space(4.0);

                // Strict vertical-only scroll area for the workshop accordion & bottom nav
                egui::ScrollArea::vertical()
                    .id_salt("sidebar_accordion_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                    let inner_w = (ui.available_width() - 4.0).max(180.0);
                    ui.set_max_width(inner_w);

                let dark = ui.visuals().dark_mode;
                let acc_btn = |ui: &mut egui::Ui, active: bool, title: &str| -> bool {
                    let bg = if active {
                        ws_col
                    } else if dark {
                        egui::Color32::from_rgb(34, 42, 56)
                    } else {
                        egui::Color32::from_rgb(214, 219, 226)
                    };
                    let fg = if active {
                        egui::Color32::WHITE
                    } else if dark {
                        egui::Color32::from_rgb(216, 224, 236)
                    } else {
                        egui::Color32::from_rgb(30, 41, 59)
                    };
                    ui.add_sized(
                        egui::vec2(inner_w, 24.0),
                        egui::Button::new(egui::RichText::new(title).color(fg).strong().size(12.0))
                            .fill(bg)
                            .truncate(),
                    ).clicked()
                };
                let listbox = |ui: &mut egui::Ui, add_fn: &mut dyn FnMut(&mut egui::Ui)| {
                    let lb_bg = if dark { egui::Color32::from_rgb(26, 33, 44) } else { egui::Color32::from_rgb(207, 217, 230) };
                    let lb_border = if dark { egui::Color32::from_rgb(56, 68, 86) } else { egui::Color32::from_rgb(176, 190, 208) };
                    let lb_inner_w = (inner_w - 14.0).max(140.0);
                    egui::Frame::new()
                        .fill(lb_bg)
                        .stroke(egui::Stroke::new(1.0_f32, lb_border))
                        .corner_radius(3.0)
                        .inner_margin(egui::Margin::same(5))
                        .show(ui, |ui| {
                            ui.set_width(lb_inner_w);
                            ui.set_max_width(lb_inner_w);
                            add_fn(ui);
                        });
                };

                if self.active_tab == NavTab::Workshop1 {
                    if acc_btn(ui, self.ws1_accordion == 0, lbl.t("Définir le cadre de l'étude", "Define Study Scope")) {
                        self.ws1_accordion = 0;
                    }
                    if self.ws1_accordion == 0 {
                        let t0 = lbl.t("Définir les objectifs et le cadre temporel", "Objectives & Timeframe");
                        let t1 = lbl.t("Planifier les ateliers", "Plan Workshops");
                        let mut sub = self.ws1_subtab;
                        let mut open_t: Option<(&str, usize)> = None;
                        listbox(ui, &mut |ui| {
                            if crate::ui_kit::sidebar_item(ui, sub == 0, t0, ws_col) {
                                sub = 0;
                                open_t = Some((t0, 0));
                            }
                            if crate::ui_kit::sidebar_item(ui, sub == 1, t1, ws_col) {
                                sub = 1;
                                open_t = Some((t1, 1));
                            }
                        });
                        if let Some((title, idx)) = open_t {
                            self.open_or_focus_tab(title, NavTab::Workshop1, idx);
                        }
                    }

                    if acc_btn(ui, self.ws1_accordion == 1, lbl.t("Définir le périmètre métier et technique", "Define Business & Technical Scope")) {
                        self.ws1_accordion = 1;
                    }
                    if self.ws1_accordion == 1 {
                        ui.allocate_ui(egui::vec2(inner_w, 18.0), |ui| {
                            ui.add(egui::Label::new(egui::RichText::new(lbl.t("Préparer les besoins de sécurité", "Prepare security needs")).strong().size(11.5)).truncate());
                        });
                        listbox(ui, &mut |ui| {
                            let t_crit = lbl.t("Critères de sécurité", "Security Criteria");
                            if crate::ui_kit::sidebar_item_icon(ui, self.ws1_subtab == 7, crate::ui_kit::ArmIcon::Book, ws_col, t_crit, ws_col) {
                                self.open_or_focus_tab(t_crit, NavTab::Workshop1, 7);
                            }
                            let t_scale = lbl.t("Échelles de besoin de sécurité", "Security Need Scales");
                            if crate::ui_kit::sidebar_item_icon(ui, false, crate::ui_kit::ArmIcon::Scale, ws_col, t_scale, ws_col) {
                                self.selected_scale = ScaleKind::SecurityNeed;
                                self.open_or_focus_tab(t_scale, NavTab::ScalesMatrices, 0);
                            }
                        });
                        ui.allocate_ui(egui::vec2(inner_w, 18.0), |ui| {
                            ui.add(egui::Label::new(egui::RichText::new(lbl.t("Préparer valeurs métier et biens supports", "Prepare business & supporting assets")).strong().size(11.5)).truncate());
                        });
                        listbox(ui, &mut |ui| {
                            for (sub, icon, txt) in [
                                (8, crate::ui_kit::ArmIcon::Folder, lbl.t("Natures de valeur métier", "Business Asset Natures")),
                                (3, crate::ui_kit::ArmIcon::Asset, lbl.business_assets()),
                                (9, crate::ui_kit::ArmIcon::Folder, lbl.t("Catégories de bien support", "Supporting Asset Categories")),
                                (4, crate::ui_kit::ArmIcon::Server, lbl.t("Biens supports", "Supporting Assets")),
                                (10, crate::ui_kit::ArmIcon::Person, lbl.t("Responsables (Depositaries)", "Owners (Depositaries)")),
                            ] {
                                if crate::ui_kit::sidebar_item_icon(ui, self.ws1_subtab == sub, icon, ws_col, txt, ws_col) {
                                    self.open_or_focus_tab(txt, NavTab::Workshop1, sub);
                                }
                            }
                        });
                        let t_mis = lbl.t("Identifier les missions", "Identify Missions");
                        if ui.button(t_mis).clicked() {
                            self.open_or_focus_tab(t_mis, NavTab::Workshop1, 2);
                        }
                    }

                    if acc_btn(ui, self.ws1_accordion == 2, lbl.t("Identifier les évènements redoutés", "Identify Feared Events")) {
                        self.ws1_accordion = 2;
                    }
                    if self.ws1_accordion == 2 {
                        listbox(ui, &mut |ui| {
                            let t_sev = lbl.t("Échelle de gravité", "Severity Scale");
                            if crate::ui_kit::sidebar_item_icon(ui, false, crate::ui_kit::ArmIcon::Scale, ws_col, t_sev, ws_col) {
                                self.selected_scale = ScaleKind::Severity;
                                self.open_or_focus_tab(t_sev, NavTab::ScalesMatrices, 0);
                            }
                            let t_imp = lbl.t("Impacts & Catégories", "Impacts & Categories");
                            if crate::ui_kit::sidebar_item_icon(ui, self.ws1_subtab == 11, crate::ui_kit::ArmIcon::Bomb, ws_col, t_imp, ws_col) {
                                self.open_or_focus_tab(t_imp, NavTab::Workshop1, 11);
                            }
                            let t_fe = lbl.feared_events();
                            if crate::ui_kit::sidebar_item_icon(ui, self.ws1_subtab == 5, crate::ui_kit::ArmIcon::Bomb, ws_col, t_fe, ws_col) {
                                self.open_or_focus_tab(t_fe, NavTab::Workshop1, 5);
                            }
                        });
                    }

                    if acc_btn(ui, self.ws1_accordion == 3, lbl.t("Déterminer le socle de sécurité", "Determine Security Baseline")) {
                        self.ws1_accordion = 3;
                    }
                    if self.ws1_accordion == 3 {
                        listbox(ui, &mut |ui| {
                            let t_meas = lbl.t("Mesures de sécurité", "Security Measures");
                            if crate::ui_kit::sidebar_item_icon(ui, self.ws1_subtab == 6, crate::ui_kit::ArmIcon::Shield, ws_col, t_meas, ws_col) {
                                self.open_or_focus_tab(t_meas, NavTab::Workshop1, 6);
                            }
                        });
                        let t_ref = lbl.t("Évaluer l'état d'application des référentiels", "Evaluate Reference Standards");
                        if ui.button(t_ref).clicked() {
                            self.open_or_focus_tab(t_ref, NavTab::Workshop1, 12);
                        }
                    }
                    ui.separator();
                } else if self.active_tab == NavTab::Workshop2 {
                    if acc_btn(ui, self.ws2_accordion == 0, lbl.t("Identifier les sources de risque", "Identify Risk Origins")) {
                        self.ws2_accordion = 0;
                    }
                    if self.ws2_accordion == 0 {
                        listbox(ui, &mut |ui| {
                            for (sub, icon, txt) in [
                                (1, crate::ui_kit::ArmIcon::Origin, lbl.t("Sources de risque", "Risk Origins")),
                                (2, crate::ui_kit::ArmIcon::Target, lbl.t("Objectifs visés", "Target Objectives")),
                                (3, crate::ui_kit::ArmIcon::Target, lbl.t("États finaux recherchés", "Desired End States")),
                            ] {
                                if crate::ui_kit::sidebar_item_icon(ui, self.ws2_subtab == sub, icon, ws_col, txt, ws_col) {
                                    self.open_or_focus_tab(txt, NavTab::Workshop2, sub);
                                }
                            }
                        });
                    }
                    if acc_btn(ui, self.ws2_accordion == 1, lbl.t("Évaluer les couples SR/OV", "Evaluate ROTO Pairs")) {
                        self.ws2_accordion = 1;
                    }
                    if self.ws2_accordion == 1 {
                        listbox(ui, &mut |ui| {
                            let t_roto = lbl.t("Couples SR/OV (ROTO)", "ROTO Pairs");
                            if crate::ui_kit::sidebar_item_icon(ui, self.ws2_subtab == 0, crate::ui_kit::ArmIcon::Matrix, ws_col, t_roto, ws_col) {
                                self.open_or_focus_tab(t_roto, NavTab::Workshop2, 0);
                            }
                            let t_rel = lbl.t("Échelle de pertinence", "Relevance Scale");
                            if crate::ui_kit::sidebar_item_icon(ui, false, crate::ui_kit::ArmIcon::Scale, ws_col, t_rel, ws_col) {
                                self.selected_scale = ScaleKind::Relevance;
                                self.open_or_focus_tab(t_rel, NavTab::ScalesMatrices, 0);
                            }
                            let t_cat = lbl.t("Catalogues & Modes opératoires", "Catalogs & Operating Modes");
                            if crate::ui_kit::sidebar_item_icon(ui, self.ws2_subtab == 4, crate::ui_kit::ArmIcon::Book, ws_col, t_cat, ws_col) {
                                self.open_or_focus_tab(t_cat, NavTab::Workshop2, 4);
                            }
                        });
                    }
                    ui.separator();
                } else if self.active_tab == NavTab::Workshop3 {
                    if acc_btn(ui, self.ws3_accordion == 0, lbl.t("Cartographier l'écosystème", "Map the Ecosystem")) {
                        self.ws3_accordion = 0;
                    }
                    if self.ws3_accordion == 0 {
                        listbox(ui, &mut |ui| {
                            let t_st = lbl.stakeholders();
                            if crate::ui_kit::sidebar_item_icon(ui, self.ws3_subtab == 0, crate::ui_kit::ArmIcon::Person, ws_col, t_st, ws_col) {
                                self.open_or_focus_tab(t_st, NavTab::Workshop3, 0);
                            }
                            let t_rad = lbl.t("Radar Écosystème (Danger)", "Ecosystem Danger Radar");
                            if crate::ui_kit::sidebar_item_icon(ui, self.ws3_subtab == 1, crate::ui_kit::ArmIcon::Target, ws_col, t_rad, ws_col) {
                                self.open_or_focus_tab(t_rad, NavTab::Workshop3, 1);
                            }
                            let t_sc = lbl.t("Échelles Danger / Exposition", "Danger / Exposure Scales");
                            if crate::ui_kit::sidebar_item_icon(ui, false, crate::ui_kit::ArmIcon::Scale, ws_col, t_sc, ws_col) {
                                self.selected_scale = ScaleKind::Danger;
                                self.open_or_focus_tab(t_sc, NavTab::ScalesMatrices, 0);
                            }
                        });
                    }
                    if acc_btn(ui, self.ws3_accordion == 1, lbl.t("Élaborer les scénarios stratégiques", "Develop Strategic Scenarios")) {
                        self.ws3_accordion = 1;
                    }
                    if self.ws3_accordion == 1 {
                        listbox(ui, &mut |ui| {
                            let t_ss = lbl.t("Scénarios stratégiques (Graphe)", "Strategic Scenarios (Canvas)");
                            if crate::ui_kit::sidebar_item_icon(ui, self.ws3_subtab == 2, crate::ui_kit::ArmIcon::Graph, ws_col, t_ss, ws_col) {
                                self.open_or_focus_tab(t_ss, NavTab::Workshop3, 2);
                            }
                        });
                    }
                    ui.separator();
                } else if self.active_tab == NavTab::Workshop4 {
                    if acc_btn(ui, self.ws4_accordion == 0, lbl.t("Élaborer les scénarios opérationnels", "Develop Operational Scenarios")) {
                        self.ws4_accordion = 0;
                    }
                    if self.ws4_accordion == 0 {
                        listbox(ui, &mut |ui| {
                            for (sub, icon, txt) in [
                                (0, crate::ui_kit::ArmIcon::Graph, lbl.t("Scénarios opérationnels", "Operational Scenarios")),
                                (2, crate::ui_kit::ArmIcon::Origin, lbl.t("Actions élémentaires", "Elementary Actions")),
                                (3, crate::ui_kit::ArmIcon::Bomb, lbl.t("Vulnérabilités (CVE)", "Vulnerabilities")),
                            ] {
                                if crate::ui_kit::sidebar_item_icon(ui, self.ws4_subtab == sub, icon, ws_col, txt, ws_col) {
                                    self.open_or_focus_tab(txt, NavTab::Workshop4, sub);
                                }
                            }
                        });
                    }
                    if acc_btn(ui, self.ws4_accordion == 1, lbl.t("Évaluer les risques", "Assess Risks")) {
                        self.ws4_accordion = 1;
                    }
                    if self.ws4_accordion == 1 {
                        listbox(ui, &mut |ui| {
                            let t_mat = lbl.t("Matrice des risques (G x V)", "Risk Matrix (S x L)");
                            if crate::ui_kit::sidebar_item_icon(ui, self.ws4_subtab == 1, crate::ui_kit::ArmIcon::Matrix, ws_col, t_mat, ws_col) {
                                self.open_or_focus_tab(t_mat, NavTab::Workshop4, 1);
                            }
                        });
                    }
                    ui.separator();
                } else if self.active_tab == NavTab::Workshop5 {
                    if acc_btn(ui, self.ws5_accordion == 0, lbl.t("Définir le plan de traitement", "Define Treatment Plan")) {
                        self.ws5_accordion = 0;
                    }
                    if self.ws5_accordion == 0 {
                        listbox(ui, &mut |ui| {
                            let t_rtp = lbl.t("Plan d'action (PACS / RTP)", "Action Plan (RTP)");
                            if crate::ui_kit::sidebar_item_icon(ui, self.ws5_subtab == 0, crate::ui_kit::ArmIcon::Shield, ws_col, t_rtp, ws_col) {
                                self.open_or_focus_tab(t_rtp, NavTab::Workshop5, 0);
                            }
                        });
                    }
                    if acc_btn(ui, self.ws5_accordion == 1, lbl.t("Évaluer les risques résiduels", "Assess Residual Risks")) {
                        self.ws5_accordion = 1;
                    }
                    if self.ws5_accordion == 1 {
                        listbox(ui, &mut |ui| {
                            let t_res = lbl.t("Évaluation du risque résiduel", "Residual Risk Evaluation");
                            if crate::ui_kit::sidebar_item_icon(ui, self.ws5_subtab == 1, crate::ui_kit::ArmIcon::Check, ws_col, t_res, ws_col) {
                                self.open_or_focus_tab(t_res, NavTab::Workshop5, 1);
                            }
                        });
                    }
                    ui.separator();
                }

                let nav_items = [
                    (NavTab::Overview, lbl.t("Vue d'ensemble", "Overview")),
                    (NavTab::KnowledgeBases, lbl.t("Bibliothèques (.armlibraries)", "Knowledge Libraries")),
                    (NavTab::ScalesMatrices, lbl.t("Échelles & Matrices", "Scales & Matrices")),
                    (NavTab::Checker, lbl.t("Vérification du projet", "Project Checker")),
                    (NavTab::Reports, lbl.t("Rapports & Exports", "Reports & Exports")),
                    (NavTab::VersionsHelp, lbl.t("Versions & Aide", "Versions & Help")),
                ];
                for (tab, label) in nav_items {
                    if crate::ui_kit::sidebar_item(ui, self.active_tab == tab, label, crate::ui_kit::NAVY) {
                        self.open_or_focus_tab(label, tab, 0);
                    }
                }
                });
            });

            let new_w = panel_resp.response.rect.width().clamp(230.0, 440.0);
            if (new_w - self.sidebar_width).abs() > 1.0 {
                self.sidebar_width = new_w;
                if ctx.input(|i| i.pointer.any_released()) {
                    self.persist_prefs();
                }
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if !self.open_tabs.is_empty() {
                let mut to_activate: Option<usize> = None;
                let mut to_close: Option<usize> = None;
                let mut close_others: Option<usize> = None;
                let mut close_all = false;
                let dark_tabs = ui.visuals().dark_mode;
                let bar_bg = if dark_tabs { egui::Color32::from_rgb(22, 28, 38) } else { egui::Color32::from_rgb(232, 237, 245) };
                let bar_border = if dark_tabs { egui::Color32::from_rgb(56, 68, 86) } else { crate::ui_kit::BORDER };
                egui::Frame::new()
                    .fill(bar_bg)
                    .stroke(egui::Stroke::new(1.0_f32, bar_border))
                    .inner_margin(egui::Margin::symmetric(6, 4))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let avail_tabs_w = (ui.available_width() - 68.0).max(120.0);
                            egui::ScrollArea::horizontal()
                                .id_salt("open_tabs_bar")
                                .max_width(avail_tabs_w)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        for (idx, ot) in self.open_tabs.iter().enumerate() {
                                            let is_active = idx == self.active_open_tab
                                                && self.active_tab == ot.tab;
                                            let bg = if is_active {
                                                if dark_tabs { egui::Color32::from_rgb(38, 52, 74) } else { egui::Color32::WHITE }
                                            } else if dark_tabs {
                                                egui::Color32::from_rgb(28, 35, 46)
                                            } else {
                                                egui::Color32::from_rgb(218, 226, 238)
                                            };
                                            let fg = if is_active {
                                                if dark_tabs { egui::Color32::WHITE } else { crate::ui_kit::NAVY }
                                            } else if dark_tabs {
                                                egui::Color32::from_rgb(190, 202, 218)
                                            } else {
                                                egui::Color32::from_rgb(55, 65, 81)
                                            };
                                            let tab_border = if is_active {
                                                if dark_tabs { crate::ui_kit::NAVY_LIGHT } else { crate::ui_kit::NAVY }
                                            } else {
                                                bar_border
                                            };
                                            egui::Frame::new()
                                                .fill(bg)
                                                .stroke(egui::Stroke::new(1.0_f32, tab_border))
                                                .corner_radius(4.0)
                                                .inner_margin(egui::Margin::symmetric(8, 3))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        let tab_resp = ui.add(
                                                            egui::Label::new(
                                                                egui::RichText::new(&ot.title)
                                                                    .color(fg)
                                                                    .size(12.0)
                                                                    .strong(),
                                                            )
                                                            .sense(egui::Sense::click()),
                                                        );
                                                        if tab_resp.clicked() {
                                                            to_activate = Some(idx);
                                                        }
                                                        if tab_resp.middle_clicked() {
                                                            to_close = Some(idx);
                                                        }
                                                        tab_resp.context_menu(|ui| {
                                                            if ui.button(lbl.t("Fermer", "Close")).clicked() {
                                                                to_close = Some(idx);
                                                                ui.close_menu();
                                                            }
                                                            if ui.button(lbl.t("Fermer les autres", "Close Others")).clicked() {
                                                                close_others = Some(idx);
                                                                ui.close_menu();
                                                            }
                                                            if ui.button(lbl.t("Tout fermer", "Close All")).clicked() {
                                                                close_all = true;
                                                                ui.close_menu();
                                                            }
                                                        });
                                                        let close_btn = ui.add(
                                                            egui::Button::new(
                                                                egui::RichText::new("x").color(fg).size(11.0),
                                                            )
                                                            .frame(false),
                                                        );
                                                        if close_btn.clicked() {
                                                            to_close = Some(idx);
                                                        }
                                                    });
                                                });
                                        }
                                    });
                                });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.menu_button(format!("▾ ({})", self.open_tabs.len()), |ui| {
                                    for (idx, ot) in self.open_tabs.iter().enumerate() {
                                        if ui.selectable_label(idx == self.active_open_tab, &ot.title).clicked() {
                                            to_activate = Some(idx);
                                            ui.close_menu();
                                        }
                                    }
                                    ui.separator();
                                    if ui.button(lbl.t("Tout fermer", "Close All")).clicked() {
                                        close_all = true;
                                        ui.close_menu();
                                    }
                                });
                            });
                        });
                    });
                if close_all {
                    self.open_tabs.clear();
                    self.active_open_tab = 0;
                } else if let Some(keep) = close_others {
                    if let Some(tab) = self.open_tabs.get(keep).cloned() {
                        self.open_tabs = vec![tab];
                        self.active_open_tab = 0;
                        self.activate_open_tab(0);
                    }
                } else if let Some(idx) = to_close {
                    self.open_tabs.remove(idx);
                    if self.open_tabs.is_empty() {
                        self.active_open_tab = 0;
                    } else {
                        if self.active_open_tab >= self.open_tabs.len() {
                            self.active_open_tab = self.open_tabs.len() - 1;
                        } else if idx < self.active_open_tab {
                            self.active_open_tab -= 1;
                        }
                        self.activate_open_tab(self.active_open_tab);
                    }
                } else if let Some(idx) = to_activate {
                    self.activate_open_tab(idx);
                }
                ui.add_space(4.0);
            }

            if !self.global_search.trim().is_empty() {
                self.show_global_search_results(ui);
            }
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| match self.active_tab {
                NavTab::Overview => views::overview::show(self, ui),
                NavTab::Workshop1 => views::workshop1::show(self, ui),
                NavTab::Workshop2 => views::workshop2::show(self, ui),
                NavTab::Workshop3 => views::workshop3::show(self, ui),
                NavTab::Workshop4 => views::workshop4::show(self, ui),
                NavTab::Workshop5 => views::workshop5::show(self, ui),
                NavTab::KnowledgeBases => views::libraries::show(self, ui),
                NavTab::ScalesMatrices => views::scales_checker::show_scales(self, ui),
                NavTab::Checker => views::scales_checker::show_checker(self, ui),
                NavTab::Reports => views::scales_checker::show_reports(self, ui),
                NavTab::VersionsHelp => views::versions_help::show(self, ui),
            });
        });

        views::project_wizard::show_modal(self, ctx);
        self.show_command_palette(ctx);
        self.show_alert_popover(ctx);

        // Auto-snapshot Undo history on interaction completion (pointer release or Enter/Delete/Backspace)
        let should_check_undo = ctx.input(|i| {
            i.pointer.any_released()
                || i.key_pressed(egui::Key::Enter)
                || i.key_pressed(egui::Key::Delete)
                || i.key_pressed(egui::Key::Backspace)
        });
        if should_check_undo {
            if let Ok(cur_json) = serde_json::to_string(&self.project) {
                if cur_json != self.last_undo_json {
                    if let Ok(prev_proj) = serde_json::from_str::<Project>(&self.last_undo_json) {
                        if self.undo_stack.len() >= 50 {
                            self.undo_stack.remove(0);
                        }
                        self.undo_stack.push(prev_proj);
                        self.redo_stack.clear();
                        self.audit_log.push(format!(
                            "Modification détectée ({} — {} scénarios, {} actifs)",
                            self.project.name,
                            self.project.strategic_scenarios.len(),
                            self.project.business_assets.len()
                        ));
                        if self.audit_log.len() > 200 {
                            self.audit_log.remove(0);
                        }
                    }
                    arm_calc::sync_project_links(&mut self.project);
                    self.checker_problems = arm_checker::run_all_checks(&self.project);
                    self.last_undo_json = serde_json::to_string(&self.project).unwrap_or(cur_json);
                }
            }
        }
    }
}

impl ArmApp {
    fn show_alert_popover(&mut self, ctx: &egui::Context) {
        if !self.alert_popover_open {
            return;
        }
        let lbl = Labels::new(self.project.language, self.project.project_type);
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let mut jump: Option<(String, NavTab, usize, String)> = None;

        egui::Window::new(format!(
            "{} ({})",
            lbl.t("Alertes de cohérence", "Consistency Alerts"),
            self.checker_problems.len()
        ))
        .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(12.0, -34.0))
        .default_width(520.0)
        .max_height(380.0)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.small_button(lbl.t("Ouvrir la vue complète", "Open Full Checker")).clicked() {
                    self.open_or_focus_tab(lbl.t("Vérification du projet", "Project Checker"), NavTab::Checker, 0);
                    close = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(lbl.t("Fermer", "Close")).clicked() {
                        close = true;
                    }
                });
            });
            ui.separator();
            if self.checker_problems.is_empty() {
                ui.colored_label(
                    egui::Color32::from_rgb(46, 160, 80),
                    lbl.t("Aucune anomalie détectée dans le projet !", "No issues detected!"),
                );
            } else {
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    for p in &self.checker_problems {
                        let (sev_col, sev_tag) = match p.severity {
                            arm_checker::CheckSeverity::Error => (egui::Color32::from_rgb(229, 57, 53), "ERR"),
                            arm_checker::CheckSeverity::Warning => (egui::Color32::from_rgb(235, 145, 25), "AVERT"),
                            arm_checker::CheckSeverity::Info => (egui::Color32::from_rgb(59, 130, 246), "INFO"),
                        };
                        let (tab, sub, title) = match (p.workshop, p.checker_id.as_str()) {
                            (0, _) => (NavTab::ScalesMatrices, 0, lbl.t("Échelles & Matrices", "Scales & Matrices")),
                            (1, "RequiredElementsChecker") => (NavTab::Workshop1, 3, lbl.business_assets()),
                            (1, _) => (NavTab::Workshop1, 0, lbl.t("Atelier 1", "Workshop 1")),
                            (2, _) => (NavTab::Workshop2, 0, lbl.t("Couples SR/OV", "ROTO Pairs")),
                            (3, _) => (NavTab::Workshop3, 0, lbl.stakeholders()),
                            (4, _) => (NavTab::Workshop4, 0, lbl.t("Scénarios opérationnels", "Operational Scenarios")),
                            (5, "ResidualRisksChecker") => (NavTab::Workshop5, 1, lbl.t("Risque résiduel", "Residual Risk")),
                            _ => (NavTab::Workshop5, 0, lbl.t("Plan d'action (PTR)", "Action Plan (RTP)")),
                        };
                        ui.horizontal(|ui| {
                            ui.colored_label(sev_col, format!("[{sev_tag}]"));
                            let ws_tag = if p.workshop == 0 { "Éch.".to_string() } else { format!("A{}", p.workshop) };
                            let row_txt = format!("[{ws_tag}] {} — {}", p.target_name, p.message);
                            if ui.selectable_label(false, row_txt).clicked() {
                                jump = Some((title.to_string(), tab, sub, p.target_name.clone()));
                                close = true;
                            }
                        });
                    }
                });
            }
        });

        if let Some((title, tab, sub, target)) = jump {
            self.highlight_element_uuid = Some(target.clone());
            self.open_or_focus_tab(&title, tab, sub);
            self.status_msg = format!("Redirection vers : {target}");
        }
        if close {
            self.alert_popover_open = false;
        }
    }

    fn show_command_palette(&mut self, ctx: &egui::Context) {
        if !self.cmd_palette_open {
            return;
        }
        let lbl = Labels::new(self.project.language, self.project.project_type);
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));

        egui::Window::new(lbl.t("Palette de commandes (Ctrl/Cmd+K)", "Command Palette (Ctrl/Cmd+K)"))
            .collapsible(false)
            .resizable(true)
            .default_width(480.0)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 90.0))
            .show(ctx, |ui| {
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.cmd_palette_query)
                        .desired_width(f32::INFINITY)
                        .hint_text(lbl.t("Tapez un atelier, une vue ou une action...", "Type a workshop, view, or action...")),
                );
                resp.request_focus();
                ui.separator();

                let q = self.cmd_palette_query.trim().to_lowercase();
                let entries: Vec<(&str, &str, NavTab, usize)> = vec![
                    ("Atelier 1 — Objectifs et cadre temporel", "A1", NavTab::Workshop1, 0),
                    ("Atelier 1 — Valeurs métier", "A1", NavTab::Workshop1, 3),
                    ("Atelier 1 — Biens supports", "A1", NavTab::Workshop1, 4),
                    ("Atelier 1 — Événements redoutés", "A1", NavTab::Workshop1, 5),
                    ("Atelier 1 — Socle de sécurité", "A1", NavTab::Workshop1, 6),
                    ("Atelier 2 — Couples SR/OV", "A2", NavTab::Workshop2, 0),
                    ("Atelier 3 — Parties prenantes", "A3", NavTab::Workshop3, 0),
                    ("Atelier 3 — Radar Écosystème", "A3", NavTab::Workshop3, 1),
                    ("Atelier 3 — Scénarios stratégiques", "A3", NavTab::Workshop3, 2),
                    ("Atelier 4 — Scénarios opérationnels", "A4", NavTab::Workshop4, 0),
                    ("Atelier 4 — Matrice des risques", "A4", NavTab::Workshop4, 1),
                    ("Atelier 5 — Plan de traitement (PACS)", "A5", NavTab::Workshop5, 0),
                    ("Atelier 5 — Risques résiduels", "A5", NavTab::Workshop5, 1),
                    ("Vue d'ensemble du projet", "Vue", NavTab::Overview, 0),
                    ("Bibliothèques (.armlibraries)", "Bib", NavTab::KnowledgeBases, 0),
                    ("Échelles & Matrices", "Ech", NavTab::ScalesMatrices, 0),
                    ("Vérification du projet", "Check", NavTab::Checker, 0),
                    ("Rapports & Exports", "Exp", NavTab::Reports, 0),
                    ("Versions & Aide", "Ver", NavTab::VersionsHelp, 0),
                ];

                egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                    for (title, tag, tab, sub) in entries {
                        if !q.is_empty() && !title.to_lowercase().contains(&q) && !tag.to_lowercase().contains(&q) {
                            continue;
                        }
                        if ui.selectable_label(false, format!("[{tag}] {title}")).clicked() {
                            self.open_or_focus_tab(title, tab, sub);
                            close = true;
                        }
                    }
                    ui.separator();
                    if (q.is_empty() || "propager liens sync".contains(&q))
                        && ui.button(lbl.t("Propager les liens (A1 -> A5)", "Sync Links (A1 -> A5)")).clicked()
                    {
                        self.push_undo();
                        self.refresh_checks();
                        close = true;
                    }
                    if (q.is_empty() || "focus sidebar".contains(&q))
                        && ui.button(lbl.t("Basculer Mode Focus", "Toggle Focus Mode")).clicked()
                    {
                        self.sidebar_visible = !self.sidebar_visible;
                        close = true;
                    }
                    if (q.is_empty() || "sombre theme dark".contains(&q))
                        && ui.button(lbl.t("Basculer Thème Sombre / Clair", "Toggle Dark / Light Theme")).clicked()
                    {
                        self.dark_mode = !self.dark_mode;
                        self.persist_prefs();
                        crate::ui_kit::apply_theme(ctx, self.dark_mode);
                        close = true;
                    }
                });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(lbl.t("Fermer (Échap)", "Close (Esc)")).clicked() {
                        close = true;
                    }
                });
            });

        if close {
            self.cmd_palette_open = false;
        }
    }
}
