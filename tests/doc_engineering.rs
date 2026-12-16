//! Verify the repository standards and the independent documentation checks.
#[test]
fn test_docs_engineering_standards_include_lore_practices() {
    let doc_types = include_str!("../knowledge/standards/canon/doc-types.md");
    let language = include_str!("../knowledge/standards/canon/language.md");
    let format = include_str!("../knowledge/standards/canon/format.md");
    let checklist = include_str!("../knowledge/standards/operational/review-checklist.md");
    let tools = include_str!("../knowledge/standards/tools/README.md");
    let proposal = include_str!("../knowledge/proposals/proposal-template.md");
    let script = include_str!("../skills/agent-docs/scripts/agent-docs");

    for term in [
        "Tutorial",
        "How-To",
        "Reference",
        "Explanation",
        "Internals",
        "ADR",
        "Code-Standard",
        "Landing",
    ] {
        assert!(doc_types.contains(term), "missing doc type {term}");
    }

    for content in [doc_types, language, format, checklist, tools, proposal] {
        assert!(content.contains("Lore"));
        assert!(content.contains("agent-spec"));
    }

    for term in ["canon", "operational", "pre-publish", "rendered preview"] {
        assert!(checklist.contains(term), "missing checklist term {term}");
    }

    for tool in ["Harper", "Chinese docs lint", "markdownlint", "lychee"] {
        assert!(tools.contains(tool), "missing tool doc {tool}");
    }

    for call in [
        "harper-cli",
        "missing-local-link",
        "zh-no-fullwidth-space",
        "zh-no-replacement-char",
        "zh-no-unresolved-placeholder",
        "markdownlint-cli2",
        "lychee",
    ] {
        assert!(script.contains(call), "missing script call {call}");
    }

    for section in [
        "Motivation",
        "Goals",
        "Non-Goals",
        "Compatibility",
        "Migration Plan",
        "Security Considerations",
        "Privacy Considerations",
        "Risks and Assumptions",
        "Alternatives Considered",
        "Unresolved Questions",
    ] {
        assert!(
            proposal.contains(section),
            "missing proposal section {section}"
        );
    }
}

#[test]
fn test_docs_lint_ci_installs_and_requires_all_docs_tools() {
    let workflow = include_str!("../.github/workflows/docs-lint.yml");

    for term in [
        "name: Documentation Lint",
        "cargo install lychee --locked",
        // harper-cli is not on crates.io; CI uses the prebuilt release binary
        "harper-cli-x86_64-unknown-linux-gnu.tar.gz",
        "npm install -g markdownlint-cli2",
        "--external required",
        // bilingual docs: harper runs but only markdownlint/lychee/zh-lint gate
        "--harper-advisory",
        "bash scripts/docs-lint.sh",
        "python3 tests/agent_docs.py",
        "pull_request",
        "push",
    ] {
        assert!(workflow.contains(term), "missing docs lint CI term {term}");
    }
}
