# Agent instructions for full task contracts

Use these instructions with [the full CLI](full-cli.md) when a project maintains
`specs/` and `knowledge/`. Ordinary [milestones](../README.md) only need the default CLI.

## Part 1: Tool-First Workflow

### Core Mental Model

**Review point displacement**: Human attention moves from "reading code diffs" to "writing contracts".

```
Traditional:  Write Issue (10%) → Agent codes (0%) → Read diff (80%) → Approve (10%)
agent-spec:   Write Contract (60%) → Agent codes (0%) → Read explain (30%) → Approve (10%)
```

### Quick Reference

| Command | Purpose | When to Use |
|---------|---------|-------------|
| `agent-spec-full init` | Scaffold new spec | Starting a new task |
| `agent-spec-full contract <spec>` | Render Task Contract | Before coding - read the execution plan |
| `agent-spec-full lint <files>` | Spec quality check | After writing spec |
| `agent-spec-full lifecycle <spec> --code .` | Full lint + verify pipeline | After edits - main quality gate |
| `agent-spec-full guard --spec-dir specs --code .` | Repo-wide check | Pre-commit / CI - all specs at once |
| `agent-spec-full explain <spec> --format markdown` | PR-ready review summary | Contract Acceptance |
| `agent-spec-full explain <spec> --history` | Execution history | See retry count |
| `agent-spec-full stamp <spec> --dry-run` | Preview git trailers | Traceability |
| `agent-spec-full verify <spec> --code .` | Raw verification only | Verify without lint gate |
| `agent-spec-full resolve-ai <spec> --decisions <file>` | Merge AI decisions | Caller mode |
| `agent-spec-full requirements graph --gate` | Validate KLL requirements and dependency graph | After importing PRD/issue requirements |
| `agent-spec-full requirements transition <ID> --to accepted` | Explicit human governance transition | Accepting/rejecting a proposed requirement |
| `agent-spec-full requirements status <ID>` | Three-axis report: governance / execution / liveness with spec evidence | "Where is REQ-X?" in one command |
| `agent-spec-full requirements export --out requirements.yaml` | YAML projection of confirmed requirements (round-trip fixpoint, `--check` drift gate) | Interop with YAML-world tooling; derived, never source of truth |
| `agent-spec-full requirements supersede <ID> --by <NEW>` | Atomic supersession pair | Replacing an accepted requirement |
| `agent-spec-full knowledge new <kind> <id>` | Scaffold a lint-clean proposal / decision / requirement | Starting any governance artifact — cheaper than hand-writing frontmatter |
| `agent-spec-full knowledge questions <id>` | Emit an artifact's open decision points as structured choices | Before asking the human anything about a proposal or decision |
| `agent-spec-full verify <spec> --emit-questions` | Emit judgment questions for scenarios the machine could not settle | When verification leaves skip/uncertain scenarios needing a human call |
| `agent-spec-full wiki status` | Check stale code live wiki articles | Before broad source reading |
| `agent-spec-full wiki query <text>` | Search tracked live wiki articles | Before opening many source files |
| `agent-spec-full wiki check` | Live wiki lint + worktree status gate | Pre-commit / CI for tracked wiki |
| `agent-spec-full atlas build/tree/query/search/explore/context/flow/impact/affected/refs/impls/status/check` | Rust project graph: scored retrieval, bounded context projection, explainable paths, reverse impact, identity, and freshness | Build before querying; use frozen reads for review and `check` for syn staleness |
| `agent-spec-full atlas benchmark validate/plan/summarize/score` | Validate an offline A/B corpus, compile paired run plans, summarize graded receipts, or score versioned query observations | Use the correctness-first E0/E3 gates; pinned repositories remain opt-in. See `docs/atlas-evaluation.md` |
| `agent-spec-full atlas benchmark agent-plan/agent-gate` | Compile symmetric A/B/C Agent runs and gate complete strict receipts | Real execution is external and opt-in; B/A and C/B are separate promotion candidates. See `docs/atlas-agent-ab-gate.md` |
| `agent-spec-full atlas benchmark serving-plan/serving-gate` | Compile and gate real-repository direct/worker burst trials | The checked template is disabled; fixture D4 receipts cannot approve worker defaults. See `docs/atlas-agent-ab-gate.md` |
| `agent-spec-full atlas provider validate/conformance` | Validate optional external Code Graph manifests and run the F1 producer contract matrix | Use explicit project registration only. A passing fixture receipt proves protocol conformance, not F2 language support. See `docs/code-graph-provider-kit.md` |

### Rust Atlas Workflow

```bash
agent-spec-full atlas build --code . --graph .agent-spec/graph
agent-spec-full atlas search <query> --code . --graph .agent-spec/graph --limit 20
agent-spec-full atlas explore <query> --profile compact --code . --graph .agent-spec/graph --frozen
agent-spec-full atlas context <query> --profile symbol --code . --graph .agent-spec/graph --frozen
agent-spec-full atlas flow --from <symbol> --to <symbol> --code . --graph .agent-spec/graph --frozen
agent-spec-full atlas impact <symbol> --depth 3 --code . --graph .agent-spec/graph --frozen
agent-spec-full atlas affected --worktree --code . --graph .agent-spec/graph --frozen
agent-spec-full atlas status --code . --graph .agent-spec/graph --format json
agent-spec-full atlas check --code . --graph .agent-spec/graph
agent-spec-full atlas daemon start --code . --graph .agent-spec/graph
agent-spec-full atlas daemon status --code . --graph .agent-spec/graph
agent-spec-full atlas daemon service-status --code . --graph .agent-spec/graph
agent-spec-full atlas daemon sync --code . --graph .agent-spec/graph
agent-spec-full atlas daemon stop --code . --graph .agent-spec/graph
```

E1 plan and gate commands are deterministic, but the external drivers are not
run by tests or CI. Agent receipts must include every planned run, including
failures, plus judge/session/trace hashes and complete query metrics. Serving
receipts use a separate non-fixture direct/worker plan. A machine pass still
requires human acceptance before any MCP, B5, or worker default changes.

Atlas builds publish one committed generation. Query and status results pin and
report that generation; build reports expose input-plan hit/miss, touched
shards, edge deltas, bounded working bytes, orphan recovery, and fallback
reason. Healthy zero-change builds do not stage, resolve, validate, or rewrite
authority files. Use `--features`, `--target`, `--cfg`, `--frontier-limit`,
`--batch-size`, and `--working-byte-limit` when the project needs explicit
input/resource identity. Cancellation, overflow, and failed publication leave
the prior generation readable; later builds recover orphan work. Automatic
refresh preserves committed Cargo inputs, and capability changes report an
explicit full-frontier fallback. The optional D3 watcher/daemon persists a
pending watermark and exposes typed `degraded` state. Writer-lock and ordinary
failures have separate bounded retries. Queries hold a reader lease until their
immutable generation read ends; ambiguous leases prevent reclamation. MCP
discovery and no-daemon queries remain deterministic. This runtime never
replaces graph freshness, KLL, or lifecycle authority. See
`docs/atlas-incremental-builds.md` and `docs/atlas-live-runtime.md`.

D4 query workers remain disabled by default. For explicit concurrency, start
the daemon with `--query-workers 2`, inspect `daemon service-status`, and use
`atlas context --execution worker`. Queue, deadline, memory, cancellation,
panic, circuit, fallback, generation, and lease state must remain typed in the
response receipt. Worker mode cannot repair stale graph authority. See
`docs/atlas-concurrent-query-serving.md`.

`atlas build --scip <index> --dynamic-dispatch` opt-in enriches resolved trait
method calls with at most 64 sorted implementation candidates. It preserves the
exact declaration edge and marks the inferred edge unresolved,
`bounded-candidates`, and `dispatch: trait`; see
`docs/atlas-dynamic-dispatch.md`.

MIR is opt-in. Build the binary with Cargo feature `mir`, then pass exactly one
of `atlas build --mir <overlay.json>` or `--mir-driver <absolute-binary>`.
Failures degrade with `mir-extraction-failed`, clear old MIR facts, and preserve
the syn plus optional SCIP graph. The repository ships the versioned consumer
protocol and fixed-argv driver adapter; it does not bundle an official
`rustc_public` producer binary. See `docs/atlas-mir-overlay.md`.

Build the derived graph before querying. `status` reports recorded/current graph
identity and independent syn, SCIP, and MIR freshness; syn fresh does not make a
SCIP or MIR layer fresh. `check` preserves the syn stale-file gate. Rebuild with
`atlas build` after `atlas-schema-mismatch` or any `atlas-query-index-*`
diagnostic. A worktree mismatch or stale available semantic layer blocks
definitive provider, binding, lifecycle-symbol, and typed trace evidence.

`explore` has fixed compact/deep budgets of 8/32/48/8/4/20/16,000 and
16/96/160/20/12/40/24,000 for seeds, nodes, edges, paths, excerpts, excerpt
lines, and serialized bytes. Source excerpts require a current hash matching
the graph metadata. `flow` keeps found, no-path, capability-unavailable,
truncated, unknown-endpoint, and ambiguous-endpoint distinct. A fresh
disconnected flow can add bounded `runtime_boundaries` for async tasks,
channels, callback registries, reflection, and framework routes. Treat them as
heuristic query hints, never graph facts or binding/lifecycle/archive evidence;
see `docs/atlas-runtime-boundaries.md`. `affected`
accepts exactly one explicit, stdin, staged, worktree, or commit-range input and
never infers tests or coverage from filenames.

`atlas context` separates retrieval from projection. Select exactly one
`symbol`, `flow`, `architecture`, or `impact` profile. Treat candidate scores,
omission manifests, source slices, continuations, and receipts as derived graph
views, never KLL truth. Execute continuation argv literally and retain
`--expect-graph`; do not invent a hidden cursor. Required evidence overflow,
stale source, graph mismatch, and unknown cursor are typed failures. See
`docs/atlas-query-context.md` for budgets and receipt fields.

MCP Atlas reads are frozen and read-only. `atlas_search` is omitted from the
default MCP tool list; set `AGENT_SPEC_MCP_ATLAS_SEARCH=1` when starting
`agent-spec-full mcp` to list it. `atlas_explore` is unavailable unless
`AGENT_SPEC_MCP_ATLAS_EXPLORE=1`; the default MCP surface stays unchanged while
real Agent A/B remains pending. `atlas_context` requires
`AGENT_SPEC_MCP_ATLAS_CONTEXT=1`; its concurrent daemon route additionally
requires `AGENT_SPEC_MCP_ATLAS_QUERY_MODE=worker`. The graph, index, and bindings remain derived
working data, while KLL truth remains in `knowledge/`.

External Code Graph providers are also opt-in. Validate their strict manifest
and project registration before conformance. Extraction providers may publish
provider-scoped nodes, containment, and basic references; semantic enrichers
may only add evidence-bearing edges or query hints against an explicit base
graph fingerprint. Never treat stale, partial, wrong-worktree, timed-out,
cancelled, or oversized output as an empty fresh graph. The checked-in F1
fixture proves the adapter protocol only and does not implement F2.

### KLL Requirements Intake

Use this when raw PRD/issue material needs to become executable, verifiable,
traceable agent-spec work:

```bash
agent-spec-full requirements import --from docs/prd.md --out knowledge/requirements
agent-spec-full requirements import --from requirements.yaml --out knowledge/requirements
agent-spec-full lint-knowledge --knowledge knowledge --gate
agent-spec-full requirements graph --knowledge knowledge --format json --gate
agent-spec-full requirements work-units --knowledge knowledge --out .agent-spec/work_units.json
agent-spec-full requirements draft-specs --knowledge knowledge --out specs/generated
```

Imported candidates carry `status: proposed`; a human accepts them with
`requirements transition <ID> --to accepted` before work units become ready —
missing status fails the governance gate.

### Walking the pipeline forward

Governance flows `proposal → decision → requirement → contract`, one exit per
layer, with `knowledge/standards/operational/id-registry.md` as the authority
for which prefix lives where. Scaffold each artifact instead of hand-writing
frontmatter:

```bash
agent-spec-full knowledge new proposal LEP-002 --title "Some Debate"
agent-spec-full knowledge new decision ADR-003 --title "Some Ruling"
agent-spec-full knowledge new requirement REQ-SOME-THING --title "Some Thing"
```

Do NOT write a task contract without `satisfies: [REQ-*]` when the workspace
has a requirements corpus: `lint-knowledge --gate` reports it as `orphan-spec`,
alongside `dependency-kind-mismatch` (an `ADR-*` id under a requirement's
`## Dependencies` belongs in `## Source Trace`) and `produces-link-integrity`
(an accepted proposal's produced decision must link back). The gate also
carries the requirement graph and plan diagnostics, so a dangling `satisfies:`
edge fails there rather than silently in a separate command.

### Decision points

When something needs a human, emit it as a structured question rather than
improvising the phrasing:

```bash
agent-spec-full requirements questions --format json          # ambiguity a lint found
agent-spec-full knowledge questions LEP-002 --format json     # unresolved questions, alternatives
agent-spec-full verify <spec> --code . --emit-questions --format json
```

Each question carries `kind`, `prompt`, `source`, and `options`; the payload is
wrapped in an envelope with `envelope_version`. Draft candidates yourself from
the source text and hand them back with `requirements questions --options
<file>` — the CLI validates shape (at most four, each with a label and a
one-sentence description) and never authors a candidate. An empty `options`
list is correct when nothing can be grounded; the free-form answer path always
remains. Do not present a candidate as the answer: only a human-confirmed
choice changes KLL truth.

Answers to `--emit-questions` convert directly into the decisions JSON that
`resolve-ai` consumes. A human-settled scenario records the judgment's class
(`source: human`), verdict, reasoning, and an evidence digest — never an
identity, per ADR-001. Never add `actor`, `authority`, `approval`, or `policy`
fields to any core output; a mechanical check rejects them.

`requirements import` consumes explicit `<!-- agent-spec:requirement ... -->`
Markdown blocks, or the constrained YAML dialect when the source ends in
`.yaml`/`.yml` (see `docs/intent-compiler/yaml-frontend-v1.md`). It never
interprets raw prose. Marked blocks need
blocks with `id` and `title`. The generated draft specs include
`satisfies: [REQ-*]` and placeholder `pending_...` test selectors; lifecycle is
expected to fail until those selectors are replaced with real tests.

### Code Live Wiki

agent-spec can maintain a repo-local code live wiki from code, KLL artifacts,
Task Contracts, docs, archive summaries, and lifecycle trace evidence. The
default location is `.agent-spec/wiki`.

```bash
agent-spec-full wiki init --code . --wiki .agent-spec/wiki
agent-spec-full wiki seed --code . --wiki .agent-spec/wiki
agent-spec-full wiki seed --code . --wiki .agent-spec/wiki --check
agent-spec-full wiki status --code . --wiki .agent-spec/wiki
agent-spec-full wiki query "intent compiler" --wiki .agent-spec/wiki
agent-spec-full wiki inspect src/spec_wiki/live.rs --code . --wiki .agent-spec/wiki
agent-spec-full wiki inventory --code . --format json
agent-spec-full wiki inventory --code . --format mermaid
agent-spec-full wiki project-map --code . --wiki .agent-spec/wiki --format json --out .agent-spec/wiki/architecture/project-map.json
agent-spec-full wiki project-map --code . --wiki .agent-spec/wiki --format mermaid --out .agent-spec/wiki/architecture/project-map.mmd
agent-spec-full wiki inspect-project brain-rs --code . --wiki .agent-spec/wiki --format text
agent-spec-full wiki index --wiki .agent-spec/wiki
agent-spec-full wiki lint --code . --wiki .agent-spec/wiki
agent-spec-full wiki check --code . --wiki .agent-spec/wiki
agent-spec-full wiki meta update --code . --wiki .agent-spec/wiki
```

Wiki pages are tracked agent working memory under `.agent-spec/wiki/**`, not
KLL truth and not published docs. Keep `.agent-spec/runs`, `.agent-spec/trace`,
temporary files, and other runtime state ignored. Each article declares
`source_files`; `wiki status` reports stale pages when those files change,
including dirty, staged, and untracked worktree changes. Run `wiki query` before
broad source reading and `wiki inspect <path>` to list related wiki pages, KLL
requirements, and task specs.

`wiki seed` creates focused draft module, concept, and decision pages without
overwriting maintained articles. `wiki inventory` emits Rust architecture inventory
and module graphs when Cargo metadata is available. `wiki check` combines index
freshness, lint, and current worktree stale status; in CI clean checkouts it is
the tracked wiki structure gate: `agent-spec-full wiki check --code .
--wiki .agent-spec/wiki`. Old wiki content should move into a `learnings/` or
`archive/` summary with source links rather than being deleted abruptly.
Non-goals: no built-in LLM long-form generation, no web UI, and no replacement
for `knowledge/`.

#### Cross-Project Wiki

Use project articles when the main repository depends on another important
project. Project articles live under `.agent-spec/wiki/projects/*.md` and use
stable `project_id` values. Use flow articles under `.agent-spec/wiki/flows/*.md`
to document working mechanisms and data flow between projects.
Project and flow articles must be regular Markdown files; symlinks are rejected
so discovery, copying, and stale checks use one deterministic file boundary.
Every field shown in the examples is required and non-empty. Invalid
frontmatter lines, duplicate keys, and incomplete articles fail project-map
validation instead of producing partial architecture records.

`source_files` stay repo-local and participate in stale article checks.
`external_sources` record outside project paths, URLs, or repo identifiers as
evidence labels; agent-spec performs no external repository scan by default.

Project article example:

```md
---
title: "brain-rs"
type: external-project
project_id: brain-rs
repo: rust-agents/brain-rs
role: "Context provider"
interfaces: [cli, json]
protocols: [stdio]
status: active
source_files:
  - src/integration/brain.rs
external_sources:
  - https://example.invalid/rust-agents/brain-rs
---
# brain-rs
```

Flow article example:

```md
---
title: "agent-spec to brain-rs context flow"
type: project-flow
flow_id: agent-spec-to-brain
projects:
  - agent-spec
  - brain-rs
kind: calls
protocols: [stdio, json]
requirements:
  - REQ-CROSS-PROJECT-WIKI
specs:
  - specs/task-cross-project-wiki.spec.md
source_files:
  - src/integration/brain.rs
external_sources:
  - https://example.invalid/rust-agents/brain-rs/src/lib.rs
---
# agent-spec to brain-rs context flow
```

The `projects` list is ordered; each adjacent pair becomes a directed edge.
`requirements` and `specs` resolve inside the current repository. Put paths,
URLs, and repository identifiers from outside the current repository in
`external_sources` only.

The `wiki project-map` command builds project-map JSON or Mermaid output under
`.agent-spec/wiki/architecture/`. The maintained truth remains the project
articles and flow articles; `project-map.json` and `project-map.mmd` are derived
artifacts. Use `wiki inspect-project <project-id>` to list the project article,
related flows, protocols, requirements, specs, and external source labels.
`wiki lint` and `wiki check` also require both derived artifacts to match the
maintained articles exactly.

### The Seven-Step Workflow

1. **Human writes Task Contract** — structured spec with Intent, Decisions, Boundaries, Completion Criteria
2. **Quality gate** — `agent-spec-full lint specs/task.spec --min-score 0.7`
3. **Agent reads Contract** — `agent-spec-full contract specs/task.spec`
4. **Agent self-checks with lifecycle** — retry loop until all scenarios pass
5. **Guard gate** — `agent-spec-full guard --spec-dir specs --code .` (pre-commit / CI)
6. **Contract Acceptance** — `agent-spec-full explain specs/task.spec --format markdown` (human reviews)
7. **Stamp and archive** — `agent-spec-full stamp specs/task.spec --dry-run`

### Retry Protocol

When `lifecycle` fails:

1. Run: `agent-spec-full lifecycle <spec> --code . --format json`
2. Parse JSON output, find each scenario's `verdict` and `evidence`
3. For `fail`: the bound test ran and failed — read evidence, fix code
4. For `skip`: test not found — check `Test:` selector matches a real test name
5. For `uncertain`: AI verification pending — review manually or enable AI backend
6. **Fix code based on evidence. Do NOT modify the spec file.**
7. Re-run lifecycle
8. After 3 consecutive failures on the same scenario, stop and escalate to the human

### Verdict Interpretation

| Verdict | Meaning | Action |
|---------|---------|--------|
| `pass` | Scenario verified | No action needed |
| `fail` | Scenario failed verification | Read evidence, fix code |
| `skip` | Test not found or not run | Add missing test or fix selector |
| `uncertain` | AI stub / manual review needed | Review manually or enable AI backend |

**Key rule: `skip` != `pass`**. All four verdicts are distinct.

### Change Set Options

| Flag | Behavior | Default |
|------|----------|---------|
| `--change <path>` | Explicit file/dir for boundary checking | (none) |
| `--change-scope staged` | Git staged files | guard default |
| `--change-scope worktree` | All git working tree changes | (none) |
| `--change-scope jj` | Jujutsu VCS changes | (none) |
| `--change-scope none` | No change detection | lifecycle/verify default |

### AI Verification: Caller Mode

When `--ai-mode caller` is used, the calling Agent acts as the AI verifier:

**Step 1**: `agent-spec-full lifecycle specs/task.spec --code . --ai-mode caller --format json`
- Output includes `"ai_pending": true` and `"ai_requests_file"` if scenarios need AI review

**Step 2**: Read pending requests, analyze each scenario, write decisions JSON, then merge:
```bash
agent-spec-full resolve-ai specs/task.spec --code . --decisions decisions.json
```

### Common Errors

| Error | Cause | Solution |
|-------|-------|----------|
| Guard reports N specs failing | Specs have lint or verify issues | Run `lifecycle` on each failing spec |
| `skip` verdict | Test selector doesn't match | Check `Test:` / `Filter:` in spec |
| Quality score below threshold | Lint warnings | Fix vague verbs, add quantifiers |
| Boundary violation | Changed file outside allowed paths | Update Boundaries or revert change |
| Agent keeps failing | Criteria too vague or strict | Improve Completion Criteria |

---

## Part 2: Authoring Workflow

### Spec File Structure

```spec
spec: task           # Level: org, project, task
name: "Task Name"
inherits: project    # Parent spec (optional)
tags: [feature, api]
---

## Intent
One focused paragraph: what to do and why.

## Decisions
- Specific fixed technical choices (tech, version, params)

## Boundaries

### Allowed Changes
- src/module/**
- tests/**

### Forbidden
- Do not add new dependencies
- Do not modify existing public API

## Out of Scope
- Feature X (deferred to next task)

## Completion Criteria

Scenario: Happy path
  Test: test_happy_path
  Given precondition
  When action
  Then expected result

Scenario: Error path 1
  Test: test_error_case
  Given error condition
  When action
  Then error response
```

### Section Reference

| Section | Chinese Header | English Header | Purpose |
|---------|---------------|----------------|---------|
| Intent | `## 意图` | `## Intent` | What to do and why |
| Constraints | `## 约束` | `## Constraints` | Must / Must NOT rules |
| Decisions | `## 已定决策` / `## 决策` | `## Decisions` | Fixed technical choices |
| Boundaries | `## 边界` | `## Boundaries` | Allowed / Forbidden / Out-of-scope |
| Acceptance Criteria | `## 验收标准` / `## 完成条件` | `## Acceptance Criteria` / `## Completion Criteria` | BDD scenarios |
| Out of Scope | `## 排除范围` | `## Out of Scope` | Explicitly excluded items |

### BDD Step Keywords

| English | Chinese | Usage |
|---------|---------|-------|
| `Given` | `假设` | Precondition |
| `When` | `当` | Action |
| `Then` | `那么` | Expected result |
| `And` | `并且` | Additional step |
| `But` | `但是` | Negative additional step |

### Test Selector Patterns

Simple: `Test: test_name`

Structured:
```spec
Test:
  Filter: test_specific_name
```

Chinese equivalents:
```spec
测试: test_name

测试:
  过滤: test_specific_name
```

### Key Authoring Rules

1. **Exception scenarios >= happy path scenarios** — forces edge-case thinking upfront
2. **Every scenario must have a `Test:` selector** — required for mechanical verification
3. **Decisions must be specific** (tech, version, params) — Agent shouldn't choose technology
4. **Boundaries must have path globs** — enables mechanical enforcement
5. **Use deterministic wording** — "returns 201" not "should return 201"
6. **Lint score >= 0.7** before handing to Agent

### Three-Layer Inheritance

```
org.spec(.md) → project.spec(.md) → task.spec(.md)
```

Constraints and decisions inherit downward. Both `.spec` and `.spec.md` extensions are supported; `.spec.md` is preferred for new files (enables Markdown preview in editors and GitHub).

### Conventions

- Task specs live in `specs/`
- Roadmap specs go in `specs/roadmap/`, promote to `specs/` when active
- Verdicts: pass, fail, skip, uncertain — all four are distinct
- **skip ≠ pass**: skipped scenarios block the pipeline

### Intent Compiler Workflow

> Terminology: **Intent Compiler（意图编译器）** is what agent-spec as a whole does. Requirements are the compiler's intermediate representation (IR): intent → structured requirements → Task Contracts. The artifact layer keeps the requirement noun (`agent-spec-full requirements`, `knowledge/requirements/`, `REQ-*`) because it names the IR, not the compiler; historical file stems are unchanged.

For raw PRDs or issues, keep the raw source in `docs/`, import or author stable requirements under `knowledge/requirements/`, then run:

If the source is unstructured prose, use the `agent-spec-intent-compiler` skill to draft human-reviewed Candidate Requirement Block entries first. Those entries must carry source excerpts, confidence, scenarios, and open questions; the CLI imports accepted blocks only and does not silently interpret raw prose.

```bash
agent-spec-full lint-knowledge --knowledge knowledge --gate
agent-spec-full requirements graph --knowledge knowledge --format json --gate
agent-spec-full requirements plan --knowledge knowledge --specs specs --format json --gate
agent-spec-full requirements test-obligations --knowledge knowledge --specs specs --format json --out .agent-spec/test_obligations.json
agent-spec-full requirements worktrees --knowledge knowledge --specs specs --base main --path-prefix ../agent-spec-worktrees --out .agent-spec/worktrees.json
agent-spec-full requirements affected --path src/lib.rs --knowledge knowledge --specs specs --out .agent-spec/intent-impact.json
agent-spec-full requirements affected-bundle --impact .agent-spec/intent-impact.json --knowledge knowledge --out .agent-spec/affected-bundle.json
agent-spec-full requirements affected-record --impact .agent-spec/intent-impact.json --bundle .agent-spec/affected-bundle.json --quality-outcomes .agent-spec/quality-outcomes.json --run-id "$RUN_ID" --timestamp "$TIMESTAMP"
agent-spec-full requirements replay REQ-123 --format text
agent-spec-full requirements explain-failure REQ-123 --format json
agent-spec-full requirements trace-graph REQ-123 --format mermaid
agent-spec-full requirements questions --knowledge knowledge --specs specs --format json
agent-spec-full archive --spec-dir specs --archive-dir .agent-spec/archive/specs --summary knowledge/context/spec-archives.md --run-log-dir . --dry-run
```

`affected-record` only records existing artifacts. It does not run Atlas,
tests, quality providers, skills, or models. The optional quality outcomes file
is a JSON array of `{provider_id, outcome, summary}` records; reuse the
lifecycle `run_id` so v2 trace evidence merges into the same ledger file.
Repeated partial recording preserves existing bundle and quality evidence;
conflicting immutable evidence for one run is rejected.

The CLI is deterministic. Use AI only to draft candidate KLL requirements or ask reverse interview questions generated by `requirements questions`; human-reviewed KLL artifacts remain the source of truth. `requirements affected` consumes a fresh provider graph and reports typed binding, obligation, worktree, and VCS gaps; generated selector slugs remain candidates unless the Task Contract contains an explicit selector. `affected-bundle` applies the risk A/B/C evidence policy and retains executable provider configuration. `affected-record` stores already-produced artifacts and normalized quality outcomes in trace ledger v2. Requirement replay and trace graph are evidence replay and never rerun providers, tools, skills, or models. V1 ledgers remain readable with an explicit `affected-trace-missing` gap.

Treat compiler roots as trust boundaries: unsafe ids, malformed or duplicate frontmatter, a missing root, a directory-kind mismatch, and symlinked compiler inputs are blocking errors. `requirements plan` contains first-class requirement, work-unit, and spec nodes with explicit `satisfies` and `spec_depends` edges.

For agent-spec's own development, dogfood the same compiler workflow before relying on fixture examples: create or update the repository KLL requirement, keep the task spec's `satisfies:` link current, run `requirements plan --gate`, run lifecycle, and confirm replay/trace-graph can walk from requirement to evidence.

QA class gates and state-machine lint apply before implementation. Completed specs should be archived out of the active specs scan set after contract acceptance. Run `agent-spec-full archive --run-log-dir . --dry-run` first, review the compressed summary, then archive only specs tagged `done` or `completed` whose latest lifecycle evidence is still passing. Missing, failing, name-only, or stale lifecycle evidence blocks archive application and appears as an archive diagnostic. Passing archive evidence must match the current canonical spec path and content fingerprint; all archive targets are preflighted before any source is moved.

### Documentation Engineering

agent-spec adopts Lore-style documentation engineering for human-facing docs:
doc types, canon, operational checklists, and docs lint tooling. Use `docs/`
for reader-facing prose and `knowledge/` for machine-consumable truth. Run
`bash scripts/docs-lint.sh` before publishing substantial documentation changes.
KLL gates and docs gates are complementary: docs gates check readability,
structure, English prose style, Chinese project style, and links with Harper,
agent-docs Chinese docs lint, markdownlint, and lychee; KLL/spec
gates check traceability and behavior. Treat these checks as pre-publish review
for substantial documentation changes. CI uses `--external required --harper-advisory`
so Harper, markdownlint, and lychee must all run.
