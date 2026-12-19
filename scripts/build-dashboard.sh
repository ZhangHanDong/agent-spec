#!/usr/bin/env bash
# Both CI providers publish only the new directory. Never put build tools,
# receipts, logs or an existing working tree in the upload path.
set -euo pipefail
site=${1:?Usage: build-dashboard.sh NEW_DIRECTORY [NEW_VERIFICATION_FILE]}
check_file=${2:-}
tool=$(cd "$(dirname "$0")/.." && pwd -P)
workspace=$(pwd -P)
fail() { printf 'dashboard: %s\n' "$*" >&2; exit 2; }
[[ ! -e "$site" && ! -L "$site" ]] || fail "output already exists: $site"
[[ -z "$check_file" || ( ! -e "$check_file" && ! -L "$check_file" ) ]] || fail "verification file exists"
root=$(cd -P -- "$workspace/${DASHBOARD_ROOT:-.}" && pwd -P)
case "$root/" in
  "$workspace/"*) ;;
  *) fail "the project must be inside the checked-out workspace" ;;
esac
case "${DASHBOARD_LANG:-}" in en|zh|'') ;; *) fail "expected en or zh" ;; esac

work=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/agent-spec-tools.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
# Compile this distribution with its own lockfile. Never build the consuming
# project unless the workflow explicitly opts into verification.
if [[ -n "${AGENT_SPEC_BIN:-}" ]]; then
  cli=$AGENT_SPEC_BIN
else
  (cd "$work" && cargo build --locked --bin agent-spec --manifest-path "$tool/Cargo.toml" --target-dir "$work/target")
  cli="$work/target/debug/agent-spec"
fi
[[ -x "$cli" && -f "$cli" ]] || fail "agent-spec not executable"
args=(status --dashboard --code "$root" --publish)
if [[ -n "${DASHBOARD_LANG:-}" ]]; then args+=(--lang "$DASHBOARD_LANG"); fi
if [[ -n "${DASHBOARD_ENTRY:-}" ]]; then args+=(--entry "$DASHBOARD_ENTRY"); fi
if [[ -n "${DASHBOARD_ROADMAP:-}" ]]; then args+=(--roadmap "$DASHBOARD_ROADMAP"); fi
add_files() {
  local option=$1 line
  while IFS= read -r line; do
    line=${line%$'\r'}
    if [[ -n "$line" ]]; then args+=("$option" "$line"); fi
  done <<< "$2"
}
add_files --tasks "${DASHBOARD_TASKS:-}"
add_files --ael-report "${DASHBOARD_AEL_REPORTS:-}"

verification=skipped
verify() {
  local code=0
  if [[ "$verification" == skipped ]]; then verification=passed; fi
  "$cli" verify --code "$root" "$@" || code=$?
  case "$code" in
    0) ;;
    1) verification=failed ;; # A valid negative result is useful on the site.
    *) fail "verification did not produce a usable result (exit $code)" ;;
  esac
}
while IFS= read -r id; do
  id=${id%$'\r'}
  [[ -n "$id" ]] || continue
  [[ "$id" =~ ^[a-zA-Z0-9_][a-zA-Z0-9_-]*$ ]] || fail "invalid milestone id"
  verify "$id"
done <<< "${DASHBOARD_VERIFY:-}"
if [[ -n "${DASHBOARD_AEL_BIN:-}" ]]; then
  verify --ael "$DASHBOARD_AEL_BIN"
  args+=(--ael-report .agent-spec/ael/latest.report.json)
fi

# One read and one render. The CLI rejects missing or malformed sources
# before writing HTML, even if the other sources were readable.
"$cli" "${args[@]}" --output "$work/index.html"
if [[ -n "$check_file" ]]; then
  (set -o noclobber; printf '%s\n' "$verification" >"$check_file")
fi
mkdir -- "$site"
mv "$work/index.html" "$site/index.html"
printf 'Dashboard: %s/index.html (verification: %s)\n' "$site" "$verification"
if [[ "$verification" == failed && -z "$check_file" ]]; then exit 1; fi
