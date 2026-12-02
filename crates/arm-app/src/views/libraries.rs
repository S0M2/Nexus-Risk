use crate::app::ArmApp;
use crate::i18n::Labels;
use eframe::egui;

pub fn show(app: &mut ArmApp, ui: &mut egui::Ui) {
    let lbl = Labels::new(app.project.language, app.project.project_type);
    ui.heading(lbl.t("Bibliothèques de connaissances (.armlibraries)", "Knowledge Libraries (.armlibraries)"));
    ui.separator();

    if app.libraries.is_empty() {
        ui.label(lbl.t("Aucune bibliothèque chargée. Utilisez Importer -> Dossier .armlibraries.", "No libraries loaded."));
        return;
    }

    ui.horizontal(|ui| {
        ui.label(lbl.t("Rechercher :", "Search:"));
        ui.text_edit_singleline(&mut app.lib_search);
    });
    ui.add_space(6.0);

    ui.columns(2, |cols| {
        cols[0].heading(lbl.t("Bibliothèques", "Libraries"));
        egui::ScrollArea::vertical().id_salt("lib_list").max_height(520.0).show(&mut cols[0], |ui| {
            for (i, lib) in app.libraries.iter().enumerate() {
                let total_items: usize = lib.bases.iter().map(|b| b.items.len()).sum();
                let label = format!("{} ({} bases, {} items)", lib.file_name, lib.bases.len(), total_items);
                if ui.selectable_label(app.selected_lib_idx == i, label).clicked() {
                    app.selected_lib_idx = i;
                }
            }
        });

        let l_idx = app.selected_lib_idx.min(app.libraries.len() - 1);
        let lib = app.libraries[l_idx].clone();
        cols[1].heading(&lib.name);
        egui::ScrollArea::vertical().id_salt("lib_bases").max_height(520.0).show(&mut cols[1], |ui| {
            let query = app.lib_search.to_lowercase();
            for base in &lib.bases {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.strong(format!("{} [{}] ({})", base.name, base.base_type, base.items.len()));
                        if ui.button(lbl.t("Importer dans le projet", "Import into Project")).clicked() {
                            let n = arm_xmi::import_library_base_into_project(&mut app.project, base);
                            app.refresh_checks();
                            app.status_msg = format!("{} éléments importés depuis {}", n, base.name);
                        }
                    });
                    let mut shown = 0;
                    for item in &base.items {
                        if !query.is_empty() && !item.name.to_lowercase().contains(&query) && !item.description.to_lowercase().contains(&query) {
                            continue;
                        }
                        if shown >= 15 {
                            ui.label(format!("... (+{} autres)", base.items.len().saturating_sub(15)));
                            break;
                        }
                        ui.label(format!("• {}", item.name));
                        shown += 1;
                    }
                });
            }
        });
    });
}
