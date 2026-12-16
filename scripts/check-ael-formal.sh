#!/usr/bin/env bash
# Demonstrate a mixed Rust / TLC / Lean plan without changing the user's .ael.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd -P)
ael=${1:?Pass an assurance-capable AEL executable}
cli=${AGENT_SPEC_BIN:-"$root/target/debug/agent-spec"}
[[ "$ael" = /* ]] || ael="$PWD/$ael"
[[ "$cli" = /* ]] || cli="$PWD/$cli"
export AEL_NO_DAEMON=1 GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 CARGO_NET_OFFLINE=true
unset AEL_BASE GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE CARGO_TARGET_DIR
work=$(mktemp -d "${TMPDIR:-/tmp}/agent-spec-formal.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
out=
if [[ -n "${2:-}" ]]; then
  mkdir "$2"
  out=$(cd "$2" && pwd -P)
fi
cd "$work"
git init -q
mkdir .ael .agent-spec src tests scripts
cp "$root"/{Cargo.toml,Cargo.lock,build.rs} .
cp -R "$root/crates" .
cp -R "$root/src/milestone" "$root/src/test_summary.rs" src/
cp "$root/tests/milestone.rs" tests/
cp -R "$root/scripts/formal" scripts/
cp scripts/formal/system.k .ael/
printf 'target/\n.agent-spec/\n' > .gitignore
printf '.gen/\n' > .ael/.gitignore
cat > .ael/kcl.mod <<'KCL'
[package]
name = "milestones"
edition = "v0.13.3"
version = "0.1.0"

[dependencies]
ael = { path = ".gen/ael" }
packs = { path = ".gen/packs" }
KCL
"$ael" pin
test -s .ael/ael.pins
git add .ael .gitignore Cargo.toml Cargo.lock build.rs crates src tests scripts
git -c user.name=Fixture -c user.email=fixture@example.invalid commit -qm "Verify milestone evidence"

# Execute each test and proof once. The rest are read-only assessments of subsets.
full=.agent-spec/complete.json
"$cli" verify --ael "$ael" --producer scripts/formal/check.py --format json > "$full"
jq -e '.assurance | .passed and .coverage.supported_scopes == 2 and
  (.observations | length == 4 and all(.validity == "current" and .record.result == "supports")) and
  ([.observations[].record.method] | sort == ["integration_test","integration_test","lean4","tlc"])' "$full" >/dev/null
context=$(jq -er '.assurance.context' "$full")
jq '.assurance | {version:1,revision,records:[.observations[].record]}' "$full" > .agent-spec/bundle.json
expect_blocked() {
  local code=0
  "$ael" assurance --context "$context" --evidence "$1" --json > "$2" || code=$?
  [[ "$code" == 1 ]]
}
jq '.records |= map(select(.method=="integration_test"))' .agent-spec/bundle.json > .agent-spec/rust.json
expect_blocked .agent-spec/rust.json .agent-spec/rust-only.json
jq -e '.assurance.coverage.critical_gaps==2' .agent-spec/rust-only.json >/dev/null

jq 'del(.records[] | select(.method=="lean4").mutations)' .agent-spec/bundle.json > .agent-spec/partial.json
expect_blocked .agent-spec/partial.json .agent-spec/without-mutation.json
jq -e '.assurance | .coverage.critical_gaps==1 and
  any(.claims[].obligations[].scopes[].checks[]; .method=="lean4" and
  (.gaps | index("mutation_not_killed"))!=null)' .agent-spec/without-mutation.json >/dev/null

# Only the disposable project's model settings are changed here.
cp scripts/formal/WithoutCheck.cfg scripts/formal/Freshness.cfg
expect_blocked .agent-spec/bundle.json .agent-spec/changed-config.json
jq -e 'any(.diagnostics[]; .rule=="drift/verifier-modified" and
  (.message | contains("Freshness.cfg")))' .agent-spec/changed-config.json >/dev/null
cp "$root/scripts/formal/Freshness.cfg" scripts/formal/Freshness.cfg
git diff --exit-code HEAD
jq -r '"\(input_filename)  \(.assurance.coverage.supported_scopes)/2"' \
  .agent-spec/{rust-only,complete,without-mutation}.json
echo "Changing Freshness.cfg invalidated the verifier."
if [[ -n "${out:-}" ]]; then
  cp -R .agent-spec "$out/"
  echo "Evidence in $out/.agent-spec"
fi
