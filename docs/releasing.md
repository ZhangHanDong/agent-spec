# Release Process

agent-spec publishes three Cargo packages from one workspace. Release commits
must keep their dependency versions, changelog, user documentation, and
`Cargo.lock` consistent.

The `skills/agent-docs` folder is independently installable with Python.
Verify it from a copy outside the source tree. The documentation command
and skill are distributed together, outside the Rust packages.
The `agent-spec-contract-tools` workspace member is for repository checks
and has `publish = false`. The public `agent-spec` package has no workspace
crate dependencies.

## Version Policy

- `agent-spec` follows stable semantic versioning for the CLI and documented
  machine contracts.
- `rust-atlas` is independently versioned. While it is below 1.0, graph schema
  or public API changes require a minor version bump.
- `agent-spec-code-graph-provider` is independently versioned. Its Cargo API,
  wire schema ids, and provider IR range are separate compatibility gates.
- Atlas graphs, indexes, bindings, and receipts are derived artifacts. Release
  notes must state whether an upgrade requires `rust-atlas build --full`.

## Release Gate

From the release PR worktree, run:

```bash
cargo fmt --all -- --check
cargo test --locked
cargo test --locked --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo package --locked -p agent-spec --allow-dirty
cargo package --locked -p agent-spec-code-graph-provider -p rust-atlas --allow-dirty
python3 tests/agent_docs.py
bash scripts/docs-lint.sh --external required --harper-advisory
cargo build --locked --features full
cargo build --locked -p rust-atlas --features cli
target/debug/agent-spec verify milestone-core
target/debug/agent-spec verify dashboard
target/debug/agent-spec verify dashboard-roadmap
target/debug/agent-spec verify first-run
python3 tests/dashboard_publish.py
target/debug/agent-spec verify capacity --code examples/pool
site_tests="$(mktemp -d)"
npm install --prefix "$site_tests" --ignore-scripts --no-save jsdom@29.1.1
NODE_PATH="$site_tests/node_modules" AGENT_SPEC_BIN=target/debug/agent-spec \
  node --test tests/learn.cjs tests/site.cjs tests/dashboard.cjs
bash scripts/build-site.sh
target/debug/rust-atlas build --code .
target/debug/rust-atlas check --code .
target/debug/agent-spec-full lint-knowledge --knowledge knowledge --gate
target/debug/agent-spec-full requirements graph --knowledge knowledge --format json --gate
target/debug/agent-spec-full wiki check --code . --wiki .agent-spec/wiki
```

Run the active release Task Contracts with `agent-spec-full lifecycle`. Review the
package file lists so fixtures, runtime state, build output, and secrets are not
included. Use `--allow-dirty` only in the release PR worktree; the merge commit
and tagged checkout must be clean.

## Stable releases and candidates

Use `release/<version>` for a release. A push runs the full workspace,
contract, documentation, registry dry-run and offline site checks. Check
the exact commit before publication. The production Pages job stays on
`main`. Fast-forward `main` to the tested release commit to deploy the
site. Only a version with a prerelease suffix is a GitHub prerelease.

Publish only `agent-spec 2.0.0` for this release. The published
`rust-atlas 0.4.0-rc.1` and graph provider `0.1.0` are unchanged. Verify
the source archives and run both dry runs with registry access.

```bash
cargo publish --dry-run --locked -p rust-atlas --features cli
cargo publish --dry-run --locked -p agent-spec
```

After the gates pass, publish the updated crate. Sign the version tag for
the same commit. For the stable release, point the GitHub Action's `v2`
tag at that commit and mark the release as latest. Leave `v2` unchanged
for candidates. Include
`target/agent-spec-site.zip`, `docs/agent-docs.zip`, the sample
`docs/dashboard.html` as `agent-spec-dashboard.html`, both
`target/agent-spec-dashboard-{github,gitcode}.zip` kits and `SHA256SUMS`.
Verify the deployed site, book, kits and dashboard after merging into `main`.
Download the published crate and compare its SHA-256 with the packaged
archive. From outside the repository, run `cargo install --locked agent-spec`
with an isolated install root. Check the default version and try an empty
directory, an existing checklist and a fresh Rust project.

## Publish Order

For a milestone release, `cargo package --locked -p agent-spec` and
`cargo publish -p agent-spec` work independently of both graph packages.
When both graph packages change, publish `agent-spec-code-graph-provider`
first and wait for registry resolution before publishing `rust-atlas`.

After publication, create and push the signed `v<agent-spec-version>` tag,
publish GitHub release notes from `CHANGELOG.md`, and verify the crates.io and
docs.rs pages. Tags identify the workspace release; the changelog records the
independent crate versions included in it.
