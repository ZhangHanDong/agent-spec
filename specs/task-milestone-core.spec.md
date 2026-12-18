spec: task
name: "Milestone Core"
tags: [milestone, cli, verification]
satisfies: [REQ-MILESTONE-CORE]
---

## Intent

Deliver one Markdown milestone, focused executable acceptance checks and two
diagrams derived from local inputs. Let readers review the outcome in their language and use documentation tools independently.

## Decisions

- Provide init, verify, status, graph and report in the default binary.
- Use status --dashboard to follow several projects, distinguish acceptance from task completion and inspect direct dependencies without running tests.
- Keep demonstration projects separate from real delivery evidence. Publish a standalone dashboard for GitHub Pages or GitCode with explicit AEL inputs and no test logs.
- Release agent-spec 2.0.0 with one default agent-spec skill and a runnable example shared by the README and website.
- Keep the bilingual guide usable offline. Compare its simulated pool verdicts with the CLI across 36 combinations in CI.
- Keep the Chinese 2.0 handbook concise. Cover two worked examples, twelve chapters, three appendices and an independent documentation exercise.
- Use explicit Rust test bindings and local JSON receipts with input digests.
- Ship agent-spec and rust-atlas from one Cargo workspace. Allow installation of rust-atlas with --atlas independently of --formal and --docs.
- Provide an English or Chinese review with open work first, human decisions separate and test evidence available on demand.
- Keep documentation guidance and tools in agent-docs. An installation with --docs-only requires Python and no Rust build.
- Keep contract tooling and Atlas symbol references in an unpublished workspace member. Preserve the original source paths and benchmark revisions.
- Keep skipped, failed, uncertain and manual results distinguishable.
- Accept an explicit AEL binary in verify. Use its assurance plan and gate without requiring duplicate Markdown or test annotations.
- Let an explicit local producer read that plan and return a version 1 AEL bundle. Keep TLA+ and Lean in optional project checks.

## Boundaries

### Allowed Changes
- Cargo.toml
- Cargo.lock
- build.rs
- src/**
- crates/rust-atlas/**
- crates/contract-tools/**
- .gitignore
- tests/**
- scripts/**
- .github/workflows/**
- action.yml
- examples/dashboard/github-pages.yml
- examples/dashboard/gitcode.yml
- .agent-spec/wiki/**
- README*
- AGENTS.md
- CLAUDE.md
- CHANGELOG.md
- docs/**
- book/**
- specs/task-agent-spec-book.spec.md
- examples/pool/**
- examples/README.md
- milestones/**
- skills/**
- .claude/skills/**
- .aider.conf.yml
- .cursorrules
- install-skills.sh
- knowledge/standards/tools/README.md
- knowledge/requirements/req-milestone-core.md
- specs/task-atlas-agent-evaluation.spec.md
- specs/task-atlas-concurrent-query-serving.spec.md
- specs/task-atlas-query-quality-regression.spec.md
- specs/task-atlas-scip-semantic.spec.md
- specs/task-milestone-core.spec.md

### Forbidden
- Do not remove existing task contracts, requirements or archived evidence.
- Do not execute commands embedded in milestone prose.
- Do not require a repository-wide code coverage percentage.

## Out of Scope

Automatic conversion of previous approvals or migration of existing trace records.

## Completion Criteria

<!-- lint-ack: bdd-rule-grouping — Explicit clause ownership is recorded in the linked requirement. -->

Scenario: Start with one Markdown milestone
  Test: milestone_init_is_minimal_and_non_destructive
  Given an empty repository
  When init creates a milestone
  Then the file output contains a goal, acceptance list and references and a second init preserves edits

Scenario: Install one entry skill by default
  Test: test_entry_skill_installation_is_selective
  Given a clean skill destination
  When the installer runs with and without optional modules
  Then the default copies one self-contained skill and extra modules follow the flags

Scenario: Reject the ninth connection in the published example
  Test: test_capacity_example_detects_boundary_mutation
  Given the passing capacity example
  When the strict limit changes to an inclusive comparison
  Then the ninth connection fails verification while the eighth still passes

Scenario: Read the current handbook and its documentation exercise
  Test: test_book_current_edition_and_documentation
  Given the handbook and the documentation tools
  When the table of contents and sample commands are checked
  Then all twelve current chapters have a diagram and a version and one teaches standalone documentation checks

Scenario: Reject a stale tutorial
  Test: test_book_detects_stale_pool_tutorial
  Given the pool example in the handbook and a changed comparison
  When the tutorial is checked against the runnable example
  Then the original examples match and the stale comparison is rejected

Scenario: Record selected Rust tests once
  Test: milestone_verify_records_real_evidence_once
  Given a named acceptance item and a bound test
  When verify runs and status, report and graph follow
  Then the run counter file contains 1 and the three views show the same outcome

Scenario: Reject missing or ignored tests
  Test: milestone_ignored_missing_and_conflicting_tests_do_not_pass
  Given ignored, unbound and ambiguous acceptance items
  When verify collects test evidence
  Then the command exits nonzero without counting any of these items as passed

Scenario: Reject stale verification results
  Test: milestone_stale_evidence_cannot_close_a_milestone
  Given a passing result
  When the source or specification changes
  Then status output shows stale with zero passing test items

Scenario: Show goals and direct Rust structure
  Test: milestone_graph_shows_tasks_and_architecture
  Given a Rust project with two module declarations
  When graph renders the task and architecture views
  Then the output shows the acceptance list and both modules without creating a wiki or an index

Scenario: Reject incomplete milestones
  Test: milestone_rejects_incomplete_or_ambiguous_input
  Given missing headings, duplicate keys or pending human checks
  When verification is requested
  Then the command exits nonzero without inferring an acceptance decision

Scenario: Keep specialist commands optional
  Test: milestone_help_has_only_the_five_default_commands
  Given a default installation
  When help is requested
  Then the user sees init, verify, status, graph and report without governance and code graph commands

Scenario: Build the milestone package independently
  Test: test_public_package_is_independent_of_workspace_tools
  Given the public CLI and repository tools in one workspace
  When Cargo resolves the package metadata
  Then the public CLI has one binary and no workspace dependencies and the repository tools are unpublished

Scenario: Run the declared AEL checks once
  Test: milestone_ael_runs_shared_checks_once_without_markdown
  Given a reviewed AEL plan without a Markdown milestone
  When two properties share a native Rust test
  Then the test runs once and both records reference the original revision

Scenario: Reject incomplete AEL evidence
  Test: milestone_ael_never_invents_support
  Given ignored tests and checks for a different scope
  When the producer submits the observed results
  Then no supporting record is submitted for those checks and the gate stays closed

Scenario: Combine independent evidence on the same revision
  Test:
    Filter: milestone_ael_combines_explicit_producer_and_rust_once
    Level: integration
    Test Double: AEL transport fixture and producer process
  Given a Rust test and a formal check in a reviewed AEL plan
  When verify runs with an explicit producer
  Then AEL receives the two observations and decides the result

Scenario: Reject invalid producer evidence
  Test:
    Filter: milestone_ael_rejects_invalid_producer_evidence
    Level: integration
    Test Double: AEL transport fixture and producer process
  Given a producer failure, malformed output or a revision mismatch
  When verification runs
  Then the command exits with an error before submitting the bundle

Scenario: Review a milestone with unfinished work
  Test: milestone_human_report_separates_open_work_and_technical_evidence
  Given a Chinese goal with manual and test-based acceptance items
  When a reader requests a report in either language
  Then the report leads with open work and the JSON remains unchanged

Scenario: Read the AEL outcome in terms of promises
  Test:
    Filter: milestone_ael_shows_open_promises_before_verified_ones
    Level: integration
    Test Double: AEL transport fixture
  Given an AEL assessment with one missing check and one verified claim
  When the reader requests a Chinese summary
  Then the uncovered obligation and critical gap appear before the verified claim

Scenario: Follow multiple projects in a dashboard
  Test: dashboard_reads_selected_projects_without_project_dependencies
  Given projects with different task layouts and no Cargo manifest
  When the reader selects local projects and task lists
  Then the dashboard lists tasks once per source with their location and status

Scenario: Keep examples outside the delivery plan
  Test: dashboard_keeps_example_tasks_and_reports_out_of_workspace_totals_and_exports
  Given a workspace and a demo with a matching milestone key
  When the reader adds the demo as an example
  Then its tasks and evidence stay separate from the workspace and its delivery counts

Scenario: Publish only selected dashboard evidence
  Test: dashboard_publication_selects_reports_and_fails_closed
  Given local reports and a roadmap with a failing test
  When a project publishes its dashboard
  Then the page keeps the verdict, excludes logs and unselected reports, and rejects unreadable sources

Scenario: Keep progress separate from acceptance
  Test: dashboard_reuses_the_status_verdict_and_never_runs_tests
  Given a reviewed milestone item, a passing test and a completed checklist task
  When the reader edits the source and checks the dashboard again
  Then the test becomes stale while the reviewed item and task retain their own status

Scenario: Follow local changes without serving project files
  Test: dashboard_live_view_rereads_only_the_configured_sources
  Given a dashboard bound to a local project
  When a task file changes while a reader is connected
  Then the reader receives a change event and can read the new task status without access to arbitrary files

Scenario: Inspect immediate module dependencies
  Test: dashboard_separates_module_declarations_imports_and_external_graphs
  Given a Rust entry file and an external dependency list
  When the reader opens the architecture view
  Then the graph distinguishes declarations, explicit imports and dependencies supplied by the other project

Scenario: Check a document without installing the milestone CLI
  Test:
    Filter: test_documentation_runs_without_the_milestone_cli
    Level: integration
  Given a plain folder and an isolated documentation installation
  When the user runs --docs-only, creates a guide at a chosen output path and checks the draft
  Then unfinished content is reported and creating the same file again preserves its text
