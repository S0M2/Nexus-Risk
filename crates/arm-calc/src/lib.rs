use arm_model::*;

/// Look up a scale item's level by ID.
pub fn scale_level(project: &Project, kind: ScaleKind, id: Option<&str>) -> Option<i32> {
    let id = id?;
    project.find_scale_item(kind, id).map(|i| i.level)
}

/// Workshop 2: Compute proposed relevance for a ROTO pair.
/// Step 1: Motivation x Resources -> Relevance (via RelevanceMatrix)
/// Step 2: Relevance x Activity -> RelevanceWithActivity (via RelevanceWithActivityMatrix), if Activity is set.
pub fn compute_roto_relevance(project: &Project, roto: &RiskOriginWithTargetObjective) -> Option<Id> {
    let mot = roto.motivation_id.as_deref()?;
    let res = roto.resources_id.as_deref()?;

    let base_rel = project
        .relevance_matrix
        .iter()
        .find(|e| e.motivation_id == mot && e.resources_id == res)
        .map(|e| e.relevance_id.clone())?;

    if let Some(act) = roto.activity_id.as_deref() {
        if let Some(with_act) = project
            .relevance_with_activity_matrix
            .iter()
            .find(|e| e.relevance_id == base_rel && e.activity_id == act)
            .map(|e| e.relevance_with_activity_id.clone())
        {
            return Some(with_act);
        }
    }

    Some(base_rel)
}

/// Workshop 3: Result of DangerQuotation calculation for a Stakeholder.
#[derive(Debug, Clone, Default)]
pub struct DangerResult {
    pub exposure: f64,
    pub cyber_reliability: f64,
    pub threshold: f64,
    pub exposure_item_id: Option<Id>,
    pub cyber_reliability_item_id: Option<Id>,
    pub danger_item_id: Option<Id>,
}

/// Compute Exposure = Dependency * Penetration, CyberReliability = CyberMaturity * Trust,
/// Threshold = Exposure / CyberReliability, and match against ExposureScale, CyberReliabilityScale, DangerScale.
pub fn compute_danger(project: &Project, q: &DangerQuotation) -> Option<DangerResult> {
    let exposure = if let Some(custom) = q.custom_exposure {
        custom
    } else {
        let dep = scale_level(project, ScaleKind::DangerQuotationCriteria, q.dependency_level_id.as_deref())? as f64;
        let pen = scale_level(project, ScaleKind::DangerQuotationCriteria, q.penetration_level_id.as_deref())? as f64;
        dep * pen
    };

    let cyber_reliability = if let Some(custom) = q.custom_cyber_reliability {
        custom
    } else {
        let mat = scale_level(project, ScaleKind::DangerQuotationCriteria, q.cyber_maturity_level_id.as_deref())? as f64;
        let tru = scale_level(project, ScaleKind::DangerQuotationCriteria, q.trust_level_id.as_deref())? as f64;
        mat * tru
    };

    let threshold = if let Some(t) = q.threshold_level {
        t
    } else if cyber_reliability > 0.0 {
        exposure / cyber_reliability
    } else {
        exposure
    };

    let exposure_item_id = project.scale(ScaleKind::Exposure).and_then(|s| {
        s.items
            .iter()
            .find(|i| {
                let lo = i.lower_value.unwrap_or(f64::MIN);
                let hi = i.upper_value.unwrap_or(f64::MAX);
                exposure >= lo && exposure <= hi
            })
            .map(|i| i.meta.uuid.clone())
    });

    let cyber_reliability_item_id = project.scale(ScaleKind::CyberReliability).and_then(|s| {
        s.items
            .iter()
            .find(|i| {
                let lo = i.lower_value.unwrap_or(f64::MIN);
                let hi = i.upper_value.unwrap_or(f64::MAX);
                cyber_reliability >= lo && cyber_reliability <= hi
            })
            .map(|i| i.meta.uuid.clone())
    });

    let danger_item_id = project.scale(ScaleKind::Danger).and_then(|s| {
        let mut sorted: Vec<&ScaleItem> = s.items.iter().collect();
        sorted.sort_by(|a, b| a.level.cmp(&b.level));
        sorted
            .iter()
            .find(|i| i.threshold.map(|t| threshold <= t).unwrap_or(false))
            .or_else(|| sorted.last())
            .map(|i| i.meta.uuid.clone())
    });

    Some(DangerResult {
        exposure,
        cyber_reliability,
        threshold,
        exposure_item_id,
        cyber_reliability_item_id,
        danger_item_id,
    })
}

/// Workshop 1: Compute proposed severity for a FearedEvent from its linked Impacts.
pub fn compute_feared_event_severity(project: &Project, fe: &FearedEvent) -> Option<Id> {
    let sev_scale = project.scale(ScaleKind::Severity)?;
    let mut max_sev: Option<&ScaleItem> = None;

    for imp_id in &fe.impact_ids {
        if let Some(imp) = project.impacts.iter().find(|i| &i.meta.uuid == imp_id) {
            if let Some(imp_lvl_id) = &imp.impact_level_id {
                if let Some(imp_lvl) = project.find_scale_item(ScaleKind::ImpactLevel, imp_lvl_id) {
                    if let Some(sev_id) = &imp_lvl.severity_level_id {
                        if let Some(sev) = sev_scale.find(sev_id) {
                            if max_sev.map(|m| sev.level > m.level).unwrap_or(true) {
                                max_sev = Some(sev);
                            }
                        }
                    }
                }
            }
        }
    }

    max_sev.map(|s| s.meta.uuid.clone())
}

/// Workshop 3: Compute proposed severity for a StrategicScenario from its ROTO's feared events.
pub fn compute_strategic_scenario_severity(project: &Project, ss: &StrategicScenario) -> Option<Id> {
    let roto_id = ss.roto_id.as_deref()?;
    let roto = project.roto_pairs.iter().find(|r| r.meta.uuid == roto_id)?;
    let sev_scale = project.scale(ScaleKind::Severity)?;

    let mut max_sev: Option<&ScaleItem> = None;
    for fe_id in &roto.feared_event_ids {
        if let Some(fe) = project.feared_events.iter().find(|f| &f.meta.uuid == fe_id) {
            let sev_id = fe.retained_severity_id.as_deref().or(fe.proposed_severity_id.as_deref());
            if let Some(sid) = sev_id {
                if let Some(sev) = sev_scale.find(sid) {
                    if max_sev.map(|m| sev.level > m.level).unwrap_or(true) {
                        max_sev = Some(sev);
                    }
                }
            }
        }
    }

    max_sev.map(|s| s.meta.uuid.clone())
}

fn eval_os_node_level(
    os: &OperationalScenario,
    lik_scale: &ScaleBase,
    node_id: &str,
    visited: &mut std::collections::HashSet<String>,
) -> Option<i32> {
    if !visited.insert(node_id.to_string()) {
        return None;
    }
    let node = os.nodes.iter().find(|n| n.uuid == node_id)?;
    let res = match node.kind {
        OSNodeKind::AndGroup => {
            let incoming: Vec<i32> = os
                .links
                .iter()
                .filter(|l| l.target_node_id == node_id)
                .filter_map(|l| eval_os_node_level(os, lik_scale, &l.source_node_id, visited))
                .collect();
            incoming.into_iter().min()
        }
        OSNodeKind::OrGroup => {
            let incoming: Vec<i32> = os
                .links
                .iter()
                .filter(|l| l.target_node_id == node_id)
                .filter_map(|l| eval_os_node_level(os, lik_scale, &l.source_node_id, visited))
                .collect();
            incoming.into_iter().max()
        }
        _ => {
            let own = node
                .likelihood_id
                .as_deref()
                .and_then(|id| lik_scale.find(id))
                .map(|i| i.level);
            let incoming: Vec<i32> = os
                .links
                .iter()
                .filter(|l| l.target_node_id == node_id)
                .filter_map(|l| eval_os_node_level(os, lik_scale, &l.source_node_id, visited))
                .collect();
            match (own, incoming.into_iter().min()) {
                (Some(o), Some(inc)) => Some(o.min(inc)),
                (Some(o), None) => Some(o),
                (None, Some(inc)) => Some(inc),
                (None, None) => None,
            }
        }
    };
    visited.remove(node_id);
    res
}

/// Workshop 4: Compute likelihood for an OperationalScenario using the project's CalculationMethod.
/// - Standard / Express: evaluates `OSLink`s + `AndGroup` (`min`) / `OrGroup` (`max`) when present,
///   or falls back to path max / weakest link across elementary actions.
/// - StandardMultiplicative: product of normalized node probabilities (level / max_level).
/// - StandardAdditive: average/sum bounded to scale.
/// - Advanced: uses SuccessProbability x TechnicalDifficulty via AdvancedLikelihoodMatrix.
pub fn compute_operational_scenario_likelihood(project: &Project, os: &OperationalScenario) -> Option<Id> {
    let lik_scale = project.scale(ScaleKind::Likelihood)?;
    if lik_scale.items.is_empty() {
        return None;
    }
    let max_level = lik_scale.items.iter().map(|i| i.level).max().unwrap_or(4).max(1);

    // Collect node likelihood levels
    let node_levels: Vec<i32> = os
        .nodes
        .iter()
        .filter(|n| n.kind == OSNodeKind::ElementaryAction)
        .filter_map(|n| {
            n.likelihood_id
                .as_deref()
                .and_then(|id| lik_scale.find(id))
                .map(|i| i.level)
        })
        .collect();

    let has_gates_or_links = !os.links.is_empty()
        && os
            .nodes
            .iter()
            .any(|n| matches!(n.kind, OSNodeKind::AndGroup | OSNodeKind::OrGroup));

    if node_levels.is_empty() && os.paths.is_empty() && !has_gates_or_links {
        return None;
    }

    if project.likelihood_calculation_method == CalculationMethod::Express {
        // ARM 3.4 Express mode: likelihood is strictly manual, never auto-overwritten.
        return None;
    }

    let node_reduced_level = |n: &OSNode| -> Option<i32> {
        let base_lvl = n
            .likelihood_id
            .as_deref()
            .and_then(|id| lik_scale.find(id))
            .map(|i| i.level)?;
        let reductions: Vec<i32> = n
            .security_measures_to_apply
            .iter()
            .filter_map(|mid| project.security_measures.iter().find(|m| &m.meta.uuid == mid))
            .map(|m| m.likelihood_reduction.clamp(0, 100))
            .filter(|&r| r > 0)
            .collect();
        if reductions.is_empty() {
            return Some(base_lvl);
        }
        match project.likelihood_calculation_method {
            CalculationMethod::StandardMultiplicative => {
                let factor: f64 = reductions.iter().map(|&r| 1.0 - (r as f64 / 100.0)).product();
                Some(((base_lvl as f64) * factor).ceil().clamp(1.0, max_level as f64) as i32)
            }
            CalculationMethod::StandardAdditive => {
                let sum_pct: f64 = reductions.iter().map(|&r| r as f64 / 100.0).sum();
                let factor = (1.0 - sum_pct).max(0.0);
                Some(((base_lvl as f64) * factor).ceil().clamp(1.0, max_level as f64) as i32)
            }
            _ => Some(base_lvl),
        }
    };

    let target_level = match project.likelihood_calculation_method {
        CalculationMethod::Express => return None,
        CalculationMethod::Standard
        | CalculationMethod::StandardMultiplicative
        | CalculationMethod::StandardAdditive => {
            if has_gates_or_links {
                // Evaluate sink nodes (nodes with no outgoing links) and take max across parallel attack branches
                let sinks: Vec<&OSNode> = os
                    .nodes
                    .iter()
                    .filter(|n| !os.links.iter().any(|l| l.source_node_id == n.uuid))
                    .collect();
                let mut sink_vals = Vec::new();
                for s in sinks {
                    let mut visited = std::collections::HashSet::new();
                    if let Some(v) = eval_os_node_level(os, lik_scale, &s.uuid, &mut visited) {
                        sink_vals.push(v);
                    }
                }
                sink_vals
                    .into_iter()
                    .max()
                    .unwrap_or_else(|| {
                        os.nodes
                            .iter()
                            .filter_map(node_reduced_level)
                            .min()
                            .unwrap_or(1)
                    })
            } else if !os.paths.is_empty() {
                // Max across paths' retained/proposed likelihoods
                let path_max = os
                    .paths
                    .iter()
                    .filter_map(|p| {
                        p.retained_likelihood_id
                            .as_deref()
                            .or(p.proposed_likelihood_id.as_deref())
                            .and_then(|id| lik_scale.find(id))
                            .map(|i| i.level)
                    })
                    .max();
                path_max.unwrap_or_else(|| {
                    os.nodes
                        .iter()
                        .filter_map(node_reduced_level)
                        .min()
                        .unwrap_or(1)
                })
            } else {
                // Sequential attack steps: weakest link (minimum) after measure reduction
                os.nodes
                    .iter()
                    .filter_map(node_reduced_level)
                    .min()
                    .unwrap_or(1)
            }
        }
        CalculationMethod::Advanced => {
            // Check AdvancedLikelihoodMatrix on paths first; fallback to (min SP, max TD) across ElementaryAction nodes
            let path_lvl = os.paths.iter().filter_map(|p| {
                let sp = p.success_probability_id.as_deref()?;
                let td = p.technical_difficulty_id.as_deref()?;
                project
                    .advanced_likelihood_matrix
                    .iter()
                    .find(|e| e.success_probability_id == sp && e.technical_difficulty_id == td)
                    .and_then(|e| lik_scale.find(&e.likelihood_id))
                    .map(|i| i.level)
            }).max();

            if let Some(lvl) = path_lvl {
                lvl
            } else {
                let sp_scale = project.scale(ScaleKind::SuccessProbability);
                let td_scale = project.scale(ScaleKind::TechnicalDifficulty);
                let mut min_sp: Option<(i32, &str)> = None;
                let mut max_td: Option<(i32, &str)> = None;
                for n in &os.nodes {
                    if let Some(ea_id) = n.element_id.as_deref() {
                        if let Some(ea) = project.elementary_actions.iter().find(|a| a.meta.uuid == ea_id) {
                            if let (Some(sc), Some(sp_id)) = (sp_scale, ea.success_probability_id.as_deref()) {
                                if let Some(item) = sc.find(sp_id) {
                                    if min_sp.map(|(l, _)| item.level < l).unwrap_or(true) {
                                        min_sp = Some((item.level, item.meta.uuid.as_str()));
                                    }
                                }
                            }
                            if let (Some(tc), Some(td_id)) = (td_scale, ea.technical_difficulty_id.as_deref()) {
                                if let Some(item) = tc.find(td_id) {
                                    if max_td.map(|(l, _)| item.level > l).unwrap_or(true) {
                                        max_td = Some((item.level, item.meta.uuid.as_str()));
                                    }
                                }
                            }
                        }
                    }
                }
                if let (Some((_, sp_id)), Some((_, td_id))) = (min_sp, max_td) {
                    project
                        .advanced_likelihood_matrix
                        .iter()
                        .find(|e| e.success_probability_id == sp_id && e.technical_difficulty_id == td_id)
                        .and_then(|e| lik_scale.find(&e.likelihood_id))
                        .map(|i| i.level)
                        .unwrap_or_else(|| *node_levels.iter().min().unwrap_or(&1))
                } else {
                    *node_levels.iter().min().unwrap_or(&1)
                }
            }
        }
    };

    lik_scale
        .find_by_level(target_level)
        .map(|i| i.meta.uuid.clone())
}

/// Workshop 4: Look up RiskLevel from Severity x Likelihood in RiskLevelMatrix.
pub fn compute_risk_level(project: &Project, severity_id: Option<&str>, likelihood_id: Option<&str>) -> Option<Id> {
    let s = severity_id?;
    let l = likelihood_id?;
    project
        .risk_level_matrix
        .iter()
        .find(|e| e.severity_id == s && e.likelihood_id == l)
        .map(|e| e.risk_level_id.clone())
}

/// Workshop 5: Compute residual severity, likelihood, and risk level after applying SecurityMeasures.
pub fn compute_residual_risk(
    project: &Project,
    initial_severity_id: Option<&str>,
    initial_likelihood_id: Option<&str>,
    measure_ids: &[Id],
) -> (Option<Id>, Option<Id>, Option<Id>) {
    let apply_reduction = |cur: i32, min_lvl: i32, reds: &[i32]| -> i32 {
        let mut level = cur as f64;
        for &r in reds {
            if r <= 0 {
                continue;
            }
            if r <= 5 {
                // Discrete level reduction (e.g. 1 = -1 level)
                level -= r as f64;
            } else {
                // Percentage reduction (ARM 3.4: 10..=100%)
                level *= (1.0 - (r.min(100) as f64 / 100.0)).max(0.0);
            }
        }
        (level.ceil() as i32).max(min_lvl)
    };

    let mut sev_reds = Vec::new();
    let mut lik_reds = Vec::new();
    for mid in measure_ids {
        if let Some(m) = project.security_measures.iter().find(|m| &m.meta.uuid == mid) {
            if m.severity_reduction > 0 {
                sev_reds.push(m.severity_reduction);
            }
            if m.likelihood_reduction > 0 {
                lik_reds.push(m.likelihood_reduction);
            }
        }
    }

    let res_sev = initial_severity_id.and_then(|sid| {
        let scale = project.scale(ScaleKind::Severity)?;
        let cur = scale.find(sid)?.level;
        let min_lvl = scale.items.iter().map(|i| i.level).min().unwrap_or(1);
        let new_lvl = apply_reduction(cur, min_lvl, &sev_reds);
        scale.find_by_level(new_lvl).map(|i| i.meta.uuid.clone())
    });

    let res_lik = initial_likelihood_id.and_then(|lid| {
        let scale = project.scale(ScaleKind::Likelihood)?;
        let cur = scale.find(lid)?.level;
        let min_lvl = scale.items.iter().map(|i| i.level).min().unwrap_or(1);
        let new_lvl = apply_reduction(cur, min_lvl, &lik_reds);
        scale.find_by_level(new_lvl).map(|i| i.meta.uuid.clone())
    });

    let res_risk = compute_risk_level(project, res_sev.as_deref(), res_lik.as_deref());
    (res_sev, res_lik, res_risk)
}

/// Automatically propagate and synchronize links and derived evaluations across Workshops 1 -> 5:
/// 1. Bidirectional sync: BusinessAsset <-> Depositary, SupportingAsset <-> Depositary
/// 2. W1: FearedEvent.proposed_severity_id from linked Impacts
/// 3. W2: ROTO.proposed_relevance_id from Motivation x Resources x Activity
/// 4. W3: Auto-create StrategicScenario for each retained ROTO pair (if missing) and compute proposed_severity_id
/// 5. W3->W4: Ensure each StrategicScenario has at least one RiskScenario if retained, inherit severity & depositaries
/// 6. W4: Compute OperationalScenario.proposed_likelihood_id and RiskScenario.retained_risk_level_id
/// 7. W5: Compute ResidualRiskEvaluation for each RiskScenario from linked RTPItems / SecurityMeasures
pub fn sync_project_links(project: &mut Project) {
    // 1. Bidirectional Depositary <-> BusinessAsset / SupportingAsset
    for ba in &project.business_assets {
        for dep_id in &ba.depositary_ids {
            if let Some(dep) = project.depositaries.iter_mut().find(|d| &d.meta.uuid == dep_id) {
                if !dep.business_asset_ids.contains(&ba.meta.uuid) {
                    dep.business_asset_ids.push(ba.meta.uuid.clone());
                }
            }
        }
    }
    for sa in &project.supporting_assets {
        for dep_id in &sa.depositary_ids {
            if let Some(dep) = project.depositaries.iter_mut().find(|d| &d.meta.uuid == dep_id) {
                if !dep.supporting_asset_ids.contains(&sa.meta.uuid) {
                    dep.supporting_asset_ids.push(sa.meta.uuid.clone());
                }
            }
        }
    }

    // 2. W1: FearedEvent proposed severity
    for idx in 0..project.feared_events.len() {
        if let Some(sev) = compute_feared_event_severity(project, &project.feared_events[idx]) {
            project.feared_events[idx].proposed_severity_id = Some(sev.clone());
            if project.feared_events[idx].retained_severity_id.is_none() {
                project.feared_events[idx].retained_severity_id = Some(sev);
            }
        }
    }

    // 3. W2: ROTO proposed relevance
    for idx in 0..project.roto_pairs.len() {
        if let Some(rel) = compute_roto_relevance(project, &project.roto_pairs[idx]) {
            project.roto_pairs[idx].proposed_relevance_id = Some(rel.clone());
            if project.roto_pairs[idx].retained_relevance_id.is_none() {
                project.roto_pairs[idx].retained_relevance_id = Some(rel);
            }
        }
    }

    // 4. W3: Auto-create StrategicScenario ONLY for retained & configured ROTO pairs
    // (avoid polluting real ARM files like Dino-Secure.arm that have an empty placeholder RO/TO01)
    let retained_rotos: Vec<(Id, String, Option<Id>, Option<Id>, Vec<Id>)> = project
        .roto_pairs
        .iter()
        .filter(|r| {
            r.meta.retained
                && (!r.meta.name.trim().is_empty()
                    || r.risk_origin_id.is_some()
                    || r.target_objective_id.is_some())
        })
        .map(|r| {
            (
                r.meta.uuid.clone(),
                r.meta.name.clone(),
                r.risk_origin_id.clone(),
                r.target_objective_id.clone(),
                r.feared_event_ids.clone(),
            )
        })
        .collect();

    for (roto_id, roto_name, ro_id, to_id, fe_ids) in retained_rotos {
        if !project.strategic_scenarios.iter().any(|ss| ss.roto_id.as_deref() == Some(roto_id.as_str())) {
            let mut nodes = Vec::new();
            let mut links = Vec::new();

            let ro_label = ro_id
                .as_deref()
                .and_then(|id| project.risk_origins.iter().find(|r| r.meta.uuid == id))
                .map(|r| r.meta.name.clone())
                .unwrap_or_else(|| "Source de risque".into());
            let ro_node_id = new_id();
            nodes.push(SSNode {
                uuid: ro_node_id.clone(),
                kind: SSNodeKind::RiskOrigin,
                element_id: ro_id,
                label: ro_label,
                x: 40.0,
                y: 130.0,
                ..Default::default()
            });

            let mut mid_node_id = ro_node_id.clone();
            if let Some(tid) = to_id {
                let to_label = project
                    .target_objectives
                    .iter()
                    .find(|t| t.meta.uuid == tid)
                    .map(|t| t.meta.name.clone())
                    .unwrap_or_else(|| "Objectif visé".into());
                let to_node_id = new_id();
                nodes.push(SSNode {
                    uuid: to_node_id.clone(),
                    kind: SSNodeKind::TargetObjective,
                    element_id: Some(tid),
                    label: to_label,
                    x: 240.0,
                    y: 70.0,
                    ..Default::default()
                });
                links.push(SSLink {
                    uuid: new_id(),
                    source_node_id: ro_node_id.clone(),
                    target_node_id: to_node_id.clone(),
                    ..Default::default()
                });
                mid_node_id = to_node_id;
            }

            for (i, fid) in fe_ids.iter().enumerate() {
                let fe_label = project
                    .feared_events
                    .iter()
                    .find(|f| &f.meta.uuid == fid)
                    .map(|f| f.meta.name.clone())
                    .unwrap_or_else(|| "Événement redouté".into());
                let fe_node_id = new_id();
                nodes.push(SSNode {
                    uuid: fe_node_id.clone(),
                    kind: SSNodeKind::FearedEvent,
                    element_id: Some(fid.clone()),
                    label: fe_label,
                    x: 450.0,
                    y: 60.0 + (i as f32) * 75.0,
                    ..Default::default()
                });
                links.push(SSLink {
                    uuid: new_id(),
                    source_node_id: mid_node_id.clone(),
                    target_node_id: fe_node_id,
                    ..Default::default()
                });
            }

            project.strategic_scenarios.push(StrategicScenario {
                meta: NamedItem::new(format!("SS - {roto_name}")),
                roto_id: Some(roto_id),
                nodes,
                links,
                ..Default::default()
            });
        }
    }

    // 5 & 6. W3 -> W4: Severity, RiskScenarios, Likelihood, RiskLevel
    for idx in 0..project.strategic_scenarios.len() {
        let prop_sev = compute_strategic_scenario_severity(project, &project.strategic_scenarios[idx]);
        if prop_sev.is_some() {
            project.strategic_scenarios[idx].proposed_severity_id = prop_sev.clone();
        }
        if project.strategic_scenarios[idx].meta.retained && project.strategic_scenarios[idx].risk_scenarios.is_empty() {
            let ss_name = project.strategic_scenarios[idx].meta.name.clone();
            project.strategic_scenarios[idx].risk_scenarios.push(RiskScenario {
                meta: NamedItem::new(format!("RS - {ss_name}")),
                proposed_severity_id: prop_sev.clone(),
                retained_severity_id: prop_sev.clone(),
                ..Default::default()
            });
        }

        let rs_len = project.strategic_scenarios[idx].risk_scenarios.len();
        for r_i in 0..rs_len {
            if project.strategic_scenarios[idx].risk_scenarios[r_i].proposed_severity_id.is_none() {
                project.strategic_scenarios[idx].risk_scenarios[r_i].proposed_severity_id = prop_sev.clone();
            }
            if project.strategic_scenarios[idx].risk_scenarios[r_i].retained_severity_id.is_none() {
                project.strategic_scenarios[idx].risk_scenarios[r_i].retained_severity_id = prop_sev.clone();
            }

            let os_clone = project.strategic_scenarios[idx].risk_scenarios[r_i].operational_scenario.clone();
            if let Some(lik) = compute_operational_scenario_likelihood(project, &os_clone) {
                let os = &mut project.strategic_scenarios[idx].risk_scenarios[r_i].operational_scenario;
                os.proposed_likelihood_id = Some(lik.clone());
                if os.retained_likelihood_id.is_none() {
                    os.retained_likelihood_id = Some(lik);
                }
            }

            let rs_ro = &project.strategic_scenarios[idx].risk_scenarios[r_i];
            let eff_s = rs_ro.retained_severity_id.clone().or_else(|| rs_ro.proposed_severity_id.clone());
            let eff_l = rs_ro.operational_scenario.retained_likelihood_id.clone().or_else(|| rs_ro.operational_scenario.proposed_likelihood_id.clone());
            if let Some(rl) = compute_risk_level(project, eff_s.as_deref(), eff_l.as_deref()) {
                project.strategic_scenarios[idx].risk_scenarios[r_i].retained_risk_level_id = Some(rl);
            }
        }
    }

    // 7. W5: Residual risk calculation from RTPItems (both overall "default" and per DueDateScale milestone)
    let due_dates: Vec<(Id, i32)> = project
        .scale(ScaleKind::DueDate)
        .map(|s| s.items.iter().map(|i| (i.meta.uuid.clone(), i.level)).collect())
        .unwrap_or_default();
    let due_level = |did: Option<&str>| -> i32 {
        did.and_then(|id| due_dates.iter().find(|(u, _)| u == id).map(|(_, l)| *l))
            .unwrap_or(i32::MAX)
    };

    let rtp_snapshot: Vec<(Vec<Id>, Option<Id>, i32)> = project
        .rtp_items
        .iter()
        .filter(|r| r.meta.retained)
        .map(|r| {
            let eff_due = r.corrected_due_date_id.as_deref().or(r.due_date_id.as_deref());
            (r.risk_scenario_ids.clone(), r.security_measure_id.clone(), due_level(eff_due))
        })
        .collect();

    for ss_idx in 0..project.strategic_scenarios.len() {
        let rs_len = project.strategic_scenarios[ss_idx].risk_scenarios.len();
        for r_i in 0..rs_len {
            let rs_id = project.strategic_scenarios[ss_idx].risk_scenarios[r_i].meta.uuid.clone();
            let measure_ids: Vec<Id> = rtp_snapshot
                .iter()
                .filter(|(rs_ids, _, _)| rs_ids.contains(&rs_id))
                .filter_map(|(_, sm_id, _)| sm_id.clone())
                .collect();

            if !measure_ids.is_empty() {
                let rs_ro = &project.strategic_scenarios[ss_idx].risk_scenarios[r_i];
                let init_s = rs_ro.retained_severity_id.clone().or_else(|| rs_ro.proposed_severity_id.clone());
                let init_l = rs_ro.operational_scenario.retained_likelihood_id.clone().or_else(|| rs_ro.operational_scenario.proposed_likelihood_id.clone());
                let (res_s, res_l, res_rl) = compute_residual_risk(project, init_s.as_deref(), init_l.as_deref(), &measure_ids);
                let existing_desc = project.strategic_scenarios[ss_idx].risk_scenarios[r_i]
                    .residual_evaluations
                    .get("default")
                    .map(|e| (e.description.clone(), e.residual_risk_management.clone()))
                    .unwrap_or_default();
                project.strategic_scenarios[ss_idx].risk_scenarios[r_i]
                    .residual_evaluations
                    .insert(
                        "default".into(),
                        ResidualRiskEvaluation {
                            uuid: "default".into(),
                            security_measure_ids: measure_ids,
                            residual_severity_id: res_s,
                            residual_likelihood_id: res_l,
                            residual_risk_level_id: res_rl,
                            description: existing_desc.0,
                            residual_risk_management: existing_desc.1,
                            ..Default::default()
                        },
                    );

                // Cumulative per-DueDate milestone evaluations
                for (dd_id, dd_lvl) in &due_dates {
                    let milestone_measures: Vec<Id> = rtp_snapshot
                        .iter()
                        .filter(|(rs_ids, _, lvl)| rs_ids.contains(&rs_id) && *lvl <= *dd_lvl)
                        .filter_map(|(_, sm_id, _)| sm_id.clone())
                        .collect();
                    let (ms_s, ms_l, ms_rl) = compute_residual_risk(
                        project,
                        init_s.as_deref(),
                        init_l.as_deref(),
                        &milestone_measures,
                    );
                    let prev_m = project.strategic_scenarios[ss_idx].risk_scenarios[r_i]
                        .residual_evaluations
                        .get(dd_id)
                        .map(|e| (e.description.clone(), e.residual_risk_management.clone()))
                        .unwrap_or_default();
                    project.strategic_scenarios[ss_idx].risk_scenarios[r_i]
                        .residual_evaluations
                        .insert(
                            dd_id.clone(),
                            ResidualRiskEvaluation {
                                uuid: dd_id.clone(),
                                due_date_id: Some(dd_id.clone()),
                                security_measure_ids: milestone_measures,
                                residual_severity_id: ms_s,
                                residual_likelihood_id: ms_l,
                                residual_risk_level_id: ms_rl,
                                description: prev_m.0,
                                residual_risk_management: prev_m.1,
                                ..Default::default()
                            },
                        );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_risk_level_and_residual() {
        let p = defaults::new_project("Test", ProjectProfile::EbiosRmFr);
        let sev4 = p.scale(ScaleKind::Severity).unwrap().find_by_level(4).unwrap().meta.uuid.clone();
        let lik4 = p.scale(ScaleKind::Likelihood).unwrap().find_by_level(4).unwrap().meta.uuid.clone();
        let rl = compute_risk_level(&p, Some(&sev4), Some(&lik4)).unwrap();
        let rl_item = p.find_scale_item(ScaleKind::RiskLevel, &rl).unwrap();
        assert_eq!(rl_item.level, 4);

        let mut p2 = p.clone();
        let m = SecurityMeasure {
            meta: NamedItem::new("MFA"),
            severity_reduction: 1,
            likelihood_reduction: 2,
            ..Default::default()
        };
        let mid = m.meta.uuid.clone();
        p2.security_measures.push(m);
        let (rs, rl_id, rr) = compute_residual_risk(&p2, Some(&sev4), Some(&lik4), &[mid]);
        assert_eq!(p2.find_scale_item(ScaleKind::Severity, rs.as_deref().unwrap()).unwrap().level, 3);
        assert_eq!(p2.find_scale_item(ScaleKind::Likelihood, rl_id.as_deref().unwrap()).unwrap().level, 2);
        assert!(rr.is_some());
    }

    #[test]
    fn test_sync_project_links_propagates_w1_to_w5() {
        let mut p = defaults::new_project("AutoSync", ProjectProfile::EbiosRmFr);
        let imp_lvl4 = p.scale(ScaleKind::ImpactLevel).unwrap().find_by_level(4).unwrap().meta.uuid.clone();
        let imp = Impact { meta: NamedItem::new("I1"), impact_level_id: Some(imp_lvl4), ..Default::default() };
        let imp_id = imp.meta.uuid.clone();
        p.impacts.push(imp);

        let fe = FearedEvent { meta: NamedItem::new("FE1"), impact_ids: vec![imp_id], ..Default::default() };
        let fe_id = fe.meta.uuid.clone();
        p.feared_events.push(fe);

        let mot4 = p.scale(ScaleKind::Motivation).unwrap().find_by_level(4).unwrap().meta.uuid.clone();
        let res4 = p.scale(ScaleKind::Resources).unwrap().find_by_level(4).unwrap().meta.uuid.clone();
        let roto = RiskOriginWithTargetObjective {
            meta: NamedItem::new("ROTO1"),
            motivation_id: Some(mot4),
            resources_id: Some(res4),
            feared_event_ids: vec![fe_id],
            ..Default::default()
        };
        p.roto_pairs.push(roto);

        sync_project_links(&mut p);

        assert!(p.feared_events[0].proposed_severity_id.is_some());
        assert!(p.roto_pairs[0].proposed_relevance_id.is_some());
        assert_eq!(p.strategic_scenarios.len(), 1);
        assert!(p.strategic_scenarios[0].nodes.len() >= 2);
        assert!(!p.strategic_scenarios[0].links.is_empty());
        assert_eq!(p.strategic_scenarios[0].risk_scenarios.len(), 1);
        assert!(p.strategic_scenarios[0].risk_scenarios[0].retained_severity_id.is_some());
    }

    #[test]
    fn test_operational_scenario_and_or_gates() {
        let p = defaults::new_project("Gates", ProjectProfile::EbiosRmFr);
        let lik1 = p.scale(ScaleKind::Likelihood).unwrap().find_by_level(1).unwrap().meta.uuid.clone();
        let lik4 = p.scale(ScaleKind::Likelihood).unwrap().find_by_level(4).unwrap().meta.uuid.clone();

        let os_or = OperationalScenario {
            meta: NamedItem::new("OR"),
            nodes: vec![
                OSNode { uuid: "a".into(), kind: OSNodeKind::ElementaryAction, likelihood_id: Some(lik1.clone()), ..Default::default() },
                OSNode { uuid: "b".into(), kind: OSNodeKind::ElementaryAction, likelihood_id: Some(lik4.clone()), ..Default::default() },
                OSNode { uuid: "g".into(), kind: OSNodeKind::OrGroup, ..Default::default() },
            ],
            links: vec![
                OSLink { uuid: "l1".into(), path_id: None, source_node_id: "a".into(), target_node_id: "g".into() },
                OSLink { uuid: "l2".into(), path_id: None, source_node_id: "b".into(), target_node_id: "g".into() },
            ],
            ..Default::default()
        };
        let res_or = compute_operational_scenario_likelihood(&p, &os_or).unwrap();
        assert_eq!(p.find_scale_item(ScaleKind::Likelihood, &res_or).unwrap().level, 4);

        let mut os_and = os_or.clone();
        os_and.nodes[2].kind = OSNodeKind::AndGroup;
        let res_and = compute_operational_scenario_likelihood(&p, &os_and).unwrap();
        assert_eq!(p.find_scale_item(ScaleKind::Likelihood, &res_and).unwrap().level, 1);
    }

    #[test]
    fn test_calculation_methods_express_mult_add_and_empty_roto() {
        let mut p = defaults::new_project("Methods", ProjectProfile::EbiosRmFr);
        let lik4 = p.scale(ScaleKind::Likelihood).unwrap().find_by_level(4).unwrap().meta.uuid.clone();

        // Empty placeholder ROTO should NOT create fake StrategicScenarios
        p.roto_pairs.push(RiskOriginWithTargetObjective {
            meta: NamedItem::new("").with_short("RO/TO01"),
            ..Default::default()
        });
        sync_project_links(&mut p);
        assert!(p.strategic_scenarios.is_empty());

        // Express mode leaves likelihood manual (returns None)
        p.likelihood_calculation_method = CalculationMethod::Express;
        let os = OperationalScenario {
            meta: NamedItem::new("OS"),
            nodes: vec![OSNode {
                uuid: "n1".into(),
                kind: OSNodeKind::ElementaryAction,
                likelihood_id: Some(lik4.clone()),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(compute_operational_scenario_likelihood(&p, &os).is_none());

        // Multiplicative & Additive with 50% reduction security measure on node
        let m = SecurityMeasure {
            meta: NamedItem::new("MFA"),
            likelihood_reduction: 50,
            ..Default::default()
        };
        let mid = m.meta.uuid.clone();
        p.security_measures.push(m);
        let mut os_m = os.clone();
        os_m.nodes[0].security_measures_to_apply.push(mid);

        p.likelihood_calculation_method = CalculationMethod::StandardMultiplicative;
        let res_mult = compute_operational_scenario_likelihood(&p, &os_m).unwrap();
        assert_eq!(p.find_scale_item(ScaleKind::Likelihood, &res_mult).unwrap().level, 2);

        p.likelihood_calculation_method = CalculationMethod::StandardAdditive;
        let res_add = compute_operational_scenario_likelihood(&p, &os_m).unwrap();
        assert_eq!(p.find_scale_item(ScaleKind::Likelihood, &res_add).unwrap().level, 2);
    }
}
