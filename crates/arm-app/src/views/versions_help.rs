use crate::app::ArmApp;
use crate::i18n::Labels;
use arm_model::*;
use eframe::egui;

pub fn show(app: &mut ArmApp, ui: &mut egui::Ui) {
    let lbl = Labels::new(app.project.language, app.project.project_type);
    ui.heading(lbl.t(
        "Versions du projet & Guide méthodologique",
        "Project Versions & Methodology Guide",
    ));
    ui.separator();

    show_versions_section(app, ui, &lbl);
    ui.add_space(10.0);
    show_project_diff_section(app, ui, &lbl);
    ui.add_space(14.0);
    ui.separator();
    ui.add_space(8.0);
    show_methodology_guide(ui, &lbl);
    show_audit_log(&app.audit_log, ui, &lbl);
}

fn version_type_label(vt: VersionType, lbl: &Labels) -> &'static str {
    match vt {
        VersionType::IntermediateVersion => lbl.t("Version intermédiaire", "Intermediate Version"),
        VersionType::OperationalCycle => lbl.t("Cycle opérationnel", "Operational Cycle"),
        VersionType::StrategicCycle => lbl.t("Cycle stratégique", "Strategic Cycle"),
    }
}

fn show_versions_section(app: &mut ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    ui.horizontal(|ui| {
        ui.heading(lbl.t("Historique des versions", "Version History"));
        if ui
            .button(lbl.t("+ Nouvelle version", "+ New Version"))
            .clicked()
        {
            app.push_undo();
            let next_num = app.project.versions.len() + 1;
            let default_date = if app.project.date.trim().is_empty() {
                "2026-01-01".to_string()
            } else {
                app.project.date.clone()
            };
            app.project.versions.push(Version {
                uuid: new_id(),
                name: format!("v1.{next_num}"),
                description: String::new(),
                creation_date: default_date,
                version_type: VersionType::IntermediateVersion,
            });
            app.status_msg = lbl
                .t("Nouvelle version ajoutée", "New version added")
                .into();
        }
    });

    ui.add_space(4.0);
    if app.project.versions.is_empty() {
        ui.label(lbl.t(
            "Aucune version enregistrée. Cliquez sur '+ Nouvelle version' pour figer un jalon.",
            "No versions recorded yet. Click '+ New Version' to create a milestone.",
        ));
        return;
    }

    let mut del_idx = None;
    for (idx, ver) in app.project.versions.iter_mut().enumerate() {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(lbl.t("Nom :", "Name:"));
                ui.add(egui::TextEdit::singleline(&mut ver.name).desired_width(140.0));

                ui.label(lbl.t("Type :", "Type:"));
                egui::ComboBox::from_id_salt(format!("ver_type_{idx}"))
                    .selected_text(version_type_label(ver.version_type, lbl))
                    .show_ui(ui, |ui| {
                        for vt in [
                            VersionType::IntermediateVersion,
                            VersionType::OperationalCycle,
                            VersionType::StrategicCycle,
                        ] {
                            ui.selectable_value(
                                &mut ver.version_type,
                                vt,
                                version_type_label(vt, lbl),
                            );
                        }
                    });

                ui.label(lbl.t("Date :", "Date:"));
                ui.add(egui::TextEdit::singleline(&mut ver.creation_date).desired_width(100.0));

                if ui.button(lbl.t("Suppr.", "Delete")).clicked() {
                    del_idx = Some(idx);
                }
            });

            ui.add_space(4.0);
            ui.label(lbl.t("Description / Notes de version :", "Description / Release Notes:"));
            ui.add(
                egui::TextEdit::multiline(&mut ver.description)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );
        });
        ui.add_space(4.0);
    }

    if let Some(idx) = del_idx {
        app.push_undo();
        app.project.versions.remove(idx);
        app.status_msg = lbl.t("Version supprimée", "Version deleted").into();
    }
}

fn show_project_diff_section(app: &ArmApp, ui: &mut egui::Ui, lbl: &Labels) {
    crate::ui_kit::section_bar(
        ui,
        lbl.t("Comparateur de versions (Diff vs dernière sauvegarde)", "Version Diff (Current vs Last Saved)"),
        |_ui| {},
    );
    let Ok(base) = serde_json::from_str::<Project>(&app.last_saved_json) else {
        return;
    };
    let cur = &app.project;

    let diff_names = |old: Vec<&str>, new: Vec<&str>| -> String {
        let added: Vec<&str> = new.iter().copied().filter(|x| !old.contains(x)).collect();
        let removed: Vec<&str> = old.iter().copied().filter(|x| !new.contains(x)).collect();
        let mut parts = Vec::new();
        if !added.is_empty() {
            parts.push(format!("+ {}", added.join(", ")));
        }
        if !removed.is_empty() {
            parts.push(format!("- {}", removed.join(", ")));
        }
        if parts.is_empty() { "-".to_string() } else { parts.join(" | ") }
    };

    let rows: Vec<(&str, usize, usize, String)> = vec![
        (
            lbl.business_assets(),
            base.business_assets.len(),
            cur.business_assets.len(),
            diff_names(
                base.business_assets.iter().map(|x| x.meta.name.as_str()).collect(),
                cur.business_assets.iter().map(|x| x.meta.name.as_str()).collect(),
            ),
        ),
        (
            lbl.t("Biens supports", "Supporting Assets"),
            base.supporting_assets.len(),
            cur.supporting_assets.len(),
            diff_names(
                base.supporting_assets.iter().map(|x| x.meta.name.as_str()).collect(),
                cur.supporting_assets.iter().map(|x| x.meta.name.as_str()).collect(),
            ),
        ),
        (
            lbl.feared_events(),
            base.feared_events.len(),
            cur.feared_events.len(),
            diff_names(
                base.feared_events.iter().map(|x| x.meta.name.as_str()).collect(),
                cur.feared_events.iter().map(|x| x.meta.name.as_str()).collect(),
            ),
        ),
        (
            lbl.t("Mesures de sécurité", "Security Measures"),
            base.security_measures.len(),
            cur.security_measures.len(),
            diff_names(
                base.security_measures.iter().map(|x| x.meta.name.as_str()).collect(),
                cur.security_measures.iter().map(|x| x.meta.name.as_str()).collect(),
            ),
        ),
        (
            lbl.t("Parties prenantes", "Stakeholders"),
            base.stakeholders.len(),
            cur.stakeholders.len(),
            diff_names(
                base.stakeholders.iter().map(|x| x.meta.name.as_str()).collect(),
                cur.stakeholders.iter().map(|x| x.meta.name.as_str()).collect(),
            ),
        ),
        (
            lbl.t("Scénarios stratégiques", "Strategic Scenarios"),
            base.strategic_scenarios.len(),
            cur.strategic_scenarios.len(),
            diff_names(
                base.strategic_scenarios.iter().map(|x| x.meta.name.as_str()).collect(),
                cur.strategic_scenarios.iter().map(|x| x.meta.name.as_str()).collect(),
            ),
        ),
        (
            lbl.t("Plan de traitement (PACS)", "Treatment Plan (RTP)"),
            base.rtp_items.len(),
            cur.rtp_items.len(),
            diff_names(
                base.rtp_items.iter().map(|x| x.meta.name.as_str()).collect(),
                cur.rtp_items.iter().map(|x| x.meta.name.as_str()).collect(),
            ),
        ),
    ];

    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "version_diff_table")
            .column(egui_extras::Column::initial(190.0).at_least(110.0).resizable(true))
            .column(egui_extras::Column::exact(80.0).resizable(false))
            .column(egui_extras::Column::exact(80.0).resizable(false))
            .column(egui_extras::Column::exact(70.0).resizable(false))
            .column(egui_extras::Column::remainder().at_least(180.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Catégorie", "Category"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Avant", "Before"));
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Actuel", "Current"));
                crate::ui_kit::table_header_cell(&mut header, "Delta");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Détails (+/-)", "Details (+/-)"));
            })
            .body(|mut body| {
                for (cat, before, after, details) in rows {
                    let delta = after as isize - before as isize;
                    let delta_str = if delta > 0 { format!("+{delta}") } else { format!("{delta}") };
                    body.row(28.0, |mut row| {
                        crate::ui_kit::table_cell(&mut row, false, |ui| { ui.strong(cat); });
                        crate::ui_kit::table_cell(&mut row, false, |ui| { ui.label(format!("{before}")); });
                        crate::ui_kit::table_cell(&mut row, false, |ui| { ui.label(format!("{after}")); });
                        crate::ui_kit::table_cell(&mut row, false, |ui| { ui.label(delta_str); });
                        crate::ui_kit::table_cell(&mut row, false, |ui| { ui.label(details); });
                    });
                }
            });
    });
}

fn show_methodology_guide(ui: &mut egui::Ui, lbl: &Labels) {
    ui.heading(lbl.t(
        "Guide méthodologique intégré (EBIOS RM / ISO 27005)",
        "Integrated Methodology Guide (EBIOS RM / ISO 27005)",
    ));
    ui.label(lbl.t(
        "Déroulez chaque section ci-dessous pour consulter les objectifs, entrées et sorties de chaque atelier.",
        "Expand each section below to review objectives, inputs, and outputs for every workshop.",
    ));
    ui.add_space(6.0);

    let sections: [(&str, &str); 7] = [
        (
            lbl.t("0. Principes généraux (EBIOS RM & ISO 27005)", "0. Core Principles (EBIOS RM & ISO 27005)"),
            lbl.t(
                "EBIOS Risk Manager (ANSSI) et ISO/IEC 27005 structurent l'analyse des risques cyber en 5 ateliers itératifs :\n\
                - Approche par les valeurs métier et les événements redoutés (socle de conformité).\n\
                - Approche par les menaces et les scénarios (couples SR/OV, écosystème, chemins d'attaque).\n\
                - Traitement proportionné des risques (PACS / RTP) et suivi des risques résiduels.\n\
                Conseil : utilisez 'Propager liens' régulièrement pour recalculer les gravités, pertinences, dangers et niveaux de risque.",
                "EBIOS Risk Manager (ANSSI) and ISO/IEC 27005 structure cyber risk analysis into 5 iterative workshops:\n\
                - Value-driven & feared-event approach (security baseline).\n\
                - Threat & scenario-driven approach (ROTO pairs, ecosystem danger, attack paths).\n\
                - Proportionate risk treatment (RTP) and residual risk tracking.\n\
                Tip: use 'Sync Links' regularly to recompute severities, relevance, danger scores, and risk levels.",
            ),
        ),
        (
            lbl.t("Atelier 1 — Cadrage et socle de sécurité", "Workshop 1 — Scope & Security Baseline"),
            lbl.t(
                "Objectif : délimiter le périmètre de l'étude et évaluer le socle de sécurité.\n\
                1. Définir les objectifs et le cadre temporel (cycles stratégiques et opérationnels).\n\
                2. Planifier les ateliers et les participants.\n\
                3. Identifier les missions et les valeurs métier (processus, informations).\n\
                4. Cartographier les biens supports (SI, serveurs, réseaux, locaux) liés aux valeurs métier.\n\
                5. Formuler les événements redoutés (atteintes D/I/C/T) et leur gravité.\n\
                6. Recenser les mesures de sécurité du socle et les référentiels applicables.",
                "Objective: define the study scope and assess the security baseline.\n\
                1. Set study objectives and timeframes (strategic & operational cycles).\n\
                2. Plan workshops and participants.\n\
                3. Identify missions and business assets (processes, data).\n\
                4. Map supporting assets (IT systems, servers, networks, sites) linked to business assets.\n\
                5. Define feared events (A/I/C impacts) and their severity.\n\
                6. Record baseline security measures and applicable reference standards.",
            ),
        ),
        (
            lbl.t("Atelier 2 — Sources de risque & Objectifs visés", "Workshop 2 — Risk Origins & Target Objectives"),
            lbl.t(
                "Objectif : identifier les attaquants pertinents et leurs cibles.\n\
                1. Sélectionner les sources de risque (SR : cybercriminels, États, internes, etc.).\n\
                2. Définir les objectifs visés (OV : espionnage, sabotage, rançongiciel, fraude...).\n\
                3. Former les couples SR/OV (ROTO) et les relier aux événements redoutés.\n\
                4. Évaluer Motivation, Ressources et Activité pour obtenir la Pertinence proposée.\n\
                5. Retenir les couples SR/OV les plus pertinents pour l'Atelier 3.",
                "Objective: identify relevant threat actors and their objectives.\n\
                1. Select Risk Origins (RO: cybercriminals, state-sponsored, insiders, etc.).\n\
                2. Define Target Objectives (TO: espionage, sabotage, ransomware, fraud...).\n\
                3. Build ROTO pairs and link them to feared events.\n\
                4. Assess Motivation, Resources, and Activity to compute Proposed Relevance.\n\
                5. Retain the most relevant ROTO pairs for Workshop 3.",
            ),
        ),
        (
            lbl.t("Atelier 3 — Scénarios stratégiques & Écosystème", "Workshop 3 — Strategic Scenarios & Ecosystem"),
            lbl.t(
                "Objectif : modéliser les chemins d'attaque de haut niveau à travers l'écosystème.\n\
                1. Recenser les parties prenantes (prestataires, partenaires, fournisseurs, clients).\n\
                2. Évaluer leur niveau de danger (Dépendance, Pénétration, Maturité cyber, Confiance).\n\
                3. Visualiser la zone de danger sur le Radar Écosystème.\n\
                4. Construire les scénarios stratégiques reliant SR -> Partie prenante -> Valeur métier.",
                "Objective: model high-level attack paths across the ecosystem.\n\
                1. List stakeholders (vendors, partners, suppliers, customers).\n\
                2. Assess their danger level (Dependency, Penetration, Cyber Maturity, Trust).\n\
                3. Inspect the Ecosystem Danger Radar.\n\
                4. Build strategic scenarios connecting RO -> Stakeholder -> Business Asset.",
            ),
        ),
        (
            lbl.t("Atelier 4 — Scénarios opérationnels & Matrice des risques", "Workshop 4 — Operational Scenarios & Risk Matrix"),
            lbl.t(
                "Objectif : détailler techniquement les modes opératoires et évaluer la vraisemblance.\n\
                1. Décomposer chaque scénario de risque en actions élémentaires (Connaître, Rentrer, Trouver, Exploiter).\n\
                2. Relier les nœuds dans le graphe d'attaque (portes ET / OU) et associer les vulnérabilités.\n\
                3. Calculer la vraisemblance proposée et la comparer à la gravité dans la matrice des risques (G x V).",
                "Objective: detail technical attack paths and evaluate likelihood.\n\
                1. Break down each risk scenario into elementary actions (Recon, Intrusion, Discovery, Exploitation).\n\
                2. Connect nodes in the attack graph (AND / OR gates) and link vulnerabilities.\n\
                3. Compute proposed likelihood and map Severity x Likelihood on the Risk Matrix.",
            ),
        ),
        (
            lbl.t("Atelier 5 — Traitement du risque (PACS / RTP)", "Workshop 5 — Risk Treatment (RTP)"),
            lbl.t(
                "Objectif : définir le Plan d'Amélioration Continue de la Sécurité (PACS / RTP).\n\
                1. Choisir la stratégie de traitement par scénario (Réduire, Éviter, Transférer, Accepter).\n\
                2. Créer les actions du PACS/RTP : mesure de sécurité associée, responsable, coût/complexité, échéance.\n\
                3. Réévaluer les risques résiduels (gravité et vraisemblance résiduelles) après mesures.",
                "Objective: define the Risk Treatment Plan (RTP).\n\
                1. Choose a treatment option per scenario (Reduce, Avoid, Transfer, Accept).\n\
                2. Create RTP actions: linked security measure, owner, cost/complexity, due date.\n\
                3. Re-evaluate residual risks (residual severity & likelihood) after controls.",
            ),
        ),
        (
            lbl.t("Outils rapides : Historique, Recherche, Vérificateur & Exports", "Quick Tools: Undo/Redo, Search, Checker & Exports"),
            lbl.t(
                "- Annuler / Rétablir (Undo / Redo) : annule ou rétablit les modifications structurelles du projet.\n\
                - Recherche globale : saisissez un mot-clé dans la barre rapide pour naviguer instantanément vers tout élément.\n\
                - Vérificateur : détecte les liens manquants, échelles incomplètes ou incohérences.\n\
                - Exports : générez des rapports HTML, Word (.docx), Markdown (.md), CSV ou XMI (.arm).",
                "- Undo / Redo: revert or replay structural changes to the project.\n\
                - Global Search: type any keyword in the quick toolbar to jump directly to any item.\n\
                - Checker: detects missing links, incomplete scales, or inconsistencies.\n\
                - Exports: generate HTML, Word (.docx), Markdown (.md), CSV, or XMI (.arm) outputs.",
            ),
        ),
    ];

    for (title, body) in sections {
        egui::CollapsingHeader::new(title)
            .default_open(false)
            .show(ui, |ui| {
                ui.label(body);
            });
    }
}

fn show_audit_log(audit_log: &[String], ui: &mut egui::Ui, lbl: &Labels) {
    ui.add_space(12.0);
    ui.separator();
    ui.heading(lbl.t("Journal d'audit des modifications", "Change Audit Log"));
    crate::ui_kit::card(ui, |ui| {
        crate::ui_kit::data_table(ui, "audit_log_table")
            .column(egui_extras::Column::exact(38.0).resizable(false))
            .column(egui_extras::Column::remainder().at_least(220.0))
            .header(26.0, |mut header| {
                crate::ui_kit::table_header_cell(&mut header, "#");
                crate::ui_kit::table_header_cell(&mut header, lbl.t("Événement", "Event"));
            })
            .body(|mut body| {
                for (idx, entry) in audit_log.iter().rev().enumerate() {
                    body.row(26.0, |mut row| {
                        crate::ui_kit::table_index_cell(&mut row, idx + 1, false);
                        crate::ui_kit::table_cell(&mut row, false, |ui| {
                            ui.label(entry);
                        });
                    });
                }
            });
    });
}
