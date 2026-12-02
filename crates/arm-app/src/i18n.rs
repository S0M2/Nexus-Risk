use arm_model::{Language, ProjectType};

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
