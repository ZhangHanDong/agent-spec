---
name: verify-milestone-evidence
description: Recheck agent-spec's receipt freshness and skipped-test accounting after changes to milestone evidence, the Rust runner or their tests. Run the repository's TLA+ and Lean controls and diagnose model drift.
---

# Verify milestone evidence

> **Version:** 1.0.0 | **Last Updated:** 2026-12-16 | **Tracks:** agent-spec 2.0.0-rc.1

Run from the agent-spec root. Choose just the affected check or omit its name
to run both. Python 3 and Cargo are shared. The freshness check uses JDK 17
and a trusted `TLA2TOOLS` jar path. The counting check uses Lean 4.31.0.

```bash
scripts/formal/check.py --local fresh
scripts/formal/check.py --local skip
```

- **Freshness.** Compare `scripts/formal/Freshness.tla` with the two input
  snapshots, save and later status read in `src/milestone/evidence.rs::read`.
  Assume one passing run and at most one edit that changes a tracked input.
  Rechecking and publishing are separate actions. Expect 9 states, 12
  transitions and no stale pass. Disabling the read check must yield a
  four-step violation. Open both Mermaid diagrams in the output directory.
  Replay an edit between the final snapshot and save in a disposable copy.
  The original verify result describes the snapshot just tested. The next
  status must be stale. Multi-writer races, undo, crashes and
  progress are outside the model.
- **Counting.** Compare the seven verdicts in `src/milestone/runner.rs` and
  the final state calculation in `evidence.rs` with
  `scripts/formal/Acceptance.lean`. Theorem `acceptance_iff` assumes valid
  results and natural-number counts. The single skipped item must break
  the mutated rule. Review the axiom list and lemma dependencies. A change
  that counts skipped tests in the Rust implementation must break the
  corresponding integration test.

The reviewed files are pinned by `scripts/formal/sources.sha256`. On drift,
review the source and test changes against these properties. Check the real
Rust tests on clean and intentionally broken copies. Only then update the
digests and rerun the controls. A model pass by itself cannot establish that
the Rust code implements the model.

For a complete isolated AEL trial, have Git and jq on PATH, build the CLI
with `cargo build --locked --bin agent-spec`, set `AEL_BIN` to the local
assurance-capable binary, then run `bash scripts/check-ael-formal.sh "$AEL_BIN"`.
The demo creates its own temporary repository and checks missing evidence,
mutation omissions and configuration drift. Never update the project’s `.ael/ael.pins`
to clear a failure.
