use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ProjectType {
    #[default]
    EbiosRm,
    Iso27005,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ProjectProfile {
    #[default]
    EbiosRmFr,
    EbiosRmEn,
    Iso27005Fr,
    Iso27005En,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Language {
    ProjectLanguage,
    En,
    #[default]
    Fr,
    NotDefined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum CalculationMethod {
    #[default]
    Standard,
    StandardMultiplicative,
    StandardAdditive,
    Advanced,
    Express,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StudyObjective {
    SecurityBase,
    StandardCompliance,
    DangerLevelEvaluation,
    IdentifyScenarios,
    PreliminaryStudy,
    RiskStudy,
    SecurityAudit,
    DetectionAndReactionSystems,
}

impl StudyObjective {
    pub fn all() -> &'static [StudyObjective] {
        &[
            Self::SecurityBase,
            Self::StandardCompliance,
            Self::DangerLevelEvaluation,
            Self::IdentifyScenarios,
            Self::PreliminaryStudy,
            Self::RiskStudy,
            Self::SecurityAudit,
            Self::DetectionAndReactionSystems,
        ]
    }

    pub fn label(&self, lang: Language) -> &'static str {
        match (self, lang) {
            (Self::SecurityBase, Language::En) => "Establish security baseline",
            (Self::SecurityBase, _) => "Établir le socle de sécurité",
            (Self::StandardCompliance, Language::En) => "Standard compliance",
            (Self::StandardCompliance, _) => "Conformité à un référentiel",
            (Self::DangerLevelEvaluation, Language::En) => "Evaluate ecosystem danger level",
            (Self::DangerLevelEvaluation, _) => "Évaluer le niveau de danger de l'écosystème",
            (Self::IdentifyScenarios, Language::En) => "Identify strategic & operational scenarios",
            (Self::IdentifyScenarios, _) => "Identifier les scénarios de risque",
            (Self::PreliminaryStudy, Language::En) => "Preliminary risk study",
            (Self::PreliminaryStudy, _) => "Étude préliminaire",
            (Self::RiskStudy, Language::En) => "Complete risk study",
            (Self::RiskStudy, _) => "Étude de risques complète",
            (Self::SecurityAudit, Language::En) => "Security audit",
            (Self::SecurityAudit, _) => "Audit de sécurité",
            (Self::DetectionAndReactionSystems, Language::En) => "Detection & reaction systems",
            (Self::DetectionAndReactionSystems, _) => "Systèmes de détection et de réaction",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum VersionType {
    #[default]
    IntermediateVersion,
    OperationalCycle,
    StrategicCycle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum LikelihoodDisplay {
    #[default]
    Initial,
    InitialResidual,
    Residual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum NameFormat {
    #[default]
    DefaultName,
    Name,
    ShortName,
    LongName,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ShortNameStrategy {
    #[default]
    Preferences,
    Custom,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum MatchKey {
    #[default]
    Uuid,
    Name,
    ShortName,
    Level,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PropertyType {
    #[default]
    String,
    Integer,
    Float,
    File,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DiagramType {
    #[default]
    StrategicScenario,
    OperationalScenario,
    Ecosystem,
}
