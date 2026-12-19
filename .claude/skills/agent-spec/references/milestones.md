# One Markdown milestone

Start with `agent-spec status` in the project. Without an ID, text output
summarizes discovered tasks and reports alongside milestone progress.
`status --format json` still needs exactly one milestone or an ID. For the
whole project use `status --dashboard --format json`. If a source cannot be
read, investigate the file before describing overall progress.

Look in `milestones/` first. Read the goal, acceptance items and linked
documents. If several milestones match, use the id the user named or the
one governing the changed behavior. Create a file only for a new outcome.

`agent-spec init capacity --name "Pool capacity"` creates
`milestones/capacity.md` without overwriting an existing file. Add `--lang zh`
for `目标`, `验收` and `相关文档`. Keep the headings in order. Put task
breakdowns in the implementation plan. Write the goal in the reader's words.
Name each observable outcome so a reviewer can understand it without knowing
the test name. Use the reference list to point to the source of truth.

```markdown
# Pool capacity

## Goal
Limit the pool to eight connections.

## Acceptance
- `ninth` Reject the ninth connection.
- [ ] Review the message with a user.

## References
- [Pool implementation](../src/lib.rs)
```

Place the matching comment directly above a Rust test in the package.
The id is the filename stem. Use one binding per key. Several keys may share
the same test. Plain bullets and unchecked boxes stay open until a person
confirms them. Never mark the human review complete from a passing test.

```rust
// @spec: capacity/ninth
#[test]
fn refuses_ninth() {
    let allowed = admits(8);
    assert!(!allowed);
}
```

Run `agent-spec verify capacity --format json` after changes in a trusted
project. Cargo may execute build scripts. Exit 0 means complete, 1 means
incomplete or failed, and 2 means invalid input or an operational error.
The example above stays incomplete while review is pending. Inspect the
evidence before deciding what to fix.

Read `agent-spec report capacity` or `agent-spec graph capacity` afterwards.
Use `--code PATH` to select the project. Keep `.agent-spec/milestones/` local.
Changed Rust inputs or milestone text invalidate receipts. Recheck changes
to external fixtures or referenced documents separately.

A report starts with the original goal and lists open items first. A reader
can expand the test evidence to check the binding. A `## 目标` heading selects
Chinese labels automatically. Use `--lang en` or `--lang zh` to override
the labels while preserving the author's words. Use `--format json` for
automation. The output language has no effect on the evidence.

## Dashboard

For a board or cross-project review, choose `agent-spec status --dashboard`
without a milestone id. Use `--code DIR` to select the primary project.
This view reads existing milestones, root `tasks.md`,
`tasks/*.md`, `specs/*/tasks.md`, `openspec/changes/*/tasks.md` outside the
archive and `.kiro/specs/*/tasks.md`. It needs no initialization.
Use `--entry path/to/main.rs` for a custom Rust root.

Reuse the running dashboard. Use `--project DIR` for real projects and, if
`status --help` lists it, `--example DIR` for demos or comparison reports.
Examples stay separate from workspace totals and exports. Select them in
the sidebar and use **Back to workspace** to return. A fixed `--port` keeps
one local bookmark across restarts.

If the project already maps tasks to phases and `status --help` lists
`--roadmap`, pass the project-relative plan with `--roadmap FILE`. Use
`--project DIR` for other evidence sources. Inspect unresolved links and
keep delivered tasks, passing tests and confirmed checks separate.

A checked task counts toward completion. Keep it awaiting acceptance until a
current test passes, a person confirms the milestone, or the external list
explicitly records acceptance. Identify which source supplied each decision.
Review the `issues` and `architecture_error` fields in dashboard JSON.
Do not infer a passing milestone from an aggregate percentage or a graph.
Snapshots include task text and failure details. Check their scope before sharing.

If `status --help` lists `--ael-report`, the independent AEL view reads final
assurance or delivery JSON. A local `verify --ael` run can supply the latest
report. For other inputs use `--ael-report FILE` relative to the primary root.
Inspect `ael_reports` and `ael_issues`. Never treat a bundle, cached verdict or
an external report as a new milestone pass. Explain each obligation in the
reader's language using its property, then give its ID. The dashboard's
**中文 / EN** switch keeps the evidence intact. Check **Original report text**
for the exact scope. A passing `skip` obligation here means skipped tests
cannot earn a pass. Other projects may reuse the same ID for a different rule.

For GitHub Pages or GitCode, use
`--publish --output index.html` and explicitly select any AEL reports to share.
Review the exported text and the destination before publishing.
