//! Five commands for one human-readable Markdown milestone.

mod ael;
mod bindings;
mod dashboard;
mod evidence;
mod graph;
mod help;
mod present;
mod runner;
mod spec;
#[path = "../test_summary.rs"]
mod test_summary;

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;
use std::process::ExitCode;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Parser)]
#[command(
    version,
    about = "Review a milestone with focused acceptance tests.",
    disable_help_subcommand = true,
    after_help = "Start with 'agent-spec status'. Use 'agent-spec init demo' for a new milestone or 'agent-spec status --dashboard' for a live view."
)]
struct Cli {
    /// Project root. Only Rust tests require Cargo.toml.
    #[arg(long, default_value = ".", global = true)]
    code: PathBuf,
    /// Language for templates and summaries. Defaults to the milestone's headings, otherwise English.
    #[arg(long, value_enum, global = true)]
    lang: Option<Language>,
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Create milestones/<id>.md without overwriting an existing file.
    Init {
        #[arg(default_value = "milestone")]
        id: String,
        /// Human-readable title (defaults to the id).
        #[arg(long)]
        name: Option<String>,
    },
    /// Run bound tests and save evidence. Exit 1 if acceptance is incomplete.
    Verify {
        /// ID or milestones/<id>.md. Optional when there is only one milestone.
        milestone: Option<String>,
        /// Use this local AEL executable's assurance plan and gate instead of Markdown.
        #[arg(long, value_name = "BINARY", conflicts_with = "milestone")]
        ael: Option<PathBuf>,
        /// Run this trusted program once with the AEL plan on stdin. Expect a v1 evidence bundle.
        #[arg(long, value_name = "PROGRAM", requires = "ael")]
        producer: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "text")]
        format: SummaryFormat,
    },
    /// Show project progress, read one milestone or serve a local --dashboard.
    Status {
        /// ID or milestones/<id>.md. JSON needs one milestone or --dashboard.
        milestone: Option<String>,
        #[arg(long, value_enum, default_value = "text")]
        format: SummaryFormat,
        #[command(flatten)]
        dashboard: dashboard::Options,
    },
    /// Draw the acceptance items or direct Rust module declarations.
    Graph {
        milestone: Option<String>,
        #[arg(long, value_enum, default_value = "tasks")]
        kind: GraphKind,
        /// Rust source file relative to --code for a custom architecture view.
        #[arg(long)]
        entry: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "mermaid")]
        format: GraphFormat,
    },
    /// Read the acceptance report without running tests.
    Report {
        milestone: Option<String>,
        #[arg(long, value_enum, default_value = "markdown")]
        format: ReportFormat,
    },
}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
enum Language {
    En,
    Zh,
}
#[derive(Clone, Copy, ValueEnum)]
enum SummaryFormat {
    Text,
    Json,
}
#[derive(Clone, Copy, ValueEnum)]
enum ReportFormat {
    Markdown,
    Json,
}
#[derive(Clone, Copy, ValueEnum)]
enum GraphKind {
    Tasks,
    Architecture,
}
#[derive(Clone, Copy, ValueEnum)]
enum GraphFormat {
    Mermaid,
    Json,
}

fn main() -> ExitCode {
    run(help::parse()).unwrap_or_else(|error| {
        eprintln!("agent-spec: {error}");
        ExitCode::from(2)
    })
}

fn run(cli: Cli) -> Result<ExitCode> {
    let lang = cli.lang.unwrap_or(Language::En);
    let root = cli.code.canonicalize().map_err(|e| {
        format!(
            "{} {} · {e}",
            lang.text("Cannot open project", "无法打开项目目录"),
            cli.code.display()
        )
    })?;
    if !root.is_dir() {
        return Err(format!(
            "{} {}",
            lang.text("Expected a project directory:", "请选择项目目录"),
            root.display()
        )
        .into());
    }
    let load = |id: Option<String>| spec::Milestone::load(&root, id.as_deref(), cli.lang);
    let verify = matches!(cli.command, Action::Verify { .. });
    match cli.command {
        Action::Init { id, name } => {
            spec::init(&root, &id, name.as_deref().unwrap_or(&id), lang)?;
            println!("{} milestones/{id}.md", lang.text("Created", "已创建"));
            println!(
                "{} milestones/{id}.md{}",
                lang.text("Edit", "编辑"),
                lang.text(
                    " to describe the goal and acceptance criteria.",
                    "，写下目标和验收条件。"
                )
            );
            println!(
                "{} agent-spec status {id}",
                lang.text("Check progress with", "查看进展请运行")
            );
        }
        Action::Verify {
            ael: Some(binary),
            producer,
            format,
            ..
        } => {
            return ael::verify(&root, &binary, producer.as_deref(), format, lang);
        }
        Action::Status {
            format, dashboard, ..
        } if dashboard.enabled => dashboard::run(root, dashboard, format, cli.lang)?,
        Action::Status {
            milestone: None,
            format: SummaryFormat::Text,
            dashboard,
        } => dashboard::overview(root, dashboard, cli.lang)?,
        Action::Verify {
            milestone, format, ..
        }
        | Action::Status {
            milestone, format, ..
        } => {
            let spec = load(milestone)?;
            let view = evidence::read(&root, &spec, verify)?;
            match format {
                SummaryFormat::Json => println!("{}", serde_json::to_string_pretty(&view)?),
                SummaryFormat::Text => {
                    present::print(&view, cli.lang.unwrap_or(spec.language), false)
                }
            }
            if verify && !view.verified() {
                return Ok(ExitCode::FAILURE);
            }
        }
        Action::Report { milestone, format } => {
            let spec = load(milestone)?;
            let view = evidence::read(&root, &spec, false)?;
            match format {
                ReportFormat::Json => println!("{}", serde_json::to_string_pretty(&view)?),
                ReportFormat::Markdown => {
                    present::print(&view, cli.lang.unwrap_or(spec.language), true)
                }
            }
        }
        Action::Graph {
            milestone,
            kind,
            entry,
            format,
        } => {
            let mut lang = lang;
            let graph = match kind {
                GraphKind::Tasks if entry.is_some() => {
                    return Err(lang
                        .text(
                            "--entry requires --kind architecture",
                            "指定 --entry 时请同时使用 --kind architecture。",
                        )
                        .into());
                }
                GraphKind::Tasks => {
                    let spec = load(milestone)?;
                    lang = cli.lang.unwrap_or(spec.language);
                    graph::tasks(&evidence::read(&root, &spec, false)?)
                }
                GraphKind::Architecture => {
                    let selected = milestone.map(|id| load(Some(id))).transpose()?;
                    graph::architecture(&root, entry.as_deref(), selected.as_ref())?
                }
            };
            match format {
                GraphFormat::Mermaid => print!("{}", graph.mermaid(lang)),
                GraphFormat::Json => println!("{}", serde_json::to_string_pretty(&graph)?),
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}
