use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::enums::*;

pub type Id = String;

pub fn new_id() -> Id {
    Uuid::new_v4().to_string()
}

/// Core metadata shared by all ARM identified/named/retained objects.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NamedItem {
    pub uuid: Id,
    pub original_uuid: Option<Id>,
    pub name: String,
    pub short_name: String,
    pub description: String,
    pub retained: bool,
    #[serde(default)]
    pub properties: HashMap<String, String>,
}

impl NamedItem {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            uuid: new_id(),
            original_uuid: None,
            name: name.into(),
            short_name: String::new(),
            description: String::new(),
            retained: true,
            properties: HashMap::new(),
        }
    }

    pub fn with_short(mut self, short: impl Into<String>) -> Self {
        self.short_name = short.into();
        self
    }

    pub fn with_desc(mut self, desc: impl Into<String>) -> Self {
        self.description = desc.into();
        self
    }

    pub fn with_retained(mut self, retained: bool) -> Self {
        self.retained = retained;
        self
    }
}

/// Scale item with level, optional value, optional color ("R,G,B"), optional lower/upper bounds.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ScaleItem {
    pub meta: NamedItem,
    pub level: i32,
    pub value: String,
    pub color: Option<String>,
    pub lower_value: Option<f64>,
    pub upper_value: Option<f64>,
    pub threshold: Option<f64>,
    pub circle_diameter: Option<i32>,
    pub acceptability: Option<String>,
    pub severity_level_id: Option<Id>,
    pub differences_required: bool,
    pub justification_required: bool,
    #[serde(default)]
    pub applied: bool,
    #[serde(default)]
    pub in_rtp: bool,
    pub associated_statuses: Vec<Id>,
    /// Extra fields for DangerQuotationCriterionItem
    pub dependency: Option<String>,
    pub penetration: Option<String>,
    pub cyber_maturity: Option<String>,
    pub trust: Option<String>,
}

impl ScaleItem {
    pub fn new(name: impl Into<String>, level: i32) -> Self {
        Self {
            meta: NamedItem::new(name),
            level,
            ..Default::default()
        }
    }

    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn with_bounds(mut self, lower: f64, upper: f64) -> Self {
        self.lower_value = Some(lower);
        self.upper_value = Some(upper);
        self
    }

    pub fn with_short(mut self, short: impl Into<String>) -> Self {
        self.meta.short_name = short.into();
        self
    }

    pub fn rgb(&self) -> Option<[u8; 3]> {
        let c = self.color.as_deref()?;
        let parts: Vec<&str> = c.split(',').collect();
        if parts.len() == 3 {
            Some([
                parts[0].trim().parse().ok()?,
                parts[1].trim().parse().ok()?,
                parts[2].trim().parse().ok()?,
            ])
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScaleKind {
    ConfidentialityLevel,
    SecurityNeed,
    ImpactLevel,
    Severity,
    Motivation,
    Resources,
    Activity,
    Relevance,
    Exposure,
    CyberReliability,
    Danger,
    DangerQuotationCriteria,
    Likelihood,
    SuccessProbability,
    TechnicalDifficulty,
    RiskLevel,
    TreatmentChoice,
    CostComplexity,
    DueDate,
    CheckDate,
    Status,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ScaleBase {
    pub uuid: Id,
    pub name: String,
    pub kind: Option<ScaleKind>,
    pub language: Language,
    pub items: Vec<ScaleItem>,
}

impl ScaleBase {
    pub fn find(&self, id: &str) -> Option<&ScaleItem> {
        self.items.iter().find(|i| i.meta.uuid == id)
    }

    pub fn find_by_level(&self, level: i32) -> Option<&ScaleItem> {
        self.items.iter().find(|i| i.level == level)
    }
}

// --- Matrices ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelevanceMatrixEntry {
    pub motivation_id: Id,
    pub resources_id: Id,
    pub relevance_id: Id,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelevanceWithActivityEntry {
    pub relevance_id: Id,
    pub activity_id: Id,
    pub relevance_with_activity_id: Id,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskLevelMatrixEntry {
    pub severity_id: Id,
    pub likelihood_id: Id,
    pub risk_level_id: Id,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedLikelihoodMatrixEntry {
    pub success_probability_id: Id,
    pub technical_difficulty_id: Id,
    pub likelihood_id: Id,
}

// --- Workshop 1: Socle & Cadrage ---

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Participant {
    pub meta: NamedItem,
    pub workshop1_roles: Vec<Id>,
    pub workshop2_roles: Vec<Id>,
    pub workshop3_roles: Vec<Id>,
    pub workshop4_roles: Vec<Id>,
    pub workshop5_roles: Vec<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Role {
    pub meta: NamedItem,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Mission {
    pub meta: NamedItem,
    pub business_asset_ids: Vec<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessAsset {
    pub meta: NamedItem,
    pub nature_id: Option<Id>,
    pub supporting_asset_ids: Vec<Id>,
    pub depositary_ids: Vec<Id>,
    pub security_criterion_ids: Vec<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SupportingAsset {
    pub meta: NamedItem,
    #[serde(default)]
    pub parent_id: Option<Id>,
    pub supporting_asset_type_ids: Vec<Id>,
    pub depositary_ids: Vec<Id>,
    pub elementary_action_ids: Vec<Id>,
    pub vulnerability_ids: Vec<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SupportingAssetType {
    pub meta: NamedItem,
    pub parent_type_id: Option<Id>,
    pub children_type_ids: Vec<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Depositary {
    pub meta: NamedItem,
    pub business_asset_ids: Vec<Id>,
    pub supporting_asset_ids: Vec<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SecurityCriterion {
    pub meta: NamedItem,
    pub security_need_scale_id: Option<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ImpactType {
    pub meta: NamedItem,
    pub parent_type_id: Option<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Impact {
    pub meta: NamedItem,
    pub impact_type_ids: Vec<Id>,
    pub impact_level_id: Option<Id>,
    pub feared_event_ids: Vec<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FearedEvent {
    pub meta: NamedItem,
    pub target_ids: Vec<Id>,
    pub impact_ids: Vec<Id>,
    pub security_criterion_id: Option<Id>,
    pub security_need_id: Option<Id>,
    pub proposed_severity_id: Option<Id>,
    pub retained_severity_id: Option<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SecurityMeasure {
    pub meta: NamedItem,
    pub theme: String,
    #[serde(default)]
    pub base_id: Option<Id>,
    pub security_measure_type_id: Option<Id>,
    pub status_id: Option<Id>,
    pub justification: String,
    pub level: String,
    pub associated_measure_ids: Vec<Id>,
    pub severity_reduction: i32,
    pub likelihood_reduction: i32,
    pub rtp_item_id: Option<Id>,
}

/// Reference Standard (SecurityMeasuresBase in arm.ecore): e.g., "Guide d'hygiène informatique ANSSI".
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SecurityMeasuresBase {
    pub meta: NamedItem,
    pub reference_standard_type_id: Option<Id>,
    pub status_id: Option<Id>,
    pub security_measure_status_scale_id: Option<Id>,
    pub reference_standard_status_scale_id: Option<Id>,
    pub justification: String,
    pub measure_ids: Vec<Id>,
}

// --- Workshop 2: Sources de Risque & Objectifs Visés ---

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RiskOrigin {
    pub meta: NamedItem,
    pub risk_origin_type_id: Option<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TargetObjective {
    pub meta: NamedItem,
    pub target_objective_type_id: Option<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DesiredEndState {
    pub meta: NamedItem,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RiskOriginWithTargetObjective {
    pub meta: NamedItem,
    pub risk_origin_id: Option<Id>,
    pub target_objective_id: Option<Id>,
    pub desired_end_state_id: Option<Id>,
    pub motivation_id: Option<Id>,
    pub resources_id: Option<Id>,
    pub activity_id: Option<Id>,
    pub proposed_relevance_id: Option<Id>,
    pub retained_relevance_id: Option<Id>,
    pub operating_mode_ids: Vec<Id>,
    pub activity_area_ids: Vec<Id>,
    pub attack_tool_ids: Vec<Id>,
    pub arm_feat_ids: Vec<Id>,
    pub justification: String,
    pub feared_event_ids: Vec<Id>,
}

// --- Workshop 3: Écosystème & Scénarios Stratégiques ---

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DangerQuotation {
    pub dependency_level_id: Option<Id>,
    pub penetration_level_id: Option<Id>,
    pub cyber_maturity_level_id: Option<Id>,
    pub trust_level_id: Option<Id>,
    pub threshold_level: Option<f64>,
    pub custom_exposure: Option<f64>,
    pub custom_cyber_reliability: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Stakeholder {
    pub meta: NamedItem,
    pub stakeholder_type_id: Option<Id>,
    pub initial_danger: DangerQuotation,
    pub residual_danger: DangerQuotation,
    pub security_measure_ids: Vec<Id>,
    pub risk_origin_ids: Vec<Id>,
    pub critical: bool,
    pub justification: String,
    pub stakeholder_ids: Vec<Id>,
    pub business_asset_ids: Vec<Id>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SSNodeKind {
    #[default]
    RiskOrigin,
    Stakeholder,
    BusinessAsset,
    TargetObjective,
    IntermediateEvent,
    FearedEvent,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SSNode {
    pub uuid: Id,
    pub kind: SSNodeKind,
    pub element_id: Option<Id>,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub name_format: NameFormat,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SSLink {
    pub uuid: Id,
    pub source_node_id: Id,
    pub target_node_id: Id,
    pub risk_scenario_id: Option<Id>,
    pub one_way: bool,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StrategicScenario {
    pub meta: NamedItem,
    pub roto_id: Option<Id>,
    pub nodes: Vec<SSNode>,
    pub links: Vec<SSLink>,
    pub risk_scenarios: Vec<RiskScenario>,
    pub proposed_severity_id: Option<Id>,
    pub justification: String,
}

// --- Workshop 4: Scénarios Opérationnels & Risques ---

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CyberKillChainPhase {
    pub meta: NamedItem,
    pub elementary_action_type_ids: Vec<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ElementaryActionType {
    pub meta: NamedItem,
    pub parent_type_id: Option<Id>,
    pub icon_path: String,
    pub cyber_kill_chain_phase_ids: Vec<Id>,
    pub supporting_asset_ids: Vec<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ElementaryAction {
    pub meta: NamedItem,
    pub elementary_action_type_ids: Vec<Id>,
    pub supporting_asset_ids: Vec<Id>,
    pub vulnerability_ids: Vec<Id>,
    pub likelihood_id: Option<Id>,
    pub success_probability_id: Option<Id>,
    pub technical_difficulty_id: Option<Id>,
    pub detectable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Vulnerability {
    pub meta: NamedItem,
    pub references: String,
    pub date: String,
    pub cvss: Option<f64>,
    pub supporting_asset_ids: Vec<Id>,
    pub elementary_action_ids: Vec<Id>,
    pub status: String,
    pub attack_vector: String,
    pub attack_complexity: String,
    pub privileges_required: String,
    pub user_interaction: String,
    pub scope: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OSNodeKind {
    #[default]
    ElementaryAction,
    SupportingAsset,
    Stakeholder,
    AndGroup,
    OrGroup,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OSNode {
    pub uuid: Id,
    pub kind: OSNodeKind,
    pub element_id: Option<Id>,
    pub phase_id: Option<Id>,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub likelihood_id: Option<Id>,
    pub likelihood_justification: String,
    pub proposed_residual_likelihood_id: Option<Id>,
    pub retained_residual_likelihood_id: Option<Id>,
    pub security_measures_to_apply: Vec<Id>,
    pub detectable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OSLink {
    pub uuid: Id,
    pub path_id: Option<Id>,
    pub source_node_id: Id,
    pub target_node_id: Id,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OSPath {
    pub meta: NamedItem,
    pub first_node_ids: Vec<Id>,
    pub color: Option<String>,
    pub proposed_likelihood_id: Option<Id>,
    pub retained_likelihood_id: Option<Id>,
    pub likelihood_justification: String,
    pub success_probability_id: Option<Id>,
    pub technical_difficulty_id: Option<Id>,
    pub proposed_residual_likelihood_id: Option<Id>,
    pub retained_residual_likelihood_id: Option<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OperationalScenario {
    pub meta: NamedItem,
    pub nodes: Vec<OSNode>,
    pub links: Vec<OSLink>,
    pub paths: Vec<OSPath>,
    pub likelihood_display: LikelihoodDisplay,
    pub proposed_likelihood_id: Option<Id>,
    pub retained_likelihood_id: Option<Id>,
    pub likelihood_justification: String,
    pub proposed_residual_likelihood_id: Option<Id>,
    pub retained_residual_likelihood_id: Option<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RiskScenario {
    pub meta: NamedItem,
    pub operational_scenario: OperationalScenario,
    pub proposed_severity_id: Option<Id>,
    pub retained_severity_id: Option<Id>,
    pub retained_risk_level_id: Option<Id>,
    pub depositary_ids: Vec<Id>,
    pub treatment_choice_id: Option<Id>,
    pub comment: String,
    pub residual_evaluations: HashMap<Id, ResidualRiskEvaluation>,
}

// --- Workshop 5: Plan de Traitement des Risques (RTP) & Risques Résiduels ---

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResidualRiskEvaluation {
    pub uuid: Id,
    pub due_date_id: Option<Id>,
    pub description: String,
    pub feared_event_ids: Vec<Id>,
    pub security_measure_ids: Vec<Id>,
    pub residual_severity_id: Option<Id>,
    pub residual_likelihood_id: Option<Id>,
    pub residual_risk_management: String,
    pub residual_risk_level_id: Option<Id>,
    pub calculated_severity: Option<f64>,
    pub calculated_likelihood: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RTPItemCheck {
    pub uuid: Id,
    pub check_date_id: Id,
    pub status_id: Option<Id>,
    pub comment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RTPItem {
    pub meta: NamedItem,
    pub security_measure_id: Option<Id>,
    pub associated_element_ids: Vec<Id>,
    pub risk_scenario_ids: Vec<Id>,
    pub depositary_ids: Vec<Id>,
    pub implementation_difficulty: String,
    pub cost_complexity_id: Option<Id>,
    pub due_date_id: Option<Id>,
    pub corrected_due_date_id: Option<Id>,
    pub comment: String,
    pub checks: Vec<RTPItemCheck>,
}

// --- Project Root ---

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DateWorkshop {
    pub uuid: Id,
    pub workshop_id: i32,
    pub name: String,
    pub date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Version {
    pub uuid: Id,
    pub name: String,
    pub description: String,
    pub creation_date: String,
    pub version_type: VersionType,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SimpleCatalogItem {
    pub meta: NamedItem,
    pub parent_id: Option<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Project {
    pub uuid: Id,
    pub name: String,
    pub short_name: String,
    pub description: String,
    pub project_type: ProjectType,
    pub profile: ProjectProfile,
    pub language: Language,
    pub date: String,
    pub study_objectives_text: String,
    pub studied_object: String,
    pub strategic_cycles_duration: String,
    pub operational_cycles_duration: String,
    pub constraints: String,
    pub study_objectives: Vec<StudyObjective>,
    pub confidentiality_id: Option<Id>,
    pub likelihood_calculation_method: CalculationMethod,
    pub severity_calculation_method: CalculationMethod,
    pub dates_workshops: Vec<DateWorkshop>,
    pub versions: Vec<Version>,
    pub workshop_progress: HashMap<i32, i32>,

    // Scales
    pub scales: HashMap<ScaleKind, ScaleBase>,
    /// Additional scale bases when a project defines multiple scales of the same kind
    /// (e.g., 4 SecurityNeedScales for C/D/I/T or multiple StatusScales).
    #[serde(default)]
    pub extra_scales: Vec<ScaleBase>,

    // Matrices
    pub relevance_matrix: Vec<RelevanceMatrixEntry>,
    pub relevance_with_activity_matrix: Vec<RelevanceWithActivityEntry>,
    pub risk_level_matrix: Vec<RiskLevelMatrixEntry>,
    pub advanced_likelihood_matrix: Vec<AdvancedLikelihoodMatrixEntry>,

    // Workshop 1
    pub roles: Vec<Role>,
    pub participants: Vec<Participant>,
    pub missions: Vec<Mission>,
    pub natures: Vec<SimpleCatalogItem>,
    pub business_assets: Vec<BusinessAsset>,
    pub supporting_asset_types: Vec<SupportingAssetType>,
    pub supporting_assets: Vec<SupportingAsset>,
    pub depositaries: Vec<Depositary>,
    pub security_criteria: Vec<SecurityCriterion>,
    pub impact_types: Vec<ImpactType>,
    pub impacts: Vec<Impact>,
    pub feared_events: Vec<FearedEvent>,
    pub security_measure_types: Vec<SimpleCatalogItem>,
    pub security_measures: Vec<SecurityMeasure>,
    #[serde(default)]
    pub security_measures_bases: Vec<SecurityMeasuresBase>,
    pub reference_standard_types: Vec<SimpleCatalogItem>,
    #[serde(default)]
    pub hypotheses: Vec<SimpleCatalogItem>,
    #[serde(default)]
    pub references: Vec<SimpleCatalogItem>,

    // Workshop 2
    pub risk_origin_types: Vec<SimpleCatalogItem>,
    pub risk_origins: Vec<RiskOrigin>,
    pub target_objective_types: Vec<SimpleCatalogItem>,
    pub target_objectives: Vec<TargetObjective>,
    pub desired_end_states: Vec<DesiredEndState>,
    pub roto_pairs: Vec<RiskOriginWithTargetObjective>,
    pub activity_areas: Vec<SimpleCatalogItem>,
    pub attack_tools: Vec<SimpleCatalogItem>,
    pub arm_feats: Vec<SimpleCatalogItem>,

    // Workshop 3
    pub stakeholder_types: Vec<SimpleCatalogItem>,
    pub stakeholders: Vec<Stakeholder>,
    pub intermediate_events: Vec<SimpleCatalogItem>,
    pub strategic_scenarios: Vec<StrategicScenario>,

    // Workshop 4
    pub cyber_kill_chain_phases: Vec<CyberKillChainPhase>,
    pub elementary_action_types: Vec<ElementaryActionType>,
    pub elementary_actions: Vec<ElementaryAction>,
    pub vulnerabilities: Vec<Vulnerability>,
    #[serde(default)]
    pub operating_modes: Vec<OperationalScenario>,

    // Workshop 5
    pub rtp_items: Vec<RTPItem>,

    // ARM 3.4 Topology & Diagram Passthrough
    #[serde(default)]
    pub ecosystem_uuid: Option<Id>,
    #[serde(default)]
    pub system_uuid: Option<Id>,
    #[serde(default)]
    pub raw_diagram_roots_xml: Vec<String>,
}

impl Project {
    pub fn scale(&self, kind: ScaleKind) -> Option<&ScaleBase> {
        self.scales.get(&kind)
    }

    pub fn scale_mut(&mut self, kind: ScaleKind) -> &mut ScaleBase {
        let lang = self.language;
        self.scales.entry(kind).or_insert_with(|| ScaleBase {
            uuid: new_id(),
            name: Self::default_scale_name(kind, lang == Language::En).to_string(),
            kind: Some(kind),
            language: lang,
            items: Vec::new(),
        })
    }

    pub fn default_scale_name(kind: ScaleKind, is_en: bool) -> &'static str {
        match (kind, is_en) {
            (ScaleKind::ConfidentialityLevel, false) => "Niveau de confidentialité",
            (ScaleKind::ConfidentialityLevel, true) => "Confidentiality Level",
            (ScaleKind::SecurityNeed, false) => "Besoin de sécurité",
            (ScaleKind::SecurityNeed, true) => "Security Need",
            (ScaleKind::ImpactLevel, false) => "Niveau d'impact",
            (ScaleKind::ImpactLevel, true) => "Impact Level",
            (ScaleKind::Severity, false) => "Gravité",
            (ScaleKind::Severity, true) => "Severity",
            (ScaleKind::Motivation, _) => "Motivation",
            (ScaleKind::Resources, false) => "Ressources",
            (ScaleKind::Resources, true) => "Resources",
            (ScaleKind::Activity, false) => "Activité",
            (ScaleKind::Activity, true) => "Activity",
            (ScaleKind::Relevance, false) => "Pertinence",
            (ScaleKind::Relevance, true) => "Relevance",
            (ScaleKind::Exposure, false) => "Exposition",
            (ScaleKind::Exposure, true) => "Exposure",
            (ScaleKind::CyberReliability, false) => "Fiabilité cyber",
            (ScaleKind::CyberReliability, true) => "Cyber Reliability",
            (ScaleKind::Danger, _) => "Danger",
            (ScaleKind::DangerQuotationCriteria, false) => "Critères de cotation du danger",
            (ScaleKind::DangerQuotationCriteria, true) => "Danger Quotation Criteria",
            (ScaleKind::Likelihood, false) => "Vraisemblance",
            (ScaleKind::Likelihood, true) => "Likelihood",
            (ScaleKind::SuccessProbability, false) => "Probabilité de succès",
            (ScaleKind::SuccessProbability, true) => "Success Probability",
            (ScaleKind::TechnicalDifficulty, false) => "Difficulté technique",
            (ScaleKind::TechnicalDifficulty, true) => "Technical Difficulty",
            (ScaleKind::RiskLevel, false) => "Niveau de risque",
            (ScaleKind::RiskLevel, true) => "Risk Level",
            (ScaleKind::TreatmentChoice, false) => "Choix de traitement",
            (ScaleKind::TreatmentChoice, true) => "Treatment Choice",
            (ScaleKind::CostComplexity, false) => "Coût / Complexité",
            (ScaleKind::CostComplexity, true) => "Cost / Complexity",
            (ScaleKind::DueDate, false) => "Échéance",
            (ScaleKind::DueDate, true) => "Due Date",
            (ScaleKind::CheckDate, false) => "Date de contrôle",
            (ScaleKind::CheckDate, true) => "Check Date",
            (ScaleKind::Status, false) => "État d'application",
            (ScaleKind::Status, true) => "Application Status",
        }
    }

    pub fn find_scale_by_uuid(&self, uuid: &str) -> Option<&ScaleBase> {
        self.scales
            .values()
            .find(|s| s.uuid == uuid)
            .or_else(|| self.extra_scales.iter().find(|s| s.uuid == uuid))
    }

    pub fn all_scales_of_kind(&self, kind: ScaleKind) -> Vec<&ScaleBase> {
        let mut out = Vec::new();
        if let Some(primary) = self.scales.get(&kind) {
            out.push(primary);
        }
        for s in &self.extra_scales {
            if s.kind == Some(kind) {
                out.push(s);
            }
        }
        out
    }

    pub fn find_scale_item(&self, kind: ScaleKind, id: &str) -> Option<&ScaleItem> {
        if let Some(item) = self.scales.get(&kind).and_then(|s| s.find(id)) {
            return Some(item);
        }
        self.extra_scales
            .iter()
            .filter(|s| s.kind == Some(kind))
            .find_map(|s| s.find(id))
    }

    pub fn find_any_scale_item(&self, id: &str) -> Option<&ScaleItem> {
        self.scales
            .values()
            .find_map(|s| s.find(id))
            .or_else(|| self.extra_scales.iter().find_map(|s| s.find(id)))
    }

    /// Detect ARM 3.4 default 1-item unconfigured placeholder scales (e.g. "Likelihood scale" -> "Likelihood").
    pub fn is_placeholder_scale(base: &ScaleBase) -> bool {
        if base.items.len() > 1 {
            return false;
        }
        let n = base.name.to_lowercase();
        base.items.is_empty()
            || n.ends_with(" scale")
            || base.items.first().map(|i| {
                matches!(
                    i.meta.name.as_str(),
                    "Likelihood"
                        | "Risk level"
                        | "Danger level"
                        | "Danger quotation criterion"
                        | "Confidentiality level"
                        | "Cost / complexity"
                        | "Cyber reliability"
                        | "Exposure"
                        | "Motivation"
                        | "Resources"
                        | "Activity"
                        | "Relevance"
                        | "Success probability"
                        | "Technical difficulty"
                        | "Due date"
                        | "Check date"
                        | "Treatment choice"
                )
            }).unwrap_or(false)
    }

    pub fn has_unconfigured_scales(&self) -> bool {
        self.scales.values().any(Self::is_placeholder_scale)
    }
}
