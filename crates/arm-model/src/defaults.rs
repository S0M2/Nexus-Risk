use std::collections::HashMap;

use crate::enums::*;
use crate::model::*;

pub fn new_project(name: impl Into<String>, profile: ProjectProfile) -> Project {
    let is_en = matches!(profile, ProjectProfile::EbiosRmEn | ProjectProfile::Iso27005En);
    let project_type = match profile {
        ProjectProfile::Iso27005Fr | ProjectProfile::Iso27005En => ProjectType::Iso27005,
        _ => ProjectType::EbiosRm,
    };
    let language = if is_en { Language::En } else { Language::Fr };

    let mut p = Project {
        uuid: new_id(),
        name: name.into(),
        short_name: "ARM".into(),
        description: String::new(),
        project_type,
        profile,
        language,
        date: "2026-12-02".into(),
        strategic_cycles_duration: if is_en { "3 years" } else { "3 ans" }.into(),
        operational_cycles_duration: if is_en { "1 year" } else { "1 an" }.into(),
        study_objectives: vec![StudyObjective::RiskStudy, StudyObjective::SecurityBase],
        likelihood_calculation_method: CalculationMethod::Standard,
        severity_calculation_method: CalculationMethod::Standard,
        ..Default::default()
    };

    populate_default_scales(&mut p, is_en);
    populate_default_matrices(&mut p);
    populate_default_catalogs(&mut p, is_en);
    p
}

fn make_scale(kind: ScaleKind, name: &str, lang: Language, items: Vec<ScaleItem>) -> ScaleBase {
    ScaleBase {
        uuid: new_id(),
        name: name.into(),
        kind: Some(kind),
        language: lang,
        items,
    }
}

fn populate_default_scales(p: &mut Project, is_en: bool) {
    let lang = p.language;

    // Confidentiality
    p.scales.insert(
        ScaleKind::ConfidentialityLevel,
        make_scale(
            ScaleKind::ConfidentialityLevel,
            if is_en { "Confidentiality Level" } else { "Niveau de confidentialité" },
            lang,
            vec![
                ScaleItem::new("C0 - Public", 1).with_color("0,159,143"),
                ScaleItem::new(if is_en { "C1 - Internal" } else { "C1 - Interne" }, 2).with_color("246,235,69"),
                ScaleItem::new(if is_en { "C2 - Restricted" } else { "C2 - Diffusion restreinte" }, 3).with_color("255,154,53"),
                ScaleItem::new("C3 - Secret", 4).with_color("231,60,80"),
            ],
        ),
    );
    p.confidentiality_id = p.scales[&ScaleKind::ConfidentialityLevel]
        .items
        .get(1)
        .map(|i| i.meta.uuid.clone());

    // Severity (1..4)
    p.scales.insert(
        ScaleKind::Severity,
        make_scale(
            ScaleKind::Severity,
            if is_en { "Severity" } else { "Gravité" },
            lang,
            vec![
                ScaleItem::new(if is_en { "G1 - Negligible" } else { "G1 - Négligeable" }, 1).with_short("G1").with_value("1").with_color("0,200,120"),
                ScaleItem::new(if is_en { "G2 - Limited" } else { "G2 - Limitée" }, 2).with_short("G2").with_value("2").with_color("245,215,66"),
                ScaleItem::new(if is_en { "G3 - Significant" } else { "G3 - Importante" }, 3).with_short("G3").with_value("3").with_color("255,140,40"),
                ScaleItem::new(if is_en { "G4 - Critical" } else { "G4 - Critique" }, 4).with_short("G4").with_value("4").with_color("220,50,60"),
            ],
        ),
    );

    // Impact Level (linked to severity)
    let sev_ids: Vec<Id> = p.scales[&ScaleKind::Severity].items.iter().map(|i| i.meta.uuid.clone()).collect();
    let mut imp_items = vec![
        ScaleItem::new(if is_en { "Minor" } else { "Mineur" }, 1).with_color("0,200,120"),
        ScaleItem::new(if is_en { "Significant" } else { "Significatif" }, 2).with_color("245,215,66"),
        ScaleItem::new(if is_en { "Major" } else { "Important" }, 3).with_color("255,140,40"),
        ScaleItem::new(if is_en { "Critical" } else { "Critique" }, 4).with_color("220,50,60"),
    ];
    for (idx, item) in imp_items.iter_mut().enumerate() {
        item.severity_level_id = sev_ids.get(idx).cloned();
    }
    p.scales.insert(
        ScaleKind::ImpactLevel,
        make_scale(ScaleKind::ImpactLevel, if is_en { "Impact Level" } else { "Niveau d'impact" }, lang, imp_items),
    );

    // Security Need (1..4)
    p.scales.insert(
        ScaleKind::SecurityNeed,
        make_scale(
            ScaleKind::SecurityNeed,
            if is_en { "Security Need" } else { "Besoin de sécurité" },
            lang,
            vec![
                ScaleItem::new(if is_en { "1 - Low" } else { "1 - Faible" }, 1),
                ScaleItem::new(if is_en { "2 - Moderate" } else { "2 - Modéré" }, 2),
                ScaleItem::new(if is_en { "3 - High" } else { "3 - Élevé" }, 3),
                ScaleItem::new(if is_en { "4 - Critical" } else { "4 - Critique" }, 4),
            ],
        ),
    );

    // Likelihood (1..4)
    p.scales.insert(
        ScaleKind::Likelihood,
        make_scale(
            ScaleKind::Likelihood,
            if is_en { "Likelihood" } else { "Vraisemblance" },
            lang,
            vec![
                ScaleItem::new(if is_en { "V1 - Minimal" } else { "V1 - Minimale" }, 1).with_short("V1").with_value("1").with_color("0,200,120"),
                ScaleItem::new(if is_en { "V2 - Significant" } else { "V2 - Significative" }, 2).with_short("V2").with_value("2").with_color("245,215,66"),
                ScaleItem::new(if is_en { "V3 - High" } else { "V3 - Élevée" }, 3).with_short("V3").with_value("3").with_color("255,140,40"),
                ScaleItem::new(if is_en { "V4 - Maximal" } else { "V4 - Maximale" }, 4).with_short("V4").with_value("4").with_color("220,50,60"),
            ],
        ),
    );

    // Motivation, Resources, Activity, Relevance (1..4)
    p.scales.insert(
        ScaleKind::Motivation,
        make_scale(
            ScaleKind::Motivation,
            "Motivation",
            lang,
            vec![
                ScaleItem::new(if is_en { "Low (+)" } else { "Faible (+)" }, 1),
                ScaleItem::new(if is_en { "Moderate (++)" } else { "Modérée (++)" }, 2),
                ScaleItem::new(if is_en { "High (+++)" } else { "Forte (+++)" }, 3),
                ScaleItem::new(if is_en { "Very High (++++)" } else { "Très forte (++++)" }, 4),
            ],
        ),
    );

    p.scales.insert(
        ScaleKind::Resources,
        make_scale(
            ScaleKind::Resources,
            if is_en { "Resources" } else { "Ressources" },
            lang,
            vec![
                ScaleItem::new(if is_en { "Limited (+)" } else { "Limitées (+)" }, 1),
                ScaleItem::new(if is_en { "Significant (++)" } else { "Significatives (++)" }, 2),
                ScaleItem::new(if is_en { "Important (+++)" } else { "Importantes (+++)" }, 3),
                ScaleItem::new(if is_en { "Unlimited (++++)" } else { "Illimitées (++++)" }, 4),
            ],
        ),
    );

    p.scales.insert(
        ScaleKind::Activity,
        make_scale(
            ScaleKind::Activity,
            if is_en { "Activity" } else { "Activité" },
            lang,
            vec![
                ScaleItem::new(if is_en { "Low (+)" } else { "Faible (+)" }, 1),
                ScaleItem::new(if is_en { "Moderate (++)" } else { "Modérée (++)" }, 2),
                ScaleItem::new(if is_en { "High (+++)" } else { "Forte (+++)" }, 3),
                ScaleItem::new(if is_en { "Very High (++++)" } else { "Très forte (++++)" }, 4),
            ],
        ),
    );

    p.scales.insert(
        ScaleKind::Relevance,
        make_scale(
            ScaleKind::Relevance,
            if is_en { "Relevance" } else { "Pertinence" },
            lang,
            vec![
                ScaleItem::new(if is_en { "Irrelevant" } else { "Non pertinente" }, 1).with_color("160,170,180"),
                ScaleItem::new(if is_en { "Low" } else { "Faible" }, 2).with_color("0,200,120"),
                ScaleItem::new(if is_en { "Moderate" } else { "Modérée" }, 3).with_color("255,160,40"),
                ScaleItem::new(if is_en { "High" } else { "Forte" }, 4).with_color("220,50,60"),
            ],
        ),
    );

    // Exposure, CyberReliability, Danger (1..4)
    p.scales.insert(
        ScaleKind::Exposure,
        make_scale(
            ScaleKind::Exposure,
            if is_en { "Exposure" } else { "Exposition" },
            lang,
            vec![
                ScaleItem::new(if is_en { "Low" } else { "Faible" }, 1).with_bounds(1.0, 3.0).with_color("0,200,120"),
                ScaleItem::new(if is_en { "Moderate" } else { "Modérée" }, 2).with_bounds(4.0, 6.0).with_color("245,215,66"),
                ScaleItem::new(if is_en { "High" } else { "Forte" }, 3).with_bounds(7.0, 12.0).with_color("255,140,40"),
                ScaleItem::new(if is_en { "Very High" } else { "Très forte" }, 4).with_bounds(13.0, 16.0).with_color("220,50,60"),
            ],
        ),
    );

    p.scales.insert(
        ScaleKind::CyberReliability,
        make_scale(
            ScaleKind::CyberReliability,
            if is_en { "Cyber Reliability" } else { "Fiabilité cyber" },
            lang,
            vec![
                ScaleItem::new(if is_en { "Low" } else { "Faible" }, 1).with_bounds(1.0, 3.0).with_color("220,50,60"),
                ScaleItem::new(if is_en { "Moderate" } else { "Modérée" }, 2).with_bounds(4.0, 6.0).with_color("255,140,40"),
                ScaleItem::new(if is_en { "High" } else { "Forte" }, 3).with_bounds(7.0, 12.0).with_color("245,215,66"),
                ScaleItem::new(if is_en { "Very High" } else { "Très forte" }, 4).with_bounds(13.0, 16.0).with_color("0,200,120"),
            ],
        ),
    );

    let mut d1 = ScaleItem::new(if is_en { "Low" } else { "Faible" }, 1).with_color("0,200,120");
    d1.threshold = Some(0.5);
    let mut d2 = ScaleItem::new(if is_en { "Moderate" } else { "Modéré" }, 2).with_color("245,215,66");
    d2.threshold = Some(1.0);
    let mut d3 = ScaleItem::new(if is_en { "High" } else { "Élevé" }, 3).with_color("255,140,40");
    d3.threshold = Some(2.0);
    let mut d4 = ScaleItem::new(if is_en { "Critical" } else { "Critique" }, 4).with_color("220,50,60");
    d4.threshold = Some(16.0);
    p.scales.insert(
        ScaleKind::Danger,
        make_scale(ScaleKind::Danger, if is_en { "Danger Level" } else { "Niveau de danger" }, lang, vec![d1, d2, d3, d4]),
    );

    p.scales.insert(
        ScaleKind::DangerQuotationCriteria,
        make_scale(
            ScaleKind::DangerQuotationCriteria,
            if is_en { "Danger Quotation Criteria" } else { "Critères de cotation du danger" },
            lang,
            vec![
                ScaleItem::new("1", 1),
                ScaleItem::new("2", 2),
                ScaleItem::new("3", 3),
                ScaleItem::new("4", 4),
            ],
        ),
    );

    // Risk Level (1..3 or 1..4)
    let mut rl1 = ScaleItem::new(if is_en { "Low" } else { "Faible" }, 1).with_color("0,185,115");
    rl1.acceptability = Some(if is_en { "Acceptable" } else { "Acceptable" }.into());
    let mut rl2 = ScaleItem::new(if is_en { "Moderate" } else { "Modéré" }, 2).with_color("245,205,55");
    rl2.acceptability = Some(if is_en { "Tolerable under control" } else { "Tolérable sous contrôle" }.into());
    let mut rl3 = ScaleItem::new(if is_en { "High" } else { "Élevé" }, 3).with_color("255,130,35");
    rl3.acceptability = Some(if is_en { "To reduce" } else { "À réduire" }.into());
    let mut rl4 = ScaleItem::new(if is_en { "Critical" } else { "Critique" }, 4).with_color("220,50,60");
    rl4.acceptability = Some(if is_en { "Unacceptable" } else { "Inacceptable" }.into());
    p.scales.insert(
        ScaleKind::RiskLevel,
        make_scale(ScaleKind::RiskLevel, if is_en { "Risk Level" } else { "Niveau de risque" }, lang, vec![rl1, rl2, rl3, rl4]),
    );

    // Advanced likelihood scales
    p.scales.insert(
        ScaleKind::SuccessProbability,
        make_scale(
            ScaleKind::SuccessProbability,
            if is_en { "Success Probability" } else { "Probabilité de succès" },
            lang,
            vec![
                ScaleItem::new(if is_en { "Low" } else { "Faible" }, 1).with_value("1"),
                ScaleItem::new(if is_en { "Moderate" } else { "Modérée" }, 2).with_value("2"),
                ScaleItem::new(if is_en { "High" } else { "Élevée" }, 3).with_value("3"),
                ScaleItem::new(if is_en { "Very High" } else { "Très élevée" }, 4).with_value("4"),
            ],
        ),
    );
    p.scales.insert(
        ScaleKind::TechnicalDifficulty,
        make_scale(
            ScaleKind::TechnicalDifficulty,
            if is_en { "Technical Difficulty" } else { "Difficulté technique" },
            lang,
            vec![
                ScaleItem::new(if is_en { "Trivial" } else { "Triviale" }, 1).with_value("1"),
                ScaleItem::new(if is_en { "Moderate" } else { "Modérée" }, 2).with_value("2"),
                ScaleItem::new(if is_en { "Difficult" } else { "Difficile" }, 3).with_value("3"),
                ScaleItem::new(if is_en { "Very Difficult" } else { "Très difficile" }, 4).with_value("4"),
            ],
        ),
    );

    // Treatment Choice
    p.scales.insert(
        ScaleKind::TreatmentChoice,
        make_scale(
            ScaleKind::TreatmentChoice,
            if is_en { "Treatment Choice" } else { "Choix de traitement" },
            lang,
            vec![
                ScaleItem::new(if is_en { "Reduce" } else { "Réduire" }, 1),
                ScaleItem::new(if is_en { "Accept" } else { "Accepter" }, 2),
                ScaleItem::new(if is_en { "Transfer / Share" } else { "Transférer / Partager" }, 3),
                ScaleItem::new(if is_en { "Avoid" } else { "Éviter" }, 4),
            ],
        ),
    );

    // Cost / Complexity
    p.scales.insert(
        ScaleKind::CostComplexity,
        make_scale(
            ScaleKind::CostComplexity,
            if is_en { "Cost / Complexity" } else { "Coût / Complexité" },
            lang,
            vec![
                ScaleItem::new(if is_en { "Low" } else { "Faible" }, 1),
                ScaleItem::new(if is_en { "Medium" } else { "Moyen" }, 2),
                ScaleItem::new(if is_en { "High" } else { "Élevé" }, 3),
                ScaleItem::new(if is_en { "Very High" } else { "Très élevé" }, 4),
            ],
        ),
    );

    // Due Dates
    p.scales.insert(
        ScaleKind::DueDate,
        make_scale(
            ScaleKind::DueDate,
            if is_en { "Due Date" } else { "Échéance" },
            lang,
            vec![
                ScaleItem::new(if is_en { "Short term (< 3m)" } else { "Court terme (< 3 mois)" }, 1),
                ScaleItem::new(if is_en { "Medium term (3-12m)" } else { "Moyen terme (3-12 mois)" }, 2),
                ScaleItem::new(if is_en { "Long term (> 12m)" } else { "Long terme (> 12 mois)" }, 3),
            ],
        ),
    );

    // Status
    p.scales.insert(
        ScaleKind::Status,
        make_scale(
            ScaleKind::Status,
            if is_en { "Status" } else { "Statut" },
            lang,
            vec![
                ScaleItem::new(if is_en { "To Do" } else { "À faire" }, 1).with_color("160,170,180"),
                ScaleItem::new(if is_en { "In Progress" } else { "En cours" }, 2).with_color("245,205,55"),
                ScaleItem::new(if is_en { "Implemented" } else { "Appliquée" }, 3).with_color("0,185,115"),
                ScaleItem::new(if is_en { "Not Applicable" } else { "Non applicable" }, 4).with_color("120,130,140"),
            ],
        ),
    );
}

fn populate_default_matrices(p: &mut Project) {
    let mot = p.scales[&ScaleKind::Motivation].items.clone();
    let res = p.scales[&ScaleKind::Resources].items.clone();
    let rel = p.scales[&ScaleKind::Relevance].items.clone();
    let act = p.scales[&ScaleKind::Activity].items.clone();

    // Motivation x Resources -> Relevance
    for m in &mot {
        for r in &res {
            let avg = (m.level + r.level) as f64 / 2.0;
            let lvl = avg.round() as i32;
            if let Some(rel_item) = rel.iter().find(|x| x.level == lvl.clamp(1, 4)) {
                p.relevance_matrix.push(RelevanceMatrixEntry {
                    motivation_id: m.meta.uuid.clone(),
                    resources_id: r.meta.uuid.clone(),
                    relevance_id: rel_item.meta.uuid.clone(),
                });
            }
        }
    }

    // Relevance x Activity -> RelevanceWithActivity
    for rl in &rel {
        for a in &act {
            let lvl = ((rl.level + a.level) as f64 / 2.0).round() as i32;
            if let Some(out) = rel.iter().find(|x| x.level == lvl.clamp(1, 4)) {
                p.relevance_with_activity_matrix.push(RelevanceWithActivityEntry {
                    relevance_id: rl.meta.uuid.clone(),
                    activity_id: a.meta.uuid.clone(),
                    relevance_with_activity_id: out.meta.uuid.clone(),
                });
            }
        }
    }

    // Severity x Likelihood -> RiskLevel
    let sev = p.scales[&ScaleKind::Severity].items.clone();
    let lik = p.scales[&ScaleKind::Likelihood].items.clone();
    let rlv = p.scales[&ScaleKind::RiskLevel].items.clone();
    // Standard 4x4 EBIOS RM risk matrix
    let matrix_levels = [
        [1, 1, 2, 3],
        [1, 2, 3, 3],
        [2, 3, 3, 4],
        [3, 3, 4, 4],
    ];
    for (si, s) in sev.iter().enumerate() {
        for (li, l) in lik.iter().enumerate() {
            let target_lvl = matrix_levels.get(si).and_then(|row| row.get(li)).copied().unwrap_or(2);
            if let Some(rl_item) = rlv.iter().find(|x| x.level == target_lvl) {
                p.risk_level_matrix.push(RiskLevelMatrixEntry {
                    severity_id: s.meta.uuid.clone(),
                    likelihood_id: l.meta.uuid.clone(),
                    risk_level_id: rl_item.meta.uuid.clone(),
                });
            }
        }
    }

    // SuccessProbability x TechnicalDifficulty -> Likelihood
    let sp = p.scales[&ScaleKind::SuccessProbability].items.clone();
    let td = p.scales[&ScaleKind::TechnicalDifficulty].items.clone();
    for (spi, s) in sp.iter().enumerate() {
        for (tdi, t) in td.iter().enumerate() {
            // Higher success probability and lower technical difficulty => higher likelihood
            let score = (spi as i32 + 1) + (4 - tdi as i32);
            let target_lvl = match score {
                0..=2 => 1,
                3..=4 => 2,
                5..=6 => 3,
                _ => 4,
            };
            if let Some(l_item) = lik.iter().find(|x| x.level == target_lvl) {
                p.advanced_likelihood_matrix.push(AdvancedLikelihoodMatrixEntry {
                    success_probability_id: s.meta.uuid.clone(),
                    technical_difficulty_id: t.meta.uuid.clone(),
                    likelihood_id: l_item.meta.uuid.clone(),
                });
            }
        }
    }
}

fn populate_default_catalogs(p: &mut Project, is_en: bool) {
    let sn_id = p.scales[&ScaleKind::SecurityNeed].uuid.clone();
    for (name, short) in if is_en {
        vec![
            ("Availability", "A"),
            ("Integrity", "I"),
            ("Confidentiality", "C"),
            ("Traceability", "T"),
        ]
    } else {
        vec![
            ("Disponibilité", "D"),
            ("Intégrité", "I"),
            ("Confidentialité", "C"),
            ("Traçabilité", "T"),
        ]
    } {
        p.security_criteria.push(SecurityCriterion {
            meta: NamedItem::new(name).with_short(short),
            security_need_scale_id: Some(sn_id.clone()),
        });
    }

    for name in if is_en {
        vec![
            "Know",
            "Enter",
            "Find",
            "Exploit",
        ]
    } else {
        vec![
            "Connaître",
            "Rentrer",
            "Trouver",
            "Exploiter",
        ]
    } {
        p.cyber_kill_chain_phases.push(CyberKillChainPhase {
            meta: NamedItem::new(name),
            elementary_action_type_ids: Vec::new(),
        });
    }

    let mut progress = HashMap::new();
    for w in 1..=5 {
        progress.insert(w, 0);
    }
    p.workshop_progress = progress;
}

/// Rebuild any matrix whose entries are empty or reference UUIDs no longer present in `p.scales`.
pub fn rebuild_missing_matrices(p: &mut Project) {
    let has_valid_rel = !p.relevance_matrix.is_empty()
        && p.relevance_matrix.iter().any(|e| {
            p.find_scale_item(ScaleKind::Motivation, &e.motivation_id).is_some()
                && p.find_scale_item(ScaleKind::Resources, &e.resources_id).is_some()
                && p.find_scale_item(ScaleKind::Relevance, &e.relevance_id).is_some()
        });
    if !has_valid_rel {
        p.relevance_matrix.clear();
        if let (Some(mot), Some(res), Some(rel)) = (
            p.scales.get(&ScaleKind::Motivation),
            p.scales.get(&ScaleKind::Resources),
            p.scales.get(&ScaleKind::Relevance),
        ) {
            if !rel.items.is_empty() {
                for (mi, m) in mot.items.iter().enumerate() {
                    for (ri, r) in res.items.iter().enumerate() {
                        let frac = ((mi + ri) as f64)
                            / ((mot.items.len() + res.items.len()).saturating_sub(2).max(1) as f64);
                        let target_idx = ((frac * (rel.items.len().saturating_sub(1) as f64)).round() as usize)
                            .min(rel.items.len() - 1);
                        p.relevance_matrix.push(RelevanceMatrixEntry {
                            motivation_id: m.meta.uuid.clone(),
                            resources_id: r.meta.uuid.clone(),
                            relevance_id: rel.items[target_idx].meta.uuid.clone(),
                        });
                    }
                }
            }
        }
    }

    let has_valid_rwa = !p.relevance_with_activity_matrix.is_empty()
        && p.relevance_with_activity_matrix.iter().any(|e| {
            p.find_scale_item(ScaleKind::Relevance, &e.relevance_id).is_some()
                && p.find_scale_item(ScaleKind::Activity, &e.activity_id).is_some()
                && p.find_scale_item(ScaleKind::Relevance, &e.relevance_with_activity_id).is_some()
        });
    if !has_valid_rwa {
        p.relevance_with_activity_matrix.clear();
        if let (Some(rel), Some(act)) = (
            p.scales.get(&ScaleKind::Relevance),
            p.scales.get(&ScaleKind::Activity),
        ) {
            if !rel.items.is_empty() {
                for (rli, rl) in rel.items.iter().enumerate() {
                    for (ai, a) in act.items.iter().enumerate() {
                        let frac = ((rli + ai) as f64)
                            / ((rel.items.len() + act.items.len()).saturating_sub(2).max(1) as f64);
                        let target_idx = ((frac * (rel.items.len().saturating_sub(1) as f64)).round() as usize)
                            .min(rel.items.len() - 1);
                        p.relevance_with_activity_matrix.push(RelevanceWithActivityEntry {
                            relevance_id: rl.meta.uuid.clone(),
                            activity_id: a.meta.uuid.clone(),
                            relevance_with_activity_id: rel.items[target_idx].meta.uuid.clone(),
                        });
                    }
                }
            }
        }
    }

    let has_valid_risk = !p.risk_level_matrix.is_empty()
        && p.risk_level_matrix.iter().any(|e| {
            p.find_scale_item(ScaleKind::Severity, &e.severity_id).is_some()
                && p.find_scale_item(ScaleKind::Likelihood, &e.likelihood_id).is_some()
                && p.find_scale_item(ScaleKind::RiskLevel, &e.risk_level_id).is_some()
        });
    if !has_valid_risk {
        p.risk_level_matrix.clear();
        if let (Some(sev), Some(lik), Some(rlv)) = (
            p.scales.get(&ScaleKind::Severity),
            p.scales.get(&ScaleKind::Likelihood),
            p.scales.get(&ScaleKind::RiskLevel),
        ) {
            if !rlv.items.is_empty() {
                let matrix_4x4 = [
                    [0usize, 0, 1, 2],
                    [0, 1, 2, 2],
                    [1, 2, 2, 3],
                    [2, 2, 3, 3],
                ];
                for (si, s) in sev.items.iter().enumerate() {
                    for (li, l) in lik.items.iter().enumerate() {
                        let idx = if sev.items.len() == 4 && lik.items.len() == 4 && rlv.items.len() >= 3 {
                            matrix_4x4[si][li].min(rlv.items.len() - 1)
                        } else {
                            let frac = ((si + li) as f64)
                                / ((sev.items.len() + lik.items.len()).saturating_sub(2).max(1) as f64);
                            ((frac * (rlv.items.len().saturating_sub(1) as f64)).round() as usize)
                                .min(rlv.items.len() - 1)
                        };
                        p.risk_level_matrix.push(RiskLevelMatrixEntry {
                            severity_id: s.meta.uuid.clone(),
                            likelihood_id: l.meta.uuid.clone(),
                            risk_level_id: rlv.items[idx].meta.uuid.clone(),
                        });
                    }
                }
            }
        }
    }

    let has_valid_adv = !p.advanced_likelihood_matrix.is_empty()
        && p.advanced_likelihood_matrix.iter().any(|e| {
            p.find_scale_item(ScaleKind::SuccessProbability, &e.success_probability_id).is_some()
                && p.find_scale_item(ScaleKind::TechnicalDifficulty, &e.technical_difficulty_id).is_some()
                && p.find_scale_item(ScaleKind::Likelihood, &e.likelihood_id).is_some()
        });
    if !has_valid_adv {
        p.advanced_likelihood_matrix.clear();
        if let (Some(sp), Some(td), Some(lik)) = (
            p.scales.get(&ScaleKind::SuccessProbability),
            p.scales.get(&ScaleKind::TechnicalDifficulty),
            p.scales.get(&ScaleKind::Likelihood),
        ) {
            if !lik.items.is_empty() {
                let td_max = td.items.len().saturating_sub(1);
                let sp_max = sp.items.len().saturating_sub(1);
                let denom = (sp_max + td_max).max(1) as f64;
                for (spi, s) in sp.items.iter().enumerate() {
                    for (tdi, t) in td.items.iter().enumerate() {
                        let inv_td = td_max.saturating_sub(tdi);
                        let frac = ((spi + inv_td) as f64) / denom;
                        let idx = ((frac * (lik.items.len().saturating_sub(1) as f64)).round() as usize)
                            .min(lik.items.len() - 1);
                        p.advanced_likelihood_matrix.push(AdvancedLikelihoodMatrixEntry {
                            success_probability_id: s.meta.uuid.clone(),
                            technical_difficulty_id: t.meta.uuid.clone(),
                            likelihood_id: lik.items[idx].meta.uuid.clone(),
                        });
                    }
                }
            }
        }
    }
}

/// Upgrade any 1-item unconfigured placeholder scales in `p` to standard EBIOS RM scales
/// (preserving all user-configured scales) and rebuild the 4 matrices to match.
pub fn initialize_unconfigured_scales_and_matrices(p: &mut Project) -> usize {
    let is_en = p.language == Language::En;
    let template = new_project(
        "template",
        if is_en { ProjectProfile::EbiosRmEn } else { ProjectProfile::EbiosRmFr },
    );
    let mut upgraded = 0usize;
    for (kind, tmpl_scale) in template.scales {
        let should_replace = match p.scales.get(&kind) {
            None => true,
            Some(existing) => Project::is_placeholder_scale(existing),
        };
        if should_replace {
            p.scales.insert(kind, tmpl_scale);
            upgraded += 1;
        }
    }
    p.relevance_matrix.clear();
    p.relevance_with_activity_matrix.clear();
    p.risk_level_matrix.clear();
    p.advanced_likelihood_matrix.clear();
    rebuild_missing_matrices(p);
    upgraded
}
