#![allow(clippy::unwrap_used)]

use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Project(PathBuf);

impl Project {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "agent-spec-milestone-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.0.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn spec(&self, items: &str) {
        self.write("milestones/demo.md", &format!(
            "# Release\n\n## Goal\nKeep user files intact.\n\n## Acceptance\n{items}\n\n## References\n- [Guide](../README.md)\n"
        ));
    }

    fn rust(&self, source: &str) {
        self.write(
            "Cargo.toml",
            "[package]\nname='demo'\nversion='0.1.0'\nedition='2021'\n[workspace]\n",
        );
        self.write("src/lib.rs", source);
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_agent-spec"))
            .arg("--code")
            .arg(&self.0)
            .args(args)
            .env("CARGO_NET_OFFLINE", "true")
            .env("CARGO_TARGET_DIR", self.0.join("target"))
            .output()
            .unwrap()
    }

    fn ok(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    fn json(&self, args: &[&str], success: bool) -> Value {
        let out = self.run(&[args, &["--format", "json"]].concat());
        assert_eq!(out.status.success(), success, "{out:?}");
        serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{out:?}"))
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// @spec: milestone-core/minimal
#[test]
fn milestone_init_is_minimal_and_non_destructive() {
    let p = Project::new();
    p.ok(&["init", "demo", "--name", "给用户的发布", "--lang", "zh"]);
    let path = p.0.join("milestones/demo.md");
    let spec = fs::read_to_string(&path).unwrap();
    assert!(spec.starts_with("# 给用户的发布\n"));
    assert_eq!(
        spec.lines()
            .filter(|l| l.starts_with("## "))
            .collect::<Vec<_>>(),
        ["## 目标", "## 验收", "## 相关文档"]
    );
    assert!(!p.0.join("knowledge").exists() && !p.0.join(".agent-spec").exists());
    assert_eq!(
        p.json(&["status", "milestones/demo.md"], true)["state"],
        "pending"
    );
    p.write("milestones/demo.md", "edited");
    assert!(!p.run(&["init", "demo"]).status.success());
    assert_eq!(fs::read_to_string(path).unwrap(), "edited");
    for id in ["../oops", ".hidden", "a/b", "a.md", " ", "a\\b"] {
        assert!(!p.run(&["init", id]).status.success(), "{id}");
    }
}

const TESTS: &str = r#"
#[cfg(test)]
mod invariants {
    // @spec: demo/keep
    // @spec: demo/second
    #[test]
    fn preserves_input() {
        use std::io::Write;
        std::fs::OpenOptions::new().create(true).append(true).open("runs")
            .unwrap().write_all(b"1").unwrap();
    }

    #[test]
    fn preserves_input_unrelated() { panic!("substring match"); }
}
"#;

// @spec: milestone-core/once
#[test]
fn milestone_verify_records_real_evidence_once() {
    let p = Project::new();
    p.spec("- `keep` Input is preserved\n- `second` A second claim\n- [x] Human check");
    p.rust(TESTS);
    let result = p.json(&["verify", "demo"], true);
    assert_eq!(result["state"], "verified");
    assert_eq!(result["passed"], 2);
    assert_eq!(result["reviewed"], 1);
    assert_eq!(result["items"][0]["test"], "invariants::preserves_input");
    assert_eq!(result["items"][2]["verdict"], "reviewed");
    let receipt = p.0.join(".agent-spec/milestones/demo.json");
    let before = fs::read(&receipt).unwrap();
    assert_eq!(p.json(&["status"], true), result);
    assert_eq!(p.json(&["report"], true), result);
    let markdown = p.ok(&["report"]);
    for expected in [
        "# Release",
        "Keep user files",
        "preserves_input",
        "[Guide](../README.md)",
    ] {
        assert!(markdown.contains(expected), "{markdown}");
    }
    assert!(p.ok(&["graph"]).contains("pass"));
    assert_eq!(fs::read(receipt).unwrap(), before);
    assert_eq!(fs::read(p.0.join("runs")).unwrap(), b"1");
}

// @spec: milestone-core/no-false-pass
#[test]
fn milestone_ignored_missing_and_conflicting_tests_do_not_pass() {
    let p = Project::new();
    p.spec("- `ignored` Ignored\n- `missing` Missing\n- `duplicate` Duplicated\n- `broken` Broken");
    p.rust(
        r#"
// @spec: demo/ignored
#[ignore = "deferred"]
#[test]
fn later() { panic!() }
// @spec: demo/duplicate
#[test]
fn one() {}
// @spec: demo/duplicate
#[test]
fn two() {}
// @spec: demo/broken
#[test]
fn wrong() { assert_eq!(1, 2); }
"#,
    );
    let result = p.json(&["verify"], false);
    assert_eq!(result["passed"], 0);
    for (index, verdict) in ["skip", "skip", "uncertain", "fail"].iter().enumerate() {
        assert_eq!(result["items"][index]["verdict"], *verdict, "{result}");
    }
    assert_eq!(p.json(&["report"], true), result);
    let path = p.0.join(".agent-spec/milestones/demo.json");
    let mut forged: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    forged["items"][0]["verdict"] = serde_json::json!("pass");
    fs::write(&path, forged.to_string()).unwrap();
    assert_eq!(p.run(&["status"]).status.code(), Some(2));
    p.spec("- `ignored` Ignored");
    let ignored = p.json(&["verify"], false);
    assert_eq!(ignored["items"][0]["verdict"], "skip");
    assert!(
        ignored["items"][0]["detail"]
            .as_str()
            .unwrap()
            .contains("ignored")
    );
    p.rust("compile_error!(\"build failed\");\n// @spec: demo/ignored\n#[test]\nfn later() {}");
    assert_eq!(
        p.json(&["verify"], false)["items"][0]["verdict"],
        "uncertain"
    );
}

// @spec: milestone-core/fresh
#[test]
fn milestone_stale_evidence_cannot_close_a_milestone() {
    let p = Project::new();
    p.spec("- `keep` Input is preserved");
    p.rust(TESTS);
    p.ok(&["verify"]);
    for file in [
        "src/lib.rs",
        "Cargo.toml",
        "Cargo.lock",
        "milestones/demo.md",
    ] {
        let original = fs::read_to_string(p.0.join(file)).unwrap();
        p.write(file, &format!("{original}\n"));
        let status = p.json(&["status"], true);
        assert_eq!(status["state"], "stale", "{file}");
        assert_eq!(status["passed"], 0);
        assert!(p.ok(&["graph"]).contains("stale"));
        assert!(p.ok(&["report"]).contains("stale"));
        p.write(file, &original);
    }
    let receipt = ".agent-spec/milestones/demo.json";
    let mut saved: Value = serde_json::from_slice(&fs::read(p.0.join(receipt)).unwrap()).unwrap();
    saved["items"] = serde_json::json!([]);
    p.write(receipt, &saved.to_string());
    assert!(!p.run(&["status"]).status.success());
    p.write(receipt, "{");
    assert!(!p.run(&["report"]).status.success());
    assert_eq!(fs::read(p.0.join("runs")).unwrap(), b"1");
}

// @spec: milestone-core/graphs
#[test]
fn milestone_graph_shows_tasks_and_architecture() {
    let p = Project::new();
    p.spec("- [ ] 保留输入\n- [ ] Verify \"quote\"] --> forged[\"node <script>");
    p.rust("pub mod reader;\nmod writer;\n// mod ghost;\nconst TEXT: &str = \"mod absent;\";\n");
    let tasks = p.ok(&["graph", "demo"]);
    assert!(tasks.contains("flowchart") && tasks.contains("保留输入"));
    assert!(!tasks.contains("--> forged") && !tasks.contains("<script>"));
    let arch = p.ok(&["graph", "--kind", "architecture"]);
    assert!(arch.contains("reader") && arch.contains("writer") && arch.contains("src/lib.rs"));
    assert!(!arch.contains("ghost") && !arch.contains("absent"));
    assert!(!p.0.join(".agent-spec").exists() && !p.0.join("target").exists());
}

#[test]
fn milestone_rejects_incomplete_or_ambiguous_input() {
    let p = Project::new();
    for items in [
        "",
        "- `x` First\n- `x` Second",
        "- [x] `machine` Bypass",
        "- [ ]",
        "- [x]no-space",
        "oops",
    ] {
        p.spec(items);
        assert!(!p.run(&["verify"]).status.success(), "{items}");
    }
    p.write("milestones/demo.md", "# Bad\n## Goal\nMissing sections");
    assert!(!p.run(&["status"]).status.success());
    p.spec("- Pending\n- [ ] More");
    assert_eq!(p.json(&["verify"], false)["items"][0]["verdict"], "pending");
    p.spec("- [x] Reviewed");
    let result = p.json(&["verify"], true);
    assert_eq!(result["passed"], 0);
    assert_eq!(result["reviewed"], 1);
    p.ok(&["init", "other", "--lang", "en"]);
    assert!(!p.run(&["verify"]).status.success());
    assert!(p.ok(&["status", "demo"]).contains("verified"));
}

// @spec: milestone-core/cli
#[test]
fn milestone_help_has_only_the_five_default_commands() {
    let p = Project::new();
    let help = p.ok(&["--help"]);
    let commands: Vec<_> = help
        .split("Commands:\n")
        .nth(1)
        .unwrap()
        .split("\n\n")
        .next()
        .unwrap()
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    assert_eq!(commands, ["init", "verify", "status", "graph", "report"]);
}

// @spec: milestone-core/standalone
#[test]
fn milestone_default_build_excludes_graph_dependencies() {
    // Inspect the resolved default build, including transitive dependencies.
    // This also runs when the enclosing test suite was built with --all-features.
    let tree = Command::new(env!("CARGO"))
        .args([
            "tree",
            "--locked",
            "--offline",
            "-p",
            env!("CARGO_PKG_NAME"),
            "--edges",
            "normal,build",
            "--prefix",
            "none",
            "--format",
            "{p}",
        ])
        .output()
        .unwrap();
    assert!(tree.status.success(), "{tree:?}");
    let text = String::from_utf8(tree.stdout).unwrap();
    let mut packages = text
        .lines()
        .filter_map(|line| line.split_whitespace().next());
    assert_eq!(packages.next(), Some(env!("CARGO_PKG_NAME")));
    for name in packages {
        assert!(
            !matches!(name, "rust-atlas" | "agent-spec-code-graph-provider"),
            "the default build pulled in {name}"
        );
    }
}

// @spec: milestone-core/identity
#[test]
fn milestone_resolves_declared_modules_and_exact_targets() {
    let p = Project::new();
    p.spec("- `guard` Run the actual test");
    p.rust("#[cfg(test)] mod shadow { #[test] fn never_selected() {} }");
    p.write(
        "src/shadow.rs",
        "// @spec: demo/guard\n#[test] fn never_selected() { panic!() }",
    );
    let detached = p.json(&["verify"], false);
    assert_eq!(detached["items"][0]["verdict"], "skip");
    p.rust("#[cfg(test)] mod shadow;");
    assert_eq!(p.json(&["verify"], false)["items"][0]["verdict"], "fail");
    p.write(
        "src/shadow.rs",
        "// @spec: demo/guard\n#[test]\n#[should_panic]\nfn never_selected() { panic!() }",
    );
    assert_eq!(
        p.json(&["verify"], true)["items"][0]["test"],
        "shadow::never_selected"
    );
    // A successful unmarked alternative must not stand in for a disabled test.
    p.rust(
        r#"
// @spec: demo/guard
#[cfg(any())]
#[test]
fn conditional() { panic!() }
#[cfg(not(any()))]
#[test]
fn conditional() {}
"#,
    );
    let ambiguous = p.json(&["verify"], false);
    assert_eq!(ambiguous["items"][0]["verdict"], "uncertain");
    assert_eq!(ambiguous["passed"], 0);
    p.spec("- `main` Only check the selected binary");
    p.write(
        "src/main.rs",
        "fn main() {}\n// @spec: demo/main\n#[test]\nfn unique() {}",
    );
    p.write(
        "src/bin/unrelated.rs",
        "fn main() {}\n#[test] fn unique() { panic!() }",
    );
    assert_eq!(
        p.json(&["verify"], true)["items"][0]["source"],
        "src/main.rs"
    );
}

#[test]
fn milestone_does_not_publish_if_the_input_changes_mid_run() {
    let p = Project::new();
    p.spec("- `race` Guard the snapshot");
    p.rust("// @spec: demo/race\n#[test] fn changing_input() {std::fs::write(\"src/change.rs\", \"\").unwrap();}");
    let out = p.run(&["verify"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("inputs changed"));
    assert!(!p.0.join(".agent-spec/milestones/demo.json").exists());
}

#[cfg(unix)]
#[test]
fn milestone_paths_never_follow_links_out_of_the_project() {
    use std::os::unix::fs::symlink;
    let p = Project::new();
    let external = Project::new();
    symlink(&external.0, p.0.join("milestones")).unwrap();
    assert!(!p.run(&["init", "demo"]).status.success());
    assert!(!external.0.join("demo.md").exists());
    fs::remove_file(p.0.join("milestones")).unwrap();
    p.spec("- [x] Reviewed");
    symlink(&external.0, p.0.join(".agent-spec")).unwrap();
    assert!(!p.run(&["verify"]).status.success());
    assert!(!external.0.join("milestones").exists());
    symlink(
        p.0.join("milestones/demo.md"),
        p.0.join("milestones/alias.md"),
    )
    .unwrap();
    assert!(!p.run(&["status", "alias"]).status.success());
}

// Transport fixture. Without arguments the same executable acts as an
// explicitly supplied producer. AEL replies are chosen by each test.
fn ael_fixture(p: &Project, obligations: Value, accepted: bool) -> String {
    use serde_json::json;
    let mut report = json!({"status":"evaluated","assurance":{
        "context":"CONTEXT","revision":"original","passed":false,"observations":[],
        "claims":[{"claim":"invariant.example","obligations":obligations}]
    }});
    p.write("plan.json", &report.to_string());
    report["assurance"]["passed"] = json!(accepted);
    p.write("result.json", &report.to_string());
    p.write(
        "Cargo.lock",
        "version = 4\n\n[[package]]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    );
    p.write("probe.rs", r#"
use std::{env,fs,io::{self,Read,Write}};
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() {
        let mut plan = Vec::new();
        io::stdin().read_to_end(&mut plan).unwrap();
        fs::write("producer-plan.json",plan).unwrap();
        fs::OpenOptions::new().create(true).append(true).open("producer-runs").unwrap().write_all(b"x").unwrap();
        let result = fs::read_to_string("producer.json").unwrap();
        if result=="crash" { std::process::exit(1) }
        if fs::metadata("change-input").is_ok() { fs::write("Cargo.lock","changed").unwrap(); }
        print!("{result}");
        return;
    }
    assert_eq!(&args[..3], ["assurance","--json","--context"]);
    assert_eq!(env::var("AEL_NO_DAEMON").unwrap(),"1");
    let context = &args[3];
    let (report, code) = if args.len() == 4 {
        fs::write("captured",context).unwrap();
        ("plan.json", if std::path::Path::new("blocked").exists() {3} else {1})
    } else {
        assert!(matches!(args.len(),6|8));
        assert_eq!(fs::read_to_string("captured").unwrap(), *context);
        for (i,arg) in args[4..].chunks_exact(2).enumerate() {
            assert_eq!(arg[0],"--evidence");
            fs::copy(&arg[1],["submitted.json","extra.json"][i]).unwrap();
        }
        ("result.json",if fs::read_to_string("result.json").unwrap().contains("\"passed\":true"){0}else{1})
    };
    println!("{}",fs::read_to_string(report).unwrap().replace("CONTEXT",context));
    std::process::exit(code);
}
"#);
    let bin =
        p.0.join(format!("local ael{}", std::env::consts::EXE_SUFFIX));
    let output = Command::new("rustc")
        .current_dir(&p.0)
        .args(["probe.rs", "-o"])
        .arg(&bin)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    bin.to_str().unwrap().to_owned()
}

fn obligation(id: &str, method: &str, verifier: &str) -> Value {
    serde_json::json!({"id":id, "property":id, "scopes":[
        {"scope":"native","checks":[{"method":method,"verifier":verifier}]}
    ]})
}

fn submitted(p: &Project) -> Value {
    serde_json::from_slice(&fs::read(p.0.join("submitted.json")).unwrap()).unwrap()
}

fn formal_bundle() -> Value {
    serde_json::json!({
        "version":1,"revision":"original","records":[{
            "claim":"invariant.example", "obligation":"fresh", "scope":"native",
            "method":"tlc", "verifier":"file:proofs/Freshness.tla", "result":"supports",
            "artifact":"proof.log", "producer":"local-model", "mutations":{"remove_check":"killed"}
        }]
    })
}

// @spec: milestone-core/producer
#[test]
fn milestone_ael_combines_explicit_producer_and_rust_once() {
    let p = Project::new();
    p.rust(r#"#[test] fn actual() { std::fs::File::create_new("ran").unwrap(); }"#);
    let mut proof = obligation("fresh", "tlc", "file:proofs/Freshness.tla");
    proof["scopes"][0]["checks"][0]["mutations"] = serde_json::json!(["remove_check"]);
    let checks = [
        obligation("actual", "unit_test", "symbol:src/lib.rs#actual"),
        proof,
    ];
    let binary = ael_fixture(&p, serde_json::json!(checks), true);
    let bundle = formal_bundle();
    p.write("producer.json", &bundle.to_string());
    let report = p.json(&["verify", "--ael", &binary, "--producer", &binary], true);
    assert_eq!(report["assurance"]["passed"], true);
    assert_eq!(fs::read(p.0.join("producer-runs")).unwrap(), b"x");
    let plan: Value =
        serde_json::from_slice(&fs::read(p.0.join("producer-plan.json")).unwrap()).unwrap();
    assert_eq!(plan["revision"], "original");
    assert_eq!(
        plan["context"],
        fs::read_to_string(p.0.join("captured")).unwrap()
    );
    assert_eq!(plan["claims"][0]["obligations"], serde_json::json!(checks));
    assert_eq!(submitted(&p)["records"][0]["result"], "supports");
    let extra: Value = serde_json::from_slice(&fs::read(p.0.join("extra.json")).unwrap()).unwrap();
    assert_eq!(extra, bundle);
}

#[test]
fn milestone_ael_producer_is_opt_in_and_preserves_ael_judgment() {
    let p = Project::new();
    let formal = obligation("fresh", "tlc", "file:proofs/Freshness.tla");
    let binary = ael_fixture(&p, serde_json::json!([formal]), false);
    p.write("producer.json", &formal_bundle().to_string());
    assert_eq!(
        p.run(&["verify", "--producer", &binary]).status.code(),
        Some(2)
    );
    assert_eq!(p.run(&["verify", "--ael", &binary]).status.code(), Some(1));
    assert!(!p.0.join("producer-runs").exists());
    assert!(!p.0.join("submitted.json").exists());
    let args = ["verify", "--ael", &binary, "--producer", &binary];
    assert_eq!(p.run(&args).status.code(), Some(1));
    assert_eq!(submitted(&p), formal_bundle());
    // A blocked plan must not execute the producer either.
    p.write("blocked", "");
    p.write(
        "plan.json",
        r#"{"status":"readonly_spec_blocked","diagnostics":[{"message":"Review the lock change"}]}"#,
    );
    let blocked = p.run(&["verify", "--ael", &binary, "--lang", "zh"]);
    assert_eq!(blocked.status.code(), Some(3));
    let message = String::from_utf8(blocked.stderr).unwrap();
    assert!(message.contains("需要人工复核") && message.contains("Review the lock change"));
    assert_eq!(fs::read(p.0.join("producer-runs")).unwrap(), b"x");
}

#[test]
fn milestone_ael_rejects_invalid_producer_evidence() {
    let p = Project::new();
    let formal = obligation("fresh", "tlc", "file:proofs/Freshness.tla");
    let binary = ael_fixture(&p, serde_json::json!([formal]), true);
    let args = ["verify", "--ael", &binary, "--producer", &binary];
    let original = formal_bundle().to_string();
    for bad in [
        "crash".to_string(),
        "garbage".to_string(),
        r#"{"version":1,"revision":"original","records":[]}"#.to_string(),
        original.replace("original", "stale"),
        original.replace("\"version\":1", "\"version\":2"),
    ] {
        p.write("producer.json", &bad);
        let result = p.run(&args);
        assert_eq!(result.status.code(), Some(2), "{bad}: {result:?}");
        assert!(!p.0.join("submitted.json").exists());
    }
    assert_eq!(fs::read(p.0.join("producer-runs")).unwrap(), b"xxxxx");
    p.write("producer.json", &original);
    p.write("change-input", "");
    let result = p.run(&args);
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("changed"));
    assert!(!p.0.join("submitted.json").exists());
}

// @spec: milestone-core/ael
#[test]
fn milestone_ael_runs_shared_checks_once_without_markdown() {
    let p = Project::new();
    p.rust("#[test] fn observed() { panic!(\"wrong target\") }");
    p.write("tests/check.rs", r#"
        #[test] fn observed() {
            use std::io::Write;
            std::fs::OpenOptions::new().create(true).append(true).open("runs").unwrap().write_all(b"x").unwrap();
        }
        #[test] fn observed_other() { panic!("wrong test") }
    "#);
    let symbol = "symbol:tests/check.rs#observed";
    let plan = ["first", "second"].map(|id| obligation(id, "integration_test", symbol));
    let binary = ael_fixture(&p, serde_json::json!(plan), true);
    let result = p.json(&["verify", "--ael", &binary], true);
    assert_eq!(result["assurance"]["passed"], true);
    assert_eq!(fs::read_to_string(p.0.join("runs")).unwrap(), "x");
    let bundle = submitted(&p);
    assert_eq!(bundle["version"], 1);
    assert_eq!(bundle["revision"], "original");
    assert_eq!(bundle["records"].as_array().unwrap().len(), 2);
    for (i, id) in ["first", "second"].into_iter().enumerate() {
        let record = &bundle["records"][i];
        assert_eq!(record["obligation"], id);
        assert_eq!(record["verifier"], symbol);
        assert_eq!(record["result"], "supports");
        assert_eq!(record["scope"], "native");
        assert!(record.get("reviewer").is_none() && record.get("mutations").is_none());
        let artifact = p.0.join(record["artifact"].as_str().unwrap());
        let bytes = fs::read(&artifact).unwrap();
        assert!(
            artifact
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with(blake3::hash(&bytes).to_hex().as_str())
        );
    }
    assert!(!p.0.join("milestones").exists() && !p.0.join(".ael").exists());
    assert_eq!(
        p.run(&["verify", "demo", "--ael", &binary]).status.code(),
        Some(2)
    );
}

#[test]
fn milestone_ael_never_invents_support() {
    let p = Project::new();
    p.rust(
        r#"
        #[test] #[ignore] fn ignored() {}
        #[test] fn broken() { panic!("fixture failed before checking behavior") }
        #[test] fn unexpected() { std::fs::write("wrong","").unwrap(); }
        #[cfg(any())] #[test] fn duplicate() {}
        #[cfg(not(any()))] #[test] fn duplicate() {}
    "#,
    );
    let mut checks = ["ignored", "broken", "missing", "duplicate"]
        .map(|id| obligation(id, "unit_test", &format!("symbol:src/lib.rs#{id}")))
        .to_vec();
    checks.push(obligation(
        "wrong-target",
        "integration_test",
        "symbol:src/lib.rs#unexpected",
    ));
    checks.push(obligation(
        "review",
        "manual_review",
        "symbol:src/lib.rs#unexpected",
    ));
    checks.push(obligation("label", "unit_test", "label:unexpected"));
    let mut wasm = obligation("other", "unit_test", "symbol:src/lib.rs#unexpected");
    wasm["scopes"][0]["scope"] = "wasm".into();
    checks.push(wasm);
    let binary = ael_fixture(&p, serde_json::json!(checks), false);
    assert_eq!(p.run(&["verify", "--ael", &binary]).status.code(), Some(1));
    let bundle = submitted(&p);
    let records = bundle["records"].as_array().unwrap();
    assert_eq!(records.len(), 5, "{bundle}");
    // A setup panic is a test failure without an observed counterexample.
    assert_eq!(records[1]["result"], "inconclusive");
    let artifact = p.0.join(records[1]["artifact"].as_str().unwrap());
    let results: Value = serde_json::from_slice(&fs::read(artifact).unwrap()).unwrap();
    assert_eq!(results["items"][1]["verdict"], "fail");
    assert!(
        records
            .iter()
            .all(|r| r["scope"] == "native" && r["result"] != "supports")
    );
    assert!(!p.0.join("wrong").exists());
}

#[test]
fn milestone_ael_blocks_readonly_changes_and_revision_drift() {
    let p = Project::new();
    p.rust(r#"#[test] fn exact() { std::fs::write("ran", "").unwrap(); }"#);
    let check = obligation("complete", "unit_test", "symbol:src/lib.rs#exact");
    let binary = ael_fixture(&p, serde_json::json!([check]), true);
    let args = ["verify", "--ael", &binary];
    let original = fs::read_to_string(p.0.join("plan.json")).unwrap();
    p.write("blocked", "");
    p.write(
        "plan.json",
        r#"{"status":"readonly_spec_blocked","diagnostics":[]}"#,
    );
    assert_eq!(p.run(&args).status.code(), Some(3));
    assert!(!p.0.join("ran").exists() && !p.0.join(".agent-spec").exists());
    fs::remove_file(p.0.join("blocked")).unwrap();
    p.write("plan.json", &original.replace("CONTEXT", "other-build"));
    assert_eq!(p.run(&args).status.code(), Some(2));
    assert!(!p.0.join("ran").exists());
    p.write("plan.json", &original);
    let result = fs::read_to_string(p.0.join("result.json")).unwrap();
    p.write("result.json", &result.replace("original", "changed"));
    assert_eq!(p.run(&args).status.code(), Some(2));
    assert_eq!(submitted(&p)["revision"], "original");
    assert!(p.0.join("ran").exists());
    fs::remove_file(p.0.join("submitted.json")).unwrap();
    p.rust(r#"#[test] fn exact() { std::fs::write("src/edited.rs", "").unwrap(); }"#);
    assert_eq!(p.run(&args).status.code(), Some(2));
    assert!(p.0.join("src/edited.rs").exists() && !p.0.join("submitted.json").exists());
}

#[test]
fn milestone_ael_shows_open_promises_before_verified_ones() {
    let p = Project::new();
    p.rust("#[test] fn example() {}");
    let check = obligation("missing", "unit_test", "symbol:src/lib.rs#missing");
    let binary = ael_fixture(&p, serde_json::json!([check]), false);
    let path = p.0.join("result.json");
    let mut report: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    report["assurance"]["coverage"] = serde_json::json!({
        "scopes":2, "supported_scopes":1, "critical_gaps":1
    });
    report["assurance"]["claims"] = serde_json::json!([
        {"claim":"a", "statement":"前八个可以进入", "status":"verified_within_scope",
         "obligations":[{"status":"verified_within_scope","property":"不要重复显示"}]},
        {"claim":"b", "statement":"池容量有限", "status":"inconclusive",
         "obligations":[{"status":"inconclusive", "property":"拒绝第九个请求"}]}
    ]);
    fs::write(path, report.to_string()).unwrap();
    let result = p.run(&["verify", "--ael", &binary, "--lang", "zh"]);
    assert_eq!(result.status.code(), Some(1));
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(text.contains("已验证 1/2 个场景，关键缺口 1 个"));
    assert!(text.contains("证据不足 · 池容量有限"));
    assert!(text.find("拒绝第九个请求").unwrap() < text.find("前八个可以进入").unwrap());
    assert!(!text.contains("不要重复显示"));
}

// @spec: milestone-core/readable
#[test]
fn milestone_human_report_separates_open_work_and_technical_evidence() {
    let p = Project::new();
    p.write("milestones/demo.md",
        "# 保留用户文件\n\n## 目标\n升级后用户仍能打开原来的文件。\n\n## 验收\n- `keep` 保留文件内容。\n- [ ] 用户确认预览。\n- [x] 人工检查文件名。\n- `unbound` 保留时间戳。\n\n## 相关文档\n- [指南](../README.md)\n");
    p.rust(TESTS);
    let result = p.json(&["verify"], false);
    let page = p.ok(&["report"]);
    let (main, details) = page.split_once("<details>").unwrap();
    for phrase in [
        "# 保留用户文件",
        "升级后用户仍能打开原来的文件。",
        "已确认 2/4 项（测试通过 1 项，人工确认 1 项），剩余 2 项",
        "## 下一步",
        "为未绑定的验收项补上测试",
        "请由人核对待确认项",
        "待人工确认",
        "缺少对应测试",
        "用户确认预览",
        "保留时间戳",
        "## 相关文档",
    ] {
        assert!(main.contains(phrase), "{page}");
    }
    assert!(main.find("保留时间戳").unwrap() < main.find("保留文件内容").unwrap());
    assert!(!main.contains("invariants::"));
    assert!(details.contains("invariants::preserves_input") && details.contains("demo/keep"));
    assert!(p.ok(&["status"]).contains("验收未完成"));
    assert!(p.ok(&["graph"]).contains("测试通过"));
    assert!(p.ok(&["report", "--lang", "en"]).contains("Still open"));
    assert_eq!(p.json(&["report", "--lang", "en"], true), result);
    assert_eq!(fs::read(p.0.join("runs")).unwrap(), b"1");
    p.rust(&format!("{TESTS}\n// changed"));
    let stale = p.ok(&["report"]);
    assert!(stale.contains("证据已过期") && stale.contains("重新验收"));
    assert!(!stale.contains("invariants::preserves_input"));
    assert_eq!(fs::read(p.0.join("runs")).unwrap(), b"1");
}
