#!/usr/bin/env bash
set -euo pipefail

skill="$(cd "$(dirname "$0")/.." && pwd -P)"
base="$HOME/.claude/skills"
case "$*" in
  "") ;;
  --codex) base="${CODEX_HOME:-$HOME/.codex}/skills" ;;
  --help|-h) echo "Usage: bash scripts/install.sh [--codex]"; exit 0 ;;
  *) echo "Usage: bash scripts/install.sh [--codex]" >&2; exit 2 ;;
esac
command -v python3 >/dev/null && python3 -c 'import sys; sys.exit(sys.version_info < (3, 9))' || {
  echo "agent-docs needs Python 3.9 or newer." >&2; exit 2
}
dest="${AGENT_DOCS_SKILLS_DIR:-$base}/agent-docs"
bin="${AGENT_DOCS_BIN_DIR:-$HOME/.local/bin}/agent-docs"
if [[ -L "$bin" || -e "$bin" ]] && ! grep -qs '^# agent-docs managed command$' "$bin"; then
  echo "Refusing to replace an unrelated command at $bin" >&2; exit 2
fi
if [[ -L "$dest" ]] || { [[ -e "$dest" ]] && ! grep -qs '^name: agent-docs$' "$dest/SKILL.md"; }; then
  echo "Refusing to replace an unrelated skill at $dest" >&2; exit 2
fi
mkdir -p "$dest" "$(dirname "$bin")"
if [[ "$(cd "$dest" && pwd -P)" != "$skill" ]]; then
  cp -R "$skill"/{SKILL.md,agents,references,scripts} "$dest/"
fi
if [[ ! "$skill/scripts/agent-docs" -ef "$bin" ]]; then
  install -m 755 "$skill/scripts/agent-docs" "$bin"
fi
printf 'Installed %s\nInstalled %s\n' "$dest" "$bin"
