# Supply evidence to a reviewed AEL plan

Use an AEL build with `assurance --evidence-schema`. Bind each formal check
using `impl.Verify` with an explicit method, file and explanation. Include
`mutations` only for named defects the check actually tests. List configuration
files, verifier code and toolchain pins under `verified_by` so changing a model
setting invalidates the old review. Keep specification edits and updates to `.ael/ael.pins`
separate from verification.

If the project already collects `cargo_test`, `cargo_clippy` or `node_test`
using a reviewed `ael check assurance collect` plan, keep that runner.
Use the run's original `before.json` assurance object for the formal checks.
Submit both evidence bundles to `ael check assurance` under the original
context. Inspect the combined gate. The runner's own `verify` command checks
its stored run and does not include the separate proof bundle.

Run an explicitly chosen, trusted project program with agent-spec 2.0.

```bash
agent-spec verify --ael "$AEL_BIN" --producer ./scripts/formal/check.py --format json
```

Both executable paths are resolved from the invoking directory. The producer
runs once from the project root, takes no arguments and reads the original
`assurance` object from stdin. Use stderr for logs. The program may execute
project code. Review it and the toolchain before running.

1. Read `revision` before starting. Walk `claims[].obligations[].scopes[].checks[]`.
   Match the claim, obligation id, scope, method and verifier to a known local
   function. Never evaluate commands or construct execution paths from the plan.
2. Run only checks the program understands. Keep tool logs, counterexamples
   and version information in fresh project-local artifacts. Record
   `supports`, `refutes` or `inconclusive` from actual observations.
   A model counterexample needs an implementation replay before making a
   claim about product behavior. Leave human review to the reviewer.
3. Emit one version 1 bundle on stdout with the unchanged `revision` and a
   nonempty `records` array. Each record has `claim`, `obligation`, `scope`,
   `method`, `verifier`, `result`, `producer` and `artifact`. Include a
   `mutations` map only for observed `killed`, `survived` or `inconclusive`
   outcomes. Follow the chosen AEL build's schema.
4. Exit zero for a valid bundle, even if it reports a counterexample. If
   unable to produce evidence, exit nonzero. The CLI reports the execution
   error and will not infer support. AEL receives the producer bundle and any
   Rust evidence separately. Its final judgment controls acceptance.

For the first run, check that omitting formal evidence leaves a critical gap
and that changing a bound configuration invalidates the result. Use a
disposable repository for those experiments.
