# agent-spec for coding agents

Use the [agent-spec skill](skills/agent-spec/SKILL.md) to choose the smallest
check that answers the user's question. It links to the milestone, Atlas and
AEL guides. For documentation-only work, use the independent
[agent-docs skill](skills/agent-docs/SKILL.md). Read a guide only when the task calls for it. Use the default
CLI for `milestones/<id>.md`. Start with the user-visible
outcome. Keep execution steps and implementation decisions in your plan unless
they change the promised result. A bug fix that preserves the promise usually
needs a regression test and no new milestone.

## Milestones

- Read the goal, acceptance items and linked documents. Run `agent-spec status`
  for a project overview. Use `agent-spec status <id>` for one milestone or
  `agent-spec status --dashboard --format json` for the whole workspace.
- Create a new file with `agent-spec init <id>`. The headings are `Goal`,
  `Acceptance`, `References` or `目标`, `验收`, `相关文档`.
- Bind a keyed item to an actual Rust test with `// @spec: <id>/<key>`.
  Test important invariants and failure cases. Choose examples, generated
  inputs or targeted mutations according to what might break.
- Run `agent-spec verify <id>` once after changes. Missing, ignored, conflicting,
  failed, uncertain and stale evidence cannot establish a pass. Leave manual
  items open until a human confirms them. Describe the promised outcome in
  the reader's language. Report what is still open before the details of
  the checks that passed.
- Read `agent-spec report <id>` for review and `agent-spec graph <id>` for
  tasks. Use `agent-spec graph --kind architecture --entry src/milestone/main.rs`
  to inspect this repository's default CLI.
- When direct inspection leaves a call path or impact unclear, use the
  optional `rust-atlas` CLI. Check freshness and build the graph if needed.
  Keep graph results separate from acceptance evidence.
- Treat `.agent-spec/milestones/` as generated local evidence. Keep receipts out
  of commits. The three read-only views never execute a test.
- For file-qualified AEL `unit_test` and `integration_test` checks in the
  `native` scope, use `agent-spec verify --ael "$AEL_BIN"`. For existing AEL
  runner plans, use AEL's `check assurance collect` and `check assurance verify`.
  Keep the test binding in AEL and the generated evidence in `.agent-spec/ael/`.
  Leave changes to the AEL specification and `.ael/ael.pins` for explicit review.
  See the [AEL guide](docs/ael-evaluation.md).
- Use [agent-spec-formal](skills/agent-spec-formal/SKILL.md) to create or
  maintain a focused proof or model when ordinary tests leave a critical gap.
  Only an explicitly chosen, trusted `--producer` may supply extra AEL evidence.
  For this repository's two invariants, follow
  [verify-milestone-evidence](.claude/skills/verify-milestone-evidence/SKILL.md).

## This workspace

Use `target/debug/agent-spec` after `cargo build --locked`. Check its version
before relying on PATH, which can still select 1.x. The website and README
share the runnable `examples/pool` project. Run `cargo test --locked`
for the default path. Test the optional workspace with
`cargo test --workspace --all-features --locked`. Run `bash scripts/docs-lint.sh`
for substantial documentation edits. Use `python3 tests/agent_docs.py`
for changes to the standalone documentation tools. The skill and its
`scripts/agent-docs` command work without a Cargo or AEL project.

For changes governed by an existing contract, read the
[full workflow](docs/full-workflow.md) and keep its requirement links and
verification rules. Build `cargo build --locked --features full`. Use
`agent-spec-full contract`, `agent-spec-full lifecycle` and `agent-spec-full guard`
with `AGENT_SPEC_TEST_WORKSPACE=1` for this repository's optional test targets.
Existing requirement transitions remain human decisions. Preserve knowledge,
tracked Wiki articles and archived evidence. The [full CLI guide](docs/full-cli.md)
covers specialized commands.
