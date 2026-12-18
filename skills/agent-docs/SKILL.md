---
name: agent-docs
description: Plan, write, and review reader-facing Markdown documentation in English or Chinese. Use for tutorials, how-to guides, references, explanations, architecture notes, ADRs, coding standards, handbook navigation, or checking links and prose before publication.
---

# Agent Docs

> **Version:** 1.0.0 | **Last Updated:** 2026-12-18 | **Tracks:** agent-spec 2.0.0-rc.3

Identify the reader and the task they should be able to complete after
reading. Follow the project's local terminology, publishing rules and directory
layout. Use the language of the surrounding pages unless asked otherwise.

- **Plan a page.** Find the existing entry point. Use the [page types](references/types.md)
  to choose the smallest suitable page or extend an existing one.
- **Write or revise.** Confirm behavior from source, a working example or
  a named decision. Use the [writing guide](references/style.md) for names,
  examples and bilingual terminology. Link to the source of each promise.
- **Review or publish.** Use the [review checklist](references/review.md).
  Reproduce examples and inspect the rendered page. Report broken links,
  uncertain claims, skipped checks and any decisions left to a human.

## Portable commands

Use `agent-docs` on PATH or run `scripts/agent-docs` relative to this skill.
Only Python 3.9+ and its standard library are needed. Run in the reader's project.

```bash
agent-docs new how-to docs/retry.md --title "Retry a failed import"
agent-docs new reference docs/options.md --lang zh --title "导入选项"
agent-docs check docs
agent-docs check docs --json
```

A new outline contains draft markers. Fill the page before review. Creation
will refuse an existing file. Checking is read-only and offline by default.
No project initialization, index or acceptance run is required. Use
`bash scripts/install.sh --codex` from this folder to install the skill and
command together. Omit `--codex` for Claude Code.
