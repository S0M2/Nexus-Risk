use arm_checker::{run_all_checks, CheckSeverity};
use arm_model::*;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use thiserror::Error;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Debug, Error)]
pub enum ReportError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),
}

fn project_type_display(pt: ProjectType) -> &'static str {
    match pt {
        ProjectType::EbiosRm => "EBIOS RM",
        ProjectType::Iso27005 => "ISO 27005",
    }
}

pub fn generate_markdown(project: &Project) -> String {
    let is_en = project.language == Language::En;
    let mut md = String::new();
    md.push_str(&format!("# {} ({})\n\n", project.name, project.short_name));
    md.push_str(&format!(
        "- **{}**: {}\n- **{}**: {}\n- **{}**: {}\n\n",
        if is_en { "Method" } else { "Méthode" },
        project_type_display(project.project_type),
        "Date",
        project.date,
        if is_en { "Studied Object" } else { "Objet de l'étude" },
        project.studied_object
    ));

    // Workshop 1
    md.push_str(if is_en { "## Workshop 1 — Scope & Security Baseline\n\n" } else { "## Atelier 1 — Cadrage et Socle de sécurité\n\n" });
    md.push_str(&format!("### {} ({})\n", if is_en { "Business Assets" } else { "Valeurs métier" }, project.business_assets.len()));
    for ba in &project.business_assets {
        md.push_str(&format!("- **{}** ({}): {}\n", ba.meta.name, ba.meta.short_name, ba.meta.description));
    }
    md.push_str(&format!("\n### {} ({})\n", if is_en { "Supporting Assets" } else { "Biens supports" }, project.supporting_assets.len()));
    for sa in &project.supporting_assets {
        md.push_str(&format!("- **{}**: {}\n", sa.meta.name, sa.meta.description));
    }
    md.push_str(&format!("\n### {} ({})\n", if is_en { "Feared Events" } else { "Événements redoutés" }, project.feared_events.len()));
    for fe in &project.feared_events {
        let sev = fe.retained_severity_id.as_deref().or(fe.proposed_severity_id.as_deref())
            .and_then(|id| project.find_scale_item(ScaleKind::Severity, id))
            .map(|i| i.meta.name.as_str()).unwrap_or("-");
        md.push_str(&format!("- **{}** [{}]: {}\n", fe.meta.name, sev, fe.meta.description));
    }

    // Workshop 2
    md.push_str(if is_en { "\n## Workshop 2 — Risk Origins\n\n" } else { "\n## Atelier 2 — Sources de risque\n\n" });
    for roto in &project.roto_pairs {
        let rel = roto.retained_relevance_id.as_deref().or(roto.proposed_relevance_id.as_deref())
            .and_then(|id| project.find_scale_item(ScaleKind::Relevance, id))
            .map(|i| i.meta.name.as_str()).unwrap_or("-");
        md.push_str(&format!("- **{}** — {} ({})\n", roto.meta.name, rel, if roto.meta.retained { "Retenu" } else { "Non retenu" }));
    }

    // Workshop 3 & 4
    md.push_str(if is_en { "\n## Workshops 3 & 4 — Strategic & Operational Scenarios\n\n" } else { "\n## Ateliers 3 & 4 — Scénarios stratégiques et opérationnels\n\n" });
    for ss in &project.strategic_scenarios {
        md.push_str(&format!("### {}\n", ss.meta.name));
        for rs in &ss.risk_scenarios {
            let sev = rs.retained_severity_id.as_deref().or(rs.proposed_severity_id.as_deref())
                .and_then(|id| project.find_scale_item(ScaleKind::Severity, id))
                .map(|i| i.meta.name.as_str()).unwrap_or("-");
            let lik = rs.operational_scenario.retained_likelihood_id.as_deref().or(rs.operational_scenario.proposed_likelihood_id.as_deref())
                .and_then(|id| project.find_scale_item(ScaleKind::Likelihood, id))
                .map(|i| i.meta.name.as_str()).unwrap_or("-");
            let rl = rs.retained_risk_level_id.as_deref()
                .and_then(|id| project.find_scale_item(ScaleKind::RiskLevel, id))
                .map(|i| i.meta.name.as_str()).unwrap_or("-");
            md.push_str(&format!("- **{}**: {} | {} | **{}**\n", rs.meta.name, sev, lik, rl));
        }
    }

    // Workshop 5
    md.push_str(if is_en { "\n## Workshop 5 — Risk Treatment Plan (RTP)\n\n" } else { "\n## Atelier 5 — Plan de traitement des risques (PACS)\n\n" });
    for item in &project.rtp_items {
        md.push_str(&format!("- **{}**: {}\n", item.meta.name, item.comment));
    }

    // Checker summary
    let problems = run_all_checks(project);
    md.push_str(&format!("\n## {} ({})\n\n", if is_en { "Consistency Checks" } else { "Vérifications de cohérence" }, problems.len()));
    for prob in problems.iter().take(50) {
        let icon = match prob.severity {
            CheckSeverity::Error => "ERROR",
            CheckSeverity::Warning => "WARN",
            CheckSeverity::Info => "INFO",
        };
        md.push_str(&format!("- `[{}]` (W{}) **{}**: {}\n", icon, prob.workshop, prob.target_name, prob.message));
    }

    md
}

pub fn export_markdown(project: &Project, path: &Path) -> Result<(), ReportError> {
    fs::write(path, generate_markdown(project))?;
    Ok(())
}

pub fn export_html(project: &Project, path: &Path) -> Result<(), ReportError> {
    let md = generate_markdown(project);
    let mut rows = String::new();
    for ss in &project.strategic_scenarios {
        for rs in &ss.risk_scenarios {
            let sev = rs.retained_severity_id.as_deref().or(rs.proposed_severity_id.as_deref())
                .and_then(|id| project.find_scale_item(ScaleKind::Severity, id))
                .map(|i| i.meta.name.as_str()).unwrap_or("-");
            let lik = rs.operational_scenario.retained_likelihood_id.as_deref().or(rs.operational_scenario.proposed_likelihood_id.as_deref())
                .and_then(|id| project.find_scale_item(ScaleKind::Likelihood, id))
                .map(|i| i.meta.name.as_str()).unwrap_or("-");
            let rl = rs.retained_risk_level_id.as_deref()
                .and_then(|id| project.find_scale_item(ScaleKind::RiskLevel, id))
                .map(|i| i.meta.name.as_str()).unwrap_or("-");
            rows.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td><b>{}</b></td></tr>\n",
                ss.meta.name, rs.meta.name, sev, lik, rl
            ));
        }
    }

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="UTF-8">
<title>{title}</title>
<style>
  body {{ font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; max-width: 1080px; margin: 2rem auto; padding: 0 1.5rem; color: #1f2937; }}
  h1, h2 {{ color: #0f172a; border-bottom: 2px solid #e2e8f0; padding-bottom: 0.3rem; }}
  table {{ width: 100%; border-collapse: collapse; margin: 1rem 0; }}
  th, td {{ border: 1px solid #cbd5e1; padding: 0.55rem 0.75rem; text-align: left; }}
  th {{ background: #f1f5f9; }}
  pre {{ background: #f8fafc; padding: 1rem; border-radius: 6px; white-space: pre-wrap; }}
</style>
</head>
<body>
<h1>{title}</h1>
<p><b>Date:</b> {date} &mdash; <b>Type:</b> {ptype:?}</p>
<h2>Matrice / Synthèse des Risques</h2>
<table>
  <thead><tr><th>Scénario Stratégique</th><th>Scénario de Risque</th><th>Gravité</th><th>Vraisemblance</th><th>Niveau de Risque</th></tr></thead>
  <tbody>{rows}</tbody>
</table>
<h2>Rapport Détaillé</h2>
<pre>{md}</pre>
</body>
</html>"#,
        title = project.name,
        date = project.date,
        ptype = project_type_display(project.project_type),
        rows = rows,
        md = md.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
    );
    fs::write(path, html)?;
    Ok(())
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn docx_paragraph(text: &str, style: Option<&str>, bold: bool) -> String {
    let ppr = match style {
        Some(st) => format!("<w:pPr><w:pStyle w:val=\"{st}\"/></w:pPr>"),
        None => String::new(),
    };
    let rpr = if bold { "<w:rPr><w:b/></w:rPr>" } else { "" };
    let esc = xml_escape(text);
    format!("<w:p>{ppr}<w:r>{rpr}<w:t xml:space=\"preserve\">{esc}</w:t></w:r></w:p>")
}

fn docx_table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::from(
        "<w:tbl><w:tblPr>\
         <w:tblW w:w=\"5000\" w:type=\"pct\"/>\
         <w:tblBorders>\
           <w:top w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"CBD5E1\"/>\
           <w:left w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"CBD5E1\"/>\
           <w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"CBD5E1\"/>\
           <w:right w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"CBD5E1\"/>\
           <w:insideH w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"E2E8F0\"/>\
           <w:insideV w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"E2E8F0\"/>\
         </w:tblBorders>\
         <w:tblCellMar>\
           <w:top w:w=\"80\" w:type=\"dxa\"/>\
           <w:left w:w=\"120\" w:type=\"dxa\"/>\
           <w:bottom w:w=\"80\" w:type=\"dxa\"/>\
           <w:right w:w=\"120\" w:type=\"dxa\"/>\
         </w:tblCellMar>\
         </w:tblPr>",
    );

    if !headers.is_empty() {
        out.push_str("<w:tblGrid>");
        for _ in headers {
            out.push_str("<w:gridCol w:w=\"2000\"/>");
        }
        out.push_str("</w:tblGrid>");

        out.push_str("<w:tr><w:trPr><w:tblHeader/></w:trPr>");
        for h in headers {
            out.push_str("<w:tc><w:tcPr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"E2E8F0\"/></w:tcPr>");
            out.push_str(&docx_paragraph(h, None, true));
            out.push_str("</w:tc>");
        }
        out.push_str("</w:tr>");
    }

    for row in rows {
        out.push_str("<w:tr>");
        for cell in row {
            out.push_str("<w:tc>");
            out.push_str(&docx_paragraph(cell, None, false));
            out.push_str("</w:tc>");
        }
        out.push_str("</w:tr>");
    }
    out.push_str("</w:tbl>");
    out
}

/// Export a valid OpenXML `.docx` document containing the full ARM report with styled headings and native Word tables.
pub fn export_docx(project: &Project, path: &Path) -> Result<(), ReportError> {
    let is_en = project.language == Language::En;
    let file = File::create(path)?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default();

    zip.start_file("[Content_Types].xml", opts)?;
    zip.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>"#)?;

    zip.start_file("_rels/.rels", opts)?;
    zip.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#)?;

    zip.start_file("word/_rels/document.xml.rels", opts)?;
    zip.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#)?;

    zip.start_file("word/styles.xml", opts)?;
    zip.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:style w:type="paragraph" w:default="1" w:styleId="Normal">
    <w:name w:val="Normal"/>
    <w:rPr>
      <w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/>
      <w:color w:val="1F2937"/>
      <w:sz w:val="22"/>
    </w:rPr>
    <w:pPr>
      <w:spacing w:after="100" w:line="276" w:lineRule="auto"/>
    </w:pPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Title">
    <w:name w:val="Title"/>
    <w:basedOn w:val="Normal"/>
    <w:pPr>
      <w:spacing w:before="120" w:after="200"/>
    </w:pPr>
    <w:rPr>
      <w:b/>
      <w:color w:val="0F172A"/>
      <w:sz w:val="44"/>
    </w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading1">
    <w:name w:val="heading 1"/>
    <w:basedOn w:val="Normal"/>
    <w:pPr>
      <w:keepNext/>
      <w:spacing w:before="280" w:after="120"/>
    </w:pPr>
    <w:rPr>
      <w:b/>
      <w:color w:val="0F172A"/>
      <w:sz w:val="32"/>
    </w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading2">
    <w:name w:val="heading 2"/>
    <w:basedOn w:val="Normal"/>
    <w:pPr>
      <w:keepNext/>
      <w:spacing w:before="200" w:after="80"/>
    </w:pPr>
    <w:rPr>
      <w:b/>
      <w:color w:val="1E3A8A"/>
      <w:sz w:val="26"/>
    </w:rPr>
  </w:style>
</w:styles>"#)?;

    let mut body = String::new();

    // Title & metadata
    let title = if project.short_name.is_empty() {
        project.name.clone()
    } else {
        format!("{} ({})", project.name, project.short_name)
    };
    body.push_str(&docx_paragraph(&title, Some("Title"), true));
    body.push_str(&docx_paragraph(
        &format!(
            "{}: {:?} | Date: {} | {}: {}",
            if is_en { "Method" } else { "Méthode" },
            project.project_type,
            project.date,
            if is_en { "Studied Object" } else { "Objet de l'étude" },
            project.studied_object
        ),
        None,
        false,
    ));
    if !project.description.is_empty() {
        body.push_str(&docx_paragraph(&project.description, None, false));
    }

    // Workshop 1: Business Assets & Feared Events
    body.push_str(&docx_paragraph(
        if is_en {
            "Workshop 1 — Scope & Security Baseline"
        } else {
            "Atelier 1 — Cadrage et Socle de sécurité"
        },
        Some("Heading1"),
        true,
    ));

    body.push_str(&docx_paragraph(
        &format!(
            "{} ({})",
            if is_en { "Business Assets" } else { "Valeurs métier" },
            project.business_assets.len()
        ),
        Some("Heading2"),
        true,
    ));
    let ba_rows: Vec<Vec<String>> = project
        .business_assets
        .iter()
        .map(|ba| {
            vec![
                ba.meta.name.clone(),
                ba.meta.short_name.clone(),
                ba.meta.description.clone(),
            ]
        })
        .collect();
    body.push_str(&docx_table(
        if is_en {
            &["Name", "Short Name", "Description"]
        } else {
            &["Nom", "Nom court", "Description"]
        },
        &ba_rows,
    ));

    body.push_str(&docx_paragraph(
        &format!(
            "{} ({})",
            if is_en { "Feared Events" } else { "Événements redoutés" },
            project.feared_events.len()
        ),
        Some("Heading2"),
        true,
    ));
    let fe_rows: Vec<Vec<String>> = project
        .feared_events
        .iter()
        .map(|fe| {
            let sev = fe
                .retained_severity_id
                .as_deref()
                .or(fe.proposed_severity_id.as_deref())
                .and_then(|id| project.find_scale_item(ScaleKind::Severity, id))
                .map(|i| i.meta.name.clone())
                .unwrap_or_else(|| "-".into());
            vec![fe.meta.name.clone(), sev, fe.meta.description.clone()]
        })
        .collect();
    body.push_str(&docx_table(
        if is_en {
            &["Feared Event", "Severity", "Description"]
        } else {
            &["Événement redouté", "Gravité", "Description"]
        },
        &fe_rows,
    ));

    // Workshop 2: ROTO pairs
    body.push_str(&docx_paragraph(
        if is_en {
            "Workshop 2 — Risk Origins & Target Objectives"
        } else {
            "Atelier 2 — Sources de risque & Objectifs visés"
        },
        Some("Heading1"),
        true,
    ));
    body.push_str(&docx_paragraph(
        &format!(
            "{} ({})",
            if is_en { "ROTO Pairs" } else { "Couples SR/OV" },
            project.roto_pairs.len()
        ),
        Some("Heading2"),
        true,
    ));
    let roto_rows: Vec<Vec<String>> = project
        .roto_pairs
        .iter()
        .map(|roto| {
            let rel = roto
                .retained_relevance_id
                .as_deref()
                .or(roto.proposed_relevance_id.as_deref())
                .and_then(|id| project.find_scale_item(ScaleKind::Relevance, id))
                .map(|i| i.meta.name.clone())
                .unwrap_or_else(|| "-".into());
            let retained = if roto.meta.retained {
                if is_en { "Yes" } else { "Oui" }
            } else if is_en {
                "No"
            } else {
                "Non"
            };
            vec![roto.meta.name.clone(), rel, retained.into(), roto.justification.clone()]
        })
        .collect();
    body.push_str(&docx_table(
        if is_en {
            &["ROTO Pair", "Relevance", "Retained", "Justification"]
        } else {
            &["Couple SR/OV", "Pertinence", "Retenu", "Justification"]
        },
        &roto_rows,
    ));

    // Workshops 3 & 4: Risk Scenarios
    body.push_str(&docx_paragraph(
        if is_en {
            "Workshops 3 & 4 — Strategic & Operational Scenarios"
        } else {
            "Ateliers 3 & 4 — Scénarios stratégiques et opérationnels"
        },
        Some("Heading1"),
        true,
    ));
    body.push_str(&docx_paragraph(
        if is_en { "Risk Scenarios" } else { "Scénarios de risque" },
        Some("Heading2"),
        true,
    ));
    let mut rs_rows: Vec<Vec<String>> = Vec::new();
    for ss in &project.strategic_scenarios {
        for rs in &ss.risk_scenarios {
            let sev = rs
                .retained_severity_id
                .as_deref()
                .or(rs.proposed_severity_id.as_deref())
                .and_then(|id| project.find_scale_item(ScaleKind::Severity, id))
                .map(|i| i.meta.name.clone())
                .unwrap_or_else(|| "-".into());
            let lik = rs
                .operational_scenario
                .retained_likelihood_id
                .as_deref()
                .or(rs.operational_scenario.proposed_likelihood_id.as_deref())
                .and_then(|id| project.find_scale_item(ScaleKind::Likelihood, id))
                .map(|i| i.meta.name.clone())
                .unwrap_or_else(|| "-".into());
            let rl = rs
                .retained_risk_level_id
                .as_deref()
                .and_then(|id| project.find_scale_item(ScaleKind::RiskLevel, id))
                .map(|i| i.meta.name.clone())
                .unwrap_or_else(|| "-".into());
            rs_rows.push(vec![ss.meta.name.clone(), rs.meta.name.clone(), sev, lik, rl]);
        }
    }
    body.push_str(&docx_table(
        if is_en {
            &["Strategic Scenario", "Risk Scenario", "Severity", "Likelihood", "Risk Level"]
        } else {
            &["Scénario stratégique", "Scénario de risque", "Gravité", "Vraisemblance", "Niveau de risque"]
        },
        &rs_rows,
    ));

    // Workshop 5: RTP Items
    body.push_str(&docx_paragraph(
        if is_en {
            "Workshop 5 — Risk Treatment Plan (RTP)"
        } else {
            "Atelier 5 — Plan de traitement des risques (PACS)"
        },
        Some("Heading1"),
        true,
    ));
    body.push_str(&docx_paragraph(
        &format!(
            "{} ({})",
            if is_en { "RTP Items" } else { "Mesures du plan de traitement" },
            project.rtp_items.len()
        ),
        Some("Heading2"),
        true,
    ));
    let rtp_rows: Vec<Vec<String>> = project
        .rtp_items
        .iter()
        .map(|item| {
            vec![
                item.meta.name.clone(),
                item.implementation_difficulty.clone(),
                item.comment.clone(),
            ]
        })
        .collect();
    body.push_str(&docx_table(
        if is_en {
            &["Action / Measure", "Difficulty", "Comment"]
        } else {
            &["Action / Mesure", "Difficulté", "Commentaire"]
        },
        &rtp_rows,
    ));

    // Checker summary
    let problems = run_all_checks(project);
    body.push_str(&docx_paragraph(
        &format!(
            "{} ({})",
            if is_en { "Consistency Checks" } else { "Vérifications de cohérence" },
            problems.len()
        ),
        Some("Heading1"),
        true,
    ));
    let chk_rows: Vec<Vec<String>> = problems
        .iter()
        .take(50)
        .map(|prob| {
            let sev = match prob.severity {
                CheckSeverity::Error => "ERROR",
                CheckSeverity::Warning => "WARN",
                CheckSeverity::Info => "INFO",
            };
            vec![
                sev.into(),
                format!("W{}", prob.workshop),
                prob.target_name.clone(),
                prob.message.clone(),
            ]
        })
        .collect();
    body.push_str(&docx_table(
        if is_en {
            &["Severity", "Workshop", "Target", "Message"]
        } else {
            &["Sévérité", "Atelier", "Cible", "Message"]
        },
        &chk_rows,
    ));

    let doc = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>{body}<w:sectPr/></w:body>
</w:document>"#
    );
    zip.start_file("word/document.xml", opts)?;
    zip.write_all(doc.as_bytes())?;
    zip.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use zip::ZipArchive;

    #[test]
    fn test_export_docx_rich_structure() {
        let mut proj = defaults::new_project("Rapport EBIOS Test", ProjectProfile::EbiosRmFr);
        proj.business_assets.push(BusinessAsset {
            meta: NamedItem::new("Donnees Bancaires").with_short("VM1").with_desc("Critique"),
            ..Default::default()
        });
        proj.feared_events.push(FearedEvent {
            meta: NamedItem::new("Vol de donnees").with_desc("Impact financier"),
            ..Default::default()
        });
        proj.roto_pairs.push(RiskOriginWithTargetObjective {
            meta: NamedItem::new("Cybercriminel -> Exfiltration"),
            justification: "Forte motivation".into(),
            ..Default::default()
        });
        proj.strategic_scenarios.push(StrategicScenario {
            meta: NamedItem::new("SS1"),
            risk_scenarios: vec![RiskScenario {
                meta: NamedItem::new("RS1"),
                ..Default::default()
            }],
            ..Default::default()
        });
        proj.rtp_items.push(RTPItem {
            meta: NamedItem::new("MFA partout"),
            implementation_difficulty: "Low".into(),
            comment: "Q1".into(),
            ..Default::default()
        });

        let tmp = std::env::temp_dir().join("arm_report_test.docx");
        export_docx(&proj, &tmp).expect("export_docx should succeed");

        let f = File::open(&tmp).expect("open docx");
        let mut archive = ZipArchive::new(f).expect("valid zip");

        let mut styles_xml = String::new();
        archive
            .by_name("word/styles.xml")
            .expect("styles.xml present")
            .read_to_string(&mut styles_xml)
            .unwrap();
        assert!(styles_xml.contains("Heading1"));
        assert!(styles_xml.contains("Heading2"));

        let mut doc_xml = String::new();
        archive
            .by_name("word/document.xml")
            .expect("document.xml present")
            .read_to_string(&mut doc_xml)
            .unwrap();
        assert!(doc_xml.contains("<w:tbl>"));
        assert!(doc_xml.contains("Heading1"));
        assert!(doc_xml.contains("Heading2"));
        assert!(doc_xml.contains("Donnees Bancaires"));
        assert!(doc_xml.contains("Vol de donnees"));
        assert!(doc_xml.contains("Cybercriminel -&gt; Exfiltration"));
        assert!(doc_xml.contains("RS1"));
        assert!(doc_xml.contains("MFA partout"));

        assert!(archive.by_name("word/_rels/document.xml.rels").is_ok());
        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn test_export_excel_xml_multi_sheet() {
        let mut proj = defaults::new_project("Excel Test", ProjectProfile::EbiosRmFr);
        proj.business_assets.push(BusinessAsset {
            meta: NamedItem::new("Donnees Clients"),
            ..Default::default()
        });
        let tmp = std::env::temp_dir().join("arm_report_test.xls");
        export_excel_xml(&proj, &tmp).expect("export_excel_xml should succeed");
        let xml = fs::read_to_string(&tmp).expect("read xls");
        assert!(xml.contains("Valeurs_Metier"));
        assert!(xml.contains("Biens_Supports"));
        assert!(xml.contains("Scenarios_Risques"));
        assert!(xml.contains("Donnees Clients"));
        let _ = fs::remove_file(&tmp);
    }
}

/// Export a multi-sheet Excel-compatible SpreadsheetML workbook (.xls).
pub fn export_excel_xml(project: &Project, path: &Path) -> Result<(), ReportError> {
    let esc_xml = |s: &str| -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let row_xml = |cells: &[&str]| -> String {
        let mut out = String::from("   <Row>\n");
        for c in cells {
            out.push_str(&format!(
                "    <Cell><Data ss:Type=\"String\">{}</Data></Cell>\n",
                esc_xml(c)
            ));
        }
        out.push_str("   </Row>\n");
        out
    };
    let mut xml = String::from(
        "<?xml version=\"1.0\"?>\n\
         <?mso-application progid=\"Excel.Sheet\"?>\n\
         <Workbook xmlns=\"urn:schemas-microsoft-com:office:spreadsheet\" \
         xmlns:ss=\"urn:schemas-microsoft-com:office:spreadsheet\">\n",
    );

    // Sheet 1: Valeurs Metier
    xml.push_str(" <Worksheet ss:Name=\"Valeurs_Metier\">\n  <Table>\n");
    xml.push_str(&row_xml(&["Nom", "Abrév.", "Retenu", "Description"]));
    for ba in &project.business_assets {
        xml.push_str(&row_xml(&[
            &ba.meta.name,
            &ba.meta.short_name,
            if ba.meta.retained { "Oui" } else { "Non" },
            &ba.meta.description,
        ]));
    }
    xml.push_str("  </Table>\n </Worksheet>\n");

    // Sheet 2: Biens Supports
    xml.push_str(" <Worksheet ss:Name=\"Biens_Supports\">\n  <Table>\n");
    xml.push_str(&row_xml(&["Nom", "Abrév.", "Retenu", "Description"]));
    for sa in &project.supporting_assets {
        xml.push_str(&row_xml(&[
            &sa.meta.name,
            &sa.meta.short_name,
            if sa.meta.retained { "Oui" } else { "Non" },
            &sa.meta.description,
        ]));
    }
    xml.push_str("  </Table>\n </Worksheet>\n");

    // Sheet 3: Evenements Redoutes
    xml.push_str(" <Worksheet ss:Name=\"Evenements_Redoutes\">\n  <Table>\n");
    xml.push_str(&row_xml(&["Nom", "Retenu", "Description"]));
    for fe in &project.feared_events {
        xml.push_str(&row_xml(&[
            &fe.meta.name,
            if fe.meta.retained { "Oui" } else { "Non" },
            &fe.meta.description,
        ]));
    }
    xml.push_str("  </Table>\n </Worksheet>\n");

    // Sheet 4: Scenarios de Risques
    xml.push_str(" <Worksheet ss:Name=\"Scenarios_Risques\">\n  <Table>\n");
    xml.push_str(&row_xml(&["Scénario stratégique", "Scénario de risque", "Commentaire"]));
    for ss in &project.strategic_scenarios {
        for rs in &ss.risk_scenarios {
            xml.push_str(&row_xml(&[&ss.meta.name, &rs.meta.name, &rs.comment]));
        }
    }
    xml.push_str("  </Table>\n </Worksheet>\n");

    // Sheet 5: Plan de Traitement
    xml.push_str(" <Worksheet ss:Name=\"Plan_Traitement\">\n  <Table>\n");
    xml.push_str(&row_xml(&["Action", "Retenu", "Difficulté", "Commentaire"]));
    for rtp in &project.rtp_items {
        xml.push_str(&row_xml(&[
            &rtp.meta.name,
            if rtp.meta.retained { "Oui" } else { "Non" },
            &rtp.implementation_difficulty,
            &rtp.comment,
        ]));
    }
    xml.push_str("  </Table>\n </Worksheet>\n");

    xml.push_str("</Workbook>\n");
    fs::write(path, xml)?;
    Ok(())
}
