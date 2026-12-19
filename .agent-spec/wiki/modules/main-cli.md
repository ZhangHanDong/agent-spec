---
title: "Main CLI"
type: module
source_files:
  - src/milestone
  - docs/dashboard.md
  - tests/dashboard.rs
  - tests/dashboard.cjs
  - skills/agent-spec/SKILL.md
  - skills/agent-docs/SKILL.md
  - crates/contract-tools/Cargo.toml
  - install-skills.sh
  - tests/onboarding.rs
  - src/test_summary.rs
  - src/main.rs
  - src/atlas_daemon.rs
  - src/atlas_agent_eval.rs
  - crates/rust-atlas/src/context.rs
tags:
  - cli
  - commands
status: draft
---

# Main CLI

## Role

The default installer ships one `agent-spec` skill and the five-command CLI.
`--atlas`, `--formal` and `--docs` select optional tools. `--docs-only` installs
the documentation skill and command without a Rust build. With an existing
CLI, `--skills-only` copies the entry skill and optional formal guidance.
For an existing
contract, consult `skills/agent-spec-tool-first/SKILL.md` in this repository
and build `agent-spec-full` with `cargo build --locked --features full`.

`src/milestone/main.rs` dispatches init, verify, status, graph and report. `src/main.rs`
dispatches the optional full toolset through `agent-spec-full`. Use `guard --format
json` for single-run contract reviews.

Reports put the original goal and open work ahead of the expandable test
evidence. The goal heading selects the display language. Changing `--lang`
leaves authored text, manual decisions and JSON evidence intact.

Install the stable CLI with `cargo install --locked agent-spec`.
Plain `status` shares the dashboard source reader, skips architecture discovery
and server startup, and guides new users when there are no sources. A selected
milestone and the single-milestone JSON path retain their original scope.
`status --dashboard` aggregates milestones, Markdown checklists and task JSON
for one or more projects. It listens on loopback unless the caller requests
`--output` or `--format json`. The architecture view reads direct Rust module
declarations, explicit sibling imports and optional JSON dependency lists.
Use Atlas for deeper analysis. See `docs/dashboard.md` for source discovery,
status meanings and the scope of an exported snapshot.

When `status --help` lists `--roadmap`, a plan groups tasks by delivery phase.
The resolver uses selected projects and loaded checklists. It reports ambiguous
project names and unreadable milestone sources before counting a delivery.
Manual checks shared across tasks leave unfinished manual-only tasks open.

In 2.0, `--example DIR` adds an isolated entry to the same
dashboard. The JSON response separates `examples` from `projects`. Switching
views and exporting a selection never combines the two.

For a local AEL review, use `--ael-report FILE` to select a specific report.
The language selector in the header changes how rules and checks are displayed.
`src/milestone/dashboard/assurance-text.json` pairs reviewed wording with the
original properties. `tests/dashboard.cjs` checks the rendered page and
`tests/dashboard.rs` checks the CLI's offline payload and language settings.

Milestone checks resolve test paths in each Cargo target. Conditional declarations
with the same path are ambiguous even if only one alternative has a binding.
An explicit `verify --ael <BINARY>` uses the AEL assurance plan in place of
Markdown. The runner shares Cargo resolution and batching across both paths.
AEL judges scoped evidence and keeps control over spec and lockfile changes.
An explicit `--producer` reads the assurance plan on stdin. Its version 1
bundle goes to the same AEL gate as the Rust results. File anchors and
method names in the specification never select an executable.
For an AEL delivery review, retain the complete report and distinguish
the selected task's results from project-wide critical gaps. Ordinary
test failures retain `fail` in the local result and supply `inconclusive`
evidence to AEL.

Full CLI dispatch and text/JSON formatting entrypoint. Atlas `flow`
always emits JSON and accepts no `--format` flag; disconnected results may
include bounded `runtime_boundaries` while preserving the existing flow state.

`atlas context <query> --profile symbol|flow|architecture|impact` is an
additive CLI surface over the B5 library pipeline. It supports graph-pinned
`--after` continuation, explicit byte/relevance limits, failure evidence,
frozen reads, and finalized JSON byte receipts. It does not alter `explore` or
the default MCP tool list.

## Maintenance

Update this page when any listed `source_files` change in a way that alters the project understanding an agent should reuse.

Atlas D2 adds deterministic build flags for input identity, frontier size,
batch size, and working bytes; command dispatch ownership remains here.

Atlas D3 adds `atlas daemon start|serve|status|sync|stop`. The optional watcher
persists a pending watermark and typed `degraded` state; queries use a reader
lease and preserve no-daemon behavior. Live runtime state is derived and never
replaces graph freshness, KLL, or lifecycle authority.

Atlas B5 was reviewed here; command dispatch exposes context compilation only
through CLI/library until E1 evaluates any default-surface promotion.

Atlas E1 adds `agent-plan`, `agent-gate`, `serving-plan`, and `serving-gate`
under `atlas benchmark`. Blocked but structurally valid gates write their
receipt before returning non-zero. The CLI never launches a real Agent; the
separate opt-in runners own that explicit boundary.
