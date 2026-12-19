---
title: "agent-spec"
type: external-project
project_id: agent-spec
repo: .
role: "Markdown milestone verification and optional full contract workflow"
interfaces:
  - cli
  - filesystem
protocols:
  - agent-spec-cli
  - markdown
status: active
source_files:
  - Cargo.toml
  - src/spec_wiki
external_sources:
  - rust-agents/agent-spec
tags:
  - primary
  - specification
  - wiki
---

# agent-spec

The default CLI reads a Markdown milestone and records selected Rust tests.
Its dashboard also reads existing task lists. Teams can open the exported
HTML and inspect their own Markdown or JSON files offline.
The agent-spec skill loads guidance for milestones, Atlas or AEL as needed.
The optional full CLI owns contract compilation, trace history and the project
and flow articles referenced here.

The project map records selected design inputs from important external projects
without scanning those repositories or treating them as local source truth.

The stable 2.0.0 release updates `agent-spec`. The two independently published
packages, `agent-spec-code-graph-provider` and `rust-atlas`, retain their
existing versions. See the Cargo manifests for the exact versions.
The fourth workspace member, `agent-spec-contract-tools`, builds the private
repository CLI. Agent Docs ships separately as a Python command and a skill.
