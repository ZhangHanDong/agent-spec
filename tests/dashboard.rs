//! Cross-project dashboard tests exercise the packaged binary in temporary projects.
#![allow(clippy::unwrap_used)]
use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

struct Project(PathBuf);

impl Project {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "agent-dashboard {}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, body: &str) {
        let file = self.0.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, body).unwrap();
    }

    fn cli(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_agent-spec"));
        cmd.current_dir(&self.0)
            .env("CARGO_NET_OFFLINE", "true")
            .env("CARGO_TARGET_DIR", self.0.join("target"));
        cmd
    }

    fn dashboard(&self) -> Command {
        let mut cmd = self.cli();
        cmd.args(["status", "--dashboard"]);
        cmd
    }

    fn read(&self, args: &[&str]) -> Value {
        let output = self
            .dashboard()
            .args(["--format", "json"])
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn text(p: &Project, args: &[&str], code: i32) -> String {
    let output = p.cli().args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(code), "{args:?}: {output:?}");
    let bytes = if code == 0 {
        output.stdout
    } else {
        output.stderr
    };
    String::from_utf8(bytes).unwrap()
}

// @spec: first-run/start
#[test]
fn first_run_guides_without_writing_or_overwriting() {
    let p = Project::new();
    assert!(text(&p, &["--lang=zh", "--help"], 0).contains("打开看板"));
    let help = text(&p, &["status", "--help", "--lang", "zh"], 0);
    assert!(help.contains("工作区") && help.contains("AEL 最终报告"));
    assert!(text(&p, &["status", "--lang", "zh", "--port", "9000"], 2).contains("请检查命令"));
    assert!(
        text(&p, &["status", "--code", "missing", "--lang", "zh"], 2).contains("无法打开项目目录")
    );
    let en = text(&p, &["status"], 0);
    assert!(en.contains("agent-spec init demo") && en.contains("tasks.md"));
    let zh = text(&p, &["status", "--lang", "zh"], 0);
    assert!(zh.contains("里程碑") && zh.contains("agent-spec init demo --lang zh"));
    assert_eq!(fs::read_dir(&p.0).unwrap().count(), 0);
    let init = text(&p, &["init", "demo", "--lang", "zh"], 0);
    assert!(init.contains("编辑 milestones/demo.md") && init.contains("agent-spec status demo"));
    assert!(text(&p, &["status"], 0).contains("待人工确认"));
    p.write("milestones/demo.md", "保留原文");
    let duplicate = text(&p, &["init", "demo", "--lang", "zh"], 2);
    assert!(duplicate.contains("已存在"));
    assert_eq!(
        fs::read_to_string(p.0.join("milestones/demo.md")).unwrap(),
        "保留原文"
    );
}

// @spec: first-run/discover
#[test]
fn first_run_finds_the_same_lists_and_reports_as_the_dashboard() {
    let p = Project::new();
    p.write("tasks.md", "- [x] Draft\n- [ ] Review");
    p.write("specs/pay/tasks.md", "- [!] Dependency");
    p.write("openspec/changes/archive/old/tasks.md", "- [x] Archived");
    p.write(".kiro/specs/read/tasks.md", "- [x] Read");
    p.write("private/ael.report.json", "not a report");
    let status = text(&p, &["status", "--lang", "zh"], 0);
    assert!(status.contains("清单已完成 2/4") && status.contains("受阻 1"));
    assert!(status.contains("agent-spec status --dashboard --lang zh"));
    assert!(!status.contains("init") && !status.contains("验收通过"));
    p.write(".agent-spec/ael/report.json", SAMPLE);
    p.write(
        "milestones/ship.md",
        "# Ship\n## Goal\nShip\n## Acceptance\n- [ ] Sign off\n## References",
    );
    let status = text(&p, &["status"], 0);
    assert!(status.contains("2/4 tasks complete") && status.contains("AEL reports: 1"));
    assert!(status.contains("ship") && status.contains("pending") && !status.contains("verified"));
    let data = p.read(&[]);
    let project = &data["projects"][0];
    assert_eq!(project["groups"].as_array().unwrap().len(), 4);
    assert_eq!(project["ael_reports"].as_array().unwrap().len(), 1);
    assert!(!p.0.join("target").exists() && !p.0.join(".agent-spec/milestones").exists());
    assert_eq!(
        fs::read_to_string(p.0.join(".agent-spec/ael/report.json")).unwrap(),
        SAMPLE
    );
}

// @spec: first-run/scope
#[test]
fn first_run_keeps_single_milestone_json_and_explicit_scope() {
    let p = Project::new();
    let json = ["status", "--format", "json"];
    assert!(text(&p, &json, 2).contains("init"));
    p.write(
        "milestones/first.md",
        "# Launch\n## Goal\nShip\n## Acceptance\n- [x] Ready\n## References",
    );
    let single: Value = serde_json::from_str(&text(&p, &json, 0)).unwrap();
    assert_eq!(single["id"], "first");
    assert_eq!(single["state"], "verified");
    p.write(
        "milestones/second.md",
        "# Next\n## Goal\nReview\n## Acceptance\n- [ ] Check\n## References",
    );
    let all = text(&p, &["status"], 0);
    assert!(
        all.contains("first")
            && all.contains("second")
            && all.contains("agent-spec status --dashboard")
    );
    assert!(all.find("pending").unwrap() < all.find("verified").unwrap());
    let one = text(&p, &["status", "first"], 0);
    assert!(one.contains("verified") && !one.contains("second"));
    assert!(text(&p, &json, 2).contains("--dashboard --format json"));
    assert_eq!(
        p.read(&[])["projects"][0]["groups"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(text(&p, &["status", "missing", "--lang", "zh"], 2).contains("找不到"));
    assert!(text(&p, &["verify", "--lang", "zh"], 2).contains("指定"));
    assert!(!p.0.join(".agent-spec").exists());
}

// @spec: first-run/errors
#[test]
fn first_run_reports_bad_sources_instead_of_suggesting_initialization() {
    let p = Project::new();
    p.write(
        "milestones/bad.md",
        "# 发布\n## 目标\n交付\n## 验收\n- `case` 甲\n- `case` 乙\n## 相关文档",
    );
    let problem = text(&p, &["status", "--lang", "zh"], 2);
    assert!(problem.contains("bad.md") && problem.contains("重复") && problem.contains("case"));
    assert!(!problem.contains("init"));
    p.write(".agent-spec/ael/report.json", "invalid");
    p.write("tasks.md", "- [x] Done");
    let problem = text(&p, &["status"], 2);
    assert!(problem.contains("bad.md") && problem.contains("report.json"));
    assert!(!problem.contains("verified"));
    assert_eq!(
        p.read(&[])["projects"][0]["ael_issues"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

// @spec: dashboard/sources
#[test]
fn dashboard_reads_selected_projects_without_project_dependencies() {
    let p = Project::new();
    let other = Project::new();
    other.write("TASKS.md", "- [X] Ship");
    p.write(
        "tasks.md",
        "# Main\n## Feature\n- [x] Released\n  * [-] Draft\n1. [!] Waiting\n+ [ ] Next",
    );
    p.write("specs/001-search/tasks.md", "- [ ] T001 [P] [US1] Find");
    p.write(".kiro/specs/pay/tasks.md", "- [ ]* Optional");
    p.write("openspec/changes/cli/tasks.md", "- [ ] [BLOCKED] Pending");
    p.write("openspec/changes/archive/tasks.md", "- [x] Archived");
    p.write(
        "openspec/changes/archive/expired/tasks.md",
        "- [x] Archived",
    );
    p.write(
        "tasks/release.md",
        "```md\n- [x] Sample\n```\n~~~\n- [x] Sample\n~~~\n<!--\n- [x] Comment\n-->\n- [~] Review",
    );
    p.write("docs/plan.md", "# Rollout\n- [ ] Canary");
    p.write("docs/private.md", "- [x] Private");
    p.write("team.json", r#"{"title":"Web","tasks":[{"id":"UX-9","text":"Search","status":"blocked","detail":"Needs API"}]}"#);
    let second = other.0.to_str().unwrap();
    let data = p.read(&[
        "--tasks",
        "docs/plan.md",
        "--tasks",
        "team.json",
        "--tasks",
        "./tasks.md",
        "--project",
        second,
        "--project",
        second,
        "--project",
        ".",
    ]);
    assert_eq!(data["schema"], 1);
    assert_eq!(data["projects"].as_array().unwrap().len(), 2);
    let project = &data["projects"][0];
    assert_eq!(project["issues"], serde_json::json!([]));
    let groups = project["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 7);
    let by_title = |title: &str| groups.iter().find(|g| g["title"] == title).unwrap();
    let items = by_title("Main")["items"].as_array().unwrap();
    assert_eq!(
        items
            .iter()
            .map(|i| i["status"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["done", "in_progress", "blocked", "todo"]
    );
    assert_eq!(items[0]["section"], "Feature");
    assert_eq!(items[0]["line"], 3);
    assert_eq!(by_title("release")["items"].as_array().unwrap().len(), 1);
    assert_eq!(by_title("release")["items"][0]["status"], "in_progress");
    assert_eq!(by_title("cli")["items"][0]["status"], "blocked");
    assert_eq!(by_title("pay")["items"][0]["text"], "Optional");
    assert_eq!(
        by_title("001-search")["items"][0]["text"],
        "T001 [P] [US1] Find"
    );
    assert_eq!(by_title("Web")["items"][0]["detail"], "Needs API");
    assert_eq!(by_title("Rollout")["kind"], "markdown");
    assert_eq!(
        data["projects"][1]["groups"][0]["items"][0]["status"],
        "done"
    );
    assert!(!data.to_string().contains("Private"));
    assert!(!p.0.join(".agent-spec").exists() && !p.0.join("Cargo.lock").exists());
}

// @spec: dashboard/evidence
#[test]
fn dashboard_reuses_the_status_verdict_and_never_runs_tests() {
    let p = Project::new();
    p.write(
        "milestones/demo.md",
        "# Demo\n## 目标\nKeep files\n## 验收\n- `limit` Limit\n- [x] Read\n## 相关文档\n- Guide",
    );
    p.write("tasks.md", "- [x] Task");
    p.write(
        "Cargo.toml",
        "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n[workspace]\n",
    );
    p.write(
        "src/lib.rs",
        "// @spec: demo/limit\n#[test]\nfn limit() {std::fs::write(\"ran\", \"yes\").unwrap();}",
    );
    let first = p.read(&[]);
    let group = &first["projects"][0]["groups"][0];
    assert_eq!(group["items"][0]["verdict"], "pending");
    assert_eq!(group["items"][1]["verdict"], "reviewed");
    assert_eq!(
        first["projects"][0]["groups"][1]["items"][0]["status"],
        "done"
    );
    assert!(!p.0.join("ran").exists() && !p.0.join(".agent-spec").exists());
    let verify = p
        .cli()
        .args(["verify", "demo", "--format", "json"])
        .output()
        .unwrap();
    assert!(verify.status.success(), "{verify:?}");
    fs::remove_file(p.0.join("ran")).unwrap();
    let receipt = p.0.join(".agent-spec/milestones/demo.json");
    let saved = fs::read(&receipt).unwrap();
    let observed = p.read(&[]);
    let current = &observed["projects"][0]["groups"][0];
    assert_eq!(
        current["items"],
        serde_json::from_slice::<Value>(&verify.stdout).unwrap()["items"]
    );
    assert_eq!(current["items"][0]["verdict"], "pass");
    p.write("src/added.rs", "// source changed");
    let stale = p.read(&[]);
    let stale = &stale["projects"][0]["groups"][0];
    assert_eq!(stale["state"], "stale");
    assert_eq!(stale["items"][0]["verdict"], "stale");
    assert_eq!(stale["items"][1]["verdict"], "reviewed");
    assert_eq!(saved, fs::read(&receipt).unwrap());
    fs::write(receipt, "broken").unwrap();
    p.write("milestones/invalid.md", "# Empty");
    let broken = p.read(&[]);
    let project = &broken["projects"][0];
    assert_eq!(project["issues"].as_array().unwrap().len(), 2);
    assert_eq!(project["groups"][0]["state"], "unavailable");
    assert_eq!(project["groups"][0]["items"][0]["verdict"], "pending");
    assert_eq!(project["groups"][1]["items"].as_array().unwrap().len(), 1);
    assert!(
        !project
            .to_string()
            .contains(&p.0.canonicalize().unwrap().to_string_lossy().to_string())
    );
    assert!(!p.0.join("ran").exists());
}

// @spec: dashboard/snapshot
#[test]
fn dashboard_snapshot_is_self_contained_and_treats_input_as_text() {
    let p = Project::new();
    p.write(
        "tasks.md",
        "- [x] </script><script>window.injected=1</script> {{script}}",
    );
    let output = p
        .dashboard()
        .args(["--output", "report.html", "--lang", "zh"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let path = p.0.join("report.html");
    let html = fs::read_to_string(&path).unwrap();
    assert!(html.contains(r#"lang="zh-CN" data-live="false""#));
    assert!(html.contains("connect-src 'none'"));
    assert!(
        html.contains(r#"\u003c/script>\u003cscript>window.injected=1\u003c/script> {{script}}"#)
    );
    assert!(!html.contains("<script src=") && !html.contains("<script>window.injected"));
    p.write("tasks.md", "- [ ] Changed");
    let next = p
        .dashboard()
        .args(["--output", "report.html"])
        .output()
        .unwrap();
    assert!(!next.status.success());
    assert_eq!(html, fs::read_to_string(path).unwrap());
    let stdout = p.dashboard().args(["--output", "-"]).output().unwrap();
    assert!(stdout.status.success());
    assert!(
        String::from_utf8(stdout.stdout)
            .unwrap()
            .contains("Changed")
    );
}

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

// @spec: dashboard/live
#[test]
fn dashboard_live_view_rereads_only_the_configured_sources() {
    let p = Project::new();
    p.write("private.md", "- [ ] Secret");
    let mut server = Server(
        p.dashboard()
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let url = BufReader::new(server.0.stdout.take().unwrap())
        .lines()
        .next()
        .unwrap()
        .unwrap();
    assert!(url.starts_with("http://127.0.0.1:"));
    let addr = url.trim_start_matches("http://").trim_end_matches('/');
    let get = |route: &str, host: &str| {
        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(8)))
            .unwrap();
        write!(stream, "GET {route} HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    };
    let page = get("/", addr);
    assert!(page.starts_with("HTTP/1.1 200") && page.contains("data-live=\"true\""));
    assert!(!page.contains("Secret"));
    assert!(get("/?view=ael&lang=zh", addr).starts_with("HTTP/1.1 200"));
    let mut events = TcpStream::connect(addr).unwrap();
    events
        .set_read_timeout(Some(Duration::from_secs(8)))
        .unwrap();
    write!(events, "GET /events HTTP/1.1\r\nHost: {addr}\r\n\r\n").unwrap();
    let mut lines = BufReader::new(events).lines();
    let mut next_message = || {
        lines
            .by_ref()
            .map(|l| l.unwrap())
            .find(|l| l.starts_with("data: "))
            .unwrap()
    };
    assert_eq!(next_message(), "data: ready");
    p.write("tasks.md", "- [ ] Ready");
    assert_eq!(next_message(), "data: changed");
    let read = || {
        let response = get("/data.json", addr);
        let (headers, body) = response.split_once("\r\n\r\n").unwrap();
        assert!(headers.contains("Cache-Control: no-store"));
        serde_json::from_str::<Value>(body).unwrap()
    };
    assert_eq!(
        read()["projects"][0]["groups"][0]["items"][0]["status"],
        "todo"
    );
    p.write("tasks.md", "- [x] Ready");
    assert_eq!(
        read()["projects"][0]["groups"][0]["items"][0]["status"],
        "done"
    );
    for path in [
        "/private.md",
        "/?view=ael&ael-report=private.json",
        "/data.json?tasks=private.md",
        "/../private.md",
    ] {
        let rejected = get(path, addr);
        assert!(rejected.starts_with("HTTP/1.1 404") && !rejected.contains("Secret"));
    }
    assert!(get("/", "other.test").starts_with("HTTP/1.1 403"));
    assert!(
        get(
            "/data.json",
            &format!("{addr}\r\nOrigin: https://other.test")
        )
        .starts_with("HTTP/1.1 403")
    );
    assert!(!p.0.join(".agent-spec").exists());
    p.write(".agent-spec/ael/report.json", SAMPLE);
    assert_eq!(
        read()["projects"][0]["ael_reports"][0]["assurance"]["coverage"]["scopes"],
        1
    );
    p.write(".agent-spec/ael/report.json", "incomplete");
    let next = read();
    assert_eq!(
        next["projects"][0]["ael_issues"].as_array().unwrap().len(),
        1
    );
    assert_eq!(next["projects"][0]["ael_reports"], serde_json::json!([]));
}

#[test]
fn dashboard_rejects_incompatible_flags_and_untrusted_verdicts() {
    let p = Project::new();
    for args in [
        &["status", "--tasks", "plan.md"][..],
        &["status", "--ael-report", "report.json"][..],
        &["status", "--dashboard", "--ael-report", "../other.json"][..],
        &["status", "--dashboard", "--ael-report", "/tmp/other.json"][..],
        &["status", "--dashboard", "--ael-report", "report.md"][..],
        &["status", "--dashboard", "--publish"][..],
        &["status", "demo", "--dashboard"][..],
        &[
            "status",
            "--dashboard",
            "--format",
            "json",
            "--port",
            "1234",
        ][..],
        &["status", "--dashboard", "--format", "json", "--output", "-"][..],
        &[
            "status",
            "--dashboard",
            "--tasks",
            "../outside.md",
            "--output",
            "-",
        ][..],
        &[
            "status",
            "--dashboard",
            "--tasks",
            "/absolute.md",
            "--output",
            "-",
        ][..],
        &[
            "status",
            "--dashboard",
            "--tasks",
            "tasks.txt",
            "--output",
            "-",
        ][..],
    ] {
        assert_eq!(
            p.cli().args(args).output().unwrap().status.code(),
            Some(2),
            "{args:?}"
        );
    }
    for task in [
        r#"{"text":"Do it","status":"pass"}"#,
        r#"{"text":"Do it","status":"done","verdict":"pass"}"#,
        r#"{"text":" ","status":"done"}"#,
        r#"{"id":"1","text":"Do it","status":"todo"},{"id":"1","text":"Do it","status":"done"}"#,
    ] {
        p.write(
            "external.json",
            &format!(r#"{{"title":"Feed","tasks":[{task}]}}"#),
        );
        let result = p.read(&["--tasks", "external.json"]);
        assert_eq!(result["projects"][0]["groups"], serde_json::json!([]));
        assert_eq!(result["projects"][0]["issues"][0]["path"], "external.json");
    }
}

#[cfg(unix)]
#[test]
fn dashboard_does_not_follow_linked_files_or_folders() {
    let inside = Project::new();
    let outside = Project::new();
    outside.write("tasks.md", "- [ ] External task");
    std::os::unix::fs::symlink(&outside.0, inside.0.join("docs")).unwrap();
    std::os::unix::fs::symlink(outside.0.join("tasks.md"), inside.0.join("tasks.md")).unwrap();
    outside.write("report.json", SAMPLE);
    std::os::unix::fs::symlink(outside.0.join("report.json"), inside.0.join("report.json"))
        .unwrap();
    let result = inside.read(&[
        "--tasks",
        "docs/tasks.md",
        "--ael-report",
        "docs/report.json",
        "--ael-report",
        "report.json",
    ]);
    assert_eq!(
        result["projects"][0]["ael_issues"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(
        result["projects"][0]["ael_reports"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(!result.to_string().contains("sample-pool-v1"));
    assert!(
        result["projects"][0]["groups"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(result["projects"][0]["issues"].as_array().unwrap().len(), 2);
    assert!(!result.to_string().contains("External task"));
}

// @spec: dashboard/failure
#[test]
fn dashboard_reports_only_the_matching_assertion_and_file() {
    let p = Project::new();
    p.write(
        "milestones/demo.md",
        "# Limit\n## Goal\nKeep limits\n## Acceptance\n- `min` Lower\n- `max` Upper\n## References",
    );
    p.write(
        "Cargo.toml",
        "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n[workspace]\n",
    );
    p.write(
        "src/lib.rs",
        r#"
// @spec: demo/min
#[test]
fn minimum() { println!("unrelated output"); assert_eq!(2,3,"lower limit"); }
// @spec: demo/max
#[test]
fn maximum() { panic!("upper limit"); }
"#,
    );
    let out = p
        .cli()
        .args(["verify", "demo", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let data = p.read(&[]);
    let items = &data["projects"][0]["groups"][0]["items"];
    for (i, name, reason, other) in [
        (0, "minimum", "lower limit", "upper limit"),
        (1, "maximum", "upper limit", "lower limit"),
    ] {
        assert_eq!(items[i]["test"], name);
        assert_eq!(items[i]["verdict"], "fail");
        assert_eq!(items[i]["source"], "src/lib.rs");
        let detail = items[i]["detail"].as_str().unwrap();
        assert!(
            detail.contains(reason) && detail.contains("src/lib.rs:"),
            "{detail}"
        );
        assert!(!detail.contains(other) && !detail.contains("unrelated output"));
    }
}

// @spec: dashboard/architecture
#[test]
fn dashboard_separates_module_declarations_imports_and_external_graphs() {
    let p = Project::new();
    p.write(
        "app/main.rs",
        "mod store; mod client; mod ui { use super::client as c; }",
    );
    p.write(
        "app/client.rs",
        "use crate::{store::Db, store::Item};\n// use super::ui;\nuse std::fs;",
    );
    p.write("app/store/mod.rs", "pub struct Db; pub struct Item;");
    p.write("web.json",r#"{"title":"Client","tasks":[],"modules":[{"name":"Home","depends_on":["API"]},{"name":"API"}]}"#);
    let data = p.read(&["--entry", "app/main.rs", "--tasks", "web.json"]);
    let project = &data["projects"][0];
    let graph = &project["architecture"];
    let edges = graph["edges"].as_array().unwrap();
    assert_eq!(edges.len(), 5, "{graph}");
    assert_eq!(edges[0], serde_json::json!([0, 1, "declares"]));
    assert_eq!(edges[3], serde_json::json!([1, 2, "imports"]));
    assert_eq!(edges[4], serde_json::json!([3, 1, "imports"]));
    assert_eq!(graph["nodes"][2]["source"], "app/store/mod.rs");
    assert_eq!(project["groups"][0]["modules"][0]["depends_on"][0], "API");
    assert!(!p.0.join("target").exists());
    p.write(
        "web.json",
        r#"{"title":"Broken","tasks":[],"modules":[{"name":"Home","depends_on":["missing"]}]}"#,
    );
    let broken = p.read(&["--tasks", "web.json"]);
    assert_eq!(broken["projects"][0]["issues"][0]["path"], "web.json");
}

// @spec: dashboard/stages
#[test]
fn dashboard_preserves_explicit_acceptance_and_delivery_stages() {
    let p = Project::new();
    p.write(
        "tasks.md",
        "- [ ] Design\n- [-] Build\n- [?] Review\n- [x] Ready\n- [x] [ACCEPTED] Signed off",
    );
    p.write("team.json",r#"{"title":"Infra","tasks":[{"text":"Check staging","status":"review","test":"login","source":"smoke.py:9"},{"text":"Ops approval","status":"accepted"}]}"#);
    let data = p.read(&["--tasks", "team.json"]);
    let groups = &data["projects"][0]["groups"];
    let rows = groups[0]["items"].as_array().unwrap();
    assert_eq!(
        rows.iter()
            .map(|r| r["status"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["todo", "in_progress", "review", "done", "accepted"]
    );
    assert!(rows.iter().all(|r| r.get("verdict").is_none()));
    assert_eq!(groups[1]["items"][0]["source"], "smoke.py:9");
    assert_eq!(groups[1]["items"][1]["status"], "accepted");
    let page = p
        .dashboard()
        .args(["--output", "-", "--lang", "zh"])
        .output()
        .unwrap();
    let html = String::from_utf8(page.stdout).unwrap();
    for label in [
        "项目总览",
        "待开发",
        "开发中",
        "待验收",
        "已通过",
        "验收证据",
        "架构",
    ] {
        assert!(html.contains(label), "{label}");
    }
}

#[test]
fn dashboard_deduplicates_spelling_aliases_but_keeps_distinct_files() {
    let p = Project::new();
    p.write("TASKS.md", "- [ ] One");
    let distinct = !p.0.join("tasks.md").exists();
    if distinct {
        p.write("tasks.md", "- [ ] Two");
    }
    let data = p.read(&["--tasks", "tasks.md", "--tasks", "./TASKS.md"]);
    let groups = data["projects"][0]["groups"].as_array().unwrap();
    assert_eq!(groups.len(), if distinct { 2 } else { 1 });
}

// The published crate can run this test without the nested pool workspace.
const SAMPLE: &str = r#"{
    "status":"evaluated",
    "assurance":{
        "revision":"sample-pool-v1", "context":"different", "passed":false, "require_complete":true,
        "coverage":{"claims":1, "obligations":1, "scopes":1, "evaluated_scopes":0,
            "supported_scopes":0, "refuted_scopes":0, "conflicting_scopes":0, "critical_gaps":1, "stale_records":1},
        "claims":[{"claim":"requirement.retry", "statement":"Retry", "critical":true, "status":"unverified",
            "obligations":[{"id":"release", "property":"Release", "critical":true, "status":"unverified",
                "scopes":[{"scope":"native", "status":"unverified", "checks":[{"method":"tlc",
                    "verifier":"file:Retry.tla", "status":"unverified", "gaps":["missing_evidence"], "observations":[0]}]}]}]}],
        "observations":[{"validity":"stale", "revision":"old", "record":{
            "claim":"requirement.retry", "obligation":"release", "scope":"native", "method":"tlc",
            "verifier":"file:Retry.tla", "result":"supports", "producer":"fixture", "artifact":"example/retry.log"}}]
    }
}"#;

fn embedded_json(page: &str, id: &str) -> Value {
    let start = format!(r#"<script type="application/json" id="{id}">"#);
    let body = page
        .split_once(&start)
        .unwrap()
        .1
        .split_once("</script>")
        .unwrap()
        .0;
    serde_json::from_str(body).unwrap()
}

// @spec: dashboard/examples
#[test]
fn dashboard_keeps_example_tasks_and_reports_out_of_workspace_totals_and_exports() {
    let p = Project::new();
    p.write("tasks.md", "- [x] Release");
    p.write("real.json", SAMPLE);
    p.write(
        "pool/dashboard.json",
        r#"{"title":"Pool","tasks":[{"text":"Retry","status":"blocked"}]}"#,
    );
    p.write("pool/ael.sample.json", SAMPLE);
    p.write("controls/ael.2.json", SAMPLE);
    p.write("controls/ael.1.json", SAMPLE);
    p.write("controls/other.json", "not a report");
    p.write(
        "controls/.agent-spec/ael/report.json",
        "do not use a local cache",
    );
    let only_real = p.read(&["--ael-report", "real.json"]);
    assert!(only_real.get("examples").is_none());
    let args = [
        "--ael-report",
        "real.json",
        "--example",
        "pool",
        "--example",
        "controls",
        "--example",
        "./pool",
    ];
    let combined = p.read(&args);
    assert_eq!(combined["projects"], only_real["projects"]);
    let examples = combined["examples"].as_array().unwrap();
    assert_eq!(examples.len(), 2);
    assert_eq!(examples[0]["groups"][0]["items"][0]["status"], "blocked");
    assert_eq!(examples[0]["ael_reports"][0]["path"], "ael.sample.json");
    assert_eq!(examples[1]["groups"], serde_json::json!([]));
    assert_eq!(examples[1]["ael_issues"], serde_json::json!([]));
    let reports = examples[1]["ael_reports"].as_array().unwrap();
    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0]["path"], "ael.1.json");
    assert_eq!(reports[1]["path"], "ael.2.json");
    assert!(
        !p.dashboard()
            .args(["--project", "pool", "--example", "pool"])
            .output()
            .unwrap()
            .status
            .success()
    );
    let export = p
        .dashboard()
        .args(args)
        .args(["--publish", "--output", "index.html"])
        .output()
        .unwrap();
    assert!(!export.status.success());
    assert!(!p.0.join("index.html").exists());
    p.write("pool/ael.sample.json", "broken");
    let broken = p.read(&args);
    assert_eq!(broken["projects"], only_real["projects"]);
    assert_eq!(
        broken["examples"][0]["ael_issues"][0]["path"],
        "ael.sample.json"
    );

    // Even a matching milestone in an example is outside the delivery plan.
    p.write("pool/milestones/screen.md", ONE);
    p.write("plan.json", &PLAN.replace(r#""project":".","#, ""));
    let args = ["--roadmap", "plan.json", "--example", "pool"];
    let missing = p.read(&args);
    assert_eq!(missing["roadmap"]["evidence"], serde_json::json!([]));
    assert_eq!(
        missing["roadmap"]["phases"][0]["items"][0]["status"],
        "attention"
    );
    p.write("milestones/screen.md", ONE);
    let found = p.read(&args);
    assert_eq!(found["roadmap"], p.read(&args[..2])["roadmap"]);
    assert_eq!(found["roadmap"]["totals"]["evidence"], 1);
    assert_eq!(found["roadmap"]["phases"][0]["items"][0]["status"], "todo");
}

// @spec: dashboard/obligations
#[test]
fn dashboard_bundles_scoped_obligation_titles_and_preserves_foreign_rules() {
    let p = Project::new();
    let unrelated = SAMPLE
        .replace("\"release\"", "\"fresh\"")
        .replace("\"Release\"", "\"Serve fresh data\"");
    p.write("report.json", &unrelated);
    let output = p
        .dashboard()
        .args(["--ael-report", "report.json", "--publish", "--output", "-"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let html = String::from_utf8(output.stdout).unwrap();
    let data = embedded_json(&html, "snapshot");
    let foreign = &data["projects"][0]["ael_reports"][0]["assurance"]["claims"][0];
    assert_eq!(foreign["obligations"][0]["property"], "Serve fresh data");
    let copy = embedded_json(&html, "ael-text");
    let rules = copy["rules"].as_array().unwrap();
    for (id, title) in [
        ("fresh", "证据过期后不得通过验收"),
        ("skip", "跳过的测试不得计入通过数"),
    ] {
        let rule = rules
            .iter()
            .find(|r| r["claim"] == "invariant.trustworthy_status" && r["id"] == id)
            .unwrap();
        assert_eq!(rule["zh"], title);
        assert_ne!(rule["property"], foreign["obligations"][0]["property"]);
        assert_ne!(rule["claim"], foreign["claim"]);
        for field in ["en", "property", "detail_en", "detail_zh"] {
            assert!(!rule[field].as_str().unwrap().trim().is_empty());
        }
    }
}

// @spec: dashboard/language
#[test]
fn dashboard_language_choices_keep_the_same_evidence_offline() {
    let p = Project::new();
    p.write("report.json", SAMPLE);
    p.write("tasks.md", "- [x] 提交 review");
    let args = ["--ael-report", "report.json"];
    let expected = p.read(&args);
    for (lang, tag) in [("zh", "zh-CN"), ("en", "en")] {
        let output = p
            .dashboard()
            .args(args)
            .args(["--lang", lang, "--output", "-"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let html = String::from_utf8(output.stdout).unwrap();
        assert!(html.contains(&format!(r#"<html lang="{tag}" data-live="false">"#)));
        assert!(html.contains("connect-src 'none'"));
        let snapshot = embedded_json(&html, "snapshot");
        assert_eq!(snapshot["projects"], expected["projects"]);
        assert_eq!(
            snapshot["projects"][0]["ael_reports"][0]["assurance"]["passed"],
            false
        );
        assert!(
            embedded_json(&html, "ael-text")["rules"]
                .as_array()
                .unwrap()
                .iter()
                .all(|rule| ["zh", "en"]
                    .iter()
                    .all(|k| rule[k].as_str().is_some_and(|s| !s.is_empty())))
        );
    }
}

// @spec: dashboard/assurance
#[test]
fn dashboard_keeps_ael_reports_separate_from_tasks_and_each_other() {
    let p = Project::new();
    p.write("tasks.md", "- [ ] Open task");
    p.write(".agent-spec/ael/record.evidence.json", SAMPLE);
    p.write(".agent-spec/ael/record.results.json", SAMPLE);
    assert_eq!(
        p.read(&[])["projects"][0]["ael_reports"],
        serde_json::json!([])
    );
    p.write(".agent-spec/ael/latest.report.json", SAMPLE);
    let other = Project::new();
    other.write(".agent-spec/ael/report.json", SAMPLE);
    let data = p.read(&["--project", other.0.to_str().unwrap()]);
    let projects = &data["projects"];
    let reports = &projects[0]["ael_reports"];
    assert_eq!(reports.as_array().unwrap().len(), 1);
    assert_eq!(reports[0]["context_match"], false);
    assert!(projects[1]["ael_reports"][0]["context_match"].is_null());
    assert_eq!(projects[0]["groups"][0]["items"][0]["status"], "todo");
    assert_eq!(projects[0]["groups"].as_array().unwrap().len(), 1);
    assert_eq!(projects[1]["groups"], serde_json::json!([]));
    let a = &reports[0]["assurance"];
    assert_eq!(a["passed"], false);
    assert_eq!(a["coverage"]["critical_gaps"], 1);
    assert_eq!(a["coverage"]["supported_scopes"], 0);
    assert_eq!(a["observations"][0]["validity"], "stale");
    let check = &a["claims"][0]["obligations"][0]["scopes"][0]["checks"][0];
    assert_eq!(check["method"], "tlc");
    assert_eq!(check["gaps"][0], "missing_evidence");
    assert_eq!(check["observations"][0], 0);
    let mut envelope = serde_json::json!({
        "format":"ael-delivery/1", "task":{"revision":"sample-pool-v1", "claims":["requirement.retry"], "request":"private note"},
        "report":serde_json::from_str::<Value>(SAMPLE).unwrap()
    });
    p.write("delivery.json", &envelope.to_string());
    p.write(
        "blocked.json",
        r#"{"status":"readonly_spec_blocked","diagnostics":[{"message":"review pins"}]}"#,
    );
    let data = p.read(&[
        "--ael-report",
        "delivery.json",
        "--ael-report",
        "./delivery.json",
        "--ael-report",
        "blocked.json",
    ]);
    let reports = &data["projects"][0]["ael_reports"];
    assert_eq!(reports.as_array().unwrap().len(), 2);
    assert_eq!(reports[0]["selected_claims"][0], "requirement.retry");
    assert_eq!(reports[1]["diagnostics"][0]["message"], "review pins");
    assert!(reports[1]["assurance"].is_null());
    assert!(!data.to_string().contains("private note"));
    envelope["task"]["revision"] = "bad".into();
    p.write("delivery.json", &envelope.to_string());
    p.write("partial.json", r#"{"version":1, "records":[]}"#);
    p.write("invalid.json", &SAMPLE.replace("[0]", "[100]"));
    let data = p.read(&[
        "--ael-report",
        "delivery.json",
        "--ael-report",
        "partial.json",
        "--ael-report",
        "invalid.json",
    ]);
    assert_eq!(
        data["projects"][0]["ael_issues"].as_array().unwrap().len(),
        3
    );
    assert_eq!(data["projects"][0]["ael_reports"], serde_json::json!([]));
    assert!(data["projects"][0]["issues"].as_array().unwrap().is_empty());
}

// @spec: dashboard/publish
#[test]
fn dashboard_publication_selects_reports_and_fails_closed() {
    let p = Project::new();
    let publish = |args: &[&str]| {
        p.dashboard()
            .args(["--publish", "--output", "-"])
            .args(args)
            .output()
            .unwrap()
    };
    p.write(".agent-spec/ael/latest.report.json", SAMPLE);
    assert!(!publish(&[]).status.success());
    p.write("tasks.md", "- [x] Ready");
    let html = String::from_utf8(publish(&[]).stdout).unwrap();
    assert!(!html.contains("sample-pool-v1"));
    p.write("extra.json",r#"{"title":"Build","tasks":[{"text":"Site","status":"blocked","detail":"PRIVATE output"}]}"#);
    let mut report: Value = serde_json::from_str(SAMPLE).unwrap();
    report["diagnostics"] = serde_json::json!([{"message":"PRIVATE diagnostic"}]);
    report["assurance"]["observations"][0]["record"]["reviewer"] = "PRIVATE reviewer".into();
    report["assurance"]["claims"][0]["statement"] = "</script><script>window.injected=1".into();
    report["extras"] = "PRIVATE extras".into();
    p.write("public.json", &report.to_string());
    let output = publish(&["--tasks", "extra.json", "--ael-report", "public.json"]);
    assert!(output.status.success());
    let html = String::from_utf8(output.stdout).unwrap();
    assert!(html.contains("sample-pool-v1") && html.contains("Ready"));
    assert!(html.contains(r#"\u003c/script>\u003cscript>window.injected"#));
    assert!(!html.contains("PRIVATE") && !html.contains("example/retry.log"));
    assert!(!html.contains(".agent-spec/ael/latest.report.json"));
    for args in [
        ["--tasks", "missing.md"],
        ["--ael-report", "missing.json"],
        ["--ael-report", "extra.json"],
        ["--entry", "missing.rs"],
    ] {
        let failed = publish(&args);
        assert!(!failed.status.success());
        assert!(failed.stdout.is_empty());
    }
    p.write("milestones/broken.md", "not a milestone");
    let output = p
        .dashboard()
        .args(["--publish", "--output", "index.html"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!p.0.join("index.html").exists());

    let delivery = Project::new();
    delivery.write("plan.json", r#"{"version":1,"phases":[{"id":"end","title":"Release","order":0}],"tasks":[{"id":"ready","phase":"end","title":"Ready","status":"todo"}]}"#);
    let args = ["--roadmap", "plan.json", "--publish", "--output", "-"];
    assert!(
        delivery
            .dashboard()
            .args(args)
            .output()
            .unwrap()
            .status
            .success()
    );
    verify_screen(&delivery);
    delivery.write(
        "src/lib.rs",
        "// @spec: screen/frame\n#[test]\nfn frame(){panic!(\"PRIVATE_TEST_LOG\")}",
    );
    assert!(
        !delivery
            .cli()
            .args(["verify", "screen"])
            .output()
            .unwrap()
            .status
            .success()
    );
    delivery.write("milestones/unlinked.md", ONE);
    let private = delivery.plan(PLAN);
    assert!(
        private["roadmap"]["evidence"][0]["detail"]
            .as_str()
            .unwrap()
            .contains("PRIVATE_TEST_LOG")
    );
    let public = delivery.dashboard().args(args).output().unwrap();
    assert!(public.status.success(), "{public:?}");
    let html = String::from_utf8(public.stdout).unwrap();
    assert!(!html.contains("PRIVATE_TEST_LOG"));
    let data = embedded_json(&html, "snapshot");
    let proofs = data["roadmap"]["evidence"].as_array().unwrap();
    assert_eq!(proofs.len(), 2);
    assert_eq!(proofs[0]["verdict"], "fail");
    assert!(proofs.iter().all(|p| p["detail"] == ""));
    assert_eq!(
        data["roadmap"]["phases"][0]["items"][0]["status"],
        "attention"
    );
}

const ONE: &str =
    "# Screen\n## Goal\nShare\n## Acceptance\n- `frame` See a real frame\n## References\n- Docs";
const PLAN: &str = r#"{
  "version":1,
  "phases":[{"id":"end","title":"Release","order":7},{"id":"ui","title":"Watch","order":1}],
  "tasks":[
    {"id":"view","title":"View","phase":"ui","status":"todo","requires":[{"project":".","milestone":"screen","key":"frame"}],"checks":["wifi"]},
    {"id":"other","title":"Second","phase":"end","status":"done","checks":["wifi"]}
  ],
  "checks":[{"id":"wifi","title":"Test on Mac","status":"done"}]
}"#;

impl Project {
    fn plan(&self, plan: &str) -> Value {
        self.write("plan.json", plan);
        self.read(&["--roadmap", "plan.json"])
    }
}

// @spec: dashboard-roadmap/phases
#[test]
fn roadmap_counts_shared_checks_once_and_orders_phases() {
    let p = Project::new();
    p.write("milestones/screen.md", ONE);
    let other = Project::new();
    other.write("milestones/screen.md", ONE);
    p.write(
        "plan.json",
        &PLAN.replace(
            r#""key":"frame"}"#,
            &format!(
                r#""key":"frame"}},{{"project":"{}","milestone":"screen","key":"frame"}}"#,
                other.0.file_name().unwrap().to_str().unwrap()
            ),
        ),
    );
    let data = p.read(&[
        "--project",
        other.0.to_str().unwrap(),
        "--roadmap",
        "plan.json",
    ]);
    let plan = &data["roadmap"];
    assert_eq!(
        plan["totals"],
        serde_json::json!({"tasks":2,"delivered":0,"evidence":2,"passed":0,"checks":1,"confirmed":0})
    );
    assert_eq!(plan["phases"][0]["id"], "ui");
    assert_eq!(plan["phases"][0]["items"][0]["status"], "todo");
    assert_eq!(
        plan["phases"][0]["items"][0]["requires"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(plan["phases"][1]["items"][0]["status"], "review");
}

fn verify_screen(p: &Project) {
    p.write("milestones/screen.md", ONE);
    p.write(
        "Cargo.toml",
        "[package]\nname='screen'\nversion='0.1.0'\nedition='2021'\n[workspace]",
    );
    p.write(
        "src/lib.rs",
        "// @spec: screen/frame\n#[test]\nfn frame(){}",
    );
    assert!(
        p.cli()
            .args(["verify", "screen"])
            .output()
            .unwrap()
            .status
            .success()
    );
}

// @spec: dashboard-roadmap/delivery
#[test]
fn roadmap_revokes_delivery_on_stale_evidence_and_unconfirmed_checks() {
    let p = Project::new();
    verify_screen(&p);
    assert_eq!(
        p.plan(PLAN)["roadmap"]["phases"][0]["items"][0]["status"],
        "review"
    );
    let ready = PLAN.replace("todo", "review");
    let data = p.plan(&ready);
    assert_eq!(data["roadmap"]["totals"]["passed"], 1);
    assert_eq!(data["roadmap"]["totals"]["delivered"], 0);
    let confirmed = ready.replace("done", "accepted");
    assert_eq!(p.plan(&confirmed)["roadmap"]["totals"]["delivered"], 2);
    let revoked = confirmed.replace(
        r#""Test on Mac","status":"accepted""#,
        r#""Test on Mac","status":"todo""#,
    );
    assert_eq!(p.plan(&revoked)["roadmap"]["totals"]["delivered"], 0);
    p.write("src/change.rs", "// new input");
    let data = p.plan(&confirmed);
    assert_eq!(data["roadmap"]["totals"]["delivered"], 1);
    let row = &data["roadmap"]["phases"][0]["items"][0];
    assert_eq!(row["status"], "attention");
    assert_eq!(row["development"], "review");
    assert_eq!(data["roadmap"]["evidence"][0]["verdict"], "stale");

    p.write(
        "src/lib.rs",
        "// @spec: screen/frame\n#[test]\nfn frame(){panic!()}",
    );
    assert!(
        !p.cli()
            .args(["verify", "screen"])
            .output()
            .unwrap()
            .status
            .success()
    );
    let failed = p.plan(&confirmed);
    assert_eq!(failed["roadmap"]["evidence"][0]["verdict"], "fail");
    assert_eq!(
        failed["roadmap"]["phases"][0]["items"][0]["status"],
        "attention"
    );
    let optional = confirmed.replace("requires", "optional");
    let data = p.plan(&optional);
    assert_eq!(data["roadmap"]["totals"]["delivered"], 2);
    assert_eq!(data["roadmap"]["totals"]["passed"], 0);
    assert_eq!(data["roadmap"]["phases"][0]["items"][0]["optional"][0], 0);
}

// @spec: dashboard-roadmap/manual
#[test]
fn roadmap_shared_manual_signoff_does_not_finish_planned_work() {
    let p = Project::new();
    let mut plan: Value = serde_json::from_str(PLAN).unwrap();
    plan["tasks"][0]["requires"] = serde_json::json!([]);
    plan["checks"][0]["status"] = "accepted".into();
    for (development, expected) in [
        ("todo", "todo"),
        ("in_progress", "in_progress"),
        ("blocked", "blocked"),
        ("done", "delivered"),
        ("review", "delivered"),
        ("accepted", "delivered"),
    ] {
        plan["tasks"][0]["status"] = development.into();
        let snapshot = p.plan(&plan.to_string());
        let map = &snapshot["roadmap"];
        assert_eq!(
            map["phases"][0]["items"][0]["status"], expected,
            "{development}"
        );
        assert_eq!(map["phases"][1]["items"][0]["status"], "delivered");
        assert_eq!(map["totals"]["confirmed"], 1);
    }
}

// @spec: dashboard-roadmap/links
#[test]
fn roadmap_keeps_markers_out_of_ids_and_links_checks_across_whitespace() {
    let p = Project::new();
    verify_screen(&p);
    let plan = r#"{"version":1,"phases":[{"id":"X","title":"UX","order":0,"source":"tasks/dev.md"}],"check_lists":["tasks/qa.md"]}"#;
    p.write("tasks/dev.md", "- [-] screen/frame Watch");
    for space in [" ", "\t", "  ", "\u{3000}"] {
        p.write(
            "tasks/qa.md",
            &format!("- [ ] load Test  screen{space}@screen/frame{space}@screen/frame"),
        );
        let data = p.plan(plan);
        let map = &data["roadmap"];
        assert_eq!(map["totals"]["delivered"], 0, "{space:?}");
        assert_eq!(map["totals"]["checks"], 1);
        assert_eq!(map["checks"]["load"]["title"], "Test  screen");
        assert_eq!(map["phases"][0]["items"][0]["status"], "review");
    }
    p.write(
        "tasks/qa.md",
        "- [x] [ACCEPTED] load Load @screen/frame\n- [x] [ACCEPTED] retry Retry @screen/frame",
    );
    let done = p.plan(plan);
    assert_eq!(done["roadmap"]["totals"]["delivered"], 1);
    assert_eq!(
        done["roadmap"]["phases"][0]["items"][0]["checks"],
        serde_json::json!(["load", "retry"])
    );
    p.write("tasks/dev.md", "- [ ] [BLOCKED] screen/frame Watch");
    let blocked = p.plan(plan);
    let task = &blocked["roadmap"]["phases"][0]["items"][0];
    assert_eq!(task["id"], "screen/frame");
    assert_eq!(task["status"], "blocked");
    p.write("tasks/dev.md", "- [x] [ACCEPTED] screen/frame Watch");
    p.write("tasks/qa.md", "- [ ] [BLOCKED] load Test @screen/frame");
    let paused = p.plan(plan);
    assert_eq!(paused["roadmap"]["checks"]["load"]["status"], "blocked");
    assert_eq!(
        paused["roadmap"]["phases"][0]["items"][0]["status"],
        "attention"
    );
    for invalid in [
        "load @screen/frame",
        "load Test @",
        "load Test @screen/frame extra",
    ] {
        p.write("tasks/qa.md", &format!("- [ ] {invalid}"));
        let data = p.plan(plan);
        assert_eq!(data["roadmap"]["totals"]["delivered"], 0);
        assert!(
            data["projects"][0]["issues"][0]["message"]
                .as_str()
                .unwrap()
                .contains("tasks/qa.md:1")
        );
    }
}

// @spec: dashboard-roadmap/projects
#[test]
fn roadmap_never_resolves_an_external_project_by_its_display_order() {
    let p = Project::new();
    let packages = Project::new();
    let a = Project(packages.0.join("east/api"));
    let b = Project(packages.0.join("west/api"));
    verify_screen(&a);
    b.write("milestones/screen.md", ONE);
    let plan = PLAN
        .replace(r#""project":".""#, r#""project":"api""#)
        .replace("done", "accepted");
    p.write("plan.json", &plan);
    for (x, y) in [(&a, &b), (&b, &a)] {
        let data = p.read(&[
            "--roadmap",
            "plan.json",
            "--project",
            x.0.to_str().unwrap(),
            "--project",
            y.0.to_str().unwrap(),
        ]);
        let task = &data["roadmap"]["phases"][0]["items"][0];
        assert_eq!(task["status"], "attention");
        assert!(task["problems"][0].as_str().unwrap().contains("ambiguous"));
    }
    // Even an empty second project must not silently make the selector unique.
    fs::remove_file(b.0.join("milestones/screen.md")).unwrap();
    let data = p.read(&[
        "--roadmap",
        "plan.json",
        "--project",
        a.0.to_str().unwrap(),
        "--project",
        b.0.to_str().unwrap(),
    ]);
    assert_eq!(
        data["roadmap"]["phases"][0]["items"][0]["status"],
        "attention"
    );
    let one = p.read(&["--roadmap", "plan.json", "--project", a.0.to_str().unwrap()]);
    assert_eq!(
        one["roadmap"]["phases"][0]["items"][0]["status"],
        "delivered"
    );
}

// @spec: dashboard-roadmap/incomplete
#[test]
fn roadmap_does_not_promote_a_key_when_another_source_breaks() {
    let p = Project::new();
    let other = Project::new();
    verify_screen(&p);
    other.write("milestones/screen.md", ONE);
    let explicit = PLAN.replace("done", "accepted");
    let implicit = explicit.replace(r#""project":".","#, "");
    let status = |plan: &str| {
        p.write("plan.json", plan);
        let data = p.read(&[
            "--roadmap",
            "plan.json",
            "--project",
            other.0.to_str().unwrap(),
        ]);
        data["roadmap"]["phases"][0]["items"][0]["status"].clone()
    };
    assert_eq!(status(&implicit), "attention");
    other.write("milestones/screen.md", "# Truncated");
    assert_eq!(status(&implicit), "attention");
    assert_eq!(status(&explicit), "delivered");
    fs::rename(
        other.0.join("milestones/screen.md"),
        other.0.join("milestones/unrelated.md"),
    )
    .unwrap();
    assert_eq!(status(&implicit), "delivered");
    fs::remove_dir_all(other.0.join("milestones")).unwrap();
    other.write("milestones", "unreadable directory");
    assert_eq!(status(&implicit), "attention");
    assert_eq!(status(&explicit), "delivered");
}

// @spec: dashboard-roadmap/move
#[test]
fn roadmap_keeps_markdown_identity_across_packages() {
    let p = Project::new();
    let other = Project::new();
    p.write("tasks/dev.md", "# Dev\n- [-] screen/frame Watch");
    p.write("tasks/qa.md", "# QA\n- [ ] wifi Real device @screen/frame");
    p.write("milestones/screen.md", ONE);
    p.write("milestones/unrelated.md", ONE);
    p.write("plan.json",r#"{"version":1,"phases":[{"id":"X","title":"UX","order":0,"source":"tasks/dev.md"}],"check_lists":["tasks/qa.md"]}"#);
    let args = [
        "--roadmap",
        "plan.json",
        "--project",
        other.0.to_str().unwrap(),
    ];
    let first = p.read(&args);
    fs::remove_file(p.0.join("milestones/screen.md")).unwrap();
    other.write("milestones/screen.md", ONE);
    let second = p.read(&args);
    for data in [first, second] {
        let plan = &data["roadmap"];
        assert_eq!(plan["totals"]["tasks"], 1);
        assert_eq!(plan["totals"]["evidence"], 1);
        assert_eq!(plan["unlinked"].as_array().unwrap().len(), 1);
        let row = &plan["phases"][0]["items"][0];
        assert_eq!(row["id"], "screen/frame");
        assert_eq!(row["status"], "in_progress");
        assert_eq!(row["line"], 2);
        assert_eq!(row["checks"][0], "wifi");
    }
}

// @spec: dashboard-roadmap/invalid
#[test]
fn roadmap_rejects_bad_ids_paths_and_forged_results() {
    let p = Project::new();
    p.write("milestones/screen.md", ONE);
    let other = Project::new();
    other.write("milestones/screen.md", ONE);
    for (plan, expected) in [
        (PLAN.replace("\"other\"", "\"view\""), "duplicate"),
        (
            PLAN.replace("\"phase\":\"ui\"", "\"phase\":\"ghost\""),
            "unknown phase",
        ),
        (
            PLAN.replace("\"title\":\"View\"", "\"verdict\":\"pass\""),
            "unknown field",
        ),
        (PLAN.replace("\"version\":1", "\"version\":3"), "version"),
    ] {
        let data = p.plan(&plan);
        assert!(
            data["projects"][0]["issues"][0]["message"]
                .as_str()
                .unwrap()
                .contains(expected),
            "{data}"
        );
        assert_eq!(data["roadmap"]["totals"]["tasks"], 0);
    }
    for (plan, expected) in [
        (
            PLAN.replace("\"project\":\".\"", "\"project\":\"../private\""),
            "missing evidence",
        ),
        (PLAN.replace("[\"wifi\"]", "[\"unknown\"]"), "unknown check"),
        (PLAN.replace("\"project\":\".\",", ""), "ambiguous"),
    ] {
        p.write("plan.json", &plan);
        let data = p.read(&[
            "--roadmap",
            "plan.json",
            "--project",
            other.0.to_str().unwrap(),
        ]);
        let row = &data["roadmap"]["phases"][0]["items"][0];
        assert_eq!(row["status"], "attention");
        let problem = row["problems"][0].as_str().unwrap();
        assert!(
            problem.contains("plan.json:5") && problem.contains(expected),
            "{problem}"
        );
    }
    for invalid in ["../plan.json", "/tmp/other.json", "plan.md"] {
        assert!(
            !p.dashboard()
                .args(["--roadmap", invalid, "--format", "json"])
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    #[cfg(unix)]
    {
        other.write("private.json", &PLAN.replace("View", "Secret test"));
        std::os::unix::fs::symlink(other.0.join("private.json"), p.0.join("linked.json")).unwrap();
        let data = p.read(&["--roadmap", "linked.json"]);
        assert!(!data.to_string().contains("Secret test"));
        assert!(!data["projects"][0]["issues"].as_array().unwrap().is_empty());
    }
}

// @spec: dashboard-roadmap/snapshot
#[test]
fn roadmap_snapshot_matches_live_data_and_tracks_mapping_edits() {
    let p = Project::new();
    p.write("milestones/screen.md", ONE);
    assert!(p.read(&[]).get("roadmap").is_none());
    let json = p.plan(&PLAN.replace("Second", "</script><b>"));
    let output = p
        .dashboard()
        .args(["--roadmap", "plan.json", "--output", "-"])
        .output()
        .unwrap();
    let html = String::from_utf8(output.stdout).unwrap();
    assert!(!html.contains("</script><b>"));
    let embedded: Value = serde_json::from_str(
        html.split_once("id=\"snapshot\">")
            .unwrap()
            .1
            .split_once("</script>")
            .unwrap()
            .0,
    )
    .unwrap();
    assert_eq!(embedded["roadmap"], json["roadmap"]);

    let mut server = Server(
        p.dashboard()
            .args(["--roadmap", "plan.json"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let url = BufReader::new(server.0.stdout.take().unwrap())
        .lines()
        .next()
        .unwrap()
        .unwrap();
    let addr = url.trim_start_matches("http://").trim_end_matches('/');
    let read = || {
        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write!(stream, "GET /data.json HTTP/1.1\r\nHost: {addr}\r\n\r\n").unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        serde_json::from_str::<Value>(response.split_once("\r\n\r\n").unwrap().1).unwrap()
    };
    assert_eq!(read()["roadmap"], json["roadmap"]);
    p.write("plan.json", &PLAN.replace("done", "accepted"));
    assert_eq!(read()["roadmap"]["totals"]["delivered"], 1);
    assert!(!p.0.join(".agent-spec").exists());
}
