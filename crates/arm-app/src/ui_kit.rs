use eframe::egui;

pub const NAVY: egui::Color32 = egui::Color32::from_rgb(19, 56, 89);
pub const NAVY_LIGHT: egui::Color32 = egui::Color32::from_rgb(32, 78, 120);
pub const BG_CANVAS: egui::Color32 = egui::Color32::from_rgb(243, 245, 249);
pub const BG_CARD: egui::Color32 = egui::Color32::WHITE;
pub const BORDER: egui::Color32 = egui::Color32::from_rgb(212, 220, 232);
pub const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(95, 108, 126);

pub const WS_COLORS: [egui::Color32; 5] = [
    egui::Color32::from_rgb(216, 27, 96),  // W1 Magenta
    egui::Color32::from_rgb(106, 27, 154), // W2 Purple
    egui::Color32::from_rgb(0, 137, 123),  // W3 Teal
    egui::Color32::from_rgb(184, 155, 40), // W4 Gold
    egui::Color32::from_rgb(229, 57, 53),  // W5 Red
];

pub fn apply_theme(ctx: &egui::Context, dark: bool) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.window_margin = egui::Margin::same(12);

    if dark {
        let mut v = egui::Visuals::dark();
        let dark_border = egui::Color32::from_rgb(56, 68, 86);
        v.panel_fill = egui::Color32::from_rgb(20, 25, 33);
        v.window_fill = egui::Color32::from_rgb(26, 32, 42);
        v.extreme_bg_color = egui::Color32::from_rgb(15, 19, 25);
        v.faint_bg_color = egui::Color32::from_rgb(31, 38, 50);
        v.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(28, 35, 46);
        v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, dark_border);
        v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(206, 216, 230));
        v.widgets.inactive.bg_fill = egui::Color32::from_rgb(36, 44, 58);
        v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, dark_border);
        v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(220, 228, 240));
        v.widgets.hovered.bg_fill = egui::Color32::from_rgb(48, 60, 78);
        v.widgets.active.bg_fill = egui::Color32::from_rgb(56, 74, 98);
        v.selection.bg_fill = NAVY_LIGHT;
        v.selection.stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
        style.visuals = v;
    } else {
        let mut v = egui::Visuals::light();
        v.panel_fill = BG_CANVAS;
        v.window_fill = BG_CARD;
        v.extreme_bg_color = BG_CARD;
        v.faint_bg_color = egui::Color32::from_rgb(248, 250, 252);
        v.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(241, 244, 249);
        v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, BORDER);
        v.widgets.inactive.bg_fill = egui::Color32::from_rgb(232, 237, 245);
        v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, BORDER);
        v.widgets.hovered.bg_fill = egui::Color32::from_rgb(216, 226, 240);
        v.widgets.active.bg_fill = egui::Color32::from_rgb(205, 218, 236);
        v.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(15, 23, 42));
        v.selection.bg_fill = NAVY;
        v.selection.stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
        style.visuals = v;
    }
    ctx.set_style(style);
}

/// High-contrast selectable pill button (never dark-on-dark).
pub fn tab_pill(ui: &mut egui::Ui, selected: bool, label: &str) -> egui::Response {
    let dark = ui.visuals().dark_mode;
    let bg = if selected {
        if dark { NAVY_LIGHT } else { NAVY }
    } else if dark {
        egui::Color32::from_rgb(38, 46, 60)
    } else {
        egui::Color32::from_rgb(230, 236, 245)
    };
    let fg = if selected {
        egui::Color32::WHITE
    } else if dark {
        egui::Color32::from_rgb(216, 224, 236)
    } else {
        egui::Color32::from_rgb(30, 41, 59)
    };
    let btn = egui::Button::new(egui::RichText::new(label).color(fg).size(12.5))
        .fill(bg)
        .corner_radius(4.0);
    ui.add(btn)
}

/// Vector icon identifiers for sidebar navigation and editors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmIcon {
    Asset,
    Server,
    Person,
    Shield,
    Bomb,
    Target,
    Origin,
    Graph,
    Scale,
    Book,
    Folder,
    Matrix,
    Check,
}

/// Allocates a 14x14 space and draws a crisp vector shape using `ui.painter()`.
pub fn draw_icon(ui: &mut egui::Ui, icon: ArmIcon, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    let c = rect.center();
    let stroke = egui::Stroke::new(1.3_f32, color);
    let thin = egui::Stroke::new(1.0_f32, color);

    match icon {
        ArmIcon::Asset => {
            let pts = vec![
                egui::pos2(c.x, rect.min.y + 1.5),
                egui::pos2(rect.max.x - 1.5, c.y),
                egui::pos2(c.x, rect.max.y - 1.5),
                egui::pos2(rect.min.x + 1.5, c.y),
            ];
            p.add(egui::Shape::convex_polygon(pts, color.linear_multiply(0.22), stroke));
            p.circle_filled(c, 1.6, color);
        }
        ArmIcon::Server => {
            let top = egui::Rect::from_min_max(
                egui::pos2(rect.min.x + 1.5, rect.min.y + 2.0),
                egui::pos2(rect.max.x - 1.5, c.y - 0.8),
            );
            let bot = egui::Rect::from_min_max(
                egui::pos2(rect.min.x + 1.5, c.y + 0.8),
                egui::pos2(rect.max.x - 1.5, rect.max.y - 2.0),
            );
            p.rect(top, 1.5, color.linear_multiply(0.18), stroke, egui::StrokeKind::Middle);
            p.rect(bot, 1.5, color.linear_multiply(0.18), stroke, egui::StrokeKind::Middle);
            p.circle_filled(egui::pos2(top.max.x - 2.5, top.center().y), 1.0, color);
            p.circle_filled(egui::pos2(bot.max.x - 2.5, bot.center().y), 1.0, color);
        }
        ArmIcon::Person => {
            p.circle(egui::pos2(c.x, rect.min.y + 4.2), 2.4, color.linear_multiply(0.2), stroke);
            let body = egui::Rect::from_min_max(
                egui::pos2(rect.min.x + 2.5, c.y + 1.2),
                egui::pos2(rect.max.x - 2.5, rect.max.y - 1.5),
            );
            p.rect(body, 3.0, color.linear_multiply(0.2), stroke, egui::StrokeKind::Middle);
        }
        ArmIcon::Shield => {
            let pts = vec![
                egui::pos2(c.x, rect.min.y + 1.5),
                egui::pos2(rect.max.x - 2.0, rect.min.y + 3.2),
                egui::pos2(rect.max.x - 2.6, c.y + 1.8),
                egui::pos2(c.x, rect.max.y - 1.3),
                egui::pos2(rect.min.x + 2.6, c.y + 1.8),
                egui::pos2(rect.min.x + 2.0, rect.min.y + 3.2),
            ];
            p.add(egui::Shape::convex_polygon(pts, color.linear_multiply(0.2), stroke));
        }
        ArmIcon::Bomb => {
            let body_c = egui::pos2(c.x - 0.8, c.y + 1.5);
            p.circle_filled(body_c, 4.2, color);
            p.line_segment(
                [egui::pos2(body_c.x + 2.5, body_c.y - 2.8), egui::pos2(rect.max.x - 2.2, rect.min.y + 2.0)],
                stroke,
            );
            p.circle_filled(egui::pos2(rect.max.x - 2.0, rect.min.y + 2.0), 1.3, color);
        }
        ArmIcon::Target => {
            p.circle_stroke(c, 5.2, stroke);
            p.circle_stroke(c, 2.7, thin);
            p.circle_filled(c, 1.2, color);
        }
        ArmIcon::Origin => {
            let pts = vec![
                egui::pos2(c.x + 1.0, rect.min.y + 1.5),
                egui::pos2(rect.min.x + 3.2, c.y + 0.5),
                egui::pos2(c.x + 0.2, c.y + 0.5),
                egui::pos2(c.x - 1.0, rect.max.y - 1.5),
                egui::pos2(rect.max.x - 3.2, c.y - 0.5),
                egui::pos2(c.x - 0.2, c.y - 0.5),
            ];
            p.add(egui::Shape::closed_line(pts, stroke));
        }
        ArmIcon::Graph => {
            let a = egui::pos2(rect.min.x + 3.0, rect.min.y + 3.5);
            let b = egui::pos2(rect.max.x - 3.0, c.y);
            let d = egui::pos2(rect.min.x + 3.5, rect.max.y - 3.0);
            p.line_segment([a, b], thin);
            p.line_segment([d, b], thin);
            p.circle_filled(a, 1.9, color);
            p.circle_filled(b, 1.9, color);
            p.circle_filled(d, 1.9, color);
        }
        ArmIcon::Scale => {
            p.line_segment([egui::pos2(c.x, rect.min.y + 2.2), egui::pos2(c.x, rect.max.y - 2.0)], stroke);
            p.line_segment([egui::pos2(rect.min.x + 2.0, rect.min.y + 4.0), egui::pos2(rect.max.x - 2.0, rect.min.y + 4.0)], stroke);
            p.line_segment([egui::pos2(c.x - 3.0, rect.max.y - 2.0), egui::pos2(c.x + 3.0, rect.max.y - 2.0)], stroke);
            p.circle_stroke(egui::pos2(rect.min.x + 3.0, c.y + 1.2), 1.8, thin);
            p.circle_stroke(egui::pos2(rect.max.x - 3.0, c.y + 1.2), 1.8, thin);
        }
        ArmIcon::Book => {
            let r = egui::Rect::from_min_max(
                egui::pos2(rect.min.x + 2.2, rect.min.y + 1.8),
                egui::pos2(rect.max.x - 2.2, rect.max.y - 1.8),
            );
            p.rect(r, 1.5, color.linear_multiply(0.16), stroke, egui::StrokeKind::Middle);
            p.line_segment([egui::pos2(r.min.x + 2.8, r.min.y), egui::pos2(r.min.x + 2.8, r.max.y)], thin);
        }
        ArmIcon::Folder => {
            let tab = egui::Rect::from_min_max(
                egui::pos2(rect.min.x + 1.8, rect.min.y + 2.5),
                egui::pos2(c.x, rect.min.y + 5.0),
            );
            let body = egui::Rect::from_min_max(
                egui::pos2(rect.min.x + 1.8, rect.min.y + 4.4),
                egui::pos2(rect.max.x - 1.8, rect.max.y - 2.2),
            );
            p.rect_filled(tab, 1.0, color.linear_multiply(0.35));
            p.rect(body, 1.5, color.linear_multiply(0.2), stroke, egui::StrokeKind::Middle);
        }
        ArmIcon::Matrix => {
            let s = 4.2;
            let x0 = rect.min.x + 2.2;
            let y0 = rect.min.y + 2.2;
            for r in 0..2 {
                for col in 0..2 {
                    let cell = egui::Rect::from_min_size(
                        egui::pos2(x0 + col as f32 * 5.2, y0 + r as f32 * 5.2),
                        egui::vec2(s, s),
                    );
                    p.rect(cell, 1.0, color.linear_multiply(0.22), thin, egui::StrokeKind::Middle);
                }
            }
        }
        ArmIcon::Check => {
            p.circle_stroke(c, 5.4, thin);
            p.line_segment(
                [egui::pos2(rect.min.x + 4.0, c.y + 0.3), egui::pos2(c.x - 0.5, rect.max.y - 4.0)],
                stroke,
            );
            p.line_segment(
                [egui::pos2(c.x - 0.5, rect.max.y - 4.0), egui::pos2(rect.max.x - 3.6, rect.min.y + 4.2)],
                stroke,
            );
        }
    }
}

/// Sidebar navigation item with left accent bar when active and a crisp vector icon.
pub fn sidebar_item_icon(
    ui: &mut egui::Ui,
    selected: bool,
    icon: ArmIcon,
    icon_col: egui::Color32,
    label: &str,
    accent: egui::Color32,
) -> bool {
    let desired_size = egui::vec2(ui.available_width(), 26.0);
    let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let dark = ui.visuals().dark_mode;
        let bg = if selected {
            if dark { egui::Color32::from_rgb(42, 62, 88) } else { egui::Color32::from_rgb(222, 232, 246) }
        } else if response.hovered() {
            if dark { egui::Color32::from_rgb(48, 56, 68) } else { egui::Color32::from_rgb(235, 240, 248) }
        } else {
            egui::Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, 4.0, bg);
        if selected {
            let bar = egui::Rect::from_min_size(rect.min, egui::vec2(3.5, rect.height()));
            ui.painter().rect_filled(bar, 2.0, accent);
        }
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(rect.min.x + 15.0, rect.center().y),
            egui::vec2(14.0, 14.0),
        );
        let mut icon_ui = ui.new_child(egui::UiBuilder::new().max_rect(icon_rect));
        draw_icon(&mut icon_ui, icon, icon_col);
        let text_col = if selected {
            if dark { egui::Color32::from_rgb(235, 242, 252) } else { NAVY }
        } else if dark {
            egui::Color32::from_rgb(208, 216, 228)
        } else {
            egui::Color32::from_rgb(45, 55, 72)
        };
        let text_clip = rect.shrink2(egui::vec2(4.0, 0.0));
        ui.painter().with_clip_rect(text_clip).text(
            egui::pos2(rect.min.x + 28.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(12.5),
            text_col,
        );
    }
    response.clicked()
}

/// Sidebar navigation item with left accent bar when active.
pub fn sidebar_item(ui: &mut egui::Ui, selected: bool, label: &str, accent: egui::Color32) -> bool {
    let desired_size = egui::vec2(ui.available_width(), 26.0);
    let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let dark = ui.visuals().dark_mode;
        let bg = if selected {
            if dark { egui::Color32::from_rgb(42, 62, 88) } else { egui::Color32::from_rgb(222, 232, 246) }
        } else if response.hovered() {
            if dark { egui::Color32::from_rgb(48, 56, 68) } else { egui::Color32::from_rgb(235, 240, 248) }
        } else {
            egui::Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, 4.0, bg);
        if selected {
            let bar = egui::Rect::from_min_size(rect.min, egui::vec2(3.5, rect.height()));
            ui.painter().rect_filled(bar, 2.0, accent);
        }
        let text_col = if selected {
            if dark { egui::Color32::from_rgb(235, 242, 252) } else { NAVY }
        } else if dark {
            egui::Color32::from_rgb(208, 216, 228)
        } else {
            egui::Color32::from_rgb(45, 55, 72)
        };
        let text_clip = rect.shrink2(egui::vec2(4.0, 0.0));
        ui.painter().with_clip_rect(text_clip).text(
            egui::pos2(rect.min.x + 10.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(12.5),
            text_col,
        );
    }
    response.clicked()
}

/// Signature ARM Navy section header bar with optional right-aligned toolbar actions.
pub fn section_bar(ui: &mut egui::Ui, title: &str, add_actions: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(NAVY)
        .corner_radius(3.0)
        .inner_margin(egui::Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).color(egui::Color32::WHITE).strong().size(13.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    add_actions(ui);
                });
            });
        });
    ui.add_space(6.0);
}

/// Colored pill badge for status, severity, risk level, or progress.
#[allow(dead_code)]
pub fn badge(ui: &mut egui::Ui, text: &str, rgb: [u8; 3]) {
    let bg = egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
    let luma = 0.299 * (rgb[0] as f32) + 0.587 * (rgb[1] as f32) + 0.114 * (rgb[2] as f32);
    let fg = if luma > 155.0 { egui::Color32::BLACK } else { egui::Color32::WHITE };
    egui::Frame::new()
        .fill(bg)
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).color(fg).size(11.5).strong());
        });
}

/// Clean card container with subtle border that expands to the full available width.
pub fn card(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    let dark = ui.visuals().dark_mode;
    let border_col = if dark { egui::Color32::from_rgb(58, 70, 88) } else { BORDER };
    let target_w = (ui.available_width() - 4.0).max(520.0);
    egui::Frame::new()
        .fill(ui.visuals().window_fill)
        .stroke(egui::Stroke::new(1.0_f32, border_col))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(target_w - 26.0);
            add_contents(ui);
        });
}

/// Colors for DHTMLX-style resizable data tables.
pub const TABLE_HEADER_BG: egui::Color32 = egui::Color32::from_rgb(220, 229, 242);
pub const TABLE_INDEX_BG: egui::Color32 = egui::Color32::from_rgb(212, 224, 238);
pub const TABLE_BORDER: egui::Color32 = egui::Color32::from_rgb(192, 204, 224);
pub const TABLE_ROW_SEL: egui::Color32 = egui::Color32::from_rgb(207, 224, 245);

/// Creates a resizable, striped `egui_extras::TableBuilder` that spans the full width.
pub fn data_table<'a>(ui: &'a mut egui::Ui, id: impl std::hash::Hash) -> egui_extras::TableBuilder<'a> {
    egui_extras::TableBuilder::new(ui)
        .id_salt(id)
        .striped(true)
        .resizable(true)
        .vscroll(false)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .auto_shrink([false, true])
}

/// Paints a full-cell `#DCE5F2` header cell (or dark-slate in dark mode) with crisp borders.
pub fn table_header_cell(header: &mut egui_extras::TableRow<'_, '_>, label: &str) {
    header.col(|ui| {
        let dark = ui.visuals().dark_mode;
        let bg = if dark { egui::Color32::from_rgb(36, 52, 74) } else { TABLE_HEADER_BG };
        let border = if dark { egui::Color32::from_rgb(68, 84, 108) } else { TABLE_BORDER };
        let fg = if dark { egui::Color32::from_rgb(222, 232, 248) } else { NAVY };
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, bg);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, border),
        );
        ui.painter().line_segment(
            [rect.right_top(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, border),
        );
        ui.add_space(6.0);
        ui.label(egui::RichText::new(label).strong().size(12.5).color(fg));
    });
}

/// Sort direction for clickable table column headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDir {
    None,
    Asc,
    Desc,
}

impl SortDir {
    pub fn next(self) -> Self {
        match self {
            Self::None => Self::Asc,
            Self::Asc => Self::Desc,
            Self::Desc => Self::None,
        }
    }
}

/// Clickable header cell with sort arrow (`^` / `v`) when active.
pub fn table_sortable_header_cell(
    header: &mut egui_extras::TableRow<'_, '_>,
    label: &str,
    dir: SortDir,
) -> bool {
    let mut clicked = false;
    header.col(|ui| {
        let dark = ui.visuals().dark_mode;
        let bg = if dark { egui::Color32::from_rgb(36, 52, 74) } else { TABLE_HEADER_BG };
        let border = if dark { egui::Color32::from_rgb(68, 84, 108) } else { TABLE_BORDER };
        let fg = if dark { egui::Color32::from_rgb(222, 232, 248) } else { NAVY };
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, bg);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, border),
        );
        ui.painter().line_segment(
            [rect.right_top(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, border),
        );
        let text = match dir {
            SortDir::None => label.to_string(),
            SortDir::Asc => format!("{label} ^"),
            SortDir::Desc => format!("{label} v"),
        };
        ui.add_space(6.0);
        if ui.add(egui::Label::new(egui::RichText::new(text).strong().size(12.5).color(fg)).sense(egui::Sense::click())).clicked() {
            clicked = true;
        }
    });
    clicked
}

/// Paints a `#EFF4FA` filter cell (or dark-slate in dark mode) directly beneath the header row.
pub fn table_filter_cell(
    row: &mut egui_extras::TableRow<'_, '_>,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    row.col(|ui| {
        let dark = ui.visuals().dark_mode;
        let bg = if dark { egui::Color32::from_rgb(30, 38, 50) } else { egui::Color32::from_rgb(239, 244, 250) };
        let border = if dark { egui::Color32::from_rgb(68, 84, 108) } else { TABLE_BORDER };
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, bg);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, border),
        );
        ui.painter().line_segment(
            [rect.right_top(), rect.right_bottom()],
            egui::Stroke::new(0.5_f32, border),
        );
        ui.add_space(4.0);
        add_contents(ui);
    });
}

/// Paints a `#D4E0EE` index `#` cell (or dark-slate in dark mode) with centered bold number.
pub fn table_index_cell(row: &mut egui_extras::TableRow<'_, '_>, num: usize, selected: bool) {
    row.col(|ui| {
        let dark = ui.visuals().dark_mode;
        let bg = if selected {
            if dark { egui::Color32::from_rgb(45, 72, 108) } else { TABLE_ROW_SEL }
        } else if dark {
            egui::Color32::from_rgb(32, 46, 66)
        } else {
            TABLE_INDEX_BG
        };
        let border = if dark { egui::Color32::from_rgb(68, 84, 108) } else { TABLE_BORDER };
        let fg = if dark { egui::Color32::from_rgb(210, 224, 244) } else { NAVY };
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, bg);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, border),
        );
        ui.painter().line_segment(
            [rect.right_top(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, border),
        );
        ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
            ui.label(egui::RichText::new(format!("{num}")).strong().size(12.0).color(fg));
        });
    });
}

/// Renders a data cell with subtle bottom/right grid border and optional selection tint.
pub fn table_cell(row: &mut egui_extras::TableRow<'_, '_>, selected: bool, add_contents: impl FnOnce(&mut egui::Ui)) {
    row.col(|ui| {
        let dark = ui.visuals().dark_mode;
        let rect = ui.max_rect();
        if selected {
            let sel_bg = if dark { egui::Color32::from_rgb(45, 72, 108) } else { TABLE_ROW_SEL };
            ui.painter().rect_filled(rect, 0.0, sel_bg);
        }
        let border = if dark { egui::Color32::from_rgb(60, 74, 94) } else { TABLE_BORDER };
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            egui::Stroke::new(0.5_f32, border),
        );
        ui.painter().line_segment(
            [rect.right_top(), rect.right_bottom()],
            egui::Stroke::new(0.5_f32, border),
        );
        ui.add_space(4.0);
        add_contents(ui);
    });
}

/// Context-menu / keyboard row actions for data tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RowAction {
    #[default]
    None,
    Select,
    MoveUp,
    MoveDown,
    Duplicate,
    ToggleRetained,
    Delete,
}

pub fn table_row_menu(ui: &mut egui::Ui, action: &mut RowAction) {
    if ui.button("Monter").clicked() {
        *action = RowAction::MoveUp;
        ui.close_menu();
    }
    if ui.button("Descendre").clicked() {
        *action = RowAction::MoveDown;
        ui.close_menu();
    }
    ui.separator();
    if ui.button("Dupliquer").clicked() {
        *action = RowAction::Duplicate;
        ui.close_menu();
    }
    if ui.button("Basculer Retenu").clicked() {
        *action = RowAction::ToggleRetained;
        ui.close_menu();
    }
    ui.separator();
    if ui.button(egui::RichText::new("Supprimer").color(egui::Color32::from_rgb(220, 60, 60))).clicked() {
        *action = RowAction::Delete;
        ui.close_menu();
    }
}

/// Interactive `#` index cell: click to select row, right-click for row context menu.
pub fn table_index_cell_ctx(
    row: &mut egui_extras::TableRow<'_, '_>,
    num: usize,
    selected: bool,
    action: &mut RowAction,
) {
    row.col(|ui| {
        let dark = ui.visuals().dark_mode;
        let bg = if selected {
            if dark { egui::Color32::from_rgb(45, 72, 108) } else { TABLE_ROW_SEL }
        } else if dark {
            egui::Color32::from_rgb(32, 46, 66)
        } else {
            TABLE_INDEX_BG
        };
        let border = if dark { egui::Color32::from_rgb(68, 84, 108) } else { TABLE_BORDER };
        let fg = if dark { egui::Color32::from_rgb(210, 224, 244) } else { NAVY };
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, bg);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, border),
        );
        ui.painter().line_segment(
            [rect.right_top(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, border),
        );
        let resp = ui.interact(rect, ui.id().with(("idx_ctx", num)), egui::Sense::click());
        if resp.clicked() && *action == RowAction::None {
            *action = RowAction::Select;
        }
        resp.context_menu(|ui| table_row_menu(ui, action));
        ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
            ui.label(egui::RichText::new(format!("{num}")).strong().size(12.0).color(fg));
        });
    });
}

/// Luminance-adaptive foreground text color for colored badges/matrix cells.
pub fn contrast_text_color(bg: egui::Color32) -> egui::Color32 {
    let luma = 0.299 * (bg.r() as f32) + 0.587 * (bg.g() as f32) + 0.114 * (bg.b() as f32);
    if luma > 148.0 {
        egui::Color32::from_rgb(18, 24, 34)
    } else {
        egui::Color32::WHITE
    }
}

/// Adaptive heading color readable in both Light and Dark mode.
pub fn adaptive_title_color(dark: bool) -> egui::Color32 {
    if dark {
        egui::Color32::from_rgb(147, 197, 253)
    } else {
        NAVY
    }
}

/// Returns true when the user pressed Delete or Backspace while NOT editing a text field.
pub fn delete_key_pressed(ui: &egui::Ui) -> bool {
    !ui.ctx().wants_keyboard_input()
        && ui.input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace))
}

/// Interactive data cell: click selects row, right-click opens row context menu.
pub fn table_cell_ctx(
    row: &mut egui_extras::TableRow<'_, '_>,
    selected: bool,
    action: &mut RowAction,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let row_idx = row.index();
    row.col(|ui| {
        let dark = ui.visuals().dark_mode;
        let rect = ui.max_rect();
        if selected {
            let sel_bg = if dark { egui::Color32::from_rgb(45, 72, 108) } else { TABLE_ROW_SEL };
            ui.painter().rect_filled(rect, 0.0, sel_bg);
        }
        let border = if dark { egui::Color32::from_rgb(60, 74, 94) } else { TABLE_BORDER };
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            egui::Stroke::new(0.5_f32, border),
        );
        ui.painter().line_segment(
            [rect.right_top(), rect.right_bottom()],
            egui::Stroke::new(0.5_f32, border),
        );
        ui.add_space(4.0);
        add_contents(ui);
        let resp = ui.interact(
            rect,
            ui.id().with(("cell_ctx", row_idx, rect.min.x as i32)),
            egui::Sense::click(),
        );
        if resp.clicked() && *action == RowAction::None {
            *action = RowAction::Select;
        }
        resp.context_menu(|ui| table_row_menu(ui, action));
    });
}

/// Subtle frameless delete button for table rows to avoid heavy gray chrome.
#[allow(dead_code)]
pub fn delete_button(ui: &mut egui::Ui) -> egui::Response {
    let col = if ui.visuals().dark_mode {
        egui::Color32::from_rgb(244, 114, 114)
    } else {
        egui::Color32::from_rgb(190, 50, 50)
    };
    ui.add(
        egui::Button::new(egui::RichText::new("x").color(col).strong().size(13.0))
            .frame(false),
    )
    .on_hover_text("Supprimer")
}

/// Clean DHTMLX-style single-line cell editor: frameless at rest, subtle accent border on hover/focus.
pub fn table_text_edit(ui: &mut egui::Ui, text: &mut String, hint: &str) -> egui::Response {
    let w = (ui.available_width() - 8.0).max(40.0);
    let mut te = egui::TextEdit::singleline(text)
        .desired_width(w)
        .frame(false);
    if !hint.is_empty() {
        te = te.hint_text(hint);
    }
    let resp = ui.add(te);
    if resp.has_focus() {
        let accent = if ui.visuals().dark_mode {
            egui::Color32::from_rgb(96, 165, 250)
        } else {
            NAVY
        };
        ui.painter().rect_stroke(
            resp.rect.expand(2.0),
            2.0,
            egui::Stroke::new(1.25_f32, accent),
            egui::StrokeKind::Inside,
        );
    } else if resp.hovered() {
        let hover_col = if ui.visuals().dark_mode {
            egui::Color32::from_rgb(76, 94, 120)
        } else {
            egui::Color32::from_rgb(180, 196, 218)
        };
        ui.painter().rect_stroke(
            resp.rect.expand(1.5),
            2.0,
            egui::Stroke::new(0.8_f32, hover_col),
            egui::StrokeKind::Inside,
        );
    }
    resp
}
