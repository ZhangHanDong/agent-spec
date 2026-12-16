# Follow Rust dependencies

Use direct file reads or `agent-spec graph --kind architecture` for a small
module map. Use Atlas when the answer needs references, call paths or reverse
dependencies. Resolve symbols in the same project root as the milestone.

```bash
rust-atlas check --code .
rust-atlas search admits --code . --limit 5
```

Use `rust-atlas build --code .` before the first query or when the index
needs refreshing and the task permits generated files. A read-only request
can use source inspection instead. Inspect other errors before rebuilding.
Only an explicit build refreshes `.agent-spec/graph/`.

Choose a qualified symbol from the matches. A syntax-only build can locate
declarations. Caller and reference edges need semantic evidence. When the
project has a current SCIP index, include it in the build before using
`refs` or following call edges. Otherwise inspect the source directly.

```bash
rust-atlas build --code . --scip "$SCIP_INDEX"
rust-atlas refs pool::admits --code .
rust-atlas impact pool::admits --depth 2 --code .
rust-atlas flow --from "$caller" --to "$callee" --code .
```

Run only the query you need. Set `caller` and `callee` to resolved symbols
before tracing a flow. Check the source. An incomplete graph can miss a
path. Select tests based on the
behavior at risk. Graph matches cannot establish a passing acceptance result.
