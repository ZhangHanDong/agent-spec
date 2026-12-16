---
title: "Lifecycle"
type: concept
source_files:
  - src/spec_gateway/lifecycle.rs
  - src/spec_verify
tags:
  - lifecycle
  - verification
status: draft
---

# Lifecycle

## Role

The full verifier uses completed libtest counts. An ignored-only selection yields
`skip`. An incomplete process report yields `uncertain`. Read a milestone with
`agent-spec report` when a fresh contract run is unnecessary.

Full lint and verification loop for a Task Contract.

## Maintenance

Update this page when any listed `source_files` change in a way that alters the project understanding an agent should reuse.

Atlas D2 was reviewed here; lifecycle symbol checks now consume a pinned fresh
generation without changing verdict semantics.
