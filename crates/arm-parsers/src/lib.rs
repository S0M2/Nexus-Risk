use arm_model::*;
use quick_xml::events::{BytesEnd, BytesStart, Event};
use quick_xml::{Reader, Writer};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParserError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("XML error: {0}")]
    Xml(#[from] quick_xml::Error),
    #[error("Invalid format: {0}")]
    Format(String),
}

#[derive(Debug, Clone, Default)]
pub struct ImportStats {
    pub risk_origins: usize,
    pub elementary_actions: usize,
    pub vulnerabilities: usize,
    pub security_measures: usize,
    pub business_assets: usize,
    pub supporting_assets: usize,
    pub feared_events: usize,
    pub relationships: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StixEntityKind {
    RiskOrigin,
    ElementaryAction,
    Vulnerability,
    SecurityMeasure,
    SupportingAsset,
}

fn append_prop_list(props: &mut HashMap<String, String>, key: &str, value: &str) {
    let entry = props.entry(key.to_string()).or_default();
    if entry.is_empty() {
        entry.push_str(value);
    } else if !entry.split(',').any(|v| v == value) {
        entry.push(',');
        entry.push_str(value);
    }
}

/// Import a STIX 2.x Bundle JSON file into the project.
/// Maps:
/// - `threat-actor` / `intrusion-set` -> `RiskOrigin`
/// - `attack-pattern` -> `ElementaryAction`
/// - `vulnerability` -> `Vulnerability`
/// - `course-of-action` -> `SecurityMeasure`
/// - `infrastructure` -> `SupportingAsset`
/// - `relationship` -> links `threat-actor` -> `attack-pattern` / `vulnerability` (and action <-> vulnerability)
pub fn import_stix_json(project: &mut Project, path: &Path) -> Result<ImportStats, ParserError> {
    let raw = fs::read_to_string(path)?;
    let val: Value = serde_json::from_str(&raw)?;
    let objects = val
        .get("objects")
        .and_then(|v| v.as_array())
        .ok_or_else(|| ParserError::Format("Missing STIX 'objects' array".into()))?;

    let mut stats = ImportStats::default();
    let mut stix_index: HashMap<String, (StixEntityKind, String)> = HashMap::new();

    // Seed index with existing project items that have original_uuid
    for ro in &project.risk_origins {
        if let Some(ref sid) = ro.meta.original_uuid {
            stix_index.insert(sid.clone(), (StixEntityKind::RiskOrigin, ro.meta.uuid.clone()));
        }
    }
    for ea in &project.elementary_actions {
        if let Some(ref sid) = ea.meta.original_uuid {
            stix_index.insert(sid.clone(), (StixEntityKind::ElementaryAction, ea.meta.uuid.clone()));
        }
    }
    for v in &project.vulnerabilities {
        if let Some(ref sid) = v.meta.original_uuid {
            stix_index.insert(sid.clone(), (StixEntityKind::Vulnerability, v.meta.uuid.clone()));
        }
    }

    // Pass 1: import SDOs
    for obj in objects {
        let otype = obj.get("type").and_then(|v| v.as_str()).unwrap_or("");
        if otype == "relationship" {
            continue;
        }
        let name = obj.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
        if name.is_empty() {
            continue;
        }
        let desc = obj.get("description").and_then(|v| v.as_str()).unwrap_or("");
        let stix_id = obj.get("id").and_then(|v| v.as_str()).map(|s| s.to_string());
        let mut meta = NamedItem::new(name).with_desc(desc);
        meta.original_uuid = stix_id.clone();

        match otype {
            "threat-actor" | "intrusion-set" => {
                let arm_uuid = if let Some(existing) = project.risk_origins.iter().find(|x| x.meta.name == meta.name) {
                    existing.meta.uuid.clone()
                } else {
                    let u = meta.uuid.clone();
                    project.risk_origins.push(RiskOrigin { meta, risk_origin_type_id: None });
                    stats.risk_origins += 1;
                    u
                };
                if let Some(sid) = stix_id {
                    stix_index.insert(sid, (StixEntityKind::RiskOrigin, arm_uuid));
                }
            }
            "attack-pattern" => {
                let arm_uuid = if let Some(existing) = project.elementary_actions.iter().find(|x| x.meta.name == meta.name) {
                    existing.meta.uuid.clone()
                } else {
                    let u = meta.uuid.clone();
                    project.elementary_actions.push(ElementaryAction { meta, ..Default::default() });
                    stats.elementary_actions += 1;
                    u
                };
                if let Some(sid) = stix_id {
                    stix_index.insert(sid, (StixEntityKind::ElementaryAction, arm_uuid));
                }
            }
            "vulnerability" => {
                let arm_uuid = if let Some(existing) = project.vulnerabilities.iter().find(|x| x.meta.name == meta.name) {
                    existing.meta.uuid.clone()
                } else {
                    let u = meta.uuid.clone();
                    project.vulnerabilities.push(Vulnerability { meta, ..Default::default() });
                    stats.vulnerabilities += 1;
                    u
                };
                if let Some(sid) = stix_id {
                    stix_index.insert(sid, (StixEntityKind::Vulnerability, arm_uuid));
                }
            }
            "course-of-action" => {
                let arm_uuid = if let Some(existing) = project.security_measures.iter().find(|x| x.meta.name == meta.name) {
                    existing.meta.uuid.clone()
                } else {
                    let u = meta.uuid.clone();
                    project.security_measures.push(SecurityMeasure { meta, ..Default::default() });
                    stats.security_measures += 1;
                    u
                };
                if let Some(sid) = stix_id {
                    stix_index.insert(sid, (StixEntityKind::SecurityMeasure, arm_uuid));
                }
            }
            "infrastructure" => {
                let arm_uuid = if let Some(existing) = project.supporting_assets.iter().find(|x| x.meta.name == meta.name) {
                    existing.meta.uuid.clone()
                } else {
                    let u = meta.uuid.clone();
                    project.supporting_assets.push(SupportingAsset { meta, ..Default::default() });
                    stats.supporting_assets += 1;
                    u
                };
                if let Some(sid) = stix_id {
                    stix_index.insert(sid, (StixEntityKind::SupportingAsset, arm_uuid));
                }
            }
            _ => {}
        }
    }

    // Pass 2: resolve STIX relationships
    for obj in objects {
        if obj.get("type").and_then(|v| v.as_str()) != Some("relationship") {
            continue;
        }
        let source_ref = match obj.get("source_ref").and_then(|v| v.as_str()) {
            Some(s) => s,
            None => continue,
        };
        let target_ref = match obj.get("target_ref").and_then(|v| v.as_str()) {
            Some(t) => t,
            None => continue,
        };
        let Some(&(src_kind, ref src_uuid)) = stix_index.get(source_ref) else {
            continue;
        };
        let Some(&(tgt_kind, ref tgt_uuid)) = stix_index.get(target_ref) else {
            continue;
        };

        match (src_kind, tgt_kind) {
            (StixEntityKind::RiskOrigin, StixEntityKind::ElementaryAction) => {
                if let Some(ro) = project.risk_origins.iter_mut().find(|r| r.meta.uuid == *src_uuid) {
                    append_prop_list(&mut ro.meta.properties, "linked_elementary_actions", tgt_uuid);
                }
                if let Some(ea) = project.elementary_actions.iter_mut().find(|e| e.meta.uuid == *tgt_uuid) {
                    append_prop_list(&mut ea.meta.properties, "linked_risk_origins", src_uuid);
                }
                stats.relationships += 1;
            }
            (StixEntityKind::RiskOrigin, StixEntityKind::Vulnerability) => {
                if let Some(ro) = project.risk_origins.iter_mut().find(|r| r.meta.uuid == *src_uuid) {
                    append_prop_list(&mut ro.meta.properties, "linked_vulnerabilities", tgt_uuid);
                }
                if let Some(v) = project.vulnerabilities.iter_mut().find(|v| v.meta.uuid == *tgt_uuid) {
                    append_prop_list(&mut v.meta.properties, "linked_risk_origins", src_uuid);
                }
                stats.relationships += 1;
            }
            (StixEntityKind::ElementaryAction, StixEntityKind::Vulnerability) => {
                if let Some(ea) = project.elementary_actions.iter_mut().find(|e| e.meta.uuid == *src_uuid) {
                    if !ea.vulnerability_ids.contains(tgt_uuid) {
                        ea.vulnerability_ids.push(tgt_uuid.clone());
                    }
                }
                if let Some(v) = project.vulnerabilities.iter_mut().find(|v| v.meta.uuid == *tgt_uuid) {
                    if !v.elementary_action_ids.contains(src_uuid) {
                        v.elementary_action_ids.push(src_uuid.clone());
                    }
                }
                stats.relationships += 1;
            }
            (StixEntityKind::SupportingAsset, StixEntityKind::Vulnerability) => {
                if let Some(sa) = project.supporting_assets.iter_mut().find(|s| s.meta.uuid == *src_uuid) {
                    if !sa.vulnerability_ids.contains(tgt_uuid) {
                        sa.vulnerability_ids.push(tgt_uuid.clone());
                    }
                }
                stats.relationships += 1;
            }
            (StixEntityKind::SupportingAsset, StixEntityKind::ElementaryAction) => {
                if let Some(sa) = project.supporting_assets.iter_mut().find(|s| s.meta.uuid == *src_uuid) {
                    if !sa.elementary_action_ids.contains(tgt_uuid) {
                        sa.elementary_action_ids.push(tgt_uuid.clone());
                    }
                }
                stats.relationships += 1;
            }
            _ => {}
        }
    }

    Ok(stats)
}

/// Import an Attack Flow JSON (MITRE Attack Flow v2) as an OperationalScenario or catalog actions.
pub fn import_attack_flow_json(project: &mut Project, path: &Path) -> Result<ImportStats, ParserError> {
    let raw = fs::read_to_string(path)?;
    let val: Value = serde_json::from_str(&raw)?;
    let mut stats = ImportStats::default();

    if let Some(objects) = val.get("objects").and_then(|v| v.as_array()) {
        for obj in objects {
            let otype = obj.get("type").and_then(|v| v.as_str()).unwrap_or("");
            let name = obj.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
            if name.is_empty() {
                continue;
            }
            let desc = obj.get("description").and_then(|v| v.as_str()).unwrap_or("");
            let meta = NamedItem::new(name).with_desc(desc);
            if otype == "attack-action" || otype == "attack-pattern" {
                if !project.elementary_actions.iter().any(|x| x.meta.name == meta.name) {
                    project.elementary_actions.push(ElementaryAction { meta, ..Default::default() });
                    stats.elementary_actions += 1;
                }
            } else if otype == "attack-asset" {
                if !project.supporting_assets.iter().any(|x| x.meta.name == meta.name) {
                    project.supporting_assets.push(SupportingAsset { meta, ..Default::default() });
                    stats.supporting_assets += 1;
                }
            }
        }
    }
    Ok(stats)
}

/// Import simple CSV rows (Type;Name;ShortName;Description) into the project.
pub fn import_csv(project: &mut Project, path: &Path) -> Result<ImportStats, ParserError> {
    let raw = fs::read_to_string(path)?;
    let mut stats = ImportStats::default();
    for (idx, line) in raw.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || (idx == 0 && line.to_lowercase().starts_with("type")) {
            continue;
        }
        let sep = if line.contains(';') { ';' } else { ',' };
        let cols: Vec<&str> = line.split(sep).map(|c| c.trim().trim_matches('"')).collect();
        if cols.len() < 2 {
            continue;
        }
        let kind = cols[0].to_lowercase();
        let name = cols[1];
        let short = cols.get(2).copied().unwrap_or("");
        let desc = cols.get(3).copied().unwrap_or("");
        if name.is_empty() {
            continue;
        }
        let meta = NamedItem::new(name).with_short(short).with_desc(desc);
        match kind.as_str() {
            "business_asset" | "valeur_metier" => {
                project.business_assets.push(BusinessAsset { meta, ..Default::default() });
                stats.business_assets += 1;
            }
            "supporting_asset" | "bien_support" => {
                project.supporting_assets.push(SupportingAsset { meta, ..Default::default() });
                stats.supporting_assets += 1;
            }
            "feared_event" | "evenement_redoute" => {
                project.feared_events.push(FearedEvent { meta, ..Default::default() });
                stats.feared_events += 1;
            }
            "risk_origin" | "source_risque" => {
                project.risk_origins.push(RiskOrigin { meta, risk_origin_type_id: None });
                stats.risk_origins += 1;
            }
            "security_measure" | "mesure_securite" => {
                project.security_measures.push(SecurityMeasure { meta, ..Default::default() });
                stats.security_measures += 1;
            }
            "vulnerability" | "vulnerabilite" => {
                project.vulnerabilities.push(Vulnerability { meta, ..Default::default() });
                stats.vulnerabilities += 1;
            }
            _ => {}
        }
    }
    Ok(stats)
}

/// Export the project's Risk Register & Assets to CSV (Excel-compatible UTF-8 with BOM).
pub fn export_risk_register_csv(project: &Project, path: &Path) -> Result<(), ParserError> {
    let mut csv = String::from("\u{FEFF}StrategicScenario;RiskScenario;Severity;Likelihood;RiskLevel;Treatment;Comment\n");
    for ss in &project.strategic_scenarios {
        for rs in &ss.risk_scenarios {
            let sev = rs
                .retained_severity_id
                .as_deref()
                .or(rs.proposed_severity_id.as_deref())
                .and_then(|id| project.find_scale_item(ScaleKind::Severity, id))
                .map(|i| i.meta.name.as_str())
                .unwrap_or("");
            let lik = rs
                .operational_scenario
                .retained_likelihood_id
                .as_deref()
                .or(rs.operational_scenario.proposed_likelihood_id.as_deref())
                .and_then(|id| project.find_scale_item(ScaleKind::Likelihood, id))
                .map(|i| i.meta.name.as_str())
                .unwrap_or("");
            let rl = rs
                .retained_risk_level_id
                .as_deref()
                .and_then(|id| project.find_scale_item(ScaleKind::RiskLevel, id))
                .map(|i| i.meta.name.as_str())
                .unwrap_or("");
            let tr = rs
                .treatment_choice_id
                .as_deref()
                .and_then(|id| project.find_scale_item(ScaleKind::TreatmentChoice, id))
                .map(|i| i.meta.name.as_str())
                .unwrap_or("");
            csv.push_str(&format!(
                "\"{}\";\"{}\";\"{}\";\"{}\";\"{}\";\"{}\";\"{}\"\n",
                ss.meta.name.replace('"', "'"),
                rs.meta.name.replace('"', "'"),
                sev,
                lik,
                rl,
                tr,
                rs.comment.replace('"', "'")
            ));
        }
    }
    fs::write(path, csv)?;
    Ok(())
}

fn xml_attr_map(e: &BytesStart) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for a in e.attributes().flatten() {
        let k = String::from_utf8_lossy(a.key.as_ref()).to_string();
        let v = a.unescape_value().map(|c| c.to_string()).unwrap_or_default();
        m.insert(k, v);
    }
    m
}

fn write_xml_named_section<W: std::io::Write, T>(
    w: &mut Writer<W>,
    section_tag: &str,
    item_tag: &str,
    items: &[T],
    meta_fn: fn(&T) -> &NamedItem,
) -> Result<(), ParserError> {
    w.write_event(Event::Start(BytesStart::new(section_tag)))?;
    for item in items {
        let meta = meta_fn(item);
        let mut el = BytesStart::new(item_tag);
        el.push_attribute(("uuid", meta.uuid.as_str()));
        el.push_attribute(("name", meta.name.as_str()));
        if !meta.short_name.is_empty() {
            el.push_attribute(("shortName", meta.short_name.as_str()));
        }
        if !meta.description.is_empty() {
            el.push_attribute(("description", meta.description.as_str()));
        }
        el.push_attribute(("retained", if meta.retained { "true" } else { "false" }));
        w.write_event(Event::Empty(el))?;
    }
    w.write_event(Event::End(BytesEnd::new(section_tag)))?;
    Ok(())
}

/// Export project entities to a generic ARM XML document using `quick-xml`.
pub fn export_xml(project: &Project, path: &Path) -> Result<(), ParserError> {
    let mut writer = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);
    let mut root = BytesStart::new("ArmProject");
    root.push_attribute(("uuid", project.uuid.as_str()));
    root.push_attribute(("name", project.name.as_str()));
    root.push_attribute(("shortName", project.short_name.as_str()));
    root.push_attribute(("description", project.description.as_str()));
    root.push_attribute(("date", project.date.as_str()));
    writer.write_event(Event::Start(root))?;

    write_xml_named_section(&mut writer, "BusinessAssets", "BusinessAsset", &project.business_assets, |x| &x.meta)?;
    write_xml_named_section(&mut writer, "SupportingAssets", "SupportingAsset", &project.supporting_assets, |x| &x.meta)?;
    write_xml_named_section(&mut writer, "FearedEvents", "FearedEvent", &project.feared_events, |x| &x.meta)?;
    write_xml_named_section(&mut writer, "SecurityMeasures", "SecurityMeasure", &project.security_measures, |x| &x.meta)?;
    write_xml_named_section(&mut writer, "RiskOrigins", "RiskOrigin", &project.risk_origins, |x| &x.meta)?;
    write_xml_named_section(&mut writer, "ElementaryActions", "ElementaryAction", &project.elementary_actions, |x| &x.meta)?;
    write_xml_named_section(&mut writer, "Vulnerabilities", "Vulnerability", &project.vulnerabilities, |x| &x.meta)?;

    writer.write_event(Event::End(BytesEnd::new("ArmProject")))?;
    let bytes = writer.into_inner().into_inner();
    fs::write(path, bytes)?;
    Ok(())
}

/// Import entities from a generic ARM XML document using `quick-xml`.
pub fn import_xml(project: &mut Project, path: &Path) -> Result<ImportStats, ParserError> {
    let raw = fs::read_to_string(path)?;
    let mut reader = Reader::from_str(&raw);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut stats = ImportStats::default();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let attrs = xml_attr_map(e);

                if tag == "ArmProject" {
                    if let Some(n) = attrs.get("name") {
                        if !n.is_empty() && project.name.is_empty() {
                            project.name = n.clone();
                        }
                    }
                    continue;
                }

                let name = attrs.get("name").map(|s| s.trim()).unwrap_or("");
                if name.is_empty() {
                    continue;
                }
                let mut meta = NamedItem::new(name)
                    .with_short(attrs.get("shortName").cloned().unwrap_or_default())
                    .with_desc(attrs.get("description").cloned().unwrap_or_default())
                    .with_retained(attrs.get("retained").map(|v| v != "false").unwrap_or(true));
                if let Some(u) = attrs.get("uuid") {
                    if !u.is_empty() {
                        meta.uuid = u.clone();
                    }
                }

                match tag.as_str() {
                    "BusinessAsset" => {
                        if !project.business_assets.iter().any(|x| x.meta.name == meta.name) {
                            project.business_assets.push(BusinessAsset { meta, ..Default::default() });
                            stats.business_assets += 1;
                        }
                    }
                    "SupportingAsset" => {
                        if !project.supporting_assets.iter().any(|x| x.meta.name == meta.name) {
                            project.supporting_assets.push(SupportingAsset { meta, ..Default::default() });
                            stats.supporting_assets += 1;
                        }
                    }
                    "FearedEvent" => {
                        if !project.feared_events.iter().any(|x| x.meta.name == meta.name) {
                            project.feared_events.push(FearedEvent { meta, ..Default::default() });
                            stats.feared_events += 1;
                        }
                    }
                    "SecurityMeasure" => {
                        if !project.security_measures.iter().any(|x| x.meta.name == meta.name) {
                            project.security_measures.push(SecurityMeasure { meta, ..Default::default() });
                            stats.security_measures += 1;
                        }
                    }
                    "RiskOrigin" => {
                        if !project.risk_origins.iter().any(|x| x.meta.name == meta.name) {
                            project.risk_origins.push(RiskOrigin { meta, risk_origin_type_id: None });
                            stats.risk_origins += 1;
                        }
                    }
                    "ElementaryAction" => {
                        if !project.elementary_actions.iter().any(|x| x.meta.name == meta.name) {
                            project.elementary_actions.push(ElementaryAction { meta, ..Default::default() });
                            stats.elementary_actions += 1;
                        }
                    }
                    "Vulnerability" => {
                        if !project.vulnerabilities.iter().any(|x| x.meta.name == meta.name) {
                            project.vulnerabilities.push(Vulnerability { meta, ..Default::default() });
                            stats.vulnerabilities += 1;
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(ParserError::Xml(e)),
            _ => {}
        }
        buf.clear();
    }

    Ok(stats)
}

/// Export `project.rtp_items` as Jira issue JSON payloads (`{ "issues": [...] }`).
pub fn export_jira_json(project: &Project, path: &Path) -> Result<(), ParserError> {
    let project_key = if project.short_name.is_empty() {
        "ARM".to_string()
    } else {
        project
            .short_name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_uppercase()
    };
    let project_key = if project_key.is_empty() { "ARM".to_string() } else { project_key };

    let issues: Vec<Value> = project
        .rtp_items
        .iter()
        .map(|item| {
            let measure_name = item
                .security_measure_id
                .as_deref()
                .and_then(|id| project.security_measures.iter().find(|m| m.meta.uuid == id))
                .map(|m| m.meta.name.as_str())
                .unwrap_or("");
            let cost = item
                .cost_complexity_id
                .as_deref()
                .and_then(|id| project.find_scale_item(ScaleKind::CostComplexity, id))
                .map(|i| i.meta.name.as_str())
                .unwrap_or("");
            let due = item
                .corrected_due_date_id
                .as_deref()
                .or(item.due_date_id.as_deref())
                .and_then(|id| project.find_scale_item(ScaleKind::DueDate, id))
                .map(|i| i.meta.name.as_str())
                .unwrap_or("");

            let mut desc_parts = Vec::new();
            if !item.meta.description.is_empty() {
                desc_parts.push(item.meta.description.clone());
            }
            if !measure_name.is_empty() {
                desc_parts.push(format!("Security Measure: {measure_name}"));
            }
            if !item.implementation_difficulty.is_empty() {
                desc_parts.push(format!("Difficulty: {}", item.implementation_difficulty));
            }
            if !cost.is_empty() {
                desc_parts.push(format!("Cost/Complexity: {cost}"));
            }
            if !due.is_empty() {
                desc_parts.push(format!("Due Date: {due}"));
            }
            if !item.comment.is_empty() {
                desc_parts.push(format!("Comment: {}", item.comment));
            }

            let priority = match item.implementation_difficulty.to_lowercase().as_str() {
                "high" | "elevee" | "élevée" | "critical" => "High",
                "low" | "faible" => "Low",
                _ => "Medium",
            };

            json!({
                "fields": {
                    "project": { "key": project_key },
                    "summary": item.meta.name,
                    "description": desc_parts.join("\n"),
                    "issuetype": { "name": "Task" },
                    "priority": { "name": priority },
                    "labels": ["ARM", "RTP", item.meta.uuid]
                }
            })
        })
        .collect();

    let payload = json!({ "issues": issues });
    fs::write(path, serde_json::to_string_pretty(&payload)?)?;
    Ok(())
}

fn json_str(obj: &Value, keys: &[&str]) -> String {
    for k in keys {
        if let Some(s) = obj.get(*k).and_then(|v| v.as_str()) {
            let t = s.trim();
            if !t.is_empty() {
                return t.to_string();
            }
        }
    }
    String::new()
}

fn import_named_array<'a>(val: &'a Value, keys: &[&str]) -> Vec<&'a Value> {
    for k in keys {
        if let Some(arr) = val.get(*k).and_then(|v| v.as_array()) {
            return arr.iter().collect();
        }
    }
    Vec::new()
}

/// Import security measures, assets, and risks from a Tenacy JSON export.
pub fn import_tenacy_json(project: &mut Project, path: &Path) -> Result<ImportStats, ParserError> {
    let raw = fs::read_to_string(path)?;
    let val: Value = serde_json::from_str(&raw)?;
    let mut stats = ImportStats::default();

    for m in import_named_array(&val, &["measures", "security_measures", "controls"]) {
        let name = json_str(m, &["name", "title", "label"]);
        if name.is_empty() || project.security_measures.iter().any(|x| x.meta.name == name) {
            continue;
        }
        let desc = json_str(m, &["description", "details"]);
        let theme = json_str(m, &["theme", "category", "domain"]);
        let level = json_str(m, &["level", "maturity", "priority"]);
        let mut meta = NamedItem::new(name).with_desc(desc);
        let ext_id = json_str(m, &["id", "uuid"]);
        if !ext_id.is_empty() {
            meta.original_uuid = Some(ext_id);
        }
        project.security_measures.push(SecurityMeasure {
            meta,
            theme,
            level,
            ..Default::default()
        });
        stats.security_measures += 1;
    }

    for a in import_named_array(&val, &["business_assets", "businessAssets"]) {
        let name = json_str(a, &["name", "title", "label"]);
        if name.is_empty() || project.business_assets.iter().any(|x| x.meta.name == name) {
            continue;
        }
        let desc = json_str(a, &["description", "details"]);
        let meta = NamedItem::new(name).with_desc(desc);
        project.business_assets.push(BusinessAsset { meta, ..Default::default() });
        stats.business_assets += 1;
    }

    for a in import_named_array(&val, &["assets", "supporting_assets", "supportingAssets"]) {
        let name = json_str(a, &["name", "title", "label"]);
        if name.is_empty() {
            continue;
        }
        let desc = json_str(a, &["description", "details"]);
        let kind = json_str(a, &["type", "kind"]).to_lowercase();
        let meta = NamedItem::new(&name).with_desc(desc);
        if kind == "business" || kind == "valeur_metier" {
            if !project.business_assets.iter().any(|x| x.meta.name == name) {
                project.business_assets.push(BusinessAsset { meta, ..Default::default() });
                stats.business_assets += 1;
            }
        } else if !project.supporting_assets.iter().any(|x| x.meta.name == name) {
            project.supporting_assets.push(SupportingAsset { meta, ..Default::default() });
            stats.supporting_assets += 1;
        }
    }

    for r in import_named_array(&val, &["risks", "feared_events", "fearedEvents"]) {
        let name = json_str(r, &["name", "title", "label"]);
        if name.is_empty() || project.feared_events.iter().any(|x| x.meta.name == name) {
            continue;
        }
        let desc = json_str(r, &["description", "details"]);
        let meta = NamedItem::new(name).with_desc(desc);
        project.feared_events.push(FearedEvent { meta, ..Default::default() });
        stats.feared_events += 1;
    }

    Ok(stats)
}

/// Import security measures, assets, and risks from a MakeItSafe JSON export.
pub fn import_makeitsafe_json(project: &mut Project, path: &Path) -> Result<ImportStats, ParserError> {
    let raw = fs::read_to_string(path)?;
    let val: Value = serde_json::from_str(&raw)?;
    let mut stats = ImportStats::default();

    for m in import_named_array(&val, &["measures", "actions", "security_measures", "mesures"]) {
        let name = json_str(m, &["name", "title", "nom", "label"]);
        if name.is_empty() || project.security_measures.iter().any(|x| x.meta.name == name) {
            continue;
        }
        let desc = json_str(m, &["description", "details"]);
        let theme = json_str(m, &["theme", "category", "categorie"]);
        let meta = NamedItem::new(name).with_desc(desc);
        project.security_measures.push(SecurityMeasure {
            meta,
            theme,
            ..Default::default()
        });
        stats.security_measures += 1;
    }

    for a in import_named_array(&val, &["business_assets", "valeurs_metier"]) {
        let name = json_str(a, &["name", "title", "nom", "label"]);
        if name.is_empty() || project.business_assets.iter().any(|x| x.meta.name == name) {
            continue;
        }
        let desc = json_str(a, &["description", "details"]);
        let meta = NamedItem::new(name).with_desc(desc);
        project.business_assets.push(BusinessAsset { meta, ..Default::default() });
        stats.business_assets += 1;
    }

    for a in import_named_array(&val, &["assets", "biens", "supporting_assets", "biens_supports"]) {
        let name = json_str(a, &["name", "title", "nom", "label"]);
        if name.is_empty() || project.supporting_assets.iter().any(|x| x.meta.name == name) {
            continue;
        }
        let desc = json_str(a, &["description", "details"]);
        let meta = NamedItem::new(name).with_desc(desc);
        project.supporting_assets.push(SupportingAsset { meta, ..Default::default() });
        stats.supporting_assets += 1;
    }

    for r in import_named_array(&val, &["risks", "risques", "feared_events"]) {
        let name = json_str(r, &["name", "title", "nom", "label"]);
        if name.is_empty() || project.feared_events.iter().any(|x| x.meta.name == name) {
            continue;
        }
        let desc = json_str(r, &["description", "details"]);
        let meta = NamedItem::new(name).with_desc(desc);
        project.feared_events.push(FearedEvent { meta, ..Default::default() });
        stats.feared_events += 1;
    }

    for v in import_named_array(&val, &["vulnerabilities", "vulnerabilites"]) {
        let name = json_str(v, &["name", "title", "nom", "cve"]);
        if name.is_empty() || project.vulnerabilities.iter().any(|x| x.meta.name == name) {
            continue;
        }
        let desc = json_str(v, &["description", "details"]);
        let cvss = v.get("cvss").and_then(|c| c.as_f64());
        let meta = NamedItem::new(name).with_desc(desc);
        project.vulnerabilities.push(Vulnerability {
            meta,
            cvss,
            ..Default::default()
        });
        stats.vulnerabilities += 1;
    }

    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stix_relationships_linking() {
        let stix = r#"{
            "type": "bundle",
            "id": "bundle--1",
            "objects": [
                { "type": "threat-actor", "id": "threat-actor--1", "name": "APT-Test", "description": "Actor" },
                { "type": "attack-pattern", "id": "attack-pattern--1", "name": "Phishing", "description": "Spearphishing" },
                { "type": "vulnerability", "id": "vulnerability--1", "name": "CVE-2026-0001", "description": "RCE" },
                { "type": "relationship", "id": "rel--1", "relationship_type": "uses", "source_ref": "threat-actor--1", "target_ref": "attack-pattern--1" },
                { "type": "relationship", "id": "rel--2", "relationship_type": "targets", "source_ref": "threat-actor--1", "target_ref": "vulnerability--1" },
                { "type": "relationship", "id": "rel--3", "relationship_type": "exploits", "source_ref": "attack-pattern--1", "target_ref": "vulnerability--1" }
            ]
        }"#;
        let tmp = std::env::temp_dir().join("arm_stix_rel_test.json");
        fs::write(&tmp, stix).unwrap();

        let mut proj = Project::default();
        let stats = import_stix_json(&mut proj, &tmp).expect("import_stix_json");
        let _ = fs::remove_file(&tmp);

        assert_eq!(stats.risk_origins, 1);
        assert_eq!(stats.elementary_actions, 1);
        assert_eq!(stats.vulnerabilities, 1);
        assert_eq!(stats.relationships, 3);

        let ro = &proj.risk_origins[0];
        let ea = &proj.elementary_actions[0];
        let v = &proj.vulnerabilities[0];
        assert_eq!(ro.meta.properties.get("linked_elementary_actions").map(|s| s.as_str()), Some(ea.meta.uuid.as_str()));
        assert_eq!(ro.meta.properties.get("linked_vulnerabilities").map(|s| s.as_str()), Some(v.meta.uuid.as_str()));
        assert_eq!(ea.vulnerability_ids, vec![v.meta.uuid.clone()]);
        assert_eq!(v.elementary_action_ids, vec![ea.meta.uuid.clone()]);
    }

    #[test]
    fn test_xml_roundtrip() {
        let mut proj = Project {
            uuid: "p-1".into(),
            name: "XML Study".into(),
            short_name: "XS".into(),
            ..Default::default()
        };
        proj.business_assets.push(BusinessAsset {
            meta: NamedItem::new("VM Test").with_short("VM1"),
            ..Default::default()
        });
        proj.feared_events.push(FearedEvent {
            meta: NamedItem::new("ER Test"),
            ..Default::default()
        });
        proj.security_measures.push(SecurityMeasure {
            meta: NamedItem::new("MFA"),
            ..Default::default()
        });

        let tmp = std::env::temp_dir().join("arm_parsers_xml_test.xml");
        export_xml(&proj, &tmp).expect("export_xml");

        let mut loaded = Project::default();
        let stats = import_xml(&mut loaded, &tmp).expect("import_xml");
        let _ = fs::remove_file(&tmp);

        assert_eq!(stats.business_assets, 1);
        assert_eq!(stats.feared_events, 1);
        assert_eq!(stats.security_measures, 1);
        assert_eq!(loaded.name, "XML Study");
    }

    #[test]
    fn test_export_jira_json() {
        let mut proj = Project {
            short_name: "DINO".into(),
            ..Default::default()
        };
        proj.rtp_items.push(RTPItem {
            meta: NamedItem::new("Deploy WAF").with_desc("Protect web apps"),
            implementation_difficulty: "High".into(),
            comment: "Urgent".into(),
            ..Default::default()
        });

        let tmp = std::env::temp_dir().join("arm_jira_test.json");
        export_jira_json(&proj, &tmp).expect("export_jira_json");
        let raw = fs::read_to_string(&tmp).unwrap();
        let _ = fs::remove_file(&tmp);

        let val: Value = serde_json::from_str(&raw).unwrap();
        let issues = val["issues"].as_array().unwrap();
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0]["fields"]["project"]["key"], "DINO");
        assert_eq!(issues[0]["fields"]["summary"], "Deploy WAF");
        assert_eq!(issues[0]["fields"]["priority"]["name"], "High");
    }

    #[test]
    fn test_import_tenacy_and_makeitsafe() {
        let tenacy = r#"{
            "measures": [{ "id": "t1", "name": "Backup Offsite", "theme": "Resilience" }],
            "assets": [{ "name": "ERP Server", "type": "supporting" }, { "name": "Customer DB", "type": "business" }],
            "risks": [{ "name": "Ransomware", "description": "Encryption of servers" }]
        }"#;
        let tmp1 = std::env::temp_dir().join("arm_tenacy_test.json");
        fs::write(&tmp1, tenacy).unwrap();
        let mut p1 = Project::default();
        let s1 = import_tenacy_json(&mut p1, &tmp1).expect("import_tenacy_json");
        let _ = fs::remove_file(&tmp1);
        assert_eq!(s1.security_measures, 1);
        assert_eq!(s1.supporting_assets, 1);
        assert_eq!(s1.business_assets, 1);
        assert_eq!(s1.feared_events, 1);

        let mis = r#"{
            "actions": [{ "nom": "Patching OS", "categorie": "Hygiene" }],
            "biens_supports": [{ "nom": "Active Directory" }],
            "risques": [{ "nom": "Compromission AD" }],
            "vulnerabilities": [{ "name": "CVE-2025-9999", "cvss": 9.8 }]
        }"#;
        let tmp2 = std::env::temp_dir().join("arm_mis_test.json");
        fs::write(&tmp2, mis).unwrap();
        let mut p2 = Project::default();
        let s2 = import_makeitsafe_json(&mut p2, &tmp2).expect("import_makeitsafe_json");
        let _ = fs::remove_file(&tmp2);
        assert_eq!(s2.security_measures, 1);
        assert_eq!(s2.supporting_assets, 1);
        assert_eq!(s2.feared_events, 1);
        assert_eq!(s2.vulnerabilities, 1);
    }
}
