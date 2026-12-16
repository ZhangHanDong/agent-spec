//! The standalone CLI only writes the graph on an explicit build.
use clap::{Parser, Subcommand};
use rust_atlas::{
    BuildOptions, FlowOptions, FlowQuery, ImpactOptions, QueryOptions, SearchOptions,
};
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(
    version,
    about = "Build and query a Rust code graph. Reads use the last published generation."
)]
struct Cli {
    #[arg(long, default_value = ".", global = true)]
    code: PathBuf,
    /// Graph directory, relative to the current directory (default: CODE/.agent-spec/graph).
    #[arg(long, global = true)]
    graph: Option<PathBuf>,
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Create or incrementally refresh the graph.
    Build {
        #[arg(long)]
        full: bool,
        #[arg(long)]
        scip: Option<PathBuf>,
    },
    /// Show graph identity and freshness.
    Status,
    /// Exit nonzero if any Rust file is stale.
    Check,
    /// List modules and symbols.
    Tree,
    /// Rank matching symbols.
    Search {
        query: String,
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Inspect one symbol and its adjacent edges.
    Query { symbol: String },
    /// List references to a symbol.
    Refs { symbol: String },
    /// List implementations of a trait.
    Impls { symbol: String },
    /// Trace a path between two symbols.
    Flow {
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
    },
    /// Find reverse dependencies of a symbol.
    Impact {
        symbol: String,
        #[arg(long, default_value_t = 3)]
        depth: usize,
    },
}

fn print_json(value: impl serde::Serialize) -> Result<(), serde_json::Error> {
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}

fn run(cli: Cli) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let code = &cli.code;
    let graph = &cli.graph.unwrap_or_else(|| code.join(".agent-spec/graph"));
    let read = &QueryOptions { frozen: true };
    match cli.command {
        Action::Build { full, scip } => print_json(rust_atlas::build(
            code,
            graph,
            &BuildOptions {
                full,
                scip_index: scip,
                ..Default::default()
            },
        )?)?,
        Action::Status => print_json(rust_atlas::status(code, graph)?)?,
        Action::Check => {
            let stale = rust_atlas::check(code, graph)?;
            print_json(&stale)?;
            if !stale.is_empty() {
                return Ok(ExitCode::FAILURE);
            }
        }
        Action::Tree => print_json(rust_atlas::tree(code, graph, read)?)?,
        Action::Search { query, limit } => print_json(rust_atlas::search(
            code,
            graph,
            &query,
            &SearchOptions {
                limit,
                frozen: true,
            },
        )?)?,
        Action::Query { symbol } => print_json(rust_atlas::query(code, graph, &symbol, read)?)?,
        Action::Refs { symbol } => print_json(rust_atlas::refs(code, graph, &symbol, read)?)?,
        Action::Impls { symbol } => print_json(rust_atlas::impls(code, graph, &symbol, read)?)?,
        Action::Flow { from, to } => print_json(rust_atlas::flow(
            code,
            graph,
            FlowQuery::Between { from, to },
            &FlowOptions {
                frozen: true,
                ..Default::default()
            },
        )?)?,
        Action::Impact { symbol, depth } => print_json(rust_atlas::impact(
            code,
            graph,
            &symbol,
            &ImpactOptions {
                max_depth: depth,
                frozen: true,
                ..Default::default()
            },
        )?)?,
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    run(Cli::parse()).unwrap_or_else(|error| {
        eprintln!("rust-atlas: {error}");
        ExitCode::from(2)
    })
}
