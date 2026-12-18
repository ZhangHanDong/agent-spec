#!/usr/bin/env bash
# Exercise a local assurance-enabled AEL build in a disposable Cargo project.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd -P)
ael=${1:?Pass the path to the AEL executable built from your checkout}
[[ "$ael" = /* ]] || ael="$PWD/$ael"
delivery=${2:-}
if [[ -n "$delivery" && "$delivery" != /* ]]; then delivery="$PWD/$delivery"; fi
producer=${AGENT_SPEC_BIN:-"$root/target/debug/agent-spec"}
[[ "$producer" = /* ]] || producer="$PWD/$producer"
export AEL_NO_DAEMON=1
unset AEL_BASE
"$ael" assurance --evidence-schema >/dev/null
"$producer" --version
work=$(mktemp -d "${TMPDIR:-/tmp}/agent-spec-ael.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
cd "$work"
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE CARGO_TARGET_DIR
git init -q
mkdir .ael tests src
printf 'target/\n.agent-spec/\n' > .gitignore
printf '.gen/\n' > .ael/.gitignore
cat > Cargo.toml <<'EOF'
[package]
name = "pool"
version = "0.1.0"
edition = "2021"
[workspace]
EOF
echo 'pub fn admits(active: u32) -> bool { active < 8 }' > src/lib.rs
echo '#[test] fn refuses_ninth() { assert!(!pool::admits(8)); }' > tests/cap.rs
cargo generate-lockfile --offline
cat > .ael/kcl.mod <<'EOF'
[package]
name = "pool"
edition = "v0.13.3"
version = "0.1.0"

[dependencies]
ael = { path = ".gen/ael" }
packs = { path = ".gen/packs" }
EOF
cat > .ael/system.k <<'EOF'
import ael
import ael.impl
import ael.ref

ael.Component("pool") {
    title = "Worker pool"
    statement = "Decide whether a worker may enter."
    preserves = [ref.invariant("bounded")]
}
impl.Bind(ref.component("pool")) { owns = [impl.glob("src/**")] }
ael.Invariant("bounded") {
    title = "Pool capacity"
    statement = "At most eight workers run concurrently."
    scope = [ref.component("pool")]
    category = "consistency"
}
impl.Bind(ref.invariant("bounded")) {
    obligations = [
        impl.Obligation("at_limit") {
            property = "Reject a ninth worker."
            critical = True
            scopes = ["native"]
            requires = [
                impl.Verify {
                    verifier = impl.symbol("refuses_ninth", file = "tests/cap.rs")
                    method = "integration_test"
                    argument = "Check admission with all eight slots occupied."
                }
            ]
        }
    ]
}
EOF
"$ael" pin
test -s .ael/ael.pins
git add .ael .gitignore Cargo.toml Cargo.lock src tests
git -c user.name=Fixture -c user.email=fixture@example.invalid commit -qm "Declare the pool limit"
"$producer" verify --ael "$ael" --format json > before.json
jq -e '.assurance.passed and .assurance.coverage.supported_scopes == 1' before.json
"$producer" status --dashboard --format json |
  jq -e '.projects[0].ael_reports | length == 1 and .[0].context_match and .[0].assurance.passed'
echo 'pub fn admits(active: u32) -> bool { active <= 8 }' > src/lib.rs
"$producer" status --dashboard --format json |
  jq -e '.projects[0].ael_reports[0].context_match == false'
code=0
"$producer" verify --ael "$ael" --format json > after.json || code=$?
[[ "$code" == 1 ]]
jq -e --slurp '.[0].assurance.revision != .[1].assurance.revision and
  .[1].assurance.coverage.refuted_scopes == 0 and
  .[1].assurance.coverage.critical_gaps == 1 and
  .[1].assurance.observations[0].record.result == "inconclusive" and
  (.[1].assurance.passed | not)' before.json after.json
artifact=$(jq -er '.assurance.observations[0].record.artifact' after.json)
jq -e '.items[0].verdict == "fail"' "$artifact"
"$producer" status --dashboard --format json |
  jq -e '.projects[0].ael_reports[0] | .context_match and (.assurance.passed | not)'
git diff --exit-code -- .ael

# AEL owns the delivery format. Exercise its actual packer only when requested.
if [[ -n "$delivery" ]]; then
  for run in before after; do
    mkdir "$run"
    cp "$run.json" "$run/report.json"
    changes="Reject requests when all eight slots are occupied."
    if [[ "$run" == after ]]; then changes="Try an inclusive capacity comparison."; fi
    node "$delivery" --run "$run" --request "Limit the pool to eight workers." \
      --changes "$changes" --claim invariant.bounded > "$run/delivery.json"
    jq -e --slurp '.[1].format == "ael-delivery/1" and
      .[1].task.claims == ["invariant.bounded"] and
      .[1].task.revision == .[0].assurance.revision and
      .[1].report == .[0]' "$run/report.json" "$run/delivery.json"
    "$producer" status --dashboard --ael-report "$run/delivery.json" --format json |
      jq -e '.projects[0].ael_reports | length == 1 and .[0].selected_claims == ["invariant.bounded"]'
  done
fi
