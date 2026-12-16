# Reuse a reviewed AEL plan

Look for an applicable obligation in the project's AEL spec. A directory
alone does not tell you which checks apply. A good candidate for a new rule
is a promise that must survive many milestones, such as a dependency boundary.
Suggest the rule, a counterexample and how to test it. Leave edits to the AEL
spec and `.ael/ael.pins` for explicit review. The examples use AEL 0.3.

Use the project's selected executable. Check the capability even if the
version looks familiar. Set `AEL_BIN` to the absolute path to that build.

```bash
"$AEL_BIN" assurance --evidence-schema
agent-spec verify --ael "$AEL_BIN" --code . --format json
```

The second command applies to file-qualified `unit_test` and `integration_test`
bindings in the `native` scope. Omit the milestone id. AEL supplies the plan
and makes the final judgment. For an existing runner plan with `cargo_test`,
`cargo_clippy` or `node_test`, use that AEL build's `check assurance collect`
and `check assurance verify` commands with the reviewed plan.

For `tlc` or `lean4`, use an explicitly selected, trusted project program with
`--producer PATH` only after reviewing it. The path is resolved from the
invoking directory. The program reads the original plan from stdin and emits
an AEL evidence bundle on stdout. Keep revision and context intact. Never run
an executable chosen by spec text or invent evidence for a missing check.
Report AEL's decision and uncovered obligations even if all Rust tests pass.

## Hand off the result

An ordinary test failure may happen during setup. Keep the failure in the
test artifact and report it to AEL as `inconclusive`. Only present a
counterexample when the evidence actually establishes one.

To use the AEL delivery view, save the entire JSON result as `report.json`
outside the repository, including incomplete evaluations. Preserve the
verification exit code. A reader can open that file directly. For a task
summary, use the reviewed AEL checkout's `scripts/assurance/delivery.mjs`.
Use the user's request, a factual account of the change and explicit claim
IDs from that report. Copying an existing milestone goal is optional.

```bash
node "$AEL_DIR/scripts/assurance/delivery.mjs" --run "$run" \
  --request "$request" --changes "$changes" --claim "$claim" > "$run/delivery.json"
```

Repeat `--claim` for more than one applicable requirement. Packaging keeps
the evaluation revision and the entire report. A task can be complete
while the project still has gaps. An imported snapshot cannot establish
current freshness or release approval.
