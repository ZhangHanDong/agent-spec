# CI for agent-spec 2.0

For a Markdown milestone, install the `agent-spec` package and run
`agent-spec verify <id>` from the project root. See the
[quick start](../../README.md) for a working example.

For existing task contracts, copy
[contract-guard-minimal.yml](contract-guard-minimal.yml) to
`.github/workflows/contract-guard.yml` in the project that owns `specs/`.
The workflow expects a Rust project and the published `v2.0.0-rc.1` Git tag.
It builds [agent-spec-full](../full-cli.md) in the runner's temporary
directory, outside the source tree being checked.

The job builds the local Atlas graph, checks each contract and adds the
results to the GitHub Actions job summary. A failing contract fails the job.
The [repository workflow](../../.github/workflows/contract-guard.yml)
also exercises this project's own milestone, handbook and optional tooling.
