//! A read-only status view. Only CLI arguments select files or projects.
mod assurance;
mod server;
mod sources;
mod watch;

use super::{Language, Result, SummaryFormat};
use clap::Args;
pub(super) use sources::overview;
use sources::{Snapshot, Workspace};
use std::fs::File;
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Args)]
pub struct Options {
    /// Show all milestones and task lists on localhost. Use --format json for a single read.
    #[arg(long = "dashboard", id = "dashboard", conflicts_with = "milestone")]
    pub enabled: bool,
    /// Include another project root in the dashboard. Repeat to add more.
    #[arg(long, requires = "dashboard", value_name = "DIR")]
    project: Vec<PathBuf>,
    /// Show an example separately from workspace totals. Reads dashboard.json and ael.*.json too.
    #[arg(
        long,
        requires = "dashboard",
        value_name = "DIR",
        conflicts_with = "output"
    )]
    example: Vec<PathBuf>,
    /// Also read a Markdown checklist or JSON task list relative to --code. Repeatable.
    #[arg(long, requires = "dashboard", value_name = "FILE")]
    tasks: Vec<PathBuf>,
    /// Read a final AEL report or delivery JSON relative to --code. Repeatable.
    #[arg(long, requires = "dashboard", value_name = "FILE")]
    ael_report: Vec<PathBuf>,
    /// Build a shareable snapshot. Omit logs and implicit AEL inputs, fail on read errors.
    #[arg(long, requires = "output")]
    publish: bool,
    /// Group tasks and existing evidence by delivery phase (project-relative JSON).
    #[arg(long, requires = "dashboard", value_name = "FILE")]
    roadmap: Option<PathBuf>,
    /// Rust entry for the primary project's architecture, relative to --code.
    #[arg(long, requires = "dashboard", value_name = "FILE")]
    entry: Option<PathBuf>,
    /// Write a self-contained HTML snapshot to a new file or - for stdout.
    #[arg(
        long,
        requires = "dashboard",
        value_name = "FILE",
        conflicts_with = "port"
    )]
    output: Option<PathBuf>,
    /// Listen at this loopback port. By default the operating system chooses one.
    #[arg(long, requires = "dashboard")]
    port: Option<u16>,
}

pub fn run(
    root: PathBuf,
    args: Options,
    format: SummaryFormat,
    lang: Option<Language>,
) -> Result<()> {
    let workspace = Workspace::new(root, &args, lang)?;
    if matches!(format, SummaryFormat::Json) {
        if args.port.is_some() || args.output.is_some() {
            return Err("--format json cannot be combined with --port or --output".into());
        }
        println!("{}", serde_json::to_string_pretty(&workspace.read())?);
    } else if let Some(path) = args.output {
        let mut snapshot = workspace.read();
        if args.publish {
            snapshot.prepare_publication()?;
        }
        let page = html(&snapshot, false)?;
        if path.as_os_str() == "-" {
            io::stdout().lock().write_all(page.as_bytes())?;
        } else {
            File::create_new(&path)
                .map_err(|e| format!("{}: {e}", path.display()))?
                .write_all(page.as_bytes())?;
            println!(
                "{} {}",
                snapshot.language.text("Saved", "已保存"),
                path.display()
            );
        }
    } else {
        server::serve(&workspace, args.port.unwrap_or(0))?;
    }
    Ok(())
}

fn html(snapshot: &Snapshot, live: bool) -> Result<String> {
    // Substitute project text last. Even a literal </script> stays inside the JSON.
    let data = serde_json::to_string(snapshot)?.replace('<', "\\u003c");
    Ok(include_str!("page.html")
        .replace("{{lang}}", snapshot.language.text("en", "zh-CN"))
        .replace("{{live}}", if live { "true" } else { "false" })
        .replace("{{connect}}", if live { "'self'" } else { "'none'" })
        .replace(
            "{{ael-text}}",
            &include_str!("assurance-text.json").replace('<', "\\u003c"),
        )
        .replace(
            "{{style}}",
            concat!(
                include_str!("style.css"),
                "\n",
                include_str!("assurance.css")
            ),
        )
        .replace(
            "{{script}}",
            concat!(
                include_str!("import.js"),
                "\n",
                include_str!("assurance.js"),
                "\n",
                include_str!("app.js")
            ),
        )
        .replace("{{data}}", &data))
}
