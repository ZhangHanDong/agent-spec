---
title: "Spec Verify"
type: module
source_files:
  - src/spec_verify
tags:
  - verification
  - lifecycle
status: draft
---

# Spec Verify

## Role

The full verifier reads `src/test_summary.rs` to distinguish tests that passed or failed
from ignored selections. `AGENT_SPEC_TEST_WORKSPACE=1` includes optional test targets
when checking this repository.

The full planner and verifier both use the boundary matcher in `boundaries.rs`.
Check a root-level file, an unrelated sibling and an explicit denial when
changing how path patterns are recognized.

Mechanical and inferential scenario verification.

## Maintenance

Update this page when any listed `source_files` change in a way that alters the project understanding an agent should reuse.

Atlas D2 was reviewed here; symbol verification uses the pinned generation and
retains the existing stale/worktree fail-closed behavior.
