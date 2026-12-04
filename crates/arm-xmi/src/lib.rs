use arm_model::*;
use quick_xml::events::{BytesEnd, BytesStart, Event};
use quick_xml::{Reader, Writer};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum XmiError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("XML error: {0}")]
    Xml(#[from] quick_xml::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KnowledgeBaseSummary {
    pub uuid: String,
    pub name: String,
    pub base_type: String,
    pub language: String,
    pub items: Vec<LibraryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LibraryEntry {
    pub uuid: String,
    pub name: String,
    pub short_name: String,
    pub description: String,
    pub item_type: String,
    pub color: Option<String>,
    pub theme: Option<String>,
    pub level: Option<String>,
    pub cvss: Option<f64>,
    pub references: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KnowledgeLibrary {
    pub file_name: String,
    pub file_path: PathBuf,
    pub name: String,
    pub bases: Vec<KnowledgeBaseSummary>,
}

/// Clean HTML entities & tags from ARM rich-text descriptions for plain-text / egui display.
pub fn clean_html(input: &str) -> String {
    let mut s = input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .replace("&eacute;", "é")
        .replace("&egrave;", "è")
        .replace("&ecirc;", "ê")
        .replace("&euml;", "ë")
        .replace("&agrave;", "à")
        .replace("&acirc;", "â")
        .replace("&auml;", "ä")
        .replace("&icirc;", "î")
        .replace("&iuml;", "ï")
        .replace("&ocirc;", "ô")
        .replace("&ouml;", "ö")
        .replace("&ucirc;", "û")
        .replace("&ugrave;", "ù")
        .replace("&uuml;", "ü")
        .replace("&ccedil;", "ç")
        .replace("&oelig;", "œ")
        .replace("&Eacute;", "É")
        .replace("&Egrave;", "È")
        .replace("&Ecirc;", "Ê")
        .replace("&Euml;", "Ë")
        .replace("&Agrave;", "À")
        .replace("&Acirc;", "Â")
        .replace("&Icirc;", "Î")
        .replace("&Iuml;", "Ï")
        .replace("&Ocirc;", "Ô")
        .replace("&Ucirc;", "Û")
        .replace("&Ugrave;", "Ù")
        .replace("&Ccedil;", "Ç")
        .replace("&OElig;", "Œ")
        .replace("&rsquo;", "’")
        .replace("&lsquo;", "‘")
        .replace("&ldquo;", "“")
        .replace("&rdquo;", "”")
        .replace("&laquo;", "«")
        .replace("&raquo;", "»")
        .replace("&ndash;", "–")
        .replace("&mdash;", "—")
        .replace("&hellip;", "…")
        .replace("&euro;", "€")
        .replace("&deg;", "°")
        .replace("<br>", " ")
        .replace("<br/>", " ")
        .replace("<br />", " ")
        .replace("</p>", " ")
        .replace("</li>", " ");

    // Decode numeric entities like &#160; or &#x2019;
    while let Some(start) = s.find("&#") {
        if let Some(rel_end) = s[start + 2..].find(';') {
            if rel_end <= 8 {
                let code_str = &s[start + 2..start + 2 + rel_end];
                let parsed = if let Some(hex) = code_str.strip_prefix('x').or_else(|| code_str.strip_prefix('X')) {
                    u32::from_str_radix(hex, 16).ok()
                } else {
                    code_str.parse::<u32>().ok()
                };
                if let Some(ch) = parsed.and_then(char::from_u32) {
                    s.replace_range(start..start + 3 + rel_end, &ch.to_string());
                    continue;
                }
            }
        }
        break;
    }

    // Strip HTML tags
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    s = out.trim().to_string();
    s
}

fn attr_map(e: &BytesStart) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for a in e.attributes().flatten() {
        let k = String::from_utf8_lossy(a.key.as_ref()).to_string();
        let v = a.unescape_value().map(|c| c.to_string()).unwrap_or_default();
        m.insert(k, v);
    }
    m
}

/// Parse an `.armlibraries` XMI file into a `KnowledgeLibrary`.
pub fn parse_armlibraries(path: &Path) -> Result<KnowledgeLibrary, XmiError> {
    let content = fs::read_to_string(path)?;
    let mut reader = Reader::from_str(&content);
    reader.config_mut().trim_text(true);

    let mut lib = KnowledgeLibrary {
        file_name: path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        file_path: path.to_path_buf(),
        name: String::new(),
        bases: Vec::new(),
    };

    let mut current_base: Option<KnowledgeBaseSummary> = None;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let attrs = attr_map(e);

                if tag.ends_with("LibrariesRoot") {
                    if let Some(n) = attrs.get("name") {
                        lib.name = n.clone();
                    }
                } else if tag == "knowledgeBasesList" {
                    let btype = attrs
                        .get("xsi:type")
                        .cloned()
                        .unwrap_or_default()
                        .replace("arm:", "");
                    current_base = Some(KnowledgeBaseSummary {
                        uuid: attrs.get("UUID").cloned().unwrap_or_else(new_id),
                        name: attrs.get("name").cloned().unwrap_or_default(),
                        base_type: btype,
                        language: attrs.get("language").cloned().unwrap_or_default(),
                        items: Vec::new(),
                    });
                } else if tag == "contentList" {
                    if let Some(ref mut base) = current_base {
                        let itype = attrs
                            .get("xsi:type")
                            .cloned()
                            .unwrap_or_default()
                            .replace("arm:", "");
                        let entry = LibraryEntry {
                            uuid: attrs.get("UUID").cloned().unwrap_or_else(new_id),
                            name: attrs.get("name").cloned().unwrap_or_default(),
                            short_name: attrs.get("shortName").cloned().unwrap_or_default(),
                            description: clean_html(attrs.get("description").map(|s| s.as_str()).unwrap_or("")),
                            item_type: itype,
                            color: attrs.get("color").cloned(),
                            theme: attrs.get("theme").cloned(),
                            level: attrs.get("level").cloned(),
                            cvss: attrs.get("cvss").and_then(|v| v.parse().ok()),
                            references: attrs.get("references").cloned(),
                        };
                        base.items.push(entry);
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if tag == "knowledgeBasesList" {
                    if let Some(base) = current_base.take() {
                        lib.bases.push(base);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(XmiError::Xml(e)),
            _ => {}
        }
        buf.clear();
    }

    if let Some(base) = current_base.take() {
        lib.bases.push(base);
    }
    if lib.name.is_empty() {
        lib.name = lib.file_name.clone();
    }

    Ok(lib)
}

/// Discover and load all `.armlibraries` files in a directory.
pub fn load_libraries_dir(dir: &Path) -> Vec<KnowledgeLibrary> {
    let mut libs = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        let mut paths: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("armlibraries"))
            .collect();
        paths.sort();
        for p in paths {
            if let Ok(lib) = parse_armlibraries(&p) {
                libs.push(lib);
            }
        }
    }
    libs
}

/// Import a `KnowledgeBaseSummary` from an `.armlibraries` file into a `Project`.
pub fn import_library_base_into_project(project: &mut Project, base: &KnowledgeBaseSummary) -> usize {
    let mut count = 0;
    for item in &base.items {
        let mut meta = NamedItem::new(&item.name)
            .with_short(&item.short_name)
            .with_desc(&item.description);
        meta.original_uuid = Some(item.uuid.clone());

        match item.item_type.as_str() {
            "RiskOrigin" => {
                if !project.risk_origins.iter().any(|x| x.meta.name == meta.name) {
                    project.risk_origins.push(RiskOrigin { meta, risk_origin_type_id: None });
                    count += 1;
                }
            }
            "TargetObjective" => {
                if !project.target_objectives.iter().any(|x| x.meta.name == meta.name) {
                    project.target_objectives.push(TargetObjective { meta, target_objective_type_id: None });
                    count += 1;
                }
            }
            "DesiredEndState" => {
                if !project.desired_end_states.iter().any(|x| x.meta.name == meta.name) {
                    project.desired_end_states.push(DesiredEndState { meta });
                    count += 1;
                }
            }
            "BusinessAsset" => {
                if !project.business_assets.iter().any(|x| x.meta.name == meta.name) {
                    project.business_assets.push(BusinessAsset { meta, ..Default::default() });
                    count += 1;
                }
            }
            "SupportingAsset" => {
                if !project.supporting_assets.iter().any(|x| x.meta.name == meta.name) {
                    project.supporting_assets.push(SupportingAsset { meta, ..Default::default() });
                    count += 1;
                }
            }
            "FearedEvent" => {
                if !project.feared_events.iter().any(|x| x.meta.name == meta.name) {
                    project.feared_events.push(FearedEvent { meta, ..Default::default() });
                    count += 1;
                }
            }
            "SecurityMeasure" => {
                if !project.security_measures.iter().any(|x| x.meta.name == meta.name) {
                    project.security_measures.push(SecurityMeasure {
                        meta,
                        theme: item.theme.clone().unwrap_or_default(),
                        level: item.level.clone().unwrap_or_default(),
                        ..Default::default()
                    });
                    count += 1;
                }
            }
            "ElementaryAction" => {
                if !project.elementary_actions.iter().any(|x| x.meta.name == meta.name) {
                    project.elementary_actions.push(ElementaryAction { meta, ..Default::default() });
                    count += 1;
                }
            }
            "ElementaryActionType" => {
                if !project.elementary_action_types.iter().any(|x| x.meta.name == meta.name) {
                    project.elementary_action_types.push(ElementaryActionType { meta, ..Default::default() });
                    count += 1;
                }
            }
            "Vulnerability" => {
                if !project.vulnerabilities.iter().any(|x| x.meta.name == meta.name) {
                    project.vulnerabilities.push(Vulnerability {
                        meta,
                        cvss: item.cvss,
                        references: item.references.clone().unwrap_or_default(),
                        ..Default::default()
                    });
                    count += 1;
                }
            }
            "Stakeholder" => {
                if !project.stakeholders.iter().any(|x| x.meta.name == meta.name) {
                    project.stakeholders.push(Stakeholder { meta, ..Default::default() });
                    count += 1;
                }
            }
            "Impact" => {
                if !project.impacts.iter().any(|x| x.meta.name == meta.name) {
                    project.impacts.push(Impact { meta, ..Default::default() });
                    count += 1;
                }
            }
            "ImpactType" => {
                if !project.impact_types.iter().any(|x| x.meta.name == meta.name) {
                    project.impact_types.push(ImpactType { meta, parent_type_id: None });
                    count += 1;
                }
            }
            "CyberKillChainPhase" => {
                if !project.cyber_kill_chain_phases.iter().any(|x| x.meta.name == meta.name) {
                    project.cyber_kill_chain_phases.push(CyberKillChainPhase { meta, elementary_action_type_ids: Vec::new() });
                    count += 1;
                }
            }
            "IntermediateEvent" => {
                if !project.intermediate_events.iter().any(|x| x.meta.name == meta.name) {
                    project.intermediate_events.push(SimpleCatalogItem { meta, parent_id: None });
                    count += 1;
                }
            }
            _ => {}
        }
    }
    count
}

/// Save project as native JSON (`.arm.json` or `.json`).
pub fn save_project_json(project: &Project, path: &Path) -> Result<(), XmiError> {
    let json = serde_json::to_string_pretty(project)?;
    fs::write(path, json)?;
    Ok(())
}

/// Load project from native JSON (`.arm.json` or `.json`).
pub fn load_project_json(path: &Path) -> Result<Project, XmiError> {
    let content = fs::read_to_string(path)?;
    let p = serde_json::from_str(&content)?;
    Ok(p)
}

fn push_opt_attr(el: &mut BytesStart, key: &str, val: Option<&str>) {
    if let Some(v) = val {
        if !v.is_empty() {
            el.push_attribute((key, v));
        }
    }
}

fn push_non_empty_attr(el: &mut BytesStart, key: &str, val: &str) {
    if !val.is_empty() {
        el.push_attribute((key, val));
    }
}

fn push_refs_attr(el: &mut BytesStart, key: &str, ids: &[String]) {
    if !ids.is_empty() {
        el.push_attribute((key, ids.join(" ").as_str()));
    }
}

fn push_named_attrs(el: &mut BytesStart, item_type: &str, meta: &NamedItem) {
    el.push_attribute(("xsi:type", item_type));
    el.push_attribute(("UUID", meta.uuid.as_str()));
    if let Some(ref ou) = meta.original_uuid {
        push_non_empty_attr(el, "originalUUID", ou);
    }
    el.push_attribute(("name", meta.name.as_str()));
    push_non_empty_attr(el, "shortName", &meta.short_name);
    push_non_empty_attr(el, "description", &meta.description);
    el.push_attribute(("retained", if meta.retained { "true" } else { "false" }));
    if !meta.properties.is_empty() {
        if let Ok(json) = serde_json::to_string(&meta.properties) {
            el.push_attribute(("armPropertiesJson", json.as_str()));
        }
    }
}

fn scale_kind_to_xmi(kind: ScaleKind) -> (&'static str, &'static str) {
    match kind {
        ScaleKind::ConfidentialityLevel => ("arm:ConfidentialityLevelScale", "arm:ConfidentialityLevelItem"),
        ScaleKind::SecurityNeed => ("arm:SecurityNeedScale", "arm:SecurityNeedItem"),
        ScaleKind::ImpactLevel => ("arm:ImpactLevelScale", "arm:ImpactLevelItem"),
        ScaleKind::Severity => ("arm:SeverityScale", "arm:SeverityItem"),
        ScaleKind::Motivation => ("arm:MotivationScale", "arm:MotivationItem"),
        ScaleKind::Resources => ("arm:ResourcesScale", "arm:ResourcesItem"),
        ScaleKind::Activity => ("arm:ActivityScale", "arm:ActivityItem"),
        ScaleKind::Relevance => ("arm:RelevanceScale", "arm:RelevanceItem"),
        ScaleKind::Exposure => ("arm:ExposureScale", "arm:ExposureItem"),
        ScaleKind::CyberReliability => ("arm:CyberReliabilityScale", "arm:CyberReliabilityItem"),
        ScaleKind::Danger => ("arm:DangerScale", "arm:DangerItem"),
        ScaleKind::DangerQuotationCriteria => ("arm:DangerQuotationCriteriaScale", "arm:DangerQuotationCriterionItem"),
        ScaleKind::Likelihood => ("arm:LikelihoodScale", "arm:LikelihoodItem"),
        ScaleKind::SuccessProbability => ("arm:SuccessProbabilityScale", "arm:SuccessProbabilityItem"),
        ScaleKind::TechnicalDifficulty => ("arm:TechnicalDifficultyScale", "arm:TechnicalDifficultyItem"),
        ScaleKind::RiskLevel => ("arm:RiskLevelScale", "arm:RiskLevelItem"),
        ScaleKind::TreatmentChoice => ("arm:TreatmentChoiceScale", "arm:TreatmentChoiceItem"),
        ScaleKind::CostComplexity => ("arm:CostComplexityScale", "arm:CostComplexityItem"),
        ScaleKind::DueDate => ("arm:DueDateScale", "arm:DueDateItem"),
        ScaleKind::CheckDate => ("arm:CheckDateScale", "arm:CheckDateItem"),
        ScaleKind::Status => ("arm:StatusScale", "arm:StatusItem"),
    }
}

fn ss_node_kind_to_str(k: SSNodeKind) -> &'static str {
    match k {
        SSNodeKind::RiskOrigin => "RISK_ORIGIN",
        SSNodeKind::Stakeholder => "STAKEHOLDER",
        SSNodeKind::BusinessAsset => "BUSINESS_ASSET",
        SSNodeKind::TargetObjective => "TARGET_OBJECTIVE",
        SSNodeKind::IntermediateEvent => "INTERMEDIATE_EVENT",
        SSNodeKind::FearedEvent => "FEARED_EVENT",
    }
}

fn str_to_ss_node_kind(s: &str) -> SSNodeKind {
    match s {
        "STAKEHOLDER" | "Stakeholder" => SSNodeKind::Stakeholder,
        "BUSINESS_ASSET" | "BusinessAsset" => SSNodeKind::BusinessAsset,
        "TARGET_OBJECTIVE" | "TargetObjective" => SSNodeKind::TargetObjective,
        "INTERMEDIATE_EVENT" | "IntermediateEvent" => SSNodeKind::IntermediateEvent,
        "FEARED_EVENT" | "FearedEvent" => SSNodeKind::FearedEvent,
        _ => SSNodeKind::RiskOrigin,
    }
}

fn os_node_kind_to_str(k: OSNodeKind) -> &'static str {
    match k {
        OSNodeKind::ElementaryAction => "ELEMENTARY_ACTION",
        OSNodeKind::SupportingAsset => "SUPPORTING_ASSET",
        OSNodeKind::Stakeholder => "STAKEHOLDER",
        OSNodeKind::AndGroup => "AND_GROUP",
        OSNodeKind::OrGroup => "OR_GROUP",
    }
}

fn str_to_os_node_kind(s: &str) -> OSNodeKind {
    match s {
        "SUPPORTING_ASSET" | "SupportingAsset" => OSNodeKind::SupportingAsset,
        "STAKEHOLDER" | "Stakeholder" => OSNodeKind::Stakeholder,
        "AND_GROUP" | "AndGroup" => OSNodeKind::AndGroup,
        "OR_GROUP" | "OrGroup" => OSNodeKind::OrGroup,
        _ => OSNodeKind::ElementaryAction,
    }
}

fn likelihood_display_to_str(d: LikelihoodDisplay) -> &'static str {
    match d {
        LikelihoodDisplay::Initial => "INITIAL",
        LikelihoodDisplay::InitialResidual => "INITIAL_RESIDUAL",
        LikelihoodDisplay::Residual => "RESIDUAL",
    }
}

fn str_to_likelihood_display(s: &str) -> LikelihoodDisplay {
    match s {
        "INITIAL_RESIDUAL" | "InitialResidual" => LikelihoodDisplay::InitialResidual,
        "RESIDUAL" | "Residual" => LikelihoodDisplay::Residual,
        _ => LikelihoodDisplay::Initial,
    }
}

fn version_type_to_str(v: VersionType) -> &'static str {
    match v {
        VersionType::IntermediateVersion => "INTERMEDIATE_VERSION",
        VersionType::OperationalCycle => "OPERATIONAL_CYCLE",
        VersionType::StrategicCycle => "STRATEGIC_CYCLE",
    }
}

fn str_to_version_type(s: &str) -> VersionType {
    match s {
        "OPERATIONAL_CYCLE" | "OperationalCycle" => VersionType::OperationalCycle,
        "STRATEGIC_CYCLE" | "StrategicCycle" => VersionType::StrategicCycle,
        _ => VersionType::IntermediateVersion,
    }
}

/// Export project to ARM v3.4.0 XMI XML (`.arm`) format.
pub fn save_project_xmi(project: &Project, path: &Path) -> Result<(), XmiError> {
    let mut writer = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);
    let mut root = BytesStart::new("arm:Project");
    root.push_attribute(("xmlns:xsi", "http://www.w3.org/2001/XMLSchema-instance"));
    root.push_attribute(("xmlns:arm", "http://www.all4tec.net/armmetamodel/v3.4.0"));
    root.push_attribute(("xmlns:diagram", "http://www.all4tec.net/armdiagram/v3.4.0"));
    root.push_attribute(("UUID", project.uuid.as_str()));
    root.push_attribute(("name", project.name.as_str()));
    push_non_empty_attr(&mut root, "shortName", &project.short_name);
    push_non_empty_attr(&mut root, "description", &project.description);
    root.push_attribute((
        "type",
        match project.project_type {
            ProjectType::EbiosRm => "EBIOS_RM",
            ProjectType::Iso27005 => "ISO_27005",
        },
    ));
    root.push_attribute((
        "language",
        match project.language {
            Language::En => "English",
            Language::Fr => "French",
            Language::ProjectLanguage => "PROJECT_LANGUAGE",
            Language::NotDefined => "NOT_DEFINED",
        },
    ));
    root.push_attribute(("date", project.date.as_str()));
    push_non_empty_attr(&mut root, "studiedObject", &project.studied_object);
    push_non_empty_attr(&mut root, "studyObjectives", &project.study_objectives_text);
    push_non_empty_attr(&mut root, "constraints", &project.constraints);
    push_non_empty_attr(&mut root, "strategicCyclesDuration", &project.strategic_cycles_duration);
    push_non_empty_attr(&mut root, "operationalCyclesDuration", &project.operational_cycles_duration);
    push_opt_attr(&mut root, "confidentiality", project.confidentiality_id.as_deref());
    writer.write_event(Event::Start(root))?;

    // Dates Workshops & Versions (ARM 3.4 tag names)
    for dw in &project.dates_workshops {
        let mut el = BytesStart::new("datesWorkshopsList");
        el.push_attribute(("UUID", dw.uuid.as_str()));
        let wid = dw.workshop_id.to_string();
        el.push_attribute(("workshopID", wid.as_str()));
        el.push_attribute(("name", dw.name.as_str()));
        el.push_attribute(("date", dw.date.as_str()));
        writer.write_event(Event::Empty(el))?;
    }
    for ver in &project.versions {
        let mut el = BytesStart::new("versionsList");
        el.push_attribute(("UUID", ver.uuid.as_str()));
        el.push_attribute(("name", ver.name.as_str()));
        push_non_empty_attr(&mut el, "description", &ver.description);
        el.push_attribute(("creationDate", ver.creation_date.as_str()));
        el.push_attribute(("type", version_type_to_str(ver.version_type)));
        writer.write_event(Event::Empty(el))?;
    }

    // Scales (primary + extra_scales so multiple SecurityNeedScales / StatusScales are lossless)
    let write_scale = |writer: &mut Writer<Cursor<Vec<u8>>>, kind: ScaleKind, scale: &ScaleBase| -> Result<(), XmiError> {
        let (base_type, item_type) = scale_kind_to_xmi(kind);
        let mut kb = BytesStart::new("knowledgeBasesList");
        kb.push_attribute(("xsi:type", base_type));
        if !scale.uuid.is_empty() {
            kb.push_attribute(("UUID", scale.uuid.as_str()));
        }
        kb.push_attribute(("name", scale.name.as_str()));
        writer.write_event(Event::Start(kb))?;
        for item in &scale.items {
            let mut el = BytesStart::new("contentList");
            push_named_attrs(&mut el, item_type, &item.meta);
            let lvl = item.level.to_string();
            el.push_attribute(("level", lvl.as_str()));
            push_non_empty_attr(&mut el, "value", &item.value);
            push_opt_attr(&mut el, "color", item.color.as_deref());
            if let Some(lv) = item.lower_value {
                let s = lv.to_string();
                el.push_attribute(("lowerValue", s.as_str()));
            }
            if let Some(uv) = item.upper_value {
                let s = uv.to_string();
                el.push_attribute(("upperValue", s.as_str()));
            }
            if let Some(th) = item.threshold {
                let s = th.to_string();
                el.push_attribute(("threshold", s.as_str()));
            }
            if let Some(cd) = item.circle_diameter {
                let s = cd.to_string();
                el.push_attribute(("circleDiameter", s.as_str()));
            }
            push_opt_attr(&mut el, "acceptability", item.acceptability.as_deref());
            push_opt_attr(&mut el, "severityLevel", item.severity_level_id.as_deref());
            if item.differences_required {
                el.push_attribute(("differencesRequired", "true"));
            }
            if item.justification_required {
                el.push_attribute(("justificationRequired", "true"));
            }
            if item.applied {
                el.push_attribute(("applied", "true"));
            }
            if item.in_rtp {
                el.push_attribute(("inRTP", "true"));
            }
            push_refs_attr(&mut el, "associatedStatusesList", &item.associated_statuses);
            push_opt_attr(&mut el, "dependency", item.dependency.as_deref());
            push_opt_attr(&mut el, "penetration", item.penetration.as_deref());
            push_opt_attr(&mut el, "cyberMaturity", item.cyber_maturity.as_deref());
            push_opt_attr(&mut el, "trust", item.trust.as_deref());
            writer.write_event(Event::Empty(el))?;
        }
        writer.write_event(Event::End(BytesEnd::new("knowledgeBasesList")))?;
        Ok(())
    };

    let mut scale_entries: Vec<(&ScaleKind, &ScaleBase)> = project.scales.iter().collect();
    scale_entries.sort_by_key(|(k, _)| format!("{k:?}"));
    for (&kind, scale) in scale_entries {
        write_scale(&mut writer, kind, scale)?;
    }
    for scale in &project.extra_scales {
        if let Some(kind) = scale.kind {
            write_scale(&mut writer, kind, scale)?;
        }
    }

    // 4 Matrices (exact ARM 3.4 schema)
    if !project.relevance_matrix.is_empty() {
        let mut kb = BytesStart::new("knowledgeBasesList");
        kb.push_attribute(("xsi:type", "arm:RelevanceMatrix"));
        kb.push_attribute(("name", "RelevanceMatrix"));
        push_opt_attr(&mut kb, "motivationScale", project.scale(ScaleKind::Motivation).map(|s| s.uuid.as_str()));
        push_opt_attr(&mut kb, "resourcesScale", project.scale(ScaleKind::Resources).map(|s| s.uuid.as_str()));
        push_opt_attr(&mut kb, "relevanceScale", project.scale(ScaleKind::Relevance).map(|s| s.uuid.as_str()));
        writer.write_event(Event::Start(kb))?;
        for e in &project.relevance_matrix {
            let mut el = BytesStart::new("contentList");
            el.push_attribute(("xsi:type", "arm:RelevanceMatrixItem"));
            el.push_attribute(("motivation", e.motivation_id.as_str()));
            el.push_attribute(("resources", e.resources_id.as_str()));
            el.push_attribute(("relevance", e.relevance_id.as_str()));
            writer.write_event(Event::Empty(el))?;
        }
        writer.write_event(Event::End(BytesEnd::new("knowledgeBasesList")))?;
    }
    if !project.relevance_with_activity_matrix.is_empty() {
        let mut kb = BytesStart::new("knowledgeBasesList");
        kb.push_attribute(("xsi:type", "arm:RelevanceWithActivityMatrix"));
        kb.push_attribute(("name", "RelevanceWithActivityMatrix"));
        push_opt_attr(&mut kb, "relevanceScale", project.scale(ScaleKind::Relevance).map(|s| s.uuid.as_str()));
        push_opt_attr(&mut kb, "activityScale", project.scale(ScaleKind::Activity).map(|s| s.uuid.as_str()));
        push_opt_attr(&mut kb, "relevanceWithActivityScale", project.scale(ScaleKind::Relevance).map(|s| s.uuid.as_str()));
        writer.write_event(Event::Start(kb))?;
        for e in &project.relevance_with_activity_matrix {
            let mut el = BytesStart::new("contentList");
            el.push_attribute(("xsi:type", "arm:RelevanceWithActivityMatrixItem"));
            el.push_attribute(("relevance", e.relevance_id.as_str()));
            el.push_attribute(("activity", e.activity_id.as_str()));
            el.push_attribute(("relevanceWithActivity", e.relevance_with_activity_id.as_str()));
            writer.write_event(Event::Empty(el))?;
        }
        writer.write_event(Event::End(BytesEnd::new("knowledgeBasesList")))?;
    }
    if !project.risk_level_matrix.is_empty() {
        let mut kb = BytesStart::new("knowledgeBasesList");
        kb.push_attribute(("xsi:type", "arm:RiskLevelMatrix"));
        kb.push_attribute(("name", "RiskLevelMatrix"));
        push_opt_attr(&mut kb, "severityScale", project.scale(ScaleKind::Severity).map(|s| s.uuid.as_str()));
        push_opt_attr(&mut kb, "likelihoodScale", project.scale(ScaleKind::Likelihood).map(|s| s.uuid.as_str()));
        push_opt_attr(&mut kb, "riskLevelScale", project.scale(ScaleKind::RiskLevel).map(|s| s.uuid.as_str()));
        writer.write_event(Event::Start(kb))?;
        for e in &project.risk_level_matrix {
            let mut el = BytesStart::new("contentList");
            el.push_attribute(("xsi:type", "arm:RiskLevelMatrixItem"));
            el.push_attribute(("severityLevel", e.severity_id.as_str()));
            el.push_attribute(("likelihoodLevel", e.likelihood_id.as_str()));
            el.push_attribute(("riskLevel", e.risk_level_id.as_str()));
            writer.write_event(Event::Empty(el))?;
        }
        writer.write_event(Event::End(BytesEnd::new("knowledgeBasesList")))?;
    }
    if !project.advanced_likelihood_matrix.is_empty() {
        let mut kb = BytesStart::new("knowledgeBasesList");
        kb.push_attribute(("xsi:type", "arm:AdvancedLikelihoodMatrix"));
        kb.push_attribute(("name", "AdvancedLikelihoodMatrix"));
        push_opt_attr(&mut kb, "successProbabilityScale", project.scale(ScaleKind::SuccessProbability).map(|s| s.uuid.as_str()));
        push_opt_attr(&mut kb, "technicalDifficultyScale", project.scale(ScaleKind::TechnicalDifficulty).map(|s| s.uuid.as_str()));
        push_opt_attr(&mut kb, "likelihoodScale", project.scale(ScaleKind::Likelihood).map(|s| s.uuid.as_str()));
        writer.write_event(Event::Start(kb))?;
        for e in &project.advanced_likelihood_matrix {
            let mut el = BytesStart::new("contentList");
            el.push_attribute(("xsi:type", "arm:AdvancedLikelihoodItem"));
            el.push_attribute(("successProbabilityLevel", e.success_probability_id.as_str()));
            el.push_attribute(("technicalDifficultyLevel", e.technical_difficulty_id.as_str()));
            el.push_attribute(("likelihoodLevel", e.likelihood_id.as_str()));
            writer.write_event(Event::Empty(el))?;
        }
        writer.write_event(Event::End(BytesEnd::new("knowledgeBasesList")))?;
    }

    // Helper to write a knowledge base with custom element builder
    fn write_kb_with<W: std::io::Write, T, F: Fn(&T, &mut BytesStart)>(
        w: &mut Writer<W>,
        xsi_type: &str,
        name: &str,
        item_type: &str,
        items: &[T],
        meta_fn: fn(&T) -> &NamedItem,
        extra_fn: F,
    ) -> Result<(), XmiError> {
        let mut kb = BytesStart::new("knowledgeBasesList");
        kb.push_attribute(("xsi:type", xsi_type));
        kb.push_attribute(("name", name));
        w.write_event(Event::Start(kb))?;
        for item in items {
            let mut el = BytesStart::new("contentList");
            push_named_attrs(&mut el, item_type, meta_fn(item));
            extra_fn(item, &mut el);
            w.write_event(Event::Empty(el))?;
        }
        w.write_event(Event::End(BytesEnd::new("knowledgeBasesList")))?;
        Ok(())
    }

    write_kb_with(
        &mut writer,
        "arm:MissionsBase",
        "Missions",
        "arm:Mission",
        &project.missions,
        |x| &x.meta,
        |x, el| push_refs_attr(el, "businessAssetsList", &x.business_asset_ids),
    )?;

    write_kb_with(
        &mut writer,
        "arm:NaturesBase",
        "Natures",
        "arm:Nature",
        &project.natures,
        |x| &x.meta,
        |_, _| {},
    )?;

    write_kb_with(
        &mut writer,
        "arm:BusinessAssetsBase",
        "BusinessAssets",
        "arm:BusinessAsset",
        &project.business_assets,
        |x| &x.meta,
        |x, el| {
            push_opt_attr(el, "nature", x.nature_id.as_deref());
            push_refs_attr(el, "supportingAssetsList", &x.supporting_asset_ids);
            push_refs_attr(el, "depositariesList", &x.depositary_ids);
            push_refs_attr(el, "securityCriteriaList", &x.security_criterion_ids);
        },
    )?;

    write_kb_with(
        &mut writer,
        "arm:SupportingAssetsBase",
        "SupportingAssets",
        "arm:SupportingAsset",
        &project.supporting_assets,
        |x| &x.meta,
        |x, el| {
            push_opt_attr(el, "hierarchicalParent", x.parent_id.as_deref());
            push_refs_attr(el, "supportingAssetTypesList", &x.supporting_asset_type_ids);
            push_refs_attr(el, "depositariesList", &x.depositary_ids);
            push_refs_attr(el, "elementaryActionsList", &x.elementary_action_ids);
            push_refs_attr(el, "vulnerabilitiesList", &x.vulnerability_ids);
        },
    )?;

    write_kb_with(
        &mut writer,
        "arm:DepositariesBase",
        "Depositaries",
        "arm:Depositary",
        &project.depositaries,
        |x| &x.meta,
        |x, el| {
            push_refs_attr(el, "businessAssetsList", &x.business_asset_ids);
            push_refs_attr(el, "supportingAssetsList", &x.supporting_asset_ids);
        },
    )?;

    write_kb_with(
        &mut writer,
        "arm:SecurityCriteriaBase",
        "SecurityCriteria",
        "arm:SecurityCriterion",
        &project.security_criteria,
        |x| &x.meta,
        |x, el| {
            push_opt_attr(el, "securityNeedScale", x.security_need_scale_id.as_deref());
        },
    )?;

    write_kb_with(
        &mut writer,
        "arm:ImpactsBase",
        "Impacts",
        "arm:Impact",
        &project.impacts,
        |x| &x.meta,
        |x, el| {
            push_refs_attr(el, "impactTypesList", &x.impact_type_ids);
            push_opt_attr(el, "impactLevel", x.impact_level_id.as_deref());
            push_refs_attr(el, "fearedEventsList", &x.feared_event_ids);
        },
    )?;

    write_kb_with(
        &mut writer,
        "arm:FearedEventsBase",
        "FearedEvents",
        "arm:FearedEvent",
        &project.feared_events,
        |x| &x.meta,
        |x, el| {
            push_refs_attr(el, "targetsList", &x.target_ids);
            push_refs_attr(el, "impactsList", &x.impact_ids);
            push_opt_attr(el, "securityCriterion", x.security_criterion_id.as_deref());
            push_opt_attr(el, "securityNeed", x.security_need_id.as_deref());
            push_opt_attr(el, "proposedSeverityLevel", x.proposed_severity_id.as_deref());
            push_opt_attr(el, "retainedSeverityLevel", x.retained_severity_id.as_deref());
        },
    )?;

    let write_sm_item = |writer: &mut Writer<Cursor<Vec<u8>>>, x: &SecurityMeasure| -> Result<(), XmiError> {
        let mut el = BytesStart::new("contentList");
        push_named_attrs(&mut el, "arm:SecurityMeasure", &x.meta);
        push_non_empty_attr(&mut el, "theme", &x.theme);
        push_opt_attr(&mut el, "securityMeasureType", x.security_measure_type_id.as_deref());
        push_opt_attr(&mut el, "status", x.status_id.as_deref());
        push_non_empty_attr(&mut el, "justification", &x.justification);
        push_non_empty_attr(&mut el, "level", &x.level);
        push_refs_attr(&mut el, "associatedSecurityMeasuresList", &x.associated_measure_ids);
        if x.severity_reduction != 0 {
            let s = x.severity_reduction.to_string();
            el.push_attribute(("severityReduction", s.as_str()));
        }
        if x.likelihood_reduction != 0 {
            let s = x.likelihood_reduction.to_string();
            el.push_attribute(("likelihoodReduction", s.as_str()));
        }
        push_opt_attr(&mut el, "RTPItem", x.rtp_item_id.as_deref());
        writer.write_event(Event::Empty(el))?;
        Ok(())
    };

    if project.security_measures_bases.is_empty() {
        let mut kb = BytesStart::new("knowledgeBasesList");
        kb.push_attribute(("xsi:type", "arm:SecurityMeasuresBase"));
        kb.push_attribute(("name", "SecurityMeasures"));
        writer.write_event(Event::Start(kb))?;
        for x in &project.security_measures {
            write_sm_item(&mut writer, x)?;
        }
        writer.write_event(Event::End(BytesEnd::new("knowledgeBasesList")))?;
    } else {
        let mut written_ids = std::collections::HashSet::new();
        for base in &project.security_measures_bases {
            let mut kb = BytesStart::new("knowledgeBasesList");
            kb.push_attribute(("xsi:type", "arm:SecurityMeasuresBase"));
            if !base.meta.uuid.is_empty() {
                kb.push_attribute(("UUID", base.meta.uuid.as_str()));
            }
            kb.push_attribute(("name", base.meta.name.as_str()));
            push_non_empty_attr(&mut kb, "description", &base.meta.description);
            push_non_empty_attr(&mut kb, "justification", &base.justification);
            push_opt_attr(&mut kb, "referenceStandardType", base.reference_standard_type_id.as_deref());
            push_opt_attr(&mut kb, "status", base.status_id.as_deref());
            push_opt_attr(&mut kb, "securityMeasureStatusScale", base.security_measure_status_scale_id.as_deref());
            push_opt_attr(&mut kb, "referenceStandardStatusScale", base.reference_standard_status_scale_id.as_deref());
            writer.write_event(Event::Start(kb))?;
            for x in project.security_measures.iter().filter(|m| m.base_id.as_deref() == Some(base.meta.uuid.as_str())) {
                write_sm_item(&mut writer, x)?;
                written_ids.insert(x.meta.uuid.clone());
            }
            writer.write_event(Event::End(BytesEnd::new("knowledgeBasesList")))?;
        }
        let orphans: Vec<&SecurityMeasure> = project
            .security_measures
            .iter()
            .filter(|m| !written_ids.contains(&m.meta.uuid))
            .collect();
        if !orphans.is_empty() {
            let mut kb = BytesStart::new("knowledgeBasesList");
            kb.push_attribute(("xsi:type", "arm:SecurityMeasuresBase"));
            kb.push_attribute(("name", "SecurityMeasures"));
            writer.write_event(Event::Start(kb))?;
            for x in orphans {
                write_sm_item(&mut writer, x)?;
            }
            writer.write_event(Event::End(BytesEnd::new("knowledgeBasesList")))?;
        }
    }

    write_kb_with(
        &mut writer,
        "arm:RiskOriginsBase",
        "RiskOrigins",
        "arm:RiskOrigin",
        &project.risk_origins,
        |x| &x.meta,
        |x, el| {
            push_opt_attr(el, "riskOriginType", x.risk_origin_type_id.as_deref());
        },
    )?;

    write_kb_with(
        &mut writer,
        "arm:TargetObjectivesBase",
        "TargetObjectives",
        "arm:TargetObjective",
        &project.target_objectives,
        |x| &x.meta,
        |x, el| {
            push_opt_attr(el, "targetObjectiveType", x.target_objective_type_id.as_deref());
        },
    )?;

    write_kb_with(
        &mut writer,
        "arm:DesiredEndStatesBase",
        "DesiredEndStates",
        "arm:DesiredEndState",
        &project.desired_end_states,
        |x| &x.meta,
        |_, _| {},
    )?;

    write_kb_with(
        &mut writer,
        "arm:RiskOriginsWithTargetObjectiveBase",
        "RiskOriginsWithTargetObjective",
        "arm:RiskOriginWithTargetObjective",
        &project.roto_pairs,
        |x| &x.meta,
        |x, el| {
            push_opt_attr(el, "riskOrigin", x.risk_origin_id.as_deref());
            push_opt_attr(el, "targetObjective", x.target_objective_id.as_deref());
            push_opt_attr(el, "desiredEndState", x.desired_end_state_id.as_deref());
            push_opt_attr(el, "motivation", x.motivation_id.as_deref());
            push_opt_attr(el, "resources", x.resources_id.as_deref());
            push_opt_attr(el, "activity", x.activity_id.as_deref());
            push_opt_attr(el, "proposedRelevance", x.proposed_relevance_id.as_deref());
            push_opt_attr(el, "retainedRelevance", x.retained_relevance_id.as_deref());
            push_refs_attr(el, "operatingModesList", &x.operating_mode_ids);
            push_refs_attr(el, "activityAreasList", &x.activity_area_ids);
            push_refs_attr(el, "attackToolsList", &x.attack_tool_ids);
            push_refs_attr(el, "armFeatsList", &x.arm_feat_ids);
            push_non_empty_attr(el, "justification", &x.justification);
            push_refs_attr(el, "fearedEventsList", &x.feared_event_ids);
        },
    )?;

    // StakeholdersBase (with initialDangerQuotation & residualDangerQuotation)
    {
        let mut kb = BytesStart::new("knowledgeBasesList");
        kb.push_attribute(("xsi:type", "arm:StakeholdersBase"));
        kb.push_attribute(("name", "Stakeholders"));
        writer.write_event(Event::Start(kb))?;
        let write_dq = |writer: &mut Writer<Cursor<Vec<u8>>>, tag: &str, dq: &DangerQuotation| -> Result<(), XmiError> {
            let mut el = BytesStart::new(tag);
            push_opt_attr(&mut el, "dependencyLevel", dq.dependency_level_id.as_deref());
            push_opt_attr(&mut el, "penetrationLevel", dq.penetration_level_id.as_deref());
            push_opt_attr(&mut el, "cyberMaturityLevel", dq.cyber_maturity_level_id.as_deref());
            push_opt_attr(&mut el, "trustLevel", dq.trust_level_id.as_deref());
            if let Some(t) = dq.threshold_level {
                let s = t.to_string();
                el.push_attribute(("thresholdLevel", s.as_str()));
            }
            if let Some(e) = dq.custom_exposure {
                let s = e.to_string();
                el.push_attribute(("customExposure", s.as_str()));
            }
            if let Some(c) = dq.custom_cyber_reliability {
                let s = c.to_string();
                el.push_attribute(("customCyberReliability", s.as_str()));
            }
            writer.write_event(Event::Empty(el))?;
            Ok(())
        };
        for x in &project.stakeholders {
            let mut el = BytesStart::new("contentList");
            push_named_attrs(&mut el, "arm:Stakeholder", &x.meta);
            push_opt_attr(&mut el, "stakeholderType", x.stakeholder_type_id.as_deref());
            if x.critical {
                el.push_attribute(("critical", "true"));
            }
            push_non_empty_attr(&mut el, "justification", &x.justification);
            push_refs_attr(&mut el, "stakeholdersList", &x.stakeholder_ids);
            push_refs_attr(&mut el, "businessAssetsList", &x.business_asset_ids);
            push_refs_attr(&mut el, "riskOriginsList", &x.risk_origin_ids);
            push_refs_attr(&mut el, "securityMeasuresList", &x.security_measure_ids);
            writer.write_event(Event::Start(el))?;
            write_dq(&mut writer, "initialDangerQuotation", &x.initial_danger)?;
            write_dq(&mut writer, "residualDangerQuotation", &x.residual_danger)?;
            writer.write_event(Event::End(BytesEnd::new("contentList")))?;
        }
        writer.write_event(Event::End(BytesEnd::new("knowledgeBasesList")))?;
    }

    // StrategicScenariosBase (nested RiskScenario + OperationalScenario)
    {
        let mut kb = BytesStart::new("knowledgeBasesList");
        kb.push_attribute(("xsi:type", "arm:StrategicScenariosBase"));
        kb.push_attribute(("name", "StrategicScenarios"));
        writer.write_event(Event::Start(kb))?;
        for ss in &project.strategic_scenarios {
            let mut ss_el = BytesStart::new("contentList");
            push_named_attrs(&mut ss_el, "arm:StrategicScenario", &ss.meta);
            push_opt_attr(&mut ss_el, "riskOriginWithTargetObjective", ss.roto_id.as_deref());
            push_opt_attr(&mut ss_el, "proposedSeverityLevel", ss.proposed_severity_id.as_deref());
            push_non_empty_attr(&mut ss_el, "justification", &ss.justification);
            writer.write_event(Event::Start(ss_el))?;

            for node in &ss.nodes {
                let mut nel = BytesStart::new("nodes");
                nel.push_attribute(("UUID", node.uuid.as_str()));
                nel.push_attribute(("kind", ss_node_kind_to_str(node.kind)));
                push_opt_attr(&mut nel, "element", node.element_id.as_deref());
                push_non_empty_attr(&mut nel, "label", &node.label);
                let xs = node.x.to_string();
                let ys = node.y.to_string();
                nel.push_attribute(("x", xs.as_str()));
                nel.push_attribute(("y", ys.as_str()));
                writer.write_event(Event::Empty(nel))?;
            }
            for link in &ss.links {
                let mut lel = BytesStart::new("links");
                lel.push_attribute(("UUID", link.uuid.as_str()));
                lel.push_attribute(("sourceNode", link.source_node_id.as_str()));
                lel.push_attribute(("targetNode", link.target_node_id.as_str()));
                push_opt_attr(&mut lel, "riskScenario", link.risk_scenario_id.as_deref());
                if link.one_way {
                    lel.push_attribute(("oneWay", "true"));
                }
                push_non_empty_attr(&mut lel, "label", &link.label);
                writer.write_event(Event::Empty(lel))?;
            }
            for rs in &ss.risk_scenarios {
                let mut rs_el = BytesStart::new("riskScenarios");
                push_named_attrs(&mut rs_el, "arm:RiskScenario", &rs.meta);
                push_opt_attr(&mut rs_el, "proposedSeverityLevel", rs.proposed_severity_id.as_deref());
                push_opt_attr(&mut rs_el, "retainedSeverityLevel", rs.retained_severity_id.as_deref());
                push_opt_attr(&mut rs_el, "retainedRiskLevel", rs.retained_risk_level_id.as_deref());
                push_refs_attr(&mut rs_el, "depositariesList", &rs.depositary_ids);
                push_opt_attr(&mut rs_el, "treatmentChoice", rs.treatment_choice_id.as_deref());
                push_non_empty_attr(&mut rs_el, "comment", &rs.comment);
                writer.write_event(Event::Start(rs_el))?;

                let os = &rs.operational_scenario;
                let mut os_el = BytesStart::new("operationalScenario");
                push_named_attrs(&mut os_el, "arm:OperationalScenario", &os.meta);
                os_el.push_attribute(("likelihoodDisplay", likelihood_display_to_str(os.likelihood_display)));
                push_opt_attr(&mut os_el, "proposedLikelihoodLevel", os.proposed_likelihood_id.as_deref());
                push_opt_attr(&mut os_el, "retainedLikelihoodLevel", os.retained_likelihood_id.as_deref());
                push_non_empty_attr(&mut os_el, "likelihoodJustification", &os.likelihood_justification);
                push_opt_attr(&mut os_el, "proposedResidualLikelihood", os.proposed_residual_likelihood_id.as_deref());
                push_opt_attr(&mut os_el, "retainedResidualLikelihood", os.retained_residual_likelihood_id.as_deref());
                writer.write_event(Event::Start(os_el))?;

                for node in &os.nodes {
                    let mut nel = BytesStart::new("nodes");
                    nel.push_attribute(("UUID", node.uuid.as_str()));
                    nel.push_attribute(("kind", os_node_kind_to_str(node.kind)));
                    push_opt_attr(&mut nel, "element", node.element_id.as_deref());
                    push_opt_attr(&mut nel, "phase", node.phase_id.as_deref());
                    push_non_empty_attr(&mut nel, "label", &node.label);
                    let xs = node.x.to_string();
                    let ys = node.y.to_string();
                    nel.push_attribute(("x", xs.as_str()));
                    nel.push_attribute(("y", ys.as_str()));
                    push_opt_attr(&mut nel, "likelihood", node.likelihood_id.as_deref());
                    push_non_empty_attr(&mut nel, "likelihoodJustification", &node.likelihood_justification);
                    push_refs_attr(&mut nel, "securityMeasuresToApply", &node.security_measures_to_apply);
                    if node.detectable {
                        nel.push_attribute(("detectable", "true"));
                    }
                    writer.write_event(Event::Empty(nel))?;
                }
                for link in &os.links {
                    let mut lel = BytesStart::new("links");
                    lel.push_attribute(("UUID", link.uuid.as_str()));
                    push_opt_attr(&mut lel, "path", link.path_id.as_deref());
                    lel.push_attribute(("sourceNode", link.source_node_id.as_str()));
                    lel.push_attribute(("targetNode", link.target_node_id.as_str()));
                    writer.write_event(Event::Empty(lel))?;
                }
                for path_item in &os.paths {
                    let mut pel = BytesStart::new("paths");
                    push_named_attrs(&mut pel, "arm:OSPath", &path_item.meta);
                    push_refs_attr(&mut pel, "firstNodesList", &path_item.first_node_ids);
                    push_opt_attr(&mut pel, "color", path_item.color.as_deref());
                    push_opt_attr(&mut pel, "proposedLikelihood", path_item.proposed_likelihood_id.as_deref());
                    push_opt_attr(&mut pel, "retainedLikelihood", path_item.retained_likelihood_id.as_deref());
                    push_non_empty_attr(&mut pel, "likelihoodJustification", &path_item.likelihood_justification);
                    writer.write_event(Event::Empty(pel))?;
                }

                writer.write_event(Event::End(BytesEnd::new("operationalScenario")))?;
                for (due_key, eval) in &rs.residual_evaluations {
                    let mut rel_entry = BytesStart::new("residualEvaluationsByDueDate");
                    rel_entry.push_attribute(("key", due_key.as_str()));
                    writer.write_event(Event::Start(rel_entry))?;
                    let mut val = BytesStart::new("value");
                    if !eval.uuid.is_empty() {
                        val.push_attribute(("UUID", eval.uuid.as_str()));
                    }
                    push_opt_attr(&mut val, "dueDate", eval.due_date_id.as_deref());
                    push_non_empty_attr(&mut val, "description", &eval.description);
                    push_refs_attr(&mut val, "fearedEventsList", &eval.feared_event_ids);
                    push_refs_attr(&mut val, "securityMeasuresList", &eval.security_measure_ids);
                    push_opt_attr(&mut val, "residualSeverityLevel", eval.residual_severity_id.as_deref());
                    push_opt_attr(&mut val, "residualLikelihoodLevel", eval.residual_likelihood_id.as_deref());
                    push_non_empty_attr(&mut val, "residualRiskManagement", &eval.residual_risk_management);
                    push_opt_attr(&mut val, "residualRiskLevel", eval.residual_risk_level_id.as_deref());
                    writer.write_event(Event::Empty(val))?;
                    writer.write_event(Event::End(BytesEnd::new("residualEvaluationsByDueDate")))?;
                }
                writer.write_event(Event::End(BytesEnd::new("riskScenarios")))?;
            }

            writer.write_event(Event::End(BytesEnd::new("contentList")))?;
        }
        writer.write_event(Event::End(BytesEnd::new("knowledgeBasesList")))?;
    }

    write_kb_with(
        &mut writer,
        "arm:ElementaryActionsBase",
        "ElementaryActions",
        "arm:ElementaryAction",
        &project.elementary_actions,
        |x| &x.meta,
        |x, el| {
            push_refs_attr(el, "elementaryActionTypesList", &x.elementary_action_type_ids);
            push_refs_attr(el, "supportingAssetsList", &x.supporting_asset_ids);
            push_refs_attr(el, "vulnerabilitiesList", &x.vulnerability_ids);
            push_opt_attr(el, "likelihoodLevel", x.likelihood_id.as_deref());
            push_opt_attr(el, "successProbabilityLevel", x.success_probability_id.as_deref());
            push_opt_attr(el, "technicalDifficultyLevel", x.technical_difficulty_id.as_deref());
            if x.detectable {
                el.push_attribute(("detectable", "true"));
            }
        },
    )?;

    write_kb_with(
        &mut writer,
        "arm:VulnerabilitiesBase",
        "Vulnerabilities",
        "arm:Vulnerability",
        &project.vulnerabilities,
        |x| &x.meta,
        |x, el| {
            push_non_empty_attr(el, "references", &x.references);
            push_non_empty_attr(el, "date", &x.date);
            if let Some(cvss) = x.cvss {
                let s = cvss.to_string();
                el.push_attribute(("cvss", s.as_str()));
            }
            push_refs_attr(el, "supportingAssetsList", &x.supporting_asset_ids);
            push_refs_attr(el, "elementaryActionsList", &x.elementary_action_ids);
            push_non_empty_attr(el, "status", &x.status);
        },
    )?;

    // RTPBase
    {
        let mut kb = BytesStart::new("knowledgeBasesList");
        kb.push_attribute(("xsi:type", "arm:RTPBase"));
        kb.push_attribute(("name", "RTP"));
        writer.write_event(Event::Start(kb))?;
        for item in &project.rtp_items {
            let mut el = BytesStart::new("contentList");
            push_named_attrs(&mut el, "arm:RTPItem", &item.meta);
            push_opt_attr(&mut el, "securityMeasure", item.security_measure_id.as_deref());
            push_refs_attr(&mut el, "associatedElementsList", &item.associated_element_ids);
            push_refs_attr(&mut el, "riskScenariosList", &item.risk_scenario_ids);
            push_refs_attr(&mut el, "depositariesList", &item.depositary_ids);
            push_non_empty_attr(&mut el, "implementationDifficulty", &item.implementation_difficulty);
            push_opt_attr(&mut el, "costComplexity", item.cost_complexity_id.as_deref());
            push_opt_attr(&mut el, "dueDate", item.due_date_id.as_deref());
            push_opt_attr(&mut el, "correctedDueDate", item.corrected_due_date_id.as_deref());
            push_non_empty_attr(&mut el, "comment", &item.comment);
            if item.checks.is_empty() {
                writer.write_event(Event::Empty(el))?;
            } else {
                writer.write_event(Event::Start(el))?;
                for chk in &item.checks {
                    let mut entry = BytesStart::new("checkDatesMap");
                    entry.push_attribute(("key", chk.check_date_id.as_str()));
                    writer.write_event(Event::Start(entry))?;
                    let mut cel = BytesStart::new("value");
                    cel.push_attribute(("UUID", chk.uuid.as_str()));
                    push_opt_attr(&mut cel, "status", chk.status_id.as_deref());
                    push_non_empty_attr(&mut cel, "comment", &chk.comment);
                    writer.write_event(Event::Empty(cel))?;
                    writer.write_event(Event::End(BytesEnd::new("checkDatesMap")))?;
                }
                writer.write_event(Event::End(BytesEnd::new("contentList")))?;
            }
        }
        writer.write_event(Event::End(BytesEnd::new("knowledgeBasesList")))?;
    }

    if !project.hypotheses.is_empty() {
        write_kb_with(&mut writer, "arm:HypothesesBase", "Hypotheses", "arm:Hypothesis", &project.hypotheses, |x| &x.meta, |_, _| {})?;
    }
    if !project.references.is_empty() {
        write_kb_with(&mut writer, "arm:ReferencesBase", "References", "arm:Reference", &project.references, |x| &x.meta, |_, _| {})?;
    }

    // Workshop progress map (ARM 3.4 uses 0-indexed keys 0..4)
    for w in 1..=5 {
        if let Some(&val) = project.workshop_progress.get(&w) {
            let mut el = BytesStart::new("workshopProgressMap");
            let k = (w - 1).to_string();
            let v = val.to_string();
            el.push_attribute(("key", k.as_str()));
            el.push_attribute(("value", v.as_str()));
            writer.write_event(Event::Empty(el))?;
        }
    }
    if let Some(ref eco) = project.ecosystem_uuid {
        let mut el = BytesStart::new("ecosystem");
        el.push_attribute(("UUID", eco.as_str()));
        writer.write_event(Event::Empty(el))?;
    }
    if let Some(ref sys) = project.system_uuid {
        let mut el = BytesStart::new("system");
        el.push_attribute(("UUID", sys.as_str()));
        writer.write_event(Event::Empty(el))?;
    }

    writer.write_event(Event::End(BytesEnd::new("arm:Project")))?;
    let bytes = writer.into_inner().into_inner();
    fs::write(path, bytes)?;
    Ok(())
}

fn split_refs(val: Option<&String>) -> Vec<String> {
    val.map(|s| s.split_whitespace().map(|x| x.to_string()).collect())
        .unwrap_or_default()
}

fn normalize_single_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_named_attrs(attrs: &HashMap<String, String>) -> NamedItem {
    let raw_name = clean_html(attrs.get("name").map(|s| s.as_str()).unwrap_or(""));
    let mut meta = NamedItem::new(normalize_single_line(&raw_name))
        .with_short(attrs.get("shortName").cloned().unwrap_or_default())
        .with_desc(clean_html(attrs.get("description").map(|s| s.as_str()).unwrap_or("")))
        .with_retained(attrs.get("retained").map(|v| v != "false").unwrap_or(true));
    if let Some(u) = attrs.get("UUID") {
        meta.uuid = u.clone();
    }
    if let Some(ou) = attrs.get("originalUUID") {
        meta.original_uuid = Some(ou.clone());
    }
    if let Some(pj) = attrs.get("armPropertiesJson") {
        if let Ok(map) = serde_json::from_str::<HashMap<String, String>>(pj) {
            meta.properties = map;
        }
    }
    meta
}

#[derive(Default)]
struct XmiLoadState {
    parsed_scales: Vec<(ScaleKind, ScaleBase)>,
    current_scale_kind: Option<ScaleKind>,
    current_scale_name: String,
    current_scale_uuid: String,
    current_scale_items: Vec<ScaleItem>,
    current_kb_name: Option<String>,
    current_sm_base_idx: Option<usize>,
    current_stakeholder_idx: Option<usize>,
    current_ss: Option<StrategicScenario>,
    current_rs: Option<RiskScenario>,
    current_os: Option<OperationalScenario>,
    current_rtp: Option<RTPItem>,
    pending_residual_key: Option<String>,
    pending_check_key: Option<String>,
}

/// Load an `.arm` XMI project (into a default template populated with the XMI elements & relationships).
pub fn load_project_xmi(path: &Path) -> Result<Project, XmiError> {
    let content = fs::read_to_string(path)?;
    let mut reader = Reader::from_str(&content);
    reader.config_mut().trim_text(true);

    let mut proj = defaults::new_project("Imported ARM Project", ProjectProfile::EbiosRmFr);
    proj.security_criteria.clear();
    proj.cyber_kill_chain_phases.clear();
    proj.relevance_matrix.clear();
    proj.relevance_with_activity_matrix.clear();
    proj.risk_level_matrix.clear();
    proj.advanced_likelihood_matrix.clear();
    proj.extra_scales.clear();
    proj.security_measures_bases.clear();
    proj.hypotheses.clear();
    proj.references.clear();
    proj.operating_modes.clear();
    let mut buf = Vec::new();
    let mut st = XmiLoadState::default();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                handle_xmi_start_or_empty(e, false, &mut proj, &mut st);
            }
            Ok(Event::Empty(ref e)) => {
                handle_xmi_start_or_empty(e, true, &mut proj, &mut st);
            }
            Ok(Event::End(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if tag == "operationalScenario" {
                    if let Some(os) = st.current_os.take() {
                        if let Some(ref mut rs) = st.current_rs {
                            rs.operational_scenario = os;
                        }
                    }
                } else if tag == "riskScenarios" || tag == "riskScenariosList" {
                    if let Some(mut rs) = st.current_rs.take() {
                        if let Some(os) = st.current_os.take() {
                            rs.operational_scenario = os;
                        }
                        if let Some(ref mut ss) = st.current_ss {
                            ss.risk_scenarios.push(rs);
                        }
                    }
                } else if tag == "residualEvaluationsByDueDate" {
                    st.pending_residual_key = None;
                } else if tag == "checkDatesMap" {
                    st.pending_check_key = None;
                } else if tag == "contentList" {
                    st.current_stakeholder_idx = None;
                    if let Some(os) = st.current_os.take() {
                        if let Some(ref mut rs) = st.current_rs {
                            rs.operational_scenario = os;
                        }
                    } else if let Some(rs) = st.current_rs.take() {
                        if let Some(ref mut ss) = st.current_ss {
                            ss.risk_scenarios.push(rs);
                        }
                    } else if let Some(ss) = st.current_ss.take() {
                        proj.strategic_scenarios.push(ss);
                    } else if let Some(rtp) = st.current_rtp.take() {
                        proj.rtp_items.push(rtp);
                    }
                } else if tag == "knowledgeBasesList" {
                    st.current_kb_name = None;
                    st.current_sm_base_idx = None;
                    if let Some(kind) = st.current_scale_kind.take() {
                        if !st.current_scale_items.is_empty() {
                            st.parsed_scales.push((
                                kind,
                                ScaleBase {
                                    uuid: st.current_scale_uuid.clone(),
                                    name: st.current_scale_name.clone(),
                                    kind: Some(kind),
                                    language: proj.language,
                                    items: st.current_scale_items.clone(),
                                },
                            ));
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(XmiError::Xml(e)),
            _ => {}
        }
        buf.clear();
    }

    // Preserve ALL scales of the same kind: pick the richest non-placeholder as primary,
    // and store all additional instances (e.g. 4 SecurityNeedScales) in `proj.extra_scales`.
    let mut grouped: HashMap<ScaleKind, Vec<ScaleBase>> = HashMap::new();
    for (k, v) in st.parsed_scales {
        grouped.entry(k).or_default().push(v);
    }
    for (k, mut list) in grouped {
        list.sort_by_key(|s| (Project::is_placeholder_scale(s), std::cmp::Reverse(s.items.len())));
        let mut iter = list.into_iter();
        if let Some(primary) = iter.next() {
            proj.scales.insert(k, primary);
        }
        for extra in iter {
            proj.extra_scales.push(extra);
        }
    }

    // Rebuild any matrices absent from the .arm file so their UUIDs match the loaded scales.
    defaults::rebuild_missing_matrices(&mut proj);

    Ok(proj)
}

fn parse_danger_quotation(attrs: &HashMap<String, String>) -> DangerQuotation {
    DangerQuotation {
        dependency_level_id: attrs.get("dependencyLevel").cloned(),
        penetration_level_id: attrs.get("penetrationLevel").cloned(),
        cyber_maturity_level_id: attrs.get("cyberMaturityLevel").cloned(),
        trust_level_id: attrs.get("trustLevel").cloned(),
        threshold_level: attrs.get("thresholdLevel").and_then(|v| v.parse().ok()),
        custom_exposure: attrs.get("customExposure").and_then(|v| v.parse().ok()),
        custom_cyber_reliability: attrs.get("customCyberReliability").and_then(|v| v.parse().ok()),
    }
}

fn handle_xmi_start_or_empty(
    e: &BytesStart,
    is_empty: bool,
    proj: &mut Project,
    st: &mut XmiLoadState,
) {
    let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
    let attrs = attr_map(e);

    if tag.ends_with("Project") {
        if let Some(u) = attrs.get("UUID") { proj.uuid = u.clone(); }
        if let Some(n) = attrs.get("name") { proj.name = normalize_single_line(n); }
        if let Some(s) = attrs.get("shortName") { proj.short_name = s.clone(); }
        if let Some(d) = attrs.get("description") { proj.description = clean_html(d); }
        if let Some(d) = attrs.get("date") { proj.date = d.clone(); }
        if let Some(o) = attrs.get("studiedObject") { proj.studied_object = clean_html(o); }
        if let Some(o) = attrs.get("studyObjectives") { proj.study_objectives_text = clean_html(o); }
        if let Some(c) = attrs.get("constraints") { proj.constraints = clean_html(c); }
        if let Some(sc) = attrs.get("strategicCyclesDuration") { proj.strategic_cycles_duration = sc.clone(); }
        if let Some(oc) = attrs.get("operationalCyclesDuration") { proj.operational_cycles_duration = oc.clone(); }
        if let Some(cf) = attrs.get("confidentiality") { proj.confidentiality_id = Some(cf.clone()); }
        if let Some(t) = attrs.get("type") {
            proj.project_type = if t.eq_ignore_ascii_case("ISO_27005") || t.eq_ignore_ascii_case("Iso27005") {
                ProjectType::Iso27005
            } else {
                ProjectType::EbiosRm
            };
        }
        if let Some(l) = attrs.get("language") {
            proj.language = if l.eq_ignore_ascii_case("English") || l == "EN" {
                Language::En
            } else {
                Language::Fr
            };
        }
    } else if tag == "datesWorkshops" || tag == "datesWorkshopsList" {
        proj.dates_workshops.push(DateWorkshop {
            uuid: attrs.get("UUID").cloned().unwrap_or_else(new_id),
            workshop_id: attrs
                .get("workshopID")
                .or_else(|| attrs.get("workshopId"))
                .and_then(|v| v.parse().ok())
                .unwrap_or(1),
            name: attrs.get("name").cloned().unwrap_or_default(),
            date: attrs.get("date").cloned().unwrap_or_default(),
        });
    } else if tag == "versions" || tag == "versionsList" {
        proj.versions.push(Version {
            uuid: attrs.get("UUID").cloned().unwrap_or_else(new_id),
            name: attrs.get("name").cloned().unwrap_or_default(),
            description: clean_html(attrs.get("description").map(|s| s.as_str()).unwrap_or("")),
            creation_date: attrs.get("creationDate").cloned().unwrap_or_default(),
            version_type: attrs
                .get("type")
                .or_else(|| attrs.get("versionType"))
                .map(|s| str_to_version_type(s))
                .unwrap_or_default(),
        });
    } else if tag == "workshopProgressMap" {
        if let (Some(k), Some(v)) = (
            attrs.get("key").and_then(|x| x.parse::<i32>().ok()),
            attrs.get("value").and_then(|x| x.parse::<i32>().ok()),
        ) {
            // ARM 3.4 stores 0..4 for workshops 1..5
            let w_num = if (0..=4).contains(&k) { k + 1 } else { k };
            proj.workshop_progress.insert(w_num, v);
        }
    } else if tag == "ecosystem" {
        proj.ecosystem_uuid = attrs.get("UUID").cloned();
    } else if tag == "system" {
        proj.system_uuid = attrs.get("UUID").cloned();
    } else if tag == "initialDangerQuotation" {
        if let Some(sidx) = st.current_stakeholder_idx {
            if let Some(stk) = proj.stakeholders.get_mut(sidx) {
                stk.initial_danger = parse_danger_quotation(&attrs);
            }
        }
    } else if tag == "residualDangerQuotation" {
        if let Some(sidx) = st.current_stakeholder_idx {
            if let Some(stk) = proj.stakeholders.get_mut(sidx) {
                stk.residual_danger = parse_danger_quotation(&attrs);
            }
        }
    } else if tag == "residualEvaluationsByDueDate" {
        st.pending_residual_key = attrs.get("key").cloned();
    } else if tag == "checkDatesMap" {
        st.pending_check_key = attrs.get("key").cloned();
    } else if tag == "value" {
        if let Some(ref key) = st.pending_residual_key {
            if let Some(ref mut rs) = st.current_rs {
                let eval = ResidualRiskEvaluation {
                    uuid: attrs.get("UUID").cloned().unwrap_or_else(new_id),
                    due_date_id: attrs.get("dueDate").cloned().or_else(|| Some(key.clone())),
                    description: clean_html(attrs.get("description").map(|s| s.as_str()).unwrap_or("")),
                    feared_event_ids: split_refs(attrs.get("fearedEventsList")),
                    security_measure_ids: split_refs(attrs.get("securityMeasuresList")),
                    residual_severity_id: attrs.get("residualSeverityLevel").or_else(|| attrs.get("retainedSeverity")).cloned(),
                    residual_likelihood_id: attrs.get("residualLikelihoodLevel").or_else(|| attrs.get("retainedLikelihood")).cloned(),
                    residual_risk_management: clean_html(attrs.get("residualRiskManagement").map(|s| s.as_str()).unwrap_or("")),
                    residual_risk_level_id: attrs.get("residualRiskLevel").cloned(),
                    calculated_severity: None,
                    calculated_likelihood: None,
                };
                rs.residual_evaluations.insert(key.clone(), eval);
            }
        } else if let Some(ref key) = st.pending_check_key {
            if let Some(ref mut rtp) = st.current_rtp {
                rtp.checks.push(RTPItemCheck {
                    uuid: attrs.get("UUID").cloned().unwrap_or_else(new_id),
                    check_date_id: key.clone(),
                    status_id: attrs.get("status").cloned(),
                    comment: clean_html(attrs.get("comment").map(|s| s.as_str()).unwrap_or("")),
                });
            }
        }
    } else if tag == "knowledgeBasesList" {
        let kb_type = attrs.get("xsi:type").cloned().unwrap_or_default().replace("arm:", "");
        if kb_type == "SecurityMeasuresBase" {
            let base_name = attrs.get("name").cloned().unwrap_or_default();
            st.current_kb_name = if !is_empty && !base_name.trim().is_empty() {
                Some(base_name.clone())
            } else {
                None
            };
            let sm_base = SecurityMeasuresBase {
                meta: parse_named_attrs(&attrs),
                reference_standard_type_id: attrs.get("referenceStandardType").cloned(),
                status_id: attrs.get("status").cloned(),
                security_measure_status_scale_id: attrs.get("securityMeasureStatusScale").cloned(),
                reference_standard_status_scale_id: attrs.get("referenceStandardStatusScale").cloned(),
                justification: clean_html(attrs.get("justification").map(|s| s.as_str()).unwrap_or("")),
                measure_ids: Vec::new(),
            };
            proj.security_measures_bases.push(sm_base);
            st.current_sm_base_idx = if !is_empty { Some(proj.security_measures_bases.len() - 1) } else { None };
        } else {
            st.current_kb_name = None;
            st.current_sm_base_idx = None;
        }
        st.current_scale_kind = match kb_type.as_str() {
            "ConfidentialityLevelScale" => Some(ScaleKind::ConfidentialityLevel),
            "SecurityNeedScale" => Some(ScaleKind::SecurityNeed),
            "ImpactLevelScale" => Some(ScaleKind::ImpactLevel),
            "SeverityScale" => Some(ScaleKind::Severity),
            "MotivationScale" => Some(ScaleKind::Motivation),
            "ResourcesScale" => Some(ScaleKind::Resources),
            "ActivityScale" => Some(ScaleKind::Activity),
            "RelevanceScale" => Some(ScaleKind::Relevance),
            "ExposureScale" => Some(ScaleKind::Exposure),
            "CyberReliabilityScale" => Some(ScaleKind::CyberReliability),
            "DangerScale" => Some(ScaleKind::Danger),
            "DangerQuotationCriteriaScale" => Some(ScaleKind::DangerQuotationCriteria),
            "LikelihoodScale" => Some(ScaleKind::Likelihood),
            "SuccessProbabilityScale" => Some(ScaleKind::SuccessProbability),
            "TechnicalDifficultyScale" => Some(ScaleKind::TechnicalDifficulty),
            "RiskLevelScale" => Some(ScaleKind::RiskLevel),
            "TreatmentChoiceScale" => Some(ScaleKind::TreatmentChoice),
            "CostComplexityScale" => Some(ScaleKind::CostComplexity),
            "DueDateScale" => Some(ScaleKind::DueDate),
            "CheckDateScale" => Some(ScaleKind::CheckDate),
            "StatusScale" => Some(ScaleKind::Status),
            _ => None,
        };
        if st.current_scale_kind.is_some() {
            st.current_scale_uuid = attrs.get("UUID").cloned().unwrap_or_else(new_id);
            st.current_scale_name = attrs.get("name").cloned().unwrap_or_default();
            st.current_scale_items.clear();
        }
    } else if tag == "riskScenarios" || tag == "riskScenariosList" {
        let meta = parse_named_attrs(&attrs);
        let rs = RiskScenario {
            meta,
            proposed_severity_id: attrs.get("proposedSeverityLevel").cloned(),
            retained_severity_id: attrs.get("retainedSeverityLevel").cloned(),
            retained_risk_level_id: attrs.get("retainedRiskLevel").cloned(),
            depositary_ids: split_refs(attrs.get("depositariesList")),
            treatment_choice_id: attrs.get("treatmentChoice").cloned(),
            comment: clean_html(attrs.get("comment").map(|s| s.as_str()).unwrap_or("")),
            ..Default::default()
        };
        if is_empty {
            if let Some(ref mut ss) = st.current_ss {
                ss.risk_scenarios.push(rs);
            }
        } else {
            st.current_rs = Some(rs);
        }
    } else if tag == "operationalScenario" {
        let meta = parse_named_attrs(&attrs);
        let os = OperationalScenario {
            meta,
            likelihood_display: attrs
                .get("likelihoodDisplay")
                .map(|s| str_to_likelihood_display(s))
                .unwrap_or_default(),
            proposed_likelihood_id: attrs
                .get("proposedLikelihoodLevel")
                .or_else(|| attrs.get("proposedLikelihood"))
                .cloned(),
            retained_likelihood_id: attrs
                .get("retainedLikelihoodLevel")
                .or_else(|| attrs.get("retainedLikelihood"))
                .cloned(),
            likelihood_justification: clean_html(attrs.get("likelihoodJustification").map(|s| s.as_str()).unwrap_or("")),
            proposed_residual_likelihood_id: attrs.get("proposedResidualLikelihood").cloned(),
            retained_residual_likelihood_id: attrs.get("retainedResidualLikelihood").cloned(),
            ..Default::default()
        };
        if is_empty {
            if let Some(ref mut rs) = st.current_rs {
                rs.operational_scenario = os;
            }
        } else {
            st.current_os = Some(os);
        }
    } else if tag == "nodes" {
        if let Some(ref mut os) = st.current_os {
            os.nodes.push(OSNode {
                uuid: attrs.get("UUID").cloned().unwrap_or_else(new_id),
                kind: attrs.get("kind").map(|s| str_to_os_node_kind(s)).unwrap_or_default(),
                element_id: attrs.get("element").cloned(),
                phase_id: attrs.get("phase").cloned(),
                label: attrs.get("label").cloned().unwrap_or_default(),
                x: attrs.get("x").and_then(|v| v.parse().ok()).unwrap_or(0.0),
                y: attrs.get("y").and_then(|v| v.parse().ok()).unwrap_or(0.0),
                likelihood_id: attrs.get("likelihood").cloned(),
                likelihood_justification: clean_html(attrs.get("likelihoodJustification").map(|s| s.as_str()).unwrap_or("")),
                security_measures_to_apply: split_refs(attrs.get("securityMeasuresToApply")),
                detectable: attrs.get("detectable").map(|v| v == "true").unwrap_or(false),
                ..Default::default()
            });
        } else if let Some(ref mut ss) = st.current_ss {
            ss.nodes.push(SSNode {
                uuid: attrs.get("UUID").cloned().unwrap_or_else(new_id),
                kind: attrs.get("kind").map(|s| str_to_ss_node_kind(s)).unwrap_or_default(),
                element_id: attrs.get("element").cloned(),
                label: attrs.get("label").cloned().unwrap_or_default(),
                x: attrs.get("x").and_then(|v| v.parse().ok()).unwrap_or(0.0),
                y: attrs.get("y").and_then(|v| v.parse().ok()).unwrap_or(0.0),
                name_format: NameFormat::DefaultName,
            });
        }
    } else if tag == "links" {
        if let Some(ref mut os) = st.current_os {
            os.links.push(OSLink {
                uuid: attrs.get("UUID").cloned().unwrap_or_else(new_id),
                path_id: attrs.get("path").cloned(),
                source_node_id: attrs.get("sourceNode").cloned().unwrap_or_default(),
                target_node_id: attrs.get("targetNode").cloned().unwrap_or_default(),
            });
        } else if let Some(ref mut ss) = st.current_ss {
            ss.links.push(SSLink {
                uuid: attrs.get("UUID").cloned().unwrap_or_else(new_id),
                source_node_id: attrs.get("sourceNode").cloned().unwrap_or_default(),
                target_node_id: attrs.get("targetNode").cloned().unwrap_or_default(),
                risk_scenario_id: attrs.get("riskScenario").cloned(),
                one_way: attrs.get("oneWay").map(|v| v == "true").unwrap_or(false),
                label: attrs.get("label").cloned().unwrap_or_default(),
            });
        }
    } else if tag == "paths" || tag == "pathsList" {
        if let Some(ref mut os) = st.current_os {
            let meta = parse_named_attrs(&attrs);
            os.paths.push(OSPath {
                meta,
                first_node_ids: split_refs(attrs.get("firstNodesList")),
                color: attrs.get("color").cloned(),
                proposed_likelihood_id: attrs
                    .get("proposedLikelihoodLevel")
                    .or_else(|| attrs.get("proposedLikelihood"))
                    .cloned(),
                retained_likelihood_id: attrs
                    .get("retainedLikelihoodLevel")
                    .or_else(|| attrs.get("retainedLikelihood"))
                    .cloned(),
                likelihood_justification: clean_html(attrs.get("likelihoodJustification").map(|s| s.as_str()).unwrap_or("")),
                ..Default::default()
            });
        }
    } else if tag == "checks" {
        if let Some(ref mut rtp) = st.current_rtp {
            rtp.checks.push(RTPItemCheck {
                uuid: attrs.get("UUID").cloned().unwrap_or_else(new_id),
                check_date_id: attrs.get("checkDate").cloned().unwrap_or_default(),
                status_id: attrs.get("status").cloned(),
                comment: clean_html(attrs.get("comment").map(|s| s.as_str()).unwrap_or("")),
            });
        }
    } else if tag == "contentList" {
        let itype = attrs.get("xsi:type").cloned().unwrap_or_default().replace("arm:", "");
        let meta = parse_named_attrs(&attrs);

        if st.current_scale_kind.is_some() {
            let mut item = ScaleItem {
                meta,
                level: attrs.get("level").and_then(|v| v.parse().ok()).unwrap_or((st.current_scale_items.len() + 1) as i32),
                value: attrs.get("value").cloned().unwrap_or_default(),
                color: attrs.get("color").cloned(),
                lower_value: attrs.get("lowerValue").and_then(|v| v.parse().ok()),
                upper_value: attrs.get("upperValue").and_then(|v| v.parse().ok()),
                threshold: attrs.get("threshold").and_then(|v| v.parse().ok()),
                circle_diameter: attrs.get("circleDiameter").and_then(|v| v.parse().ok()),
                acceptability: attrs.get("acceptability").cloned(),
                severity_level_id: attrs.get("severityLevel").cloned(),
                differences_required: attrs.get("differencesRequired").map(|v| v == "true").unwrap_or(false),
                justification_required: attrs.get("justificationRequired").map(|v| v == "true").unwrap_or(false),
                applied: attrs.get("applied").map(|v| v == "true").unwrap_or(false),
                in_rtp: attrs.get("inRTP").map(|v| v == "true").unwrap_or(false),
                associated_statuses: split_refs(attrs.get("associatedStatusesList")),
                dependency: attrs.get("dependency").cloned(),
                penetration: attrs.get("penetration").cloned(),
                cyber_maturity: attrs.get("cyberMaturity").cloned(),
                trust: attrs.get("trust").cloned(),
            };
            if item.meta.name.is_empty() {
                if !item.value.is_empty() {
                    item.meta.name = item.value.clone();
                } else if let (Some(lo), Some(hi)) = (item.lower_value, item.upper_value) {
                    item.meta.name = format!("{lo}..{hi}");
                } else if let Some(lo) = item.lower_value {
                    item.meta.name = format!(">= {lo}");
                } else if let Some(hi) = item.upper_value {
                    item.meta.name = format!("<= {hi}");
                }
            }
            st.current_scale_items.push(item);
            return;
        }

        match itype.as_str() {
            "RelevanceMatrixItem" => {
                if let (Some(m), Some(r), Some(rel)) = (
                    attrs.get("motivation").cloned(),
                    attrs.get("resources").cloned(),
                    attrs.get("relevance").cloned(),
                ) {
                    proj.relevance_matrix.push(RelevanceMatrixEntry {
                        motivation_id: m,
                        resources_id: r,
                        relevance_id: rel,
                    });
                }
            }
            "RelevanceWithActivityMatrixItem" => {
                if let (Some(rel), Some(act), Some(out)) = (
                    attrs.get("relevance").cloned(),
                    attrs.get("activity").cloned(),
                    attrs.get("relevanceWithActivity").cloned(),
                ) {
                    proj.relevance_with_activity_matrix.push(RelevanceWithActivityEntry {
                        relevance_id: rel,
                        activity_id: act,
                        relevance_with_activity_id: out,
                    });
                }
            }
            "RiskLevelMatrixItem" => {
                if let (Some(s), Some(l), Some(rl)) = (
                    attrs.get("severityLevel").cloned(),
                    attrs.get("likelihoodLevel").cloned(),
                    attrs.get("riskLevel").cloned(),
                ) {
                    proj.risk_level_matrix.push(RiskLevelMatrixEntry {
                        severity_id: s,
                        likelihood_id: l,
                        risk_level_id: rl,
                    });
                }
            }
            "AdvancedLikelihoodItem" => {
                if let (Some(sp), Some(td), Some(l)) = (
                    attrs.get("successProbabilityLevel").cloned(),
                    attrs.get("technicalDifficultyLevel").cloned(),
                    attrs.get("likelihoodLevel").cloned(),
                ) {
                    proj.advanced_likelihood_matrix.push(AdvancedLikelihoodMatrixEntry {
                        success_probability_id: sp,
                        technical_difficulty_id: td,
                        likelihood_id: l,
                    });
                }
            }
            "Mission" => proj.missions.push(Mission {
                meta,
                business_asset_ids: split_refs(attrs.get("businessAssetsList")),
            }),
            "Nature" => proj.natures.push(SimpleCatalogItem {
                meta,
                parent_id: attrs.get("hierarchicalParent").or_else(|| attrs.get("parentType")).cloned(),
            }),
            "Hypothesis" => proj.hypotheses.push(SimpleCatalogItem { meta, parent_id: None }),
            "Reference" => proj.references.push(SimpleCatalogItem { meta, parent_id: None }),
            "BusinessAsset" => proj.business_assets.push(BusinessAsset {
                meta,
                nature_id: attrs.get("nature").cloned(),
                supporting_asset_ids: split_refs(attrs.get("supportingAssetsList")),
                depositary_ids: split_refs(attrs.get("depositariesList")),
                security_criterion_ids: split_refs(attrs.get("securityCriteriaList")),
            }),
            "SupportingAssetType" => proj.supporting_asset_types.push(SupportingAssetType {
                meta,
                parent_type_id: attrs.get("parentType").cloned(),
                children_type_ids: split_refs(attrs.get("childrenTypesList")),
            }),
            "SupportingAsset" => proj.supporting_assets.push(SupportingAsset {
                meta,
                parent_id: attrs.get("hierarchicalParent").cloned(),
                supporting_asset_type_ids: split_refs(attrs.get("supportingAssetTypesList")),
                depositary_ids: split_refs(attrs.get("depositariesList")),
                elementary_action_ids: split_refs(attrs.get("elementaryActionsList")),
                vulnerability_ids: split_refs(attrs.get("vulnerabilitiesList")),
            }),
            "Depositary" => proj.depositaries.push(Depositary {
                meta,
                business_asset_ids: split_refs(attrs.get("businessAssetsList")),
                supporting_asset_ids: split_refs(attrs.get("supportingAssetsList")),
            }),
            "Participant" => proj.participants.push(Participant {
                meta,
                workshop1_roles: split_refs(attrs.get("workshop1Role")),
                workshop2_roles: split_refs(attrs.get("workshop2Role")),
                workshop3_roles: split_refs(attrs.get("workshop3Role")),
                workshop4_roles: split_refs(attrs.get("workshop4Role")),
                workshop5_roles: split_refs(attrs.get("workshop5Role")),
            }),
            "Role" => proj.roles.push(Role { meta }),
            "SecurityCriterion" => proj.security_criteria.push(SecurityCriterion {
                meta,
                security_need_scale_id: attrs.get("securityNeedScale").cloned(),
            }),
            "ImpactType" => proj.impact_types.push(ImpactType {
                meta,
                parent_type_id: attrs.get("parentType").cloned(),
            }),
            "Impact" => proj.impacts.push(Impact {
                meta,
                impact_type_ids: split_refs(attrs.get("impactTypesList")),
                impact_level_id: attrs.get("impactLevel").cloned(),
                feared_event_ids: split_refs(attrs.get("fearedEventsList")),
            }),
            "FearedEvent" => proj.feared_events.push(FearedEvent {
                meta,
                target_ids: split_refs(attrs.get("targetsList")),
                impact_ids: split_refs(attrs.get("impactsList")),
                security_criterion_id: attrs.get("securityCriterion").cloned(),
                security_need_id: attrs.get("securityNeed").cloned(),
                proposed_severity_id: attrs.get("proposedSeverityLevel").cloned(),
                retained_severity_id: attrs.get("retainedSeverityLevel").cloned(),
            }),
            "SecurityMeasure" => {
                let explicit_theme = attrs.get("theme").cloned().unwrap_or_default();
                let theme = if explicit_theme.trim().is_empty() {
                    st.current_kb_name.clone().unwrap_or_default()
                } else {
                    explicit_theme
                };
                let base_id = st
                    .current_sm_base_idx
                    .and_then(|bi| proj.security_measures_bases.get(bi))
                    .map(|b| b.meta.uuid.clone());
                if let Some(bi) = st.current_sm_base_idx {
                    if let Some(b) = proj.security_measures_bases.get_mut(bi) {
                        b.measure_ids.push(meta.uuid.clone());
                    }
                }
                proj.security_measures.push(SecurityMeasure {
                    meta,
                    theme,
                    base_id,
                    security_measure_type_id: attrs.get("securityMeasureType").cloned(),
                    status_id: attrs.get("status").cloned(),
                    justification: clean_html(attrs.get("justification").map(|s| s.as_str()).unwrap_or("")),
                    level: attrs.get("level").cloned().unwrap_or_default(),
                    associated_measure_ids: split_refs(
                        attrs
                            .get("associatedSecurityMeasuresList")
                            .or_else(|| attrs.get("associatedMeasuresList")),
                    ),
                    severity_reduction: attrs.get("severityReduction").and_then(|v| v.parse().ok()).unwrap_or(0),
                    likelihood_reduction: attrs.get("likelihoodReduction").and_then(|v| v.parse().ok()).unwrap_or(0),
                    rtp_item_id: attrs.get("RTPItem").or_else(|| attrs.get("rtpItem")).cloned(),
                });
            }
            "ReferenceStandardType" => proj.reference_standard_types.push(SimpleCatalogItem { meta, parent_id: None }),
            "SecurityMeasureType" => proj.security_measure_types.push(SimpleCatalogItem { meta, parent_id: None }),
            "RiskOriginType" => proj.risk_origin_types.push(SimpleCatalogItem { meta, parent_id: None }),
            "TargetObjectiveType" => proj.target_objective_types.push(SimpleCatalogItem { meta, parent_id: None }),
            "StakeholderType" => proj.stakeholder_types.push(SimpleCatalogItem { meta, parent_id: None }),
            "IntermediateEvent" => proj.intermediate_events.push(SimpleCatalogItem { meta, parent_id: None }),
            "ActivityArea" => proj.activity_areas.push(SimpleCatalogItem { meta, parent_id: None }),
            "AttackTool" => proj.attack_tools.push(SimpleCatalogItem { meta, parent_id: None }),
            "ArmFeat" => proj.arm_feats.push(SimpleCatalogItem { meta, parent_id: None }),
            "RiskOrigin" => proj.risk_origins.push(RiskOrigin {
                meta,
                risk_origin_type_id: attrs.get("riskOriginType").cloned(),
            }),
            "TargetObjective" => proj.target_objectives.push(TargetObjective {
                meta,
                target_objective_type_id: attrs.get("targetObjectiveType").cloned(),
            }),
            "DesiredEndState" => proj.desired_end_states.push(DesiredEndState { meta }),
            "RiskOriginWithTargetObjective" => proj.roto_pairs.push(RiskOriginWithTargetObjective {
                meta,
                risk_origin_id: attrs.get("riskOrigin").cloned(),
                target_objective_id: attrs.get("targetObjective").cloned(),
                desired_end_state_id: attrs.get("desiredEndState").cloned(),
                motivation_id: attrs.get("motivation").cloned(),
                resources_id: attrs.get("resources").cloned(),
                activity_id: attrs.get("activity").cloned(),
                proposed_relevance_id: attrs.get("proposedRelevance").cloned(),
                retained_relevance_id: attrs.get("retainedRelevance").cloned(),
                operating_mode_ids: split_refs(attrs.get("operatingModesList")),
                activity_area_ids: split_refs(attrs.get("activityAreasList")),
                attack_tool_ids: split_refs(attrs.get("attackToolsList")),
                arm_feat_ids: split_refs(attrs.get("armFeatsList")),
                justification: clean_html(attrs.get("justification").map(|s| s.as_str()).unwrap_or("")),
                feared_event_ids: split_refs(attrs.get("fearedEventsList")),
            }),
            "Stakeholder" => {
                proj.stakeholders.push(Stakeholder {
                    meta,
                    stakeholder_type_id: attrs.get("stakeholderType").cloned(),
                    critical: attrs.get("critical").map(|v| v == "true").unwrap_or(false),
                    justification: clean_html(attrs.get("justification").map(|s| s.as_str()).unwrap_or("")),
                    stakeholder_ids: split_refs(attrs.get("stakeholdersList")),
                    business_asset_ids: split_refs(attrs.get("businessAssetsList")),
                    risk_origin_ids: split_refs(attrs.get("riskOriginsList")),
                    security_measure_ids: split_refs(attrs.get("securityMeasuresList")),
                    ..Default::default()
                });
                if !is_empty {
                    st.current_stakeholder_idx = Some(proj.stakeholders.len() - 1);
                }
            }
            "StrategicScenario" => {
                let ss = StrategicScenario {
                    meta,
                    roto_id: attrs
                        .get("riskOriginWithTargetObjective")
                        .or_else(|| attrs.get("roto"))
                        .cloned(),
                    proposed_severity_id: attrs.get("proposedSeverityLevel").cloned(),
                    justification: clean_html(attrs.get("justification").map(|s| s.as_str()).unwrap_or("")),
                    ..Default::default()
                };
                if is_empty {
                    proj.strategic_scenarios.push(ss);
                } else {
                    st.current_ss = Some(ss);
                }
            }
            "RiskScenario" => {
                let rs = RiskScenario {
                    meta,
                    proposed_severity_id: attrs.get("proposedSeverityLevel").cloned(),
                    retained_severity_id: attrs.get("retainedSeverityLevel").cloned(),
                    retained_risk_level_id: attrs.get("retainedRiskLevel").cloned(),
                    depositary_ids: split_refs(attrs.get("depositariesList")),
                    treatment_choice_id: attrs.get("treatmentChoice").cloned(),
                    comment: clean_html(attrs.get("comment").map(|s| s.as_str()).unwrap_or("")),
                    ..Default::default()
                };
                if is_empty {
                    if let Some(ref mut ss) = st.current_ss {
                        ss.risk_scenarios.push(rs);
                    }
                } else {
                    st.current_rs = Some(rs);
                }
            }
            "OperationalScenario" => {
                let os = OperationalScenario {
                    meta,
                    likelihood_display: attrs
                        .get("likelihoodDisplay")
                        .map(|s| str_to_likelihood_display(s))
                        .unwrap_or_default(),
                    proposed_likelihood_id: attrs
                        .get("proposedLikelihoodLevel")
                        .or_else(|| attrs.get("proposedLikelihood"))
                        .cloned(),
                    retained_likelihood_id: attrs
                        .get("retainedLikelihoodLevel")
                        .or_else(|| attrs.get("retainedLikelihood"))
                        .cloned(),
                    likelihood_justification: clean_html(attrs.get("likelihoodJustification").map(|s| s.as_str()).unwrap_or("")),
                    proposed_residual_likelihood_id: attrs.get("proposedResidualLikelihood").cloned(),
                    retained_residual_likelihood_id: attrs.get("retainedResidualLikelihood").cloned(),
                    ..Default::default()
                };
                if is_empty {
                    if let Some(ref mut rs) = st.current_rs {
                        rs.operational_scenario = os;
                    }
                } else {
                    st.current_os = Some(os);
                }
            }
            "CyberKillChainPhase" => proj.cyber_kill_chain_phases.push(CyberKillChainPhase {
                meta,
                elementary_action_type_ids: split_refs(attrs.get("elementaryActionTypesList")),
            }),
            "ElementaryAction" => proj.elementary_actions.push(ElementaryAction {
                meta,
                elementary_action_type_ids: split_refs(attrs.get("elementaryActionTypesList")),
                supporting_asset_ids: split_refs(attrs.get("supportingAssetsList")),
                vulnerability_ids: split_refs(attrs.get("vulnerabilitiesList")),
                likelihood_id: attrs
                    .get("likelihoodLevel")
                    .or_else(|| attrs.get("likelihood"))
                    .cloned(),
                success_probability_id: attrs
                    .get("successProbabilityLevel")
                    .or_else(|| attrs.get("successProbability"))
                    .cloned(),
                technical_difficulty_id: attrs
                    .get("technicalDifficultyLevel")
                    .or_else(|| attrs.get("technicalDifficulty"))
                    .cloned(),
                detectable: attrs.get("detectable").map(|v| v == "true").unwrap_or(false),
            }),
            "Vulnerability" => proj.vulnerabilities.push(Vulnerability {
                meta,
                references: attrs.get("references").cloned().unwrap_or_default(),
                date: attrs.get("date").cloned().unwrap_or_default(),
                cvss: attrs.get("cvss").and_then(|v| v.parse().ok()),
                supporting_asset_ids: split_refs(attrs.get("supportingAssetsList")),
                elementary_action_ids: split_refs(attrs.get("elementaryActionsList")),
                status: attrs.get("status").cloned().unwrap_or_default(),
                ..Default::default()
            }),
            "RTPItem" => {
                let rtp = RTPItem {
                    meta,
                    security_measure_id: attrs.get("securityMeasure").cloned(),
                    associated_element_ids: split_refs(attrs.get("associatedElementsList")),
                    risk_scenario_ids: split_refs(attrs.get("riskScenariosList")),
                    depositary_ids: split_refs(attrs.get("depositariesList")),
                    implementation_difficulty: attrs.get("implementationDifficulty").cloned().unwrap_or_default(),
                    cost_complexity_id: attrs.get("costComplexity").cloned(),
                    due_date_id: attrs.get("dueDate").cloned(),
                    corrected_due_date_id: attrs.get("correctedDueDate").cloned(),
                    comment: clean_html(attrs.get("comment").map(|s| s.as_str()).unwrap_or("")),
                    checks: Vec::new(),
                };
                if is_empty {
                    proj.rtp_items.push(rtp);
                } else {
                    st.current_rtp = Some(rtp);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_real_armlibraries() {
        let p = Path::new("/Users/houlock/Documents/PROJETS/APP/AGILE-RISK-MANAGER/AgileRiskManager_Student_2026/plugins/com.all4tec.arm.core.metamodel.common_3.4.0.202610080813/resources/Additional_fr.armlibraries");
        if p.exists() {
            let lib = parse_armlibraries(p).expect("should parse Additional_fr.armlibraries");
            assert!(!lib.bases.is_empty());
            assert!(lib.bases.iter().any(|b| !b.items.is_empty()));
        }
    }

    #[test]
    fn test_parse_dino_secure_arm() {
        let p = Path::new("/Users/houlock/.gemini/antigravity/brain/a96f2667-9ff6-44a6-90e1-779d0a5fa587/.user_uploaded/media_1796216278779_18b7a2fd.arm");
        if p.exists() {
            let proj = load_project_xmi(p).expect("should parse Dino-Secure.arm");
            assert_eq!(proj.name, "Dino-Secure");
            assert_eq!(proj.missions.len(), 1);
            assert_eq!(proj.business_assets.len(), 5);
            assert_eq!(proj.supporting_assets.len(), 15);
            assert_eq!(proj.depositaries.len(), 9);
            assert_eq!(proj.participants.len(), 2);
            assert!(!proj.vulnerabilities.is_empty());
        }
    }

    #[test]
    fn test_xmi_roundtrip_full() {
        let mut proj = defaults::new_project("Roundtrip Study", ProjectProfile::EbiosRmFr);
        proj.dates_workshops.push(DateWorkshop {
            uuid: "dw-1".into(),
            workshop_id: 1,
            name: "Atelier 1".into(),
            date: "2026-01-15".into(),
        });
        proj.versions.push(Version {
            uuid: "ver-1".into(),
            name: "v1.0".into(),
            description: "Initial".into(),
            creation_date: "2026-01-20".into(),
            version_type: VersionType::StrategicCycle,
        });

        let mut ba = BusinessAsset {
            meta: NamedItem::new("Donnees Clients").with_short("BA1"),
            nature_id: Some("nat-1".into()),
            supporting_asset_ids: vec!["sa-1".into()],
            depositary_ids: vec!["dep-1".into()],
            security_criterion_ids: vec!["sc-1".into()],
        };
        ba.meta.uuid = "ba-1".into();
        proj.business_assets.push(ba);

        let mut fe = FearedEvent {
            meta: NamedItem::new("Fuite donnees").with_short("FE1"),
            target_ids: vec!["ba-1".into()],
            impact_ids: vec!["imp-1".into()],
            security_criterion_id: Some("sc-1".into()),
            security_need_id: Some("sn-1".into()),
            proposed_severity_id: Some("sev-3".into()),
            retained_severity_id: Some("sev-4".into()),
        };
        fe.meta.uuid = "fe-1".into();
        proj.feared_events.push(fe);

        let mut roto = RiskOriginWithTargetObjective {
            meta: NamedItem::new("Cybercriminel -> Vol").with_short("ROTO1"),
            risk_origin_id: Some("ro-1".into()),
            target_objective_id: Some("to-1".into()),
            proposed_relevance_id: Some("rel-3".into()),
            retained_relevance_id: Some("rel-4".into()),
            feared_event_ids: vec!["fe-1".into()],
            ..Default::default()
        };
        roto.meta.uuid = "roto-1".into();
        proj.roto_pairs.push(roto);

        let mut rs = RiskScenario {
            meta: NamedItem::new("RS1"),
            proposed_severity_id: Some("sev-3".into()),
            retained_severity_id: Some("sev-4".into()),
            retained_risk_level_id: Some("rl-3".into()),
            comment: "Critique".into(),
            ..Default::default()
        };
        rs.meta.uuid = "rs-1".into();
        rs.operational_scenario = OperationalScenario {
            meta: NamedItem::new("OS1"),
            proposed_likelihood_id: Some("lik-2".into()),
            retained_likelihood_id: Some("lik-3".into()),
            ..Default::default()
        };
        let mut ss = StrategicScenario {
            meta: NamedItem::new("SS1"),
            roto_id: Some("roto-1".into()),
            risk_scenarios: vec![rs],
            ..Default::default()
        };
        ss.meta.uuid = "ss-1".into();
        ss.meta.properties.insert("containers_json".into(), "[{\"name\":\"SI\"}]".into());
        proj.strategic_scenarios.push(ss);

        let mut rtp = RTPItem {
            meta: NamedItem::new("Chiffrement BDD"),
            security_measure_id: Some("sm-1".into()),
            risk_scenario_ids: vec!["rs-1".into()],
            implementation_difficulty: "Medium".into(),
            comment: "Prioritaire".into(),
            checks: vec![RTPItemCheck {
                uuid: "chk-1".into(),
                check_date_id: "cd-1".into(),
                status_id: Some("st-1".into()),
                comment: "OK".into(),
            }],
            ..Default::default()
        };
        rtp.meta.uuid = "rtp-1".into();
        proj.rtp_items.push(rtp);

        let tmp = std::env::temp_dir().join("arm_xmi_roundtrip_test.arm");
        save_project_xmi(&proj, &tmp).expect("save_project_xmi failed");
        let loaded = load_project_xmi(&tmp).expect("load_project_xmi failed");
        let _ = std::fs::remove_file(&tmp);

        assert_eq!(loaded.name, "Roundtrip Study");
        assert_eq!(loaded.dates_workshops.len(), 1);
        assert_eq!(loaded.versions.len(), 1);
        assert_eq!(loaded.versions[0].version_type, VersionType::StrategicCycle);
        assert_eq!(loaded.business_assets.len(), 1);
        assert_eq!(loaded.business_assets[0].nature_id.as_deref(), Some("nat-1"));
        assert_eq!(loaded.business_assets[0].supporting_asset_ids, vec!["sa-1"]);
        assert_eq!(loaded.feared_events.len(), 1);
        assert_eq!(loaded.feared_events[0].retained_severity_id.as_deref(), Some("sev-4"));
        assert_eq!(loaded.roto_pairs.len(), 1);
        assert_eq!(loaded.roto_pairs[0].retained_relevance_id.as_deref(), Some("rel-4"));
        assert_eq!(loaded.strategic_scenarios.len(), 1);
        assert_eq!(
            loaded.strategic_scenarios[0].meta.properties.get("containers_json").map(|s| s.as_str()),
            Some("[{\"name\":\"SI\"}]")
        );
        assert_eq!(loaded.strategic_scenarios[0].risk_scenarios.len(), 1);
        assert_eq!(
            loaded.strategic_scenarios[0].risk_scenarios[0]
                .operational_scenario
                .retained_likelihood_id
                .as_deref(),
            Some("lik-3")
        );
        assert_eq!(loaded.rtp_items.len(), 1);
        assert_eq!(loaded.rtp_items[0].checks.len(), 1);
        assert!(!loaded.scales.is_empty());
    }

    #[test]
    fn test_clean_html_and_security_measure_theme() {
        let cleaned = clean_html("<p>ma&amp;icirc;tris&amp;eacute; &amp;Eacute;changes &#39;ok&#39;</p>");
        assert_eq!(cleaned, "maîtrisé Échanges 'ok'");

        let xmi = r##"<?xml version="1.0" encoding="UTF-8"?>
<arm:Project xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:arm="http://www.all4tec.net/arm/3.4.0" UUID="p1" name="ThemeTest">
  <knowledgeBasesList xsi:type="arm:SecurityMeasuresBase" UUID="kb1" name="Guide d'hygiène informatique ANSSI">
    <contentList xsi:type="arm:SecurityMeasure" UUID="sm1" name="MS01" justification="&lt;p&gt;ma&amp;icirc;tris&amp;eacute;&lt;/p&gt;" retained="true"/>
  </knowledgeBasesList>
</arm:Project>"##;
        let tmp = std::env::temp_dir().join("arm_theme_test.arm");
        fs::write(&tmp, xmi).unwrap();
        let proj = load_project_xmi(&tmp).unwrap();
        assert_eq!(proj.security_measures.len(), 1);
        assert_eq!(proj.security_measures[0].theme, "Guide d'hygiène informatique ANSSI");
        assert_eq!(proj.security_measures[0].justification, "maîtrisé");
        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn test_phase1_lossless_matrices_scales_and_quotations() {
        let mut p = defaults::new_project("Phase1 Roundtrip", ProjectProfile::EbiosRmFr);
        p.stakeholders.push(Stakeholder {
            meta: NamedItem::new("Fournisseur\nCloud"),
            initial_danger: DangerQuotation {
                dependency_level_id: Some("d3".into()),
                penetration_level_id: Some("p2".into()),
                cyber_maturity_level_id: Some("m2".into()),
                trust_level_id: Some("t3".into()),
                threshold_level: Some(1.5),
                ..Default::default()
            },
            critical: true,
            ..Default::default()
        });
        let mut rs = RiskScenario {
            meta: NamedItem::new("RS01"),
            ..Default::default()
        };
        rs.residual_evaluations.insert(
            "due-6m".into(),
            ResidualRiskEvaluation {
                uuid: "eval-1".into(),
                due_date_id: Some("due-6m".into()),
                residual_severity_id: Some("sev-2".into()),
                residual_likelihood_id: Some("lik-1".into()),
                residual_risk_level_id: Some("rl-1".into()),
                description: "Après MFA".into(),
                ..Default::default()
            },
        );
        p.strategic_scenarios.push(StrategicScenario {
            meta: NamedItem::new("SS01"),
            risk_scenarios: vec![rs],
            ..Default::default()
        });
        let tmp = std::env::temp_dir().join("arm_phase1_roundtrip.arm");
        save_project_xmi(&p, &tmp).unwrap();
        let loaded = load_project_xmi(&tmp).unwrap();
        let _ = fs::remove_file(&tmp);

        assert!(!loaded.risk_level_matrix.is_empty());
        assert!(!loaded.relevance_matrix.is_empty());
        assert_eq!(loaded.stakeholders.len(), 1);
        assert_eq!(loaded.stakeholders[0].meta.name, "Fournisseur Cloud");
        assert_eq!(loaded.stakeholders[0].initial_danger.dependency_level_id.as_deref(), Some("d3"));
        assert_eq!(loaded.stakeholders[0].initial_danger.threshold_level, Some(1.5));
        let lrs = &loaded.strategic_scenarios[0].risk_scenarios[0];
        assert!(lrs.residual_evaluations.contains_key("due-6m"));
        assert_eq!(lrs.residual_evaluations["due-6m"].description, "Après MFA");

        let dino = Path::new("/Users/houlock/.gemini/antigravity/brain/a96f2667-9ff6-44a6-90e1-779d0a5fa587/.user_uploaded/media_1796241475134_10d436f3.arm");
        if dino.exists() {
            let dp = load_project_xmi(dino).unwrap();
            assert!(dp.all_scales_of_kind(ScaleKind::SecurityNeed).len() >= 4);
            assert!(!dp.security_measures_bases.is_empty());
            assert_eq!(dp.security_measures_bases[0].meta.name, "Guide d'hygiène informatique ANSSI");
            assert!(dp.depositaries.iter().any(|d| d.meta.name == "Jean-Luc Labonnaffaire"));
        }
    }
}
