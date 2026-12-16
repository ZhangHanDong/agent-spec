import ael
import ael.impl
import ael.ref

ael.Component("milestones") {
    title = "Milestone CLI"
    statement = "Report the current status of a milestone."
    preserves = [ref.invariant("trustworthy_status")]
}
impl.Bind(ref.component("milestones")) { owns = [impl.glob("src/**"), impl.glob("scripts/formal/**"), impl.glob("build.rs"), impl.glob("crates/**")] }

ael.Invariant("trustworthy_status") {
    title = "Do not report an unsupported pass"
    statement = "A later status read must reject stale results and skipped tests."
    scope = [ref.component("milestones")]
    category = "consistency"
}
impl.Bind(ref.invariant("trustworthy_status")) {
    # A change to model settings or the local verifier also invalidates evidence.
    verified_by = [
        impl.file("scripts/formal/Freshness.cfg")
        impl.file("scripts/formal/WithoutCheck.cfg")
        impl.file("scripts/formal/Reachable.java")
        impl.file("scripts/formal/check.py")
        impl.file("scripts/formal/lean-toolchain")
        impl.file("scripts/formal/sources.sha256")
    ]
    obligations = [
        impl.Obligation("fresh") {
            property = "In one successful run with at most one fingerprint-changing edit, the next status read never accepts stale evidence."
            critical = True
            scopes = ["native"]
            requires = [
                impl.Verify {
                    verifier = impl.symbol("milestone_stale_evidence_cannot_close_a_milestone", file = "tests/milestone.rs")
                    method = "integration_test"
                    argument = "Read status on a modified project after a successful run."
                }
                impl.Verify {
                    verifier = impl.file("scripts/formal/Freshness.tla")
                    method = "tlc"
                    argument = "Enumerate all states in the small model including an edit between the final check and publication."
                    mutations = ["omit_read_check"]
                }
            ]
        }
        impl.Obligation("skip") {
            property = "No valid verdict list containing a skipped test can verify."
            critical = True
            scopes = ["native"]
            requires = [
                impl.Verify {
                    verifier = impl.symbol("milestone_ignored_missing_and_conflicting_tests_do_not_pass", file = "tests/milestone.rs")
                    method = "integration_test"
                    argument = "Inspect the passed count after ignored, missing and conflicting Rust tests."
                }
                impl.Verify {
                    verifier = impl.file("scripts/formal/Acceptance.lean")
                    method = "lean4"
                    argument = "Prove the aggregation rule for arbitrary finite lists and verify a counterexample for the mutant."
                    mutations = ["count_skip_as_pass"]
                }
            ]
        }
    ]
}
