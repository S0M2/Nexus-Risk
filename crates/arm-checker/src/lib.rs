use arm_model::*;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckProblem {
    pub checker_id: String,
    pub checker_name: String,
    pub severity: CheckSeverity,
    pub workshop: u8,
    pub target_name: String,
    pub message: String,
}

pub fn run_all_checks(project: &Project) -> Vec<CheckProblem> {
    let mut out = Vec::new();
    check_minimum_data(project, &mut out);
    check_required_elements(project, &mut out);
    check_unconfigured_scales(project, &mut out);
    check_expo_cyber_scales(project, &mut out);
    check_evaluations(project, &mut out);
    check_duplications(project, &mut out);
    check_roto_justifications(project, &mut out);
    check_stakeholders_justifications(project, &mut out);
    check_scenarios_justifications(project, &mut out);
    check_rtp_data(project, &mut out);
    check_residual_risks(project, &mut out);
    out
}

fn check_minimum_data(p: &Project, out: &mut Vec<CheckProblem>) {
    let is_en = p.language == Language::En;
    let checker_name = if is_en { "Required Knowledge Bases" } else { "Bases de connaissances requises" };

    // Workshop 1
    if p.study_objectives_text.trim().is_empty() && p.study_objectives.is_empty() {
        out.push(CheckProblem {
            checker_id: "MinimumDataChecker".into(),
            checker_name: checker_name.into(),
            severity: CheckSeverity::Warning,
            workshop: 1,
            target_name: p.name.clone(),
            message: if is_en { "Study objectives are not defined" } else { "Les objectifs de l'étude ne sont pas définis" }.into(),
        });
    }
    if p.operational_cycles_duration.trim().is_empty() {
        out.push(CheckProblem {
            checker_id: "MinimumDataChecker".into(),
            checker_name: checker_name.into(),
            severity: CheckSeverity::Warning,
            workshop: 1,
            target_name: p.name.clone(),
            message: if is_en { "Operational cycles duration is empty" } else { "La durée des cycles opérationnels n'est pas renseignée" }.into(),
        });
    }
    if p.business_assets.is_empty() {
        out.push(CheckProblem {
            checker_id: "MinimumDataChecker".into(),
            checker_name: checker_name.into(),
            severity: CheckSeverity::Warning,
            workshop: 1,
            target_name: "BusinessAssetsBase".into(),
            message: if is_en { "Business assets base is empty" } else { "La base de valeurs métier est vide" }.into(),
        });
    }
    if p.feared_events.is_empty() {
        out.push(CheckProblem {
            checker_id: "MinimumDataChecker".into(),
            checker_name: checker_name.into(),
            severity: CheckSeverity::Warning,
            workshop: 1,
            target_name: "FearedEventsBase".into(),
            message: if is_en { "Feared events base is empty" } else { "La base d'événements redoutés est vide" }.into(),
        });
    }

    // Required scales across workshops
    let required_scales = [
        (ScaleKind::Severity, 1, "SeverityScale"),
        (ScaleKind::ImpactLevel, 1, "ImpactLevelScale"),
        (ScaleKind::Motivation, 2, "MotivationScale"),
        (ScaleKind::Resources, 2, "ResourcesScale"),
        (ScaleKind::Relevance, 2, "RelevanceScale"),
        (ScaleKind::Exposure, 3, "ExposureScale"),
        (ScaleKind::CyberReliability, 3, "CyberReliabilityScale"),
        (ScaleKind::Danger, 3, "DangerScale"),
        (ScaleKind::Likelihood, 4, "LikelihoodScale"),
        (ScaleKind::RiskLevel, 4, "RiskLevelScale"),
        (ScaleKind::CostComplexity, 5, "CostComplexityScale"),
        (ScaleKind::DueDate, 5, "DueDateScale"),
    ];
    for (kind, ws, label) in required_scales {
        match p.scale(kind) {
            None => out.push(CheckProblem {
                checker_id: "MinimumDataChecker".into(),
                checker_name: checker_name.into(),
                severity: CheckSeverity::Error,
                workshop: ws,
                target_name: label.into(),
                message: format!("{label}: missing scale"),
            }),
            Some(s) if s.items.is_empty() => out.push(CheckProblem {
                checker_id: "MinimumDataChecker".into(),
                checker_name: checker_name.into(),
                severity: CheckSeverity::Error,
                workshop: ws,
                target_name: s.name.clone(),
                message: format!("{}: scale is empty", s.name),
            }),
            _ => {}
        }
    }
}

fn check_expo_cyber_scales(p: &Project, out: &mut Vec<CheckProblem>) {
    let is_en = p.language == Language::En;
    let checker_name = if is_en {
        "Exposure & Cyber Reliability Scale Bounds"
    } else {
        "Bornes des échelles d'exposition et de fiabilité cyber"
    };

    for kind in [ScaleKind::Exposure, ScaleKind::CyberReliability] {
        if let Some(scale) = p.scale(kind) {
            let mut items: Vec<&ScaleItem> = scale.items.iter().collect();
            items.sort_by_key(|i| i.level);
            for (idx, item) in items.iter().enumerate() {
                match (item.lower_value, item.upper_value) {
                    (Some(lo), Some(hi)) => {
                        if hi < lo {
                            out.push(CheckProblem {
                                checker_id: "ExpoCyberReliabilityScaleChecker".into(),
                                checker_name: checker_name.into(),
                                severity: CheckSeverity::Error,
                                workshop: 3,
                                target_name: item.meta.name.clone(),
                                message: if is_en {
                                    "Upper bound must be >= lower bound"
                                } else {
                                    "La borne supérieure doit être égale ou supérieure à la borne inférieure"
                                }
                                .into(),
                            });
                        }
                        if idx > 0 {
                            if let Some(prev_hi) = items[idx - 1].upper_value {
                                if (lo - (prev_hi + 1.0)).abs() > 1e-6 && (lo - prev_hi).abs() > 1e-6 {
                                    out.push(CheckProblem {
                                        checker_id: "ExpoCyberReliabilityScaleChecker".into(),
                                        checker_name: checker_name.into(),
                                        severity: CheckSeverity::Warning,
                                        workshop: 3,
                                        target_name: item.meta.name.clone(),
                                        message: if is_en {
                                            "Lower bound is not contiguous with previous upper bound"
                                        } else {
                                            "La borne inférieure n'est pas contiguë avec la borne supérieure précédente"
                                        }
                                        .into(),
                                    });
                                }
                            }
                        }
                    }
                    _ => {
                        out.push(CheckProblem {
                            checker_id: "ExpoCyberReliabilityScaleChecker".into(),
                            checker_name: checker_name.into(),
                            severity: CheckSeverity::Error,
                            workshop: 3,
                            target_name: item.meta.name.clone(),
                            message: if is_en { "Bounds are not entered" } else { "Les bornes ne sont pas saisies" }.into(),
                        });
                    }
                }
            }
        }
    }
}

fn check_evaluations(p: &Project, out: &mut Vec<CheckProblem>) {
    let is_en = p.language == Language::En;
    let checker_name = if is_en { "Proposed vs Retained Evaluation" } else { "Évaluation proposée / retenue" };

    // Feared events severity
    for fe in &p.feared_events {
        if let (Some(prop), Some(ret)) = (
            arm_calc::scale_level(p, ScaleKind::Severity, fe.proposed_severity_id.as_deref()),
            arm_calc::scale_level(p, ScaleKind::Severity, fe.retained_severity_id.as_deref()),
        ) {
            if ret < prop {
                out.push(CheckProblem {
                    checker_id: "EvaluationChecker".into(),
                    checker_name: checker_name.into(),
                    severity: CheckSeverity::Warning,
                    workshop: 1,
                    target_name: fe.meta.name.clone(),
                    message: if is_en {
                        "Retained severity is lower than proposed severity"
                    } else {
                        "Le niveau de gravité retenu est inférieur à celui proposé"
                    }
                    .into(),
                });
            }
        }
    }

    // ROTO relevance
    for roto in &p.roto_pairs {
        if let (Some(prop), Some(ret)) = (
            arm_calc::scale_level(p, ScaleKind::Relevance, roto.proposed_relevance_id.as_deref()),
            arm_calc::scale_level(p, ScaleKind::Relevance, roto.retained_relevance_id.as_deref()),
        ) {
            if ret < prop {
                out.push(CheckProblem {
                    checker_id: "EvaluationChecker".into(),
                    checker_name: checker_name.into(),
                    severity: CheckSeverity::Warning,
                    workshop: 2,
                    target_name: roto.meta.name.clone(),
                    message: if is_en {
                        "Retained relevance is lower than proposed relevance"
                    } else {
                        "Le niveau de pertinence retenu est inférieur à celui proposé"
                    }
                    .into(),
                });
            }
        }
    }

    // Strategic scenarios & operational scenarios
    for ss in &p.strategic_scenarios {
        for rs in &ss.risk_scenarios {
            if let (Some(prop), Some(ret)) = (
                arm_calc::scale_level(p, ScaleKind::Severity, rs.proposed_severity_id.as_deref()),
                arm_calc::scale_level(p, ScaleKind::Severity, rs.retained_severity_id.as_deref()),
            ) {
                if ret < prop {
                    out.push(CheckProblem {
                        checker_id: "EvaluationChecker".into(),
                        checker_name: checker_name.into(),
                        severity: CheckSeverity::Warning,
                        workshop: 3,
                        target_name: rs.meta.name.clone(),
                        message: if is_en {
                            "Retained severity is lower than proposed severity"
                        } else {
                            "Le niveau de gravité retenu est inférieur à celui proposé"
                        }
                        .into(),
                    });
                }
            }

            let os = &rs.operational_scenario;
            if let (Some(prop), Some(ret)) = (
                arm_calc::scale_level(p, ScaleKind::Likelihood, os.proposed_likelihood_id.as_deref()),
                arm_calc::scale_level(p, ScaleKind::Likelihood, os.retained_likelihood_id.as_deref()),
            ) {
                if ret < prop {
                    out.push(CheckProblem {
                        checker_id: "EvaluationChecker".into(),
                        checker_name: checker_name.into(),
                        severity: CheckSeverity::Warning,
                        workshop: 4,
                        target_name: os.meta.name.clone(),
                        message: if is_en {
                            "Retained likelihood is lower than proposed likelihood"
                        } else {
                            "Le niveau de vraisemblance retenu est inférieur à celui proposé"
                        }
                        .into(),
                    });
                }
            }
        }
    }
}

fn check_duplications(p: &Project, out: &mut Vec<CheckProblem>) {
    let is_en = p.language == Language::En;
    let checker_name = if is_en { "Uniqueness of Names & Colors" } else { "Unicité des noms et couleurs" };

    fn check_unique_names(items: &[&str], ws: u8, checker_name: &str, is_en: bool, out: &mut Vec<CheckProblem>) {
        let mut seen = HashSet::new();
        for &name in items {
            let trimmed = name.trim();
            if !trimmed.is_empty() && !seen.insert(trimmed.to_lowercase()) {
                out.push(CheckProblem {
                    checker_id: "DuplicationChecker".into(),
                    checker_name: checker_name.into(),
                    severity: CheckSeverity::Warning,
                    workshop: ws,
                    target_name: trimmed.into(),
                    message: if is_en {
                        "Name is not unique within its base"
                    } else {
                        "Le nom n'est pas unique au sein de la base"
                    }
                    .into(),
                });
            }
        }
    }

    let ba: Vec<&str> = p.business_assets.iter().map(|x| x.meta.name.as_str()).collect();
    check_unique_names(&ba, 1, checker_name, is_en, out);
    let sa: Vec<&str> = p.supporting_assets.iter().map(|x| x.meta.name.as_str()).collect();
    check_unique_names(&sa, 1, checker_name, is_en, out);
    let fe: Vec<&str> = p.feared_events.iter().map(|x| x.meta.name.as_str()).collect();
    check_unique_names(&fe, 1, checker_name, is_en, out);
    let sm: Vec<&str> = p.security_measures.iter().map(|x| x.meta.name.as_str()).collect();
    check_unique_names(&sm, 1, checker_name, is_en, out);
    let st: Vec<&str> = p.stakeholders.iter().map(|x| x.meta.name.as_str()).collect();
    check_unique_names(&st, 3, checker_name, is_en, out);

    // Unique colors within each scale
    for scale in p.scales.values() {
        let mut colors = HashSet::new();
        for item in &scale.items {
            if let Some(c) = &item.color {
                if !c.is_empty() && !colors.insert(c.clone()) {
                    out.push(CheckProblem {
                        checker_id: "DuplicationChecker".into(),
                        checker_name: checker_name.into(),
                        severity: CheckSeverity::Warning,
                        workshop: 1,
                        target_name: format!("{} / {}", scale.name, item.meta.name),
                        message: if is_en {
                            "Scale item color is used multiple times"
                        } else {
                            "La couleur représentant le niveau est utilisée plusieurs fois dans l'échelle"
                        }
                        .into(),
                    });
                }
            }
        }
    }
}

fn check_roto_justifications(p: &Project, out: &mut Vec<CheckProblem>) {
    let is_en = p.language == Language::En;
    let checker_name = if is_en { "ROTO Justification" } else { "Justification des couples SR/OV" };

    for roto in &p.roto_pairs {
        if !roto.meta.retained && roto.justification.trim().is_empty() {
            out.push(CheckProblem {
                checker_id: "ROTOJustificationChecker".into(),
                checker_name: checker_name.into(),
                severity: CheckSeverity::Warning,
                workshop: 2,
                target_name: roto.meta.name.clone(),
                message: if is_en {
                    "Non-selection of ROTO pair is not justified"
                } else {
                    "La non-sélection du couple SR/OV n'est pas justifiée"
                }
                .into(),
            });
        }
    }
}

fn check_stakeholders_justifications(p: &Project, out: &mut Vec<CheckProblem>) {
    let is_en = p.language == Language::En;
    let checker_name = if is_en { "Stakeholders Justification" } else { "Justification des parties prenantes" };

    for st in &p.stakeholders {
        if !st.meta.retained && st.justification.trim().is_empty() {
            out.push(CheckProblem {
                checker_id: "StakeholdersJustificationChecker".into(),
                checker_name: checker_name.into(),
                severity: CheckSeverity::Warning,
                workshop: 3,
                target_name: st.meta.name.clone(),
                message: if is_en {
                    "Non-selection of stakeholder is not justified"
                } else {
                    "La non-sélection de la partie prenante n'est pas justifiée"
                }
                .into(),
            });
        }
    }
}

fn check_scenarios_justifications(p: &Project, out: &mut Vec<CheckProblem>) {
    let is_en = p.language == Language::En;
    let checker_name = if is_en { "Scenarios Justification" } else { "Justification des scénarios" };

    for ss in &p.strategic_scenarios {
        if !ss.meta.retained && ss.justification.trim().is_empty() {
            out.push(CheckProblem {
                checker_id: "ScenariosJustificationChecker".into(),
                checker_name: checker_name.into(),
                severity: CheckSeverity::Warning,
                workshop: 3,
                target_name: ss.meta.name.clone(),
                message: if is_en {
                    "Non-selection of strategic scenario is not justified"
                } else {
                    "La non-sélection du scénario stratégique n'est pas justifiée"
                }
                .into(),
            });
        }
    }
}

fn check_required_elements(p: &Project, out: &mut Vec<CheckProblem>) {
    let is_en = p.language == Language::En;
    let checker_name = if is_en { "Required Links & Orphans" } else { "Liens requis & Orphelins" };

    for ba in &p.business_assets {
        if ba.meta.retained && ba.supporting_asset_ids.is_empty() {
            out.push(CheckProblem {
                checker_id: "RequiredElementsChecker".into(),
                checker_name: checker_name.into(),
                severity: CheckSeverity::Warning,
                workshop: 1,
                target_name: ba.meta.name.clone(),
                message: if is_en {
                    "Business asset has no linked supporting asset"
                } else {
                    "Valeur métier sans bien support associé"
                }
                .into(),
            });
        }
        let has_fe = p.feared_events.iter().any(|fe| fe.target_ids.contains(&ba.meta.uuid));
        if ba.meta.retained && !has_fe {
            out.push(CheckProblem {
                checker_id: "RequiredElementsChecker".into(),
                checker_name: checker_name.into(),
                severity: CheckSeverity::Info,
                workshop: 1,
                target_name: ba.meta.name.clone(),
                message: if is_en {
                    "Business asset has no associated feared event"
                } else {
                    "Valeur métier sans événement redouté associé"
                }
                .into(),
            });
        }
    }
    for fe in &p.feared_events {
        if fe.meta.retained && fe.target_ids.is_empty() {
            out.push(CheckProblem {
                checker_id: "RequiredElementsChecker".into(),
                checker_name: checker_name.into(),
                severity: CheckSeverity::Warning,
                workshop: 1,
                target_name: fe.meta.name.clone(),
                message: if is_en {
                    "Feared event is not linked to any business asset"
                } else {
                    "Événement redouté non relié à une valeur métier"
                }
                .into(),
            });
        }
    }
}

fn check_unconfigured_scales(p: &Project, out: &mut Vec<CheckProblem>) {
    let is_en = p.language == Language::En;
    let count = p.scales.values().filter(|s| Project::is_placeholder_scale(s)).count();
    if count > 0 {
        out.push(CheckProblem {
            checker_id: "ScalesConfigurationChecker".into(),
            checker_name: if is_en { "Scales & Matrices" } else { "Échelles & Matrices" }.into(),
            severity: CheckSeverity::Warning,
            workshop: 0,
            target_name: if is_en { "Unconfigured scales" } else { "Échelles non configurées" }.into(),
            message: if is_en {
                format!("{count} scale(s) only have 1 placeholder item (open Scales & Matrices to initialize)")
            } else {
                format!("{count} échelle(s) sont encore à 1 niveau par défaut (ouvrez Échelles & Matrices pour initialiser)")
            },
        });
    }
}

fn check_rtp_data(p: &Project, out: &mut Vec<CheckProblem>) {
    let is_en = p.language == Language::En;
    let checker_name = if is_en { "Risk Treatment Plan (RTP)" } else { "Plan de traitement du risque (PTR)" };
    for rtp in &p.rtp_items {
        if !rtp.meta.retained {
            continue;
        }
        if rtp.risk_scenario_ids.is_empty() {
            out.push(CheckProblem {
                checker_id: "RTPDataChecker".into(),
                checker_name: checker_name.into(),
                severity: CheckSeverity::Warning,
                workshop: 5,
                target_name: rtp.meta.name.clone(),
                message: if is_en {
                    "RTP item is not linked to any risk scenario"
                } else {
                    "Action PTR non reliée à un scénario de risque"
                }
                .into(),
            });
        }
        if rtp.due_date_id.is_none() || rtp.depositary_ids.is_empty() {
            out.push(CheckProblem {
                checker_id: "RTPDataChecker".into(),
                checker_name: checker_name.into(),
                severity: CheckSeverity::Info,
                workshop: 5,
                target_name: rtp.meta.name.clone(),
                message: if is_en {
                    "RTP item is missing owner or due date"
                } else {
                    "Action PTR sans responsable ou sans échéance"
                }
                .into(),
            });
        }
    }
}

fn check_residual_risks(p: &Project, out: &mut Vec<CheckProblem>) {
    let is_en = p.language == Language::En;
    let checker_name = if is_en { "Residual Risks Coherence" } else { "Cohérence des risques résiduels" };
    let rl_scale = match p.scale(ScaleKind::RiskLevel) {
        Some(s) => s,
        None => return,
    };
    for ss in &p.strategic_scenarios {
        for rs in &ss.risk_scenarios {
            let init_lvl = rs
                .retained_risk_level_id
                .as_deref()
                .and_then(|id| rl_scale.find(id))
                .map(|i| i.level);
            let res_lvl = rs
                .residual_evaluations
                .get("default")
                .and_then(|e| e.residual_risk_level_id.as_deref())
                .and_then(|id| rl_scale.find(id))
                .map(|i| i.level);
            if let (Some(i), Some(r)) = (init_lvl, res_lvl) {
                if r > i {
                    out.push(CheckProblem {
                        checker_id: "ResidualRisksChecker".into(),
                        checker_name: checker_name.into(),
                        severity: CheckSeverity::Error,
                        workshop: 5,
                        target_name: rs.meta.name.clone(),
                        message: if is_en {
                            "Residual risk level exceeds initial risk level"
                        } else {
                            "Le niveau de risque résiduel est supérieur au risque initial"
                        }
                        .into(),
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_checker_detects_orphans_and_rtp_issues() {
        let mut p = defaults::new_project("CheckTest", ProjectProfile::EbiosRmFr);
        p.business_assets.push(BusinessAsset {
            meta: NamedItem::new("BA Orpheline"),
            ..Default::default()
        });
        p.rtp_items.push(RTPItem {
            meta: NamedItem::new("Action sans lien"),
            ..Default::default()
        });
        let problems = run_all_checks(&p);
        assert!(problems.iter().any(|x| x.checker_id == "RequiredElementsChecker"));
        assert!(problems.iter().any(|x| x.checker_id == "RTPDataChecker"));
    }
}
