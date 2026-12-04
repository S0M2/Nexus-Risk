mod app;
mod i18n;
mod ui_kit;
mod views;

use app::ArmApp;
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "nexus-risk", version = "3.4.0", about = "Nexus Risk — EBIOS RM & ISO 27005 Risk Management")]
struct Cli {
    /// Optional project file (.arm or .arm.json) to open at startup
    #[arg(long)]
    open: Option<PathBuf>,
    /// Open the Project Creation Wizard at startup
    #[arg(long)]
    wizard: bool,
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run consistency checks on a project file (.arm or .arm.json)
    Check {
        input: PathBuf,
    },
    /// Export a project to HTML, Markdown, DOCX, or CSV
    Export {
        input: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(short, long, default_value = "html")]
        format: String,
    },
    /// Import STIX / AttackFlow / CSV into a project JSON
    Import {
        project: PathBuf,
        source: PathBuf,
        #[arg(short, long, default_value = "stix")]
        kind: String,
    },
}

fn load_any_project(path: &Path) -> Result<arm_model::Project, Box<dyn std::error::Error>> {
    if path.extension().and_then(|e| e.to_str()) == Some("arm") {
        Ok(arm_xmi::load_project_xmi(path)?)
    } else {
        Ok(arm_xmi::load_project_json(path)?)
    }
}

fn main() -> eframe::Result<()> {
    let cli = Cli::parse();

    if let Some(cmd) = cli.command {
        match cmd {
            Commands::Check { input } => {
                let p = load_any_project(&input).expect("Failed to load project");
                let problems = arm_checker::run_all_checks(&p);
                println!("Checked '{}' -> {} issue(s):", p.name, problems.len());
                for prob in problems {
                    println!("[{:?}] (W{}) {}: {}", prob.severity, prob.workshop, prob.target_name, prob.message);
                }
            }
            Commands::Export { input, output, format } => {
                let p = load_any_project(&input).expect("Failed to load project");
                match format.as_str() {
                    "md" | "markdown" => arm_report::export_markdown(&p, &output).expect("Export failed"),
                    "docx" => arm_report::export_docx(&p, &output).expect("Export failed"),
                    "csv" => arm_parsers::export_risk_register_csv(&p, &output).expect("Export failed"),
                    _ => arm_report::export_html(&p, &output).expect("Export failed"),
                }
                println!("Exported {:?} to {}", format, output.display());
            }
            Commands::Import { project, source, kind } => {
                let mut p = load_any_project(&project).expect("Failed to load project");
                let stats = match kind.as_str() {
                    "attackflow" => arm_parsers::import_attack_flow_json(&mut p, &source).expect("Import failed"),
                    "csv" => arm_parsers::import_csv(&mut p, &source).expect("Import failed"),
                    _ => arm_parsers::import_stix_json(&mut p, &source).expect("Import failed"),
                };
                arm_xmi::save_project_json(&p, &project).expect("Save failed");
                println!("Imported into {}: {:?}", project.display(), stats);
            }
        }
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([960.0, 640.0])
            .with_title("Nexus Risk 3.4.0 — EBIOS RM"),
        ..Default::default()
    };

    let open_path = cli.open;
    let open_wizard = cli.wizard;

    eframe::run_native(
        "Nexus Risk",
        options,
        Box::new(move |cc| {
            let mut app = ArmApp::new(cc);
            if let Some(p) = open_path {
                if let Ok(proj) = load_any_project(&p) {
                    app.project = proj;
                    app.current_file = Some(p);
                    app.refresh_checks();
                    app.ws1_subtab = 2; // Missions table view
                }
            }
            if open_wizard {
                app.wizard.open_for(app.project.profile, &app.libraries);
            }
            Ok(Box::new(app))
        }),
    )
}
