//! Keep the default handbook and its examples in step with the CLI.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&file).unwrap_or_else(|err| panic!("{}: {err}", file.display()))
}

fn contents(summary: &str) -> BTreeSet<&str> {
    let mut files = BTreeSet::new();
    for line in summary.lines() {
        if let Some((_, tail)) = line.split_once("](") {
            let file = tail.strip_suffix(')').unwrap();
            assert!(file.ends_with(".md") && files.insert(file), "{line}");
        }
    }
    files
}

#[test]
fn test_book_current_edition_and_documentation() {
    let summary = read("book/src/SUMMARY.md");
    let current = contents(&summary);
    let config = read("book/book.toml");
    assert!(config.contains("[preprocessor.mermaid]"));
    assert!(config.contains("mermaid.min.js"));
    assert!(current.contains("ch12-docs.md"));
    assert_eq!(current.len(), 16);
    for number in 1..=12 {
        let prefix = format!("ch{number:02}-");
        assert_eq!(current.iter().filter(|f| f.starts_with(&prefix)).count(), 1);
    }
    for file in &current {
        let page = read(&format!("book/src/{file}"));
        assert!(page.len() > 500, "{file}");
        if file.starts_with("ch") {
            assert!(page.contains("> **定位**"), "{file}");
            let edition = page
                .split_once("**版本说明**")
                .and_then(|(_, note)| note.split_once("agent-spec "))
                .and_then(|(_, version)| version.split([' ', '。']).next());
            assert_eq!(edition, Some(env!("CARGO_PKG_VERSION")), "{file}");
            assert!(page.contains("```mermaid"), "{file}");
        }
    }
    let start = read("book/src/preface.md");
    for term in ["路径 A", "路径 B", "```mermaid", "英文版"] {
        assert!(start.contains(term), "preface should include {term}");
    }
    let traces = read("book/src/appendix-b-walkthroughs.md");
    let paths: Vec<_> = traces.split("## 轨迹").skip(1).collect();
    assert!(paths.len() >= 2);
    for trace in paths {
        assert!(trace.contains("```mermaid"));
        assert!(
            current
                .iter()
                .filter(|file| file.starts_with("ch") && trace.contains(**file))
                .count()
                >= 3
        );
    }
    let docs = read("book/src/ch12-docs.md");
    for term in ["agent-docs", "new how-to", "check docs", "--docs-only"] {
        assert!(docs.contains(term), "missing documentation example: {term}");
    }
    assert!(!summary.contains("migration"));
}

fn has_example(page: &str, language: &str, source: &str) -> bool {
    page.contains(&format!("```{language}\n{}\n```", source.trim_end()))
}

#[test]
fn test_book_detects_stale_pool_tutorial() {
    let spec = read("examples/pool/milestones/capacity.md");
    let source = read("examples/pool/src/lib.rs");
    let chapter = read("book/src/ch04-bindings.md");
    assert!(has_example(
        &read("book/src/ch02-milestone.md"),
        "markdown",
        &spec
    ));
    assert!(has_example(&chapter, "rust", &source));
    let changed = chapter.replace("active < 8", "active <= 8");
    assert!(!has_example(&changed, "rust", &source));
}
