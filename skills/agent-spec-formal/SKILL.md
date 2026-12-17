---
name: agent-spec-formal
description: Create, run or update a focused formal check for a high-risk invariant. Use for TLA+ interleavings, Lean 4 proofs, model drift, counterexample replay or supplying proof evidence to an AEL project.
---

# Verify one critical invariant

> **Version:** 1.0.0 | **Last Updated:** 2026-12-17 | **Tracks:** agent-spec 2.0.0-rc.2

Start with the user's failure or the costliest behavior that ordinary tests
struggle to exercise. Find the implementation, its tests and the promise in the
existing milestone or AEL obligation. If a boundary example or a generated
property test answers the question, use it. Keep the milestone short.

## Choose the check

- For an ordering hazard, model the smallest sequence of reads, decisions
  and writes that could violate the promise. Use [TLA+](references/tools.md#tla).
- For a claim over arbitrary sizes or values, state the assumptions and prove
  the property over that domain. Use [Lean 4](references/tools.md#lean-4).
- For an existing project check, run it unchanged first. Follow the local
  verification skill when one exists. If a tool is unavailable, report which
  evidence is missing. Other checks can still run.

## Connect it to the code

Give each action or definition a real code location and name the concrete
observation the user relies on. Include a real implementation test. Check a
specific broken variant in a disposable copy. A verifier that accepts the
variant has a gap. A tool crash or build failure gives no evidence that the
variant was detected.

Replay a failing trace in the implementation, preserving order and thread
boundaries. Report the shortest reproducing sequence. If a step is impossible,
revisit the mapping. If it is possible, keep the finding and its regression
case. Preserve the promised behavior and bounds unless the underlying
requirements have changed.

For repeated checks, leave the model or theorem, configuration, one runnable
command and a short project-local skill in the repository's established
locations. Record tool versions, scope, omitted cases, code paths, sync commit
or file digests, and how to repeat the negative control. Avoid global installs.

## Keep it current

Compare covered files and callers with the recorded baseline, including
uncommitted changes. Look for newly split operations, changed value ranges,
different writers and changed test fixtures. Update the model only where the
implementation or requirement warrants it. Rerun the normal and broken cases
before recording a new baseline. Report a bug separately from model drift.

When AEL is already in use, [return scoped evidence](references/ael.md) for
the reviewed plan. Otherwise report the check alongside the milestone.
Summarize the property, bounds, result, counterexample or negative control,
rerun command and remaining uncertainty. Include a small state or dependency
diagram when it clarifies the result.
