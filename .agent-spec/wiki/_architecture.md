---
title: "Architecture"
type: architecture
source_files:
  - Cargo.lock
  - Cargo.toml
  - build.rs
  - crates/code-graph-provider/Cargo.toml
  - crates/code-graph-provider/src/lib.rs
  - crates/contract-tools/Cargo.toml
  - crates/contract-tools/tests/guard.rs
  - crates/rust-atlas/Cargo.toml
  - crates/rust-atlas/src/context.rs
  - crates/rust-atlas/src/lib.rs
  - src/atlas_agent_eval.rs
  - src/main.rs
  - crates/rust-atlas/src/main.rs
  - crates/rust-atlas/tests/standalone.rs
  - src/milestone/main.rs
  - src/milestone/dashboard
  - tests/book.rs
  - tests/contract_guard_workflow.rs
  - tests/dashboard.rs
  - tests/doc_engineering.rs
  - tests/milestone.rs
  - tests/onboarding.rs
---
# Architecture

- Inventory: [architecture/inventory.json](architecture/inventory.json)
- Workspace diagram: [architecture/workspace.mmd](architecture/workspace.mmd)
- Module diagram: [architecture/modules.mmd](architecture/modules.mmd)
- Project map data: [architecture/project-map.json](architecture/project-map.json)
- Project map diagram: [architecture/project-map.mmd](architecture/project-map.mmd)
- Provider: `rust-cargo`
- Packages: 4
- Dependencies: 34
- Modules: 98
- Module edges: 167

Reviewed for Atlas D2: committed generations change graph publication, not the
workspace package or dependency topology summarized above.

Reviewed for Atlas D3: the optional local daemon adds runtime modules but no
workspace package or external service dependency.

Reviewed for Atlas B5: the context compiler is an additive `rust-atlas` module
and CLI surface. It adds no workspace package, transport, or default MCP tool.

Reviewed for Atlas E1: `src/atlas_agent_eval.rs` is an additive binary-local
evaluation module. It adds no provider/runtime dependency and changes no
default query or MCP topology.

At the 1.2 release the workspace had three packages. The root binary used
the independently publishable F1 provider SDK.

In 2.0 the default executable enters at `src/milestone/main.rs` and has no
workspace crate dependencies. The unpublished `agent-spec-contract-tools`
member owns `src/main.rs`, the build script and optional dependencies on
Rust Atlas and the provider SDK. Its `full` feature builds `agent-spec-full`
with Git provenance from loose or packed branch references.

The project overview in `src/milestone/dashboard/sources/overview.rs` reads
the same bounded sources as the dashboard without starting a listener.
The optional `--roadmap` view groups tasks by phase after the dashboard
loads the selected projects. The plan references existing evidence by
project, milestone and key. These references cannot open new sources.

The CLI package embeds the dashboard HTML, CSS and JavaScript. A single
snapshot supplies the local page, HTML export and JSON output. Live mode
uses `notify` to signal a fresh read. The page can also import task lists
directly in the browser. The AEL view embeds its bilingual descriptions in
the HTML alongside the application. Static pages and live views can switch
languages without contacting a translation service.
