# agent-spec 2.0

Write the goal, acceptance criteria and references in one Markdown file.
Bind critical behavior to tests. Read what remains open and inspect the
evidence behind each result.

[Website source](docs/index.html) · [Interactive tour / 交互教程](docs/learn.html) ·
[2.0 中文手册](book/src/preface.md) · [目录](book/src/SUMMARY.md) · [Agent skill](skills/agent-spec/SKILL.md) ·
[Progress dashboard / 进度看板](docs/dashboard.md) · [Documentation tools](#write-and-review-documentation)

Try the [interactive examples](docs/learn.html) offline in a browser. Change
the admission rule, inspect the stale receipt, verify the boundary, then
challenge the tests and see why an agent might reach for an optional tool.
The walkthrough simulates the examples locally and never runs your code.

## Start in your own project

Install the stable CLI with Rust and Cargo. If you use 1.x contracts,
read [Upgrading from 1.x](#upgrading-from-1x) before replacing your CLI.

```bash
cargo install --locked agent-spec
agent-spec --version
agent-spec status
```

`status` reads existing milestones, task lists and local AEL reports.
It never runs tests or creates project files. Try `agent-spec status --lang zh`
for Chinese or `agent-spec --lang zh --help` for the command guide. Open
`agent-spec status --dashboard` to follow changes live.

Starting from an empty folder? Run `agent-spec init demo`, edit
`milestones/demo.md` and run `agent-spec status demo`. A checkbox stays
open until a person confirms it. For a checklist alone, put
`- [ ] Review the first release` in `tasks.md` and run `agent-spec status`.
Neither path requires a Cargo project.

## Upgrading from 1.x

Version 2.0.0 changes the default CLI. A normal Cargo installation can
replace the 1.x binary. To try 2.0 alongside it, use a separate install root.

```bash
cargo install --locked --version 2.0.0 --root "$HOME/.agent-spec-v2" agent-spec
"$HOME/.agent-spec-v2/bin/agent-spec" status
```

Keep existing `specs/`, `knowledge/` and historical evidence. Build
[`agent-spec-full`](docs/full-cli.md) from the v2.0.0 checkout for those
contracts and switch the executable name in contract CI. Start new
milestones in `milestones/`. Old approvals are never imported as test passes.
If your shell still reports 1.x, check `command -v agent-spec` and your PATH.

Automation can use `agent-spec status <id> --format json` for a milestone
or `agent-spec status --dashboard --format json` for the complete workspace.

## Try a real milestone

With Rust and Cargo installed, run these commands from a fresh checkout.

```bash
git clone --branch v2.0.0 https://github.com/ZhangHanDong/agent-spec.git
cd agent-spec
cargo build --locked
target/debug/agent-spec verify capacity --code examples/pool
target/debug/agent-spec report capacity --code examples/pool
```

[The entire spec](examples/pool/milestones/capacity.md) fits on one screen.

```markdown
# Pool capacity

## Goal
Limit the pool to eight connections.

## Acceptance
- `eighth` Admit the eighth connection.
- `ninth` Reject the ninth connection.

## References
- [Pool implementation](../src/lib.rs)
```

Both checks pass. In [the Rust code](examples/pool/src/lib.rs), change
`active < 8` to `active <= 8`. Run `status capacity --code examples/pool`
with the same binary to see stale evidence. Run `verify` again and only
`ninth` fails. The report puts the open item first.

```text
Milestone failed · 1/2 confirmed · 1 open

Still open
  Test failed · Reject the ninth connection.

Confirmed outcomes
  Test passed · Admit the eighth connection.
```

Restore the strict comparison and verify again. A human decision, such as
approval of the error message, stays separate from automated checks.

## Track projects in a dashboard

From the project root, read a summary or open the live board.

```bash
agent-spec status
agent-spec status --dashboard
```

To keep demo tasks out of your progress, use `--example`. From the 2.0
checkout, start one dashboard with a separate **Examples** section.

```bash
agent-spec status --dashboard --port 8765 --entry src/milestone/main.rs --example examples/pool
```

Open the printed loopback URL. Use **Examples → pool** to explore the sample
and **Back to workspace** to restore your selection. Only real projects
contribute to workspace totals and exports. Use `--project DIR` to include
another real project. Filter open work across milestones, switch to
the four-stage board, inspect a failing assertion or explore module imports.
The page follows file and receipt changes without running tests.
Press Ctrl+C to stop. Use `--output progress.html` for an offline snapshot.

Projects using Spec Kit, OpenSpec or Kiro task layouts can point `--code` at
their root. Use `--tasks plan.md` for another checklist, or provide a
[JSON task list with dependencies](examples/pool/dashboard.json).
Checkmarks count toward progress. Acceptance needs a current test pass
or an explicit confirmation. The [dashboard guide](docs/dashboard.md)
covers the file formats, evidence and export scope.

The [example roadmap](examples/pool/roadmap.json) groups work by delivery
phase. It links two acceptance criteria and one manual check to a single
task. To try it, stop the server with Ctrl+C and restart it on the same
port with `pool` as the main project.

```bash
agent-spec status --dashboard --port 8765 --code examples/pool --roadmap roadmap.json --ael-report ael.sample.json
```

### AEL assurance and automatic publication

In the workspace, select **Examples → pool → AEL assurance** to inspect
a stale record and a missing check. In the roadmap above, select
**AEL assurance** directly. Use `--ael-report FILE` at startup to read a specific
final report for the main project.

Use **中文 / EN** in the top bar to switch languages. Search for `release`
or “允许重试” to find the retry rule. Expand **Original report text** to see
the author's wording. The pool example and this project's own checks include
bilingual explanations. Other rules show the property from the report.

Each report keeps its own verdict, revision, claims, obligations, scopes and
evidence. AEL results do not change task progress. Use `?view=ael&lang=en` for
a direct link. The [dashboard guide](docs/dashboard.md) explains freshness and imports.

To publish **your project's** dashboard, copy the [GitHub Pages workflow](examples/dashboard/github-pages.yml)
or the [GitCode pipeline](examples/dashboard/gitcode.yml) into your repository.
Both build a standalone `index.html`. Review the
[setup, data included and verification options / 自动发布指南](docs/dashboard-publishing.md)
before making it public. The [composite action](action.yml) can also generate a
subdirectory of an existing site.
To use the current checkout without fetching an upstream action, run
`python3 scripts/package-dashboard.py`. Extract one of the two source kits
from `target/agent-spec-dashboard-*.zip` into the consuming repository.

## Give your agent one entry point

Choose one installer command from this checkout. Both install the 2.0 CLI
and the [agent-spec skill](skills/agent-spec/SKILL.md). Make sure Cargo's
bin directory is on your PATH. Check `agent-spec --version` for `2.0.0`.

```bash
# Codex
bash install-skills.sh --codex

# Claude Code
bash install-skills.sh
```

Already have the CLI? Run `bash install-skills.sh --codex --skills-only`
from the checkout to copy just the entry skill. Omit `--codex` for Claude
Code. Add `--formal` for the optional guidance. Restart the agent session
to load new skills.

Try asking your agent to “Use $agent-spec to show the capacity milestone in
examples/pool. Tell me which check would catch an off-by-one error.”
The agent reads the relevant guide on demand. The CLI runs the commands the
agent selects.

| Task | What the agent uses |
| --- | --- |
| Fix a bug without changing the promise | A focused regression test. Reuse the milestone. |
| Deliver a new outcome | A three-section milestone and checks for its important invariants. |
| Review progress | Read existing evidence with `status`, `report` or `graph`. |
| Trace a call or assess a refactor | [Rust Atlas](crates/rust-atlas/README.md) when direct inspection leaves gaps. |
| Enforce a recurring rule | Reuse a reviewed [AEL plan](docs/ael-evaluation.md) and let AEL judge the evidence. |
| Check an ordering or proof obligation | [TLA+ or Lean](docs/formal-verification.md) when ordinary tests leave a specific gap. |
| Write or review documentation | [Agent Docs](skills/agent-docs/SKILL.md) works independently in a Markdown project. |

Add `--atlas` for `rust-atlas`, `--formal` for the formal verification
skill or `--docs` for the documentation command and skill. You can combine
these options. The installer leaves AEL, TLA+ and Lean toolchains to the
project. Skills go to `~/.claude/skills` or, with `--codex`, to
`$CODEX_HOME/skills` (default `~/.codex/skills`). Set `AGENT_SPEC_SKILLS_DIR`
to override either destination.

## Use it in your project

Run `agent-spec init capacity --name "Pool capacity"` from your project root.
It creates `milestones/capacity.md` and preserves existing files. Add `--lang zh`
for `目标`, `验收` and `相关文档`. No YAML header is required.

For an automated item, put its key in backticks and add a matching comment
to an ordinary Rust test. The file stem and key form `capacity/ninth`.

```rust
// @spec: capacity/ninth
#[test]
fn refuses_ninth() {
    let allowed = admits(8);
    assert!(!allowed);
}
```

Give each key one binding. Multiple keys can share a test. A plain bullet
or `[ ]` stays open until a person records `[x]`. Choose a unit test for a
boundary, property tests for ranges and targeted mutations to challenge
a check. There is no global coverage threshold.

| Command | Result |
| --- | --- |
| `agent-spec init capacity` | Create the milestone. |
| `agent-spec verify capacity` | Run the bound tests and record the outcomes. |
| `agent-spec status capacity` | Check progress and evidence freshness. |
| `agent-spec graph capacity` | Draw a Mermaid task diagram. Use `graph --kind architecture` for direct Rust modules. |
| `agent-spec report capacity` | Render a Markdown review with test locations and links. |

Omit the id when there is just one milestone. Use `--code PATH` for a
different root. A `## 目标` heading selects Chinese summaries. Use `--lang zh`
or `--lang en` for other readers. Your original wording stays intact, and
`--format json` gives the same machine-readable results in either language.
The number confirmed counts acceptance items. Two items can share one test.

### What counts as a pass

Only `verify` runs tests. Exit 0 means complete, 1 means failed or incomplete,
and 2 means invalid input or an operational error. Missing, ignored, ambiguous
or stale results cannot establish a pass. Run tests only in trusted projects.
The runner targets ordinary Cargo packages with `#[test]` in `src/lib.rs`,
`src/main.rs` or `tests/<name>.rs`. Custom harnesses and generated test names
can require other tooling.

Ignore `.agent-spec/milestones/` in Git. Editing a milestone, Rust inputs,
Cargo manifests or the lockfile invalidates its stored results. Recheck
changes to external fixtures, linked documents or services separately.

### Optional tools in the same workspace

The small diagrams work without an index. For deeper navigation, run
`rust-atlas build --code .` and `rust-atlas search admits --code .` from
the example project. For caller references, build with a current SCIP index
using `--scip PATH`. Only an explicit build refreshes `.agent-spec/graph/`.
An index refresh cannot make a milestone pass.

The AEL examples use version 0.3.0 and reviewed `.ael/ael.pins`. Set
`AEL_BIN` to your selected local build and use
`agent-spec verify --ael "$AEL_BIN"` for file-qualified native Rust tests.
AEL supplies the plan and verdict. You can skip the duplicate Markdown
and test annotations. See the [AEL guide](docs/ael-evaluation.md) for
runner plans and the [formal example](docs/formal-verification.md) for
adding a trusted evidence producer.

### Hand a result to a reader

Use `agent-spec report capacity` to share a Markdown milestone. It includes
the original goal, any gaps, next steps, document links and expandable test
details. The labels follow the language of the goal heading.

For an AEL project, save the whole `verify --ael … --format json` output.
AEL's [delivery view](docs/ael-evaluation.md#把交付结果交给人读) can show
what the task covered alongside unresolved project requirements. The
original report stays intact. A failed test still blocks the affected
critical check even if it failed before exercising the rule.

## Write and review documentation

The [agent-docs skill](skills/agent-docs/SKILL.md) and command work in any
Markdown folder with Python 3.9+. They need no Rust toolchain, milestone,
AEL project or Wiki. From this checkout, run the following commands.

```bash
bash install-skills.sh --codex --docs-only
export PATH="$HOME/.local/bin:$PATH"
agent-docs new how-to docs/retry.md --title "Retry an import"
agent-docs check docs/retry.md
```

The first check reports draft markers. Fill in the steps and expected result,
then check again. The command refuses to replace an existing page. Add
`--lang zh` to `new` for Chinese headings. The [eight outlines](skills/agent-docs/references/types.md)
cover user guides, reference pages and contributor documentation. The
[review checklist](skills/agent-docs/references/review.md) covers factual
accuracy, rendering and optional external checks. Local checks work offline.

To use only this module, download `agent-docs.zip` from the website or
copy `skills/agent-docs/`. From the extracted `agent-docs/` directory, run
`bash scripts/install.sh --codex`. Omit `--codex` for Claude
Code. `AGENT_DOCS_BIN_DIR` selects the command destination. The command also
works directly as `scripts/agent-docs` from that folder.

## Verify this repository

For this repository's own acceptance run `target/debug/agent-spec verify milestone-core`.
Run `cargo test --locked` for the default path and
`cargo test --locked --workspace --all-features` for full regression tests.
Run `python3 tests/agent_docs.py` for the standalone documentation tools.
Run `bash scripts/build-site.sh` with mdBook, mdbook-mermaid and Python
to build `docs/book/`, `docs/agent-docs.zip` and `target/agent-spec-site.zip`.
See the [changelog](CHANGELOG.md) for the 2.0 breaking changes.

For contributors working on an existing repository contract, the
[agent-spec-tool-first guide](skills/agent-spec-tool-first/SKILL.md)
describes the [repository CLI](docs/full-cli.md) and its
[verification workflow](docs/full-workflow.md).
