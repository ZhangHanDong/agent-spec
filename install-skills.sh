#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")" && pwd)"
default_destination="$HOME/.claude/skills"
skills=(agent-spec)
atlas=false
formal=false
docs=false
docs_only=false
skills_only=false

usage() {
  cat <<'EOF'
Usage: bash install-skills.sh [--codex] [--atlas] [--formal] [--docs]
       bash install-skills.sh [--codex] --skills-only [--formal]
       bash install-skills.sh [--codex] --docs-only
Install the agent-spec 2.0 CLI and one agent-spec skill for Claude Code.
  --codex   Use CODEX_HOME/skills (default ~/.codex/skills)
  --atlas   Also install the rust-atlas code navigation CLI
  --formal  Also install the TLA+ and Lean guidance skill
  --skills-only  Copy skills for an existing CLI. Leave installed commands alone.
  --docs    Also install the independent agent-docs skill and command
  --docs-only  Install just agent-docs (Python 3.9+, no Cargo)
AGENT_SPEC_SKILLS_DIR overrides the skill destination for either agent.
AGENT_DOCS_BIN_DIR overrides the command directory (default ~/.local/bin).
EOF
}

for option in "$@"; do
  case "$option" in
    --codex) default_destination="${CODEX_HOME:-$HOME/.codex}/skills" ;;
    --atlas) atlas=true ;;
    --formal) formal=true ;;
    --skills-only) skills_only=true ;;
    --docs) docs=true ;;
    --docs-only) docs_only=true ;;
    --help|-h) usage; exit 0 ;;
    *) usage >&2; exit 2 ;;
  esac
done

destination="${AGENT_SPEC_SKILLS_DIR:-$default_destination}"
if $skills_only && { $atlas || $docs || $docs_only; }; then
  usage >&2; exit 2
fi
if $docs_only && { $atlas || $formal || $docs; }; then
  usage >&2; exit 2
fi
if $docs || $docs_only; then
  AGENT_DOCS_SKILLS_DIR="$destination" bash "$root/skills/agent-docs/scripts/install.sh"
  if $docs_only; then exit 0; fi
fi
if $formal; then skills+=(agent-spec-formal); fi
if ! $skills_only; then cargo install --locked --path "$root" --bin agent-spec; fi
if $atlas; then
  cargo install --locked --path "$root/crates/rust-atlas" --features cli --bin rust-atlas
fi
for skill in "${skills[@]}"; do
  mkdir -p "$destination/$skill"
  cp -R "$root/skills/$skill/." "$destination/$skill/"
  printf 'Installed %s\n' "$destination/$skill"
done
printf 'Check the CLI on PATH with agent-spec --version. Run agent-spec status in your project.\n'
