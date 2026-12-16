---
name: agent-spec-tool-first
description: Verify existing .spec and .spec.md task contracts with agent-spec-full. Use for contract lifecycle, guard, evidence review and legacy verification failures.
---

# Agent Spec Tool-First Workflow

> **Version:** 4.0.0 | **Last Updated:** 2026-12-16 | **Tracks:** agent-spec 2.0.0-rc.1

Use this workflow for existing task contracts. For `milestones/<id>.md` or
AEL verification, use the `agent-spec` skill.

Read `agent-spec-full parse <spec>` and `agent-spec-full contract <spec>`.
Respect the contract's boundaries and existing requirement links. After
implementation run `agent-spec-full lifecycle <spec> --code . --format json`.
Inspect failed, skipped and uncertain scenarios separately. Preserve the
contract when fixing evidence failures. Use `agent-spec-full guard` for the
repository gate and `agent-spec-full explain <spec>` for review.

Consult the [full commands](references/commands.md) for parity checks,
governance, Wiki or other specialist workflows when applicable.
