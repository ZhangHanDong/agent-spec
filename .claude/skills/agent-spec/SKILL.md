---
name: agent-spec
description: Work with agent-spec milestones, acceptance evidence and project invariants. Use when asked to scope or verify a milestone, choose checks for a risky change, or show task progress or Rust dependencies in an agent-spec project.
---

# Agent Spec

> **Version:** 2.0.0-rc.1 | **Last Updated:** 2026-12-16 | **Tracks:** agent-spec 2.0.0-rc.1

Start with the result a person should see and the promise that could break.
Use the reader’s language. Check the
applicable project instructions and existing spec. Read only the guide that
answers the current question. A tool's presence alone never makes it a gate.

- **Small fix, same promise.** Reproduce the failure and add a focused
  regression test. Reuse existing acceptance checks. No new spec is needed.
- **Progress or review.** Use `agent-spec status <id>` or `report <id>`.
  Use `graph <id>` for tasks and `graph --kind architecture` for direct Rust
  modules. These views reuse local evidence. A status request needs no build.
- **Write or verify a milestone.** Follow the [milestone guide](references/milestones.md)
  for a three-section Markdown file, test bindings and verification.
- **Cross-module work.** When direct inspection leaves callers or change
  impact unclear, use [Rust Atlas](references/atlas.md) to find them.
- **A lasting invariant.** Start with a boundary example. Generate inputs
  for properties over a range. Try a targeted mutation to see if the test
  detects the defect. For an existing milestone, [verify](references/milestones.md)
  the temporary copy with its original spec. For a recurring rule, suggest a specific
  [AEL obligation](references/ael.md). Use an existing reviewed AEL plan
  directly when it governs the work. Avoid a second copy in Markdown.
- **A gap ordinary tests leave open.** Use TLA+ for ordering and interleavings,
  Lean for a proof over a stated domain. Follow the project's existing check
  or load `agent-spec-formal` if available. State assumptions and limits.
- **Documentation only.** For a tutorial, handbook, command reference or
  editorial review, load `agent-docs` if installed. Otherwise follow the
  project's writing standards. Check examples and links. A documentation
  task can run independently of milestone verification.

Check `agent-spec --version` before using the 2.x CLI in an unfamiliar setup.
Prefer a matching local build when PATH still resolves to 1.x. If a tool is
missing, use an available check when useful and identify the remaining gap.
Lead the handoff with the goal, observed result, remaining questions and
next action. Keep manual decisions and missing evidence visible. Link to the
supporting tests or the complete AEL report for inspection. Distinguish the
task's result from the state of the whole project.
