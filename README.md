# Nexus Risk

**Nexus Risk** is a native, cross-platform **EBIOS Risk Manager (EBIOS RM)** & **ISO/IEC 27005** cybersecurity risk management desktop application written in **Rust** (`egui` / `eframe`).

It implements the complete 5-workshop EBIOS RM methodology with full `.arm` (XMI/XML) and `.armlibraries` compatibility, interactive risk matrices, attack-path graphs, ecosystem danger radars, consistency checking, and automated DOCX / HTML / Markdown / CSV reporting.

---

## Key Features

- **Full 5-Workshop EBIOS RM Workflow**:
  - **Workshop 1 — Scope & Security Baseline**: Study objectives & timeframes, workshop planning, missions, business assets, supporting assets, feared events, baseline security measures, and reference standards synthesis.
  - **Workshop 2 — Risk Origins & Target Objectives**: ROTO pairs, Motivation / Resources / Activity scoring, proposed & retained relevance, and desired end states.
  - **Workshop 3 — Strategic Scenarios & Ecosystem**: Stakeholders, initial & residual danger scoring, interactive Ecosystem Danger Radar, and strategic attack paths.
  - **Workshop 4 — Operational Scenarios & Risk Matrix**: Elementary actions, interactive attack-path node editor (`AND` / `OR` gates), CVSS v3/v4 vulnerability tracking, and interactive `Severity × Likelihood` Risk Matrix with click-to-filter scenarios.
  - **Workshop 5 — Risk Treatment (RTP / PACS)**: Treatment strategies (*Reduce, Avoid, Transfer, Accept*), action plans, and initial vs. calculated vs. residual risk comparison.
- **Native `.arm` & `.armlibraries` Interoperability**: Read/write `.arm` (XMI) and `.arm.json` project files, plus import knowledge bases (CNIL, ISO 27005, ANSSI).
- **Modern UX & Productivity**:
  - Resizable, color-coded data tables (`egui_extras::TableBuilder`) with per-column filtering and grouping.
  - Command Palette (`Ctrl/Cmd + K`), Focus Mode (`Ctrl/Cmd + B`), Undo/Redo (`Ctrl/Cmd + Z` / `Shift+Z`), UI Zoom (`90%–130%`), and Light / Dark mode.
  - Real-time Consistency Checker with one-click navigation (`Fix >`) and Session Change Audit Log.
- **Multi-Format Reporting & CLI**:
  - Export to **Word (`.docx`)**, **HTML**, **Markdown**, and **CSV**, plus a built-in CLI (`check`, `export`, `import`).

---

## Workspace Architecture

```text
crates/
├── arm-model     # Core EBIOS RM / ISO 27005 domain model, scales, matrices & defaults
├── arm-xmi       # .arm (XMI/XML), .armlibraries, and .arm.json serialization
├── arm-calc      # Severity, relevance, ecosystem danger, AND/OR likelihood & residual risk engine
├── arm-checker   # Consistency & completeness rules across Workshops 1–5
├── arm-parsers   # STIX 2.1, Attack Flow, CSV, Tenacy, and MakeItSafe importers/exporters
├── arm-report    # DOCX, HTML, and Markdown report generators
└── arm-app       # Native egui/eframe desktop UI & CLI (nexus-risk)
```

---

## Building & Running

### Prerequisites
- Rust toolchain (`1.80+` recommended)

### Run the Desktop Application
```bash
cargo run --release --bin arm-app
```

### Open a `.arm` Project Directly
```bash
cargo run --release --bin arm-app -- --open path/to/project.arm
```

### Run Tests
```bash
cargo test --workspace
```

### CLI Usage
```bash
# Run consistency checks on a project
cargo run --bin arm-app -- check path/to/project.arm

# Export a report (html, docx, md, csv)
cargo run --bin arm-app -- export path/to/project.arm --output report.docx --format docx
```
