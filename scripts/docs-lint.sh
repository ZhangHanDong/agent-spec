#!/usr/bin/env bash
# Repository scope and CI policy. The portable checker lives with the skill.
set -euo pipefail
cd "$(dirname "$0")/.."
exec skills/agent-docs/scripts/agent-docs check \
  README.md AGENTS.md docs book/src knowledge/standards \
  skills/agent-docs skills/agent-spec skills/agent-spec-formal \
  --external available "$@"
