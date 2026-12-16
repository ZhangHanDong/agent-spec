---
kind: requirement
id: REQ-MILESTONE-CORE
title: "Milestone Core"
status: proposed
liveness: auto
tags: [milestone, cli, verification]
---

# Milestone Core

## Problem

A project needs one short description of a deliverable, trustworthy evidence
for the critical invariants, and small diagrams. Running the same tests again
to read a report wastes time and can change the result being reviewed.

## Requirements

[REQ-MILESTONE-CORE-START] The default CLI MUST scaffold one non-overwriting Markdown file with sections for the goal, acceptance items, document links.

[REQ-MILESTONE-CORE-SKILL] The default installer MUST provide one task-oriented agent-spec skill. Specialist packages are opt-in.

[REQ-MILESTONE-CORE-BOOK] The Chinese handbook MUST teach the 2.0 workflow with a reproducible boundary failure. The handbook links to an independent documentation engineering exercise.

[REQ-MILESTONE-CORE-TOUR] The interactive guide MUST reproduce the CLI verdicts for each editable combination of pool rule, test binding, manual review state.

[REQ-MILESTONE-CORE-RUN] Only the verify command MAY execute the selected Rust tests. Read-only views reuse its receipt.

[REQ-MILESTONE-CORE-EVIDENCE] Missing, ignored, conflicting, undecided or malformed evidence MUST prevent automatic acceptance.

[REQ-MILESTONE-CORE-FRESH] Changed specification or Rust inputs MUST invalidate stored test results.

[REQ-MILESTONE-CORE-MAP] The CLI MUST render compact views of milestone items plus direct Rust module declarations.

[REQ-MILESTONE-CORE-SEPARATE] The public CLI MUST work as a standalone Cargo package without Atlas, Wiki or contract tooling. Rust Atlas remains an optional package in the same Cargo workspace.

[REQ-MILESTONE-CORE-AEL] An explicitly selected AEL executable MUST decide the result against its assurance plan. The Rust runner reports observed test outcomes for the revision captured before execution.

[REQ-MILESTONE-CORE-PRODUCER] Evidence from an explicitly named local producer MUST match the original revision. The plan cannot select an executable.

[REQ-MILESTONE-CORE-READABLE] The report MUST put the original goal, open items, then next steps ahead of test details. Switching languages changes only the CLI's own text. The author's wording stays intact. The JSON result stays identical.

[REQ-MILESTONE-CORE-DOCS] The documentation package (skill plus command) MUST install independently in a plain Markdown project with Python.

## Scenarios

Rule: REQ-MILESTONE-CORE-START

Scenario: Start with one Markdown milestone
  Given an empty repository
  When init creates a milestone
  Then the file output contains a goal, acceptance list and references and a second init preserves edits

Rule: REQ-MILESTONE-CORE-SKILL

Scenario: Install one entry skill by default
  Given a clean skill destination
  When the default installer runs
  Then the destination contains only the agent-spec skill with its local guides

Rule: REQ-MILESTONE-CORE-TOUR

Scenario: Reject the ninth connection in the published example
  Given the example used in the README and website
  When the admission rule accepts an extra connection
  Then the CLI output shows eighth as pass and ninth as fail, matching the interactive guide

Rule: REQ-MILESTONE-CORE-BOOK

Scenario: Read the current handbook and its documentation exercise
  Given the 2.0 table of contents
  When the handbook checks run
  Then the index lists 12 chapters with an independent documentation exercise

Scenario: Reject a stale tutorial
  Given the pool example and an outdated snippet
  When the tutorial comparison runs
  Then the snippet comparison returns false for the changed rule

Rule: REQ-MILESTONE-CORE-RUN

Scenario: Record selected Rust tests once
  Given a named acceptance item and a bound test
  When verify runs and status, report and graph follow
  Then the run counter file contains 1 and the three views show the same outcome

Rule: REQ-MILESTONE-CORE-EVIDENCE

Scenario: Reject missing or ignored tests
  Given ignored, unbound and ambiguous acceptance items
  When verify collects test evidence
  Then the command exits nonzero without counting any of these items as passed

Rule: REQ-MILESTONE-CORE-FRESH

Scenario: Reject stale verification results
  Given a passing result
  When the source or specification changes
  Then status output shows stale with zero passing test items

Rule: REQ-MILESTONE-CORE-MAP

Scenario: Show goals and direct Rust structure
  Given a Rust project with two module declarations
  When graph renders the task and architecture views
  Then the output shows the acceptance list and both modules without creating a wiki or an index

Rule: REQ-MILESTONE-CORE-EVIDENCE

Scenario: Reject incomplete milestones
  Given missing headings, duplicate keys or pending human checks
  When verification is requested
  Then the command exits nonzero without inferring an acceptance decision

Rule: REQ-MILESTONE-CORE-SEPARATE

Scenario: Keep specialist commands optional
  Given a default installation
  When help is requested
  Then the user sees init, verify, status, graph and report without governance and code graph commands

Scenario: Build the milestone package independently
  Given the public CLI and repository tools in one workspace
  When Cargo resolves package metadata
  Then Cargo metadata lists only the agent-spec binary for the public package, no path dependencies, and an empty publish list for the repository tools

Rule: REQ-MILESTONE-CORE-AEL

Scenario: Run the declared AEL checks once
  Given a reviewed AEL plan without a Markdown milestone
  When two properties share a native Rust test
  Then the run counter file contains one entry and the original revision has two evidence records

Rule: REQ-MILESTONE-CORE-AEL

Scenario: Reject incomplete AEL evidence
  Given ignored tests and checks for a different scope
  When the producer submits the observed results
  Then verify exits with code 1 and the bundle contains no supporting records

Rule: REQ-MILESTONE-CORE-PRODUCER

Scenario: Combine independent evidence on the same revision
  Given a Rust test and a formal check in a reviewed AEL plan
  When verify runs with an explicit producer
  Then the AEL fixture receives both bundles and its response contains assurance.passed set to true

Rule: REQ-MILESTONE-CORE-PRODUCER

Scenario: Reject invalid producer evidence
  Given a producer failure, malformed output or a revision mismatch
  When verification runs
  Then the command exits with an error before submitting the bundle

Rule: REQ-MILESTONE-CORE-READABLE

Scenario: Review a milestone with unfinished work
  Given a Chinese goal and both manual and test-based acceptance items
  When a person changes the display language after verification
  Then the open work appears first and the JSON remains unchanged

Rule: REQ-MILESTONE-CORE-READABLE

Scenario: Read the AEL outcome in terms of promises
  Given an incomplete AEL assessment with one supported claim
  When the reader requests the Chinese summary
  Then the summary shows the missing evidence and obligation before the verified statement

Rule: REQ-MILESTONE-CORE-DOCS

Scenario: Check a document without installing the milestone CLI
  Given a plain folder and the documentation package
  When the user installs only documentation tools and creates a guide
  Then checking the draft exits with code 1 and a second creation exits with code 2 without replacing the file

## Dependencies

None.

## Source Trace

- [Milestone design and measured counterexamples](../../docs/2026-12-14-milestone-spec.md)
- [AEL assurance integration](../../docs/ael-evaluation.md)
- [Documentation toolkit](../../skills/agent-docs/SKILL.md) · [Isolated checks](../../tests/agent_docs.py)
- [Interactive guide](../../docs/learn.html) · [CLI comparison](../../tests/learn.cjs)

## Open Questions

None.

## Next

Single exit: implement the milestone workflow in the linked task contract.
