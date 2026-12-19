---
title: "Patterns"
type: patterns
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
# Patterns

Use `status` for the human project overview. For scripts, keep one milestone
and the complete workspace as distinct JSON queries. No inferred task or
assurance status can count as an observed test pass.

The public command reports outcomes in the reader's language. The JSON
contract keeps original text, verdicts and test locations. The reviewed
Markdown milestone remains the source for goals and human decisions.

Resolve roadmap tasks by stable IDs. Status markers and display order
do not change identity. If a failed read could hide another matching key,
keep the task open until its evidence can be resolved unambiguously.

Count checklist completion separately from acceptance. The dashboard labels
external confirmations, reads current receipts for native checks and keeps
items visible when evidence expires. The file watcher refreshes this
view without invoking `verify`.

An obligation ID is local to its claim. The dashboard matches the original
property as well as the claim and ID before showing a bilingual explanation.
Unrecognized properties keep their original text. AEL owns the verdict.

The optional AEL producer reads the assurance revision before executing tests.
Only declared native checks receive observations. Store results and bundles by
content hash outside the spec and return them to AEL with the same build context.

Reviewed for Atlas D2: the generation, input-plan, and incremental modules
follow deterministic JSON and typed-failure patterns. Batch phases stream
shards, while source, graph, and overlay bytes are checked before publication;
post-commit queue cleanup remains warning-only and recoverable.

Reviewed for Atlas D3: persisted watermarks, typed runtime states, advisory
leases, bounded retries, and strict loopback protocol parsing reuse those
deterministic JSON and fail-closed patterns.

Reviewed for Atlas B5: retrieval and projection are separate deterministic
stages. Stable evidence ids and graph-pinned continuation argv explain
retrieval, relevance, policy, and byte loss without hidden cursor state.

Reviewed for Atlas E1: experiment, plan, receipt, and gate are separate strict
schemas. Structural completeness precedes correctness, and correctness
precedes baseline-MAD efficiency comparison.

Reviewed for Atlas F1: provider manifest, registration, process response,
projection artifact, and conformance receipt stay separate. Host validation and
atomic publication precede any use as derived code evidence.

For milestones, bind claims to declared Rust test targets, run exact names once per
target, then read one local receipt for progress and review. Keep structural checks and
observed test outcomes distinct. When two conditional declarations share a test
path, the test harness cannot identify which declaration ran.
