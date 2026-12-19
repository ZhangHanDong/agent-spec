//! Test the public getting-started workflow without touching installed tools.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Sandbox(PathBuf);

impl Sandbox {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("agent-spec {name} {}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn test_public_package_is_independent_of_workspace_tools() {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--locked",
            "--offline",
            "--no-deps",
            "--format-version",
            "1",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let packages = metadata["packages"].as_array().unwrap();
    let public = packages.iter().find(|p| p["name"] == "agent-spec").unwrap();
    let binaries: Vec<_> = public["targets"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["kind"][0] == "bin")
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(binaries, ["agent-spec"]);
    for dep in public["dependencies"].as_array().unwrap() {
        assert!(
            dep["path"].is_null(),
            "workspace dependency in published CLI: {dep}"
        );
    }
    let internal = packages
        .iter()
        .find(|p| p["name"] == "agent-spec-contract-tools")
        .unwrap();
    assert_eq!(internal["publish"], serde_json::json!([]));
}

#[test]
fn checkout_instructions_and_template_use_the_cli_release() {
    let tag = format!("v{}", env!("CARGO_PKG_VERSION"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in [
        "README.md",
        "book/src/ch01-first-run.md",
        "docs/site.js",
        "docs/ci-templates/contract-guard-minimal.yml",
    ] {
        let text = fs::read_to_string(root.join(file)).unwrap();
        assert!(text.contains(&format!("--branch {tag} ")), "{file}");
    }
    let site = fs::read_to_string(root.join("docs/index.html")).unwrap();
    assert!(site.contains(&format!("class=\"version\">{tag}</span>")));
    assert!(site.contains("cargo install --locked agent-spec"));
    let workflow = fs::read_to_string(root.join("examples/dashboard/github-pages.yml")).unwrap();
    assert!(workflow.contains(&format!("uses: ZhangHanDong/agent-spec@{tag}\n")));
    let gitcode = fs::read_to_string(root.join("examples/dashboard/gitcode.yml")).unwrap();
    assert!(gitcode.contains(&format!("AGENT_SPEC_REF: {tag}\n")));
    let template =
        fs::read_to_string(root.join("docs/ci-templates/contract-guard-minimal.yml")).unwrap();
    assert!(template.contains("--features full --bin agent-spec-full"));
    assert!(template.contains("agent-spec-full guard "));
    assert!(!template.contains("agent-spec guard "));
    assert!(!template.contains("agent-spec atlas "));
}

#[test]
fn test_capacity_example_detects_boundary_mutation() {
    let project = Sandbox::new("capacity");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/pool");
    for file in [
        "Cargo.toml",
        "Cargo.lock",
        "src/lib.rs",
        "milestones/capacity.md",
    ] {
        let dest = project.0.join(file);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(source.join(file), dest).unwrap();
    }
    let run = |action: &str, code: i32| {
        let out = Command::new(env!("CARGO_BIN_EXE_agent-spec"))
            .args([action, "capacity", "--format", "json", "--code"])
            .arg(&project.0)
            .env("CARGO_NET_OFFLINE", "true")
            .env_remove("CARGO_TARGET_DIR")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        let view: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        view["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| {
                format!(
                    "{} {}",
                    item["key"].as_str().unwrap(),
                    item["verdict"].as_str().unwrap()
                )
            })
            .collect::<Vec<_>>()
    };
    let compare_handbook = || {
        let output = Command::new(env!("CARGO_BIN_EXE_agent-spec"))
            .args(["status", "capacity", "--code"])
            .arg(&project.0)
            .output()
            .unwrap();
        assert!(output.status.success());
        let summary = String::from_utf8(output.stdout).unwrap();
        assert!(
            include_str!("../book/src/ch01-first-run.md").contains(&summary),
            "{summary}"
        );
    };
    assert_eq!(run("verify", 0), ["eighth pass", "ninth pass"]);
    compare_handbook();
    let lib = project.0.join("src/lib.rs");
    let mutant = fs::read_to_string(&lib)
        .unwrap()
        .replace("active < 8", "active <= 8");
    fs::write(lib, mutant).unwrap();
    assert_eq!(run("status", 0), ["eighth stale", "ninth stale"]);
    assert_eq!(run("verify", 1), ["eighth pass", "ninth fail"]);
    compare_handbook();
}

// @spec: first-run/skill
#[cfg(unix)]
#[test]
fn test_entry_skill_installation_is_selective() {
    use std::os::unix::fs::PermissionsExt;
    let home = Sandbox::new("installer");
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Record Cargo's arguments. Exercise the real installer and filesystem.
    let cargo = home.0.join("cargo");
    fs::write(&cargo, "#!/bin/sh\necho \"$@\" >> \"$HOME/commands\"\n").unwrap();
    fs::set_permissions(cargo, fs::Permissions::from_mode(0o755)).unwrap();
    let install = |args: &[&str]| {
        Command::new("bash")
            .arg(repo.join("install-skills.sh"))
            .args(args)
            .current_dir(&home.0)
            .env("HOME", &home.0)
            .env("CODEX_HOME", home.0.join("codex home"))
            .env("AGENT_DOCS_BIN_DIR", home.0.join("tools"))
            .env("PATH", format!("{}:/usr/bin:/bin", home.0.display()))
            .env_remove("AGENT_SPEC_SKILLS_DIR")
            .output()
            .unwrap()
    };
    assert_eq!(install(&["--atlas", "--unknown"]).status.code(), Some(2));
    for other in ["--atlas", "--docs", "--formal"] {
        assert_eq!(install(&["--docs-only", other]).status.code(), Some(2));
    }
    assert_eq!(install(&["--full"]).status.code(), Some(2));
    assert!(install(&["--help"]).status.success());
    let calls = home.0.join("commands");
    assert!(!calls.exists());
    let codex = home.0.join("codex home/skills");
    for option in ["--atlas", "--docs-only", "--docs"] {
        assert_eq!(install(&["--skills-only", option]).status.code(), Some(2));
    }
    assert!(install(&["--codex", "--skills-only"]).status.success());
    assert!(codex.join("agent-spec/SKILL.md").is_file());
    assert_eq!(fs::read_dir(&codex).unwrap().count(), 1);
    assert!(!calls.exists());
    assert!(install(&[]).status.success());
    let default = home.0.join(".claude/skills");
    assert_eq!(fs::read_dir(&default).unwrap().count(), 1);
    assert_eq!(
        fs::read_to_string(&calls).unwrap(),
        format!(
            "install --locked --path {} --bin agent-spec\n",
            repo.display()
        )
    );
    let entry = default.join("agent-spec");
    for file in [
        "SKILL.md",
        "agents/openai.yaml",
        "references/ael.md",
        "references/atlas.md",
        "references/milestones.md",
    ] {
        let installed = fs::read(entry.join(file)).unwrap();
        assert_eq!(
            installed,
            fs::read(repo.join("skills/agent-spec").join(file)).unwrap()
        );
        assert_eq!(
            installed,
            fs::read(repo.join(".claude/skills/agent-spec").join(file)).unwrap()
        );
    }
    assert!(
        install(&["--formal", "--codex", "--atlas"])
            .status
            .success()
    );
    assert!(codex.join("agent-spec/SKILL.md").is_file());
    assert!(codex.join("agent-spec-formal/SKILL.md").is_file());
    assert_eq!(fs::read_dir(&codex).unwrap().count(), 2);
    let commands = fs::read_to_string(&calls).unwrap();
    assert!(commands.contains("--bin rust-atlas"));
    assert!(!commands.contains("agent-spec-full"));
    assert!(install(&["--docs-only", "--codex"]).status.success());
    assert_eq!(commands, fs::read_to_string(&calls).unwrap());
    assert!(codex.join("agent-docs/SKILL.md").is_file());
    assert!(home.0.join("tools/agent-docs").is_file());
    assert!(install(&["--docs"]).status.success());
    assert!(default.join("agent-docs/scripts/agent-docs").is_file());
    assert_eq!(fs::read_dir(default).unwrap().count(), 2);
}

#[cfg(unix)]
#[test]
fn test_documentation_runs_without_the_milestone_cli() {
    let home = Sandbox::new("docs only");
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("bash")
        .arg(repo.join("install-skills.sh"))
        .args(["--docs-only", "--codex"])
        .current_dir(&home.0)
        .env("HOME", &home.0)
        .env("CODEX_HOME", home.0.join(".codex"))
        .env("AGENT_DOCS_BIN_DIR", home.0.join("bin"))
        .env_remove("AGENT_SPEC_SKILLS_DIR")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let skills = home.0.join(".codex/skills");
    assert_eq!(fs::read_dir(&skills).unwrap().count(), 1);
    assert!(skills.join("agent-docs/references/review.md").is_file());
    let run = |args: &[&str]| {
        Command::new(home.0.join("bin/agent-docs"))
            .args(args)
            .current_dir(&home.0)
            .output()
            .unwrap()
    };
    let create = [
        "new",
        "how-to",
        "docs/retry.md",
        "--lang",
        "zh",
        "--title",
        "重试",
    ];
    assert!(run(&create).status.success());
    let checked = run(&["check", "docs", "--json"]);
    assert_eq!(checked.status.code(), Some(1));
    let draft: serde_json::Value = serde_json::from_slice(&checked.stdout).unwrap();
    assert_eq!(draft["findings"][0]["rule"], "zh-no-unresolved-placeholder");
    let path = home.0.join("docs/retry.md");
    fs::write(&path, "# 重试\n\n释放一个连接，再试一次。\n").unwrap();
    assert_eq!(run(&create).status.code(), Some(2));
    assert!(fs::read_to_string(&path).unwrap().contains("释放一个连接"));
    assert!(run(&["check", "docs"]).status.success());
    for absent in ["Cargo.toml", ".agent-spec", ".ael", "milestones"] {
        assert!(!home.0.join(absent).exists());
    }
}
