//! Guard results are computed once by the repository-only verifier.

#[test]
#[allow(clippy::unwrap_used)]
fn full_guard_json_reports_each_contract_without_rerunning_it() {
    use std::{fs, process::Command};
    let root = std::env::temp_dir().join(format!("guard-json-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("src")).unwrap();
    fs::create_dir(root.join("specs")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='receipt'\nversion='0.1.0'\nedition='2021'\n[workspace]\n",
    )
    .unwrap();
    fs::write(
        root.join("src/lib.rs"),
        r#"
        #[test]
        fn test_count_guard_runs() {
            use std::io::Write;
            std::fs::OpenOptions::new().create(true).append(true).open("count")
                .unwrap().write_all(b"1").unwrap();
        }
    "#,
    )
    .unwrap();
    fs::write(
        root.join("specs/a.spec.md"),
        r#"spec: task
name: "Guard summary"
---

## Intent

Preserve the result of a single contract check for review.

## Boundaries

### Allowed Changes
- src/**

## Completion Criteria

Scenario: Report a successful test
  Test: test_count_guard_runs
  Given a new project
  When guard runs
  Then the count file contains 1
"#,
    )
    .unwrap();
    fs::write(root.join("specs/b.spec.md"), "broken document").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_agent-spec-full"))
        .current_dir(&root)
        .args([
            "guard",
            "--change-scope",
            "none",
            "--min-score",
            "0",
            "--format",
            "json",
        ])
        .env_remove("AGENT_SPEC_TEST_WORKSPACE")
        .env("CARGO_TARGET_DIR", root.join("target"))
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .unwrap();
    assert!(!result.status.success());
    let summaries: serde_json::Value =
        serde_json::from_slice(&result.stdout).unwrap_or_else(|_| panic!("{result:?}"));
    assert_eq!(summaries[0]["passed"], true, "{summaries}");
    assert!(
        summaries[0]["markdown"]
            .as_str()
            .unwrap()
            .contains("Guard summary")
    );
    assert_eq!(summaries[1]["passed"], false);
    assert!(
        summaries[1]["errors"][0]
            .as_str()
            .unwrap()
            .contains("parse error")
    );
    assert_eq!(fs::read(root.join("count")).unwrap(), b"1");
    fs::remove_dir_all(root).unwrap();
}
