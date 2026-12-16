# Selecting and checking a model

## TLA+

Use a small, finite model for an ordering question. Give each independently
observable operation its own action. In a read-check-publish path, an edit may
occur *after* the check and before publication. Combining the check and write
into one step would hide this race.

Declare initial state, next actions and a named safety invariant in the model
and configuration. Record bounds on the actors, values and number of changes.
Keep a passing outcome reachable as a control. Run TLC from a scratch copy of
the model and its imports, using an explicitly selected local jar.

```bash
java -cp "$TLA2TOOLS" tlc2.TLC -workers 1 -config Freshness.cfg Freshness.tla
```

Use the actual module and configuration names. Confirm the run completed, the
specific invariant ran and the reachable states include the boundary case.
A finite safety check says nothing about progress under arbitrary scheduling.
Check the model with an intentionally disabled guard. Require the intended
violation and a concrete trace. Distinguish it from deadlock, parser errors,
resource limits or an incomplete run.

If pstack's `statechart` skill is available, use it to inspect the model and
read off the shortest failing path. Otherwise draw a compact Mermaid sequence
from the observed trace. Label any omitted actions or collapsed states.

## Lean 4

Match the project's pinned Lean toolchain. State a theorem over the actual
input domain. State preconditions that have been abstracted away, such as
valid parsing and the absence of machine integer overflow. Compare the theorem
to the implementation on concrete edge cases.

For a standalone proof run `lean -DwarningAsError=true Acceptance.lean` from
the toolchain directory. In a Lake project use its build and `lake env lean`.
Check the target theorem and put `#print axioms theoremName` in an audit file
or use `Lean.collectAxioms` on each target. Review the transitive dependencies.
Reject `sorryAx`, unchecked native evaluation and unexpected custom axioms.
A successful compiler exit alone can conceal a missing proof.

For a negative control, prove a specific counterexample to the *same* property
with the faulty definition. For example, counting a skipped test as passing
allows the singleton list containing only that test. A deliberate compile error
does not establish a counterexample.

If the installed pstack `statechart` supports the project's Lean version, use
its lemma view for explanation. Otherwise extract direct local dependencies
from Lean's elaborated declarations. Distinguish a dependency graph from a
complete tactic trace.
