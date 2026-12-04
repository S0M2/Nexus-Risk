use arm_model::{CalculationMethod, Language, ProjectProfile, ProjectType};

pub struct Labels {
    pub is_en: bool,
    pub is_iso: bool,
}

impl Labels {
    pub fn new(lang: Language, ptype: ProjectType) -> Self {
        Self {
            is_en: lang == Language::En,
            is_iso: ptype == ProjectType::Iso27005,
        }
    }

    pub fn t<'a>(&self, fr: &'a str, en: &'a str) -> &'a str {
        if self.is_en { en } else { fr }
    }

    pub fn project_type_label(&self, pt: ProjectType) -> &'static str {
        match pt {
            ProjectType::EbiosRm => "EBIOS RM",
            ProjectType::Iso27005 => "ISO 27005",
        }
    }

    pub fn profile_label(&self, p: ProjectProfile) -> &'static str {
        match p {
            ProjectProfile::EbiosRmFr => "EBIOS RM (FR)",
            ProjectProfile::EbiosRmEn => "EBIOS RM (EN)",
            ProjectProfile::Iso27005Fr => "ISO 27005 (FR)",
            ProjectProfile::Iso27005En => "ISO 27005 (EN)",
            ProjectProfile::Custom => self.t("Personnalisé", "Custom"),
        }
    }

    pub fn calc_method_label(&self, m: CalculationMethod) -> &'static str {
        match m {
            CalculationMethod::Standard => self.t("Standard (ANSSI)", "Standard (ANSSI)"),
            CalculationMethod::StandardMultiplicative => self.t("Standard multiplicatif", "Standard Multiplicative"),
            CalculationMethod::StandardAdditive => self.t("Standard additif", "Standard Additive"),
            CalculationMethod::Advanced => self.t("Avancé (PS × DT)", "Advanced (SP × TD)"),
            CalculationMethod::Express => self.t("Express (Manuel)", "Express (Manual)"),
        }
    }

    pub fn business_assets(&self) -> &'static str {
        match (self.is_en, self.is_iso) {
            (true, true) => "Primary Assets",
            (true, false) => "Business Assets",
            (false, true) => "Biens primaires",
            (false, false) => "Valeurs métier",
        }
    }

    pub fn feared_events(&self) -> &'static str {
        match (self.is_en, self.is_iso) {
            (true, true) => "Consequences",
            (true, false) => "Feared Events",
            (false, true) => "Conséquences",
            (false, false) => "Événements redoutés",
        }
    }

    pub fn stakeholders(&self) -> &'static str {
        match (self.is_en, self.is_iso) {
            (true, true) => "Interested Parties",
            (true, false) => "Stakeholders",
            (false, true) => "Parties intéressées",
            (false, false) => "Parties prenantes",
        }
    }
}
