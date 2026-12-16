use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use crate::spec_core::{
    Evidence, ReviewMode, Scenario, ScenarioResult, SpecError, SpecResult, StepVerdict,
    TestSelector, Verdict,
};

use super::{VerificationContext, Verifier};
use crate::test_summary::Summary;

pub struct TestVerifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BindingSource {
    ExplicitScenarioSelector,
    LegacyComment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TestBinding {
    selector: TestSelector,
    source: BindingSource,
}

impl Verifier for TestVerifier {
    fn name(&self) -> &str {
        "test"
    }

    fn verify(&self, ctx: &VerificationContext) -> SpecResult<Vec<ScenarioResult>> {
        let Some(workspace_root) = find_workspace_root(&ctx.code_paths) else {
            return Ok(Vec::new());
        };

        let legacy_bindings = collect_legacy_comment_bindings(&ctx.code_paths)?;
        let mut results = Vec::new();

        for scenario in &ctx.resolved_spec.all_scenarios {
            let Some(binding) = resolve_test_binding(scenario, &legacy_bindings) else {
                continue;
            };

            let started = Instant::now();
            let mut command_args = build_cargo_test_args(&binding.selector);
            // Opt in when verifying contracts for feature-gated binaries or workspace members.
            if std::env::var("AGENT_SPEC_TEST_WORKSPACE").as_deref() == Ok("1") {
                command_args.push("--all-features".into());
                if binding.selector.package.is_none() {
                    command_args.push("--workspace".into());
                }
            }
            let output = Command::new("cargo")
                .args(&command_args)
                .current_dir(&workspace_root)
                .output()
                .map_err(|err| {
                    SpecError::Verification(format!("failed to run cargo test: {err}"))
                })?;
            let duration_ms = started.elapsed().as_millis() as u64;

            let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
            let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
            let combined = if stderr.trim().is_empty() {
                stdout.clone()
            } else if stdout.trim().is_empty() {
                stderr.clone()
            } else {
                format!("{stdout}\n{stderr}")
            };
            let summary = Summary::parse(&stdout);
            let verdict = test_run_verdict(output.status.success(), summary, scenario.review);
            let selector_label = binding.selector.label();
            let reason = if verdict == Verdict::Uncertain {
                format!(
                    "could not verify `{selector_label}`: build failure or incomplete test results"
                )
            } else if verdict == Verdict::Skip && summary.is_some_and(|s| s.ignored > 0) {
                format!("test selector `{selector_label}` matched only ignored tests")
            } else if verdict == Verdict::Skip {
                format!("test selector `{selector_label}` matched zero tests")
            } else if output.status.success() {
                match binding.source {
                    BindingSource::ExplicitScenarioSelector => {
                        format!("covered by explicit test `{selector_label}`")
                    }
                    BindingSource::LegacyComment => {
                        format!("covered by legacy @spec test `{selector_label}`")
                    }
                }
            } else {
                match binding.source {
                    BindingSource::ExplicitScenarioSelector => {
                        format!("explicit test `{selector_label}` failed")
                    }
                    BindingSource::LegacyComment => {
                        format!("legacy @spec test `{selector_label}` failed")
                    }
                }
            };

            let step_results = scenario
                .steps
                .iter()
                .map(|step| StepVerdict {
                    step_text: step.text.clone(),
                    verdict,
                    reason: reason.clone(),
                })
                .collect();

            results.push(ScenarioResult {
                scenario_name: scenario.name.clone(),
                verdict,
                step_results,
                evidence: vec![Evidence::TestOutput {
                    test_name: selector_label,
                    stdout: combined,
                    passed: matches!(verdict, Verdict::Pass | Verdict::PendingReview),
                    package: binding.selector.package.clone(),
                    level: binding.selector.level.clone(),
                    test_double: binding.selector.test_double.clone(),
                    targets: binding.selector.targets.clone(),
                }],
                duration_ms,
                provenance: None,
            });
        }

        Ok(results)
    }
}

fn find_workspace_root(code_paths: &[PathBuf]) -> Option<PathBuf> {
    for path in code_paths {
        let mut current = if path.is_file() {
            path.parent()?.to_path_buf()
        } else {
            path.clone()
        };

        loop {
            if current.join("Cargo.toml").is_file() {
                return Some(current);
            }
            if !current.pop() {
                break;
            }
        }
    }

    None
}

fn collect_legacy_comment_bindings(code_paths: &[PathBuf]) -> SpecResult<HashMap<String, String>> {
    let mut bindings = HashMap::new();
    let mut files = Vec::new();

    for path in code_paths {
        if path.is_file() {
            if path.extension().is_some_and(|ext| ext == "rs") {
                files.push(path.clone());
            }
        } else if path.is_dir() {
            collect_rust_files(path, &mut files);
        }
    }

    for file in files {
        let content = fs::read_to_string(&file)?;
        for (scenario, test_name) in extract_bindings(&content) {
            bindings.entry(scenario).or_insert(test_name);
        }
    }

    Ok(bindings)
}

fn resolve_test_binding(
    scenario: &Scenario,
    legacy_bindings: &HashMap<String, String>,
) -> Option<TestBinding> {
    if let Some(selector) = scenario.test_selector.as_ref() {
        return Some(TestBinding {
            selector: selector.clone(),
            source: BindingSource::ExplicitScenarioSelector,
        });
    }

    legacy_bindings
        .get(&scenario.name)
        .map(|selector| TestBinding {
            selector: TestSelector::filter_only(selector.clone()),
            source: BindingSource::LegacyComment,
        })
}

fn build_cargo_test_args(selector: &TestSelector) -> Vec<String> {
    let mut args = vec!["test".to_string(), "-q".to_string()];
    if let Some(package) = &selector.package {
        args.push("-p".to_string());
        args.push(package.clone());
    }
    args.push(selector.filter.clone());
    args
}

fn test_run_verdict(success: bool, summary: Option<Summary>, review: ReviewMode) -> Verdict {
    match summary {
        Some(s) if s.failed > 0 => Verdict::Fail,
        None => Verdict::Uncertain,
        Some(_) if !success => Verdict::Uncertain,
        Some(s) if s.passed == 0 => Verdict::Skip,
        Some(_) if review == ReviewMode::Human => Verdict::PendingReview,
        Some(_) => Verdict::Pass,
    }
}

fn collect_rust_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            if let Some(name) = path.file_name().and_then(|name| name.to_str())
                && (name.starts_with('.') || name == "target")
            {
                continue;
            }
            collect_rust_files(&path, files);
        } else if file_type.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
}

fn extract_bindings(source: &str) -> Vec<(String, String)> {
    let mut bindings = Vec::new();
    let mut pending_specs = Vec::new();
    let mut saw_test_attr = false;

    for line in source.lines() {
        let trimmed = line.trim();

        if let Some(spec_name) = trimmed
            .strip_prefix("// @spec:")
            .or_else(|| trimmed.strip_prefix("/// @spec:"))
        {
            pending_specs.push(spec_name.trim().to_string());
            continue;
        }

        if trimmed.starts_with("#[test]") || trimmed.starts_with("#[tokio::test") {
            saw_test_attr = true;
            continue;
        }

        if saw_test_attr && trimmed.starts_with("fn ") {
            if let Some(test_name) = extract_fn_name(trimmed) {
                for spec_name in pending_specs.drain(..) {
                    bindings.push((spec_name, test_name.clone()));
                }
            }
            saw_test_attr = false;
            continue;
        }

        if !trimmed.starts_with("#[") && !trimmed.is_empty() {
            pending_specs.clear();
            saw_test_attr = false;
        }
    }

    bindings
}

fn extract_fn_name(line: &str) -> Option<String> {
    let rest = line.strip_prefix("fn ")?;
    let name = rest.split('(').next()?.trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::collections::HashMap;

    use crate::spec_core::{ReviewMode, Scenario, Span, TestSelector, Verdict};

    use super::{
        BindingSource, Summary, build_cargo_test_args, extract_bindings, resolve_test_binding,
        test_run_verdict,
    };

    #[test]
    fn test_cargo_test_executed_count_distinguishes_zero_match_from_mixed_targets() {
        let empty = "running 0 tests\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 10 filtered out";
        let hit = "running 1 test\n.\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out";
        assert_eq!(Summary::parse(empty), Some(Summary::default()));
        assert_eq!(
            Summary::parse(&format!("{empty}\n{hit}\n{empty}"))
                .unwrap()
                .passed,
            1
        );
    }

    #[test]
    fn test_ignored_tests_are_not_executed_evidence() {
        let output = "running 1 test\ni\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
        assert_eq!(
            test_run_verdict(true, Summary::parse(output), ReviewMode::Auto),
            Verdict::Skip
        );
    }

    #[test]
    fn test_run_verdict_distinguishes_build_from_test_failure() {
        let empty = Some(Summary::default());
        let pass = Some(Summary {
            passed: 1,
            ..Summary::default()
        });
        let fail = Some(Summary {
            failed: 1,
            ..Summary::default()
        });
        assert_eq!(
            test_run_verdict(true, empty, ReviewMode::Auto),
            Verdict::Skip
        );
        assert_eq!(
            test_run_verdict(true, pass, ReviewMode::Auto),
            Verdict::Pass
        );
        assert_eq!(
            test_run_verdict(true, pass, ReviewMode::Human),
            Verdict::PendingReview
        );
        assert_eq!(
            test_run_verdict(false, fail, ReviewMode::Auto),
            Verdict::Fail
        );
        assert_eq!(
            test_run_verdict(false, empty, ReviewMode::Auto),
            Verdict::Uncertain
        );
        assert_eq!(
            test_run_verdict(false, pass, ReviewMode::Auto),
            Verdict::Uncertain
        );
        assert_eq!(
            test_run_verdict(true, None, ReviewMode::Auto),
            Verdict::Uncertain
        );
    }

    #[test]
    fn extracts_spec_bindings_from_test_comments() {
        let source = r#"
// @spec: 场景一
// @spec: 场景二
#[test]
fn test_example() {}
"#;

        let bindings = extract_bindings(source);
        assert_eq!(bindings.len(), 2);
        assert_eq!(
            bindings[0],
            ("场景一".to_string(), "test_example".to_string())
        );
        assert_eq!(
            bindings[1],
            ("场景二".to_string(), "test_example".to_string())
        );
    }

    #[test]
    fn ignores_comments_not_followed_by_a_test() {
        let source = r#"
// @spec: 场景一
fn helper() {}
"#;

        assert!(extract_bindings(source).is_empty());
    }

    #[test]
    fn test_explicit_scenario_selector_takes_precedence_over_legacy_comment_binding() {
        let scenario = Scenario {
            name: "场景一".into(),
            steps: Vec::new(),
            test_selector: Some(TestSelector::filter_only(
                "test_explicit_scenario_selector_takes_precedence_over_legacy_comment_binding",
            )),
            tags: Vec::new(),
            review: Default::default(),
            mode: Default::default(),
            depends_on: vec![],
            rule: None,
            span: Span::default(),
        };
        let legacy = HashMap::from([("场景一".to_string(), "legacy_test_name".to_string())]);

        let binding = resolve_test_binding(&scenario, &legacy).unwrap();
        assert_eq!(
            binding.selector,
            TestSelector::filter_only(
                "test_explicit_scenario_selector_takes_precedence_over_legacy_comment_binding"
            )
        );
        assert_eq!(binding.source, BindingSource::ExplicitScenarioSelector);
    }

    #[test]
    fn test_legacy_comment_binding_is_used_when_no_explicit_selector_exists() {
        let scenario = Scenario {
            name: "场景一".into(),
            steps: Vec::new(),
            test_selector: None,
            tags: Vec::new(),
            review: Default::default(),
            mode: Default::default(),
            depends_on: vec![],
            rule: None,
            span: Span::default(),
        };
        let legacy = HashMap::from([(
            "场景一".to_string(),
            "test_legacy_comment_binding_is_used_when_no_explicit_selector_exists".to_string(),
        )]);

        let binding = resolve_test_binding(&scenario, &legacy).unwrap();
        assert_eq!(
            binding.selector,
            TestSelector::filter_only(
                "test_legacy_comment_binding_is_used_when_no_explicit_selector_exists"
            )
        );
        assert_eq!(binding.source, BindingSource::LegacyComment);
    }

    #[test]
    fn test_build_cargo_test_command_with_package_selector() {
        let selector = TestSelector {
            package: Some("spec-parser".into()),
            filter: "test_parse_structured_test_selector_block".into(),
            level: None,
            test_double: None,
            targets: None,
        };

        let args = build_cargo_test_args(&selector);
        assert_eq!(
            args,
            vec![
                "test".to_string(),
                "-q".to_string(),
                "-p".to_string(),
                "spec-parser".to_string(),
                "test_parse_structured_test_selector_block".to_string(),
            ]
        );
    }
}
