# Examples

## agent-spec 2.0

Run `agent-spec verify capacity --code examples/pool` from the repository root.
The [milestone](pool/milestones/capacity.md) binds two acceptance items to
[Rust tests](pool/src/lib.rs). Changing `active < 8` to `active <= 8` makes
the ninth connection fail verification. See the [quick start](../README.md).

The [release rehearsal](pool/dashboard.json) is a separate illustrative JSON
feed. From a development build, run `agent-spec status --dashboard --code examples/pool --tasks dashboard.json`
to see these external tasks alongside the actual milestone. Only the milestone
reads local test receipts.

## Task contracts for agent-spec-full

- `refund.spec`: legacy-style task spec with explicit `测试:` selectors added for the current quality gate
- `no-unwrap.spec`: minimal structural quality example with an explicit selector
- `user-registration-contract.spec`: English Task Contract example with `Decisions`, `Boundaries`, and step tables
- `refactor-payment-service.spec`: Chinese refactor/code-review example that emphasizes allowed changes and forbidden changes

Notes:

- New task specs should declare an explicit `测试:` / `Test:` selector for every scenario.
- These examples focus on DSL shape and contract structure. Replace the example test selector names with real test selectors before using them in a live repository.
