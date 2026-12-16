#![cfg(feature = "cli")]
#![allow(clippy::unwrap_used)]

use std::fs;
use std::process::Command;

#[test]
fn standalone_reads_are_frozen_and_check_detects_drift() {
    let project = std::env::temp_dir().join(format!("atlas-cli-{}", std::process::id()));
    fs::create_dir(&project).unwrap();
    fs::create_dir(project.join("src")).unwrap();
    fs::write(
        project.join("Cargo.toml"),
        "[package]\nname='standalone'\nversion='0.1.0'\nedition='2021'\n[workspace]\n",
    )
    .unwrap();
    let file = project.join("src/lib.rs");
    fs::write(&file, "pub fn open_item() {}").unwrap();
    let invoke = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_rust-atlas"))
            .arg("--code")
            .arg(&project)
            .args(args)
            .output()
            .unwrap()
    };
    assert!(!invoke(&["search", "open_item"]).status.success());
    assert!(invoke(&["build"]).status.success());
    assert!(invoke(&["check"]).status.success());
    let result = invoke(&["search", "open_item"]);
    assert!(result.status.success(), "{result:?}");
    let value: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(
        value["matches"][0]["node"]["symbol"],
        "standalone::open_item"
    );
    fs::write(&file, "pub fn close_item() {}").unwrap();
    assert!(invoke(&["search", "open_item"]).status.success());
    let stale = invoke(&["check"]);
    assert_eq!(stale.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&stale.stdout).contains("src/lib.rs"));
    assert!(invoke(&["build"]).status.success());
    assert!(invoke(&["check"]).status.success());
    fs::remove_dir_all(project).unwrap();
}
