//! One libtest invocation per selected Cargo target, with full, exact test names.
//! Neither Markdown nor AEL provides command text.
use super::Result;
use super::bindings::{self, Target};
use super::spec::Milestone;
use super::test_summary::Summary;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Pending,
    Reviewed,
    Pass,
    Fail,
    Skip,
    Uncertain,
    Stale,
}

impl Verdict {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Reviewed => "reviewed",
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::Skip => "skip",
            Self::Uncertain => "uncertain",
            Self::Stale => "stale",
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Outcome {
    pub key: Option<String>,
    pub text: String,
    pub verdict: Verdict,
    pub test: Option<String>,
    pub source: Option<String>,
    pub detail: String,
}

impl Outcome {
    pub fn set(&mut self, verdict: Verdict, detail: String) {
        self.verdict = verdict;
        self.detail = detail;
    }
}

pub struct Inputs {
    pub source: blake3::Hash,
    pub lock: Option<blake3::Hash>,
    tagged: BTreeSet<PathBuf>,
}

impl Inputs {
    pub fn fingerprint(&self) -> String {
        let mut hash = blake3::Hasher::new();
        hash.update(self.source.as_bytes());
        if let Some(lock) = self.lock {
            hash.update(lock.as_bytes());
        }
        hash.finalize().to_hex().to_string()
    }
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if matches!(
            name.as_ref(),
            ".git" | ".agent-spec" | "target" | "node_modules"
        ) {
            continue;
        }
        if ty.is_dir() {
            sources(&path, out)?;
        } else if name.ends_with(".rs")
            || matches!(
                name.as_ref(),
                "Cargo.toml" | "Cargo.lock" | "rust-toolchain" | "rust-toolchain.toml"
            )
            || (dir.ends_with(".cargo") && matches!(name.as_ref(), "config" | "config.toml"))
        {
            if !ty.is_file() {
                return Err(format!("expected regular Rust input: {}", path.display()).into());
            }
            out.push(path);
        }
    }
    Ok(())
}

/// AEL supplies its own spec revision. Both modes also pin the local Rust inputs.
pub fn inputs(root: &Path, spec: Option<&Milestone>) -> Result<Inputs> {
    let mut digest = blake3::Hasher::new();
    if spec.is_some() {
        digest.update(b"agent-spec/milestone/v1.0");
    } else {
        digest.update(b"agent-spec/ael/v1");
    }
    digest.update(env!("CARGO_PKG_VERSION").as_bytes());
    if let Some(spec) = spec {
        digest.update(spec.digest.as_bytes());
    }
    let mut lock = None;
    let mut tagged = BTreeSet::new();
    let marker = spec.map(|s| format!("@spec: {}/", s.id));
    if spec.is_none_or(|s| s.items.iter().any(|i| i.key.is_some())) {
        let mut files = vec![];
        sources(root, &mut files)?;
        files.sort();
        for file in files {
            let relative = file.strip_prefix(root)?;
            let bytes = fs::read(&file)?;
            let hash = blake3::hash(&bytes);
            if relative == Path::new("Cargo.lock") {
                lock = Some(hash);
                continue;
            }
            digest.update(relative.as_os_str().as_encoded_bytes());
            digest.update(&[0]);
            digest.update(hash.as_bytes());
            if let Some(marker) = &marker
                && relative.extension().is_some_and(|e| e == "rs")
                && let Ok(source) = std::str::from_utf8(&bytes)
                && source.contains(marker)
            {
                tagged.insert(relative.to_owned());
            }
        }
        for name in [
            "RUSTFLAGS",
            "CARGO_ENCODED_RUSTFLAGS",
            "CARGO_BUILD_TARGET",
            "RUSTUP_TOOLCHAIN",
        ] {
            digest.update(name.as_bytes());
            if let Some(value) = std::env::var_os(name) {
                digest.update(value.as_encoded_bytes());
            }
            digest.update(&[0]);
        }
    }
    Ok(Inputs {
        source: digest.finalize(),
        lock,
        tagged,
    })
}

pub fn run(root: &Path, spec: &Milestone, inputs: &Inputs, items: &mut [Outcome]) {
    let selection = bindings::Selection::Marker(format!("@spec: {}/", spec.id));
    let selected = bindings::resolve(root, selection, &inputs.tagged);
    execute(root, &spec.id, inputs, selected, items);
}

pub fn execute(
    root: &Path,
    id: &str,
    inputs: &Inputs,
    selected: Result<bindings::Bindings>,
    items: &mut [Outcome],
) {
    let bindings = match selected {
        Ok(b) => b,
        Err(e) => {
            for item in items.iter_mut().filter(|i| i.key.is_some()) {
                item.set(Verdict::Uncertain, e.to_string());
            }
            return;
        }
    };
    let mut batches = BTreeMap::<Target, BTreeMap<String, Vec<usize>>>::new();
    for (index, item) in items.iter_mut().enumerate() {
        let Some(key) = &item.key else { continue };
        match bindings.get(key).map(Vec::as_slice) {
            Some([binding]) if binding.ambiguous => item.set(
                Verdict::Uncertain,
                format!(
                    "multiple declarations of {} in the same target",
                    binding.name
                ),
            ),
            Some([binding]) => {
                item.test = Some(binding.name.clone());
                item.source = Some(binding.file.clone());
                batches
                    .entry(binding.target.clone())
                    .or_default()
                    .entry(binding.name.clone())
                    .or_default()
                    .push(index);
            }
            None => item.set(Verdict::Skip, format!("no test bound to {id}/{key}")),
            _ => item.set(
                Verdict::Uncertain,
                format!("multiple tests bound to {id}/{key}"),
            ),
        }
    }
    for (target, names) in batches {
        let mut cargo = Command::new("cargo");
        cargo.current_dir(root).args([
            "test",
            "--quiet",
            "--no-fail-fast",
            "--manifest-path",
            "Cargo.toml",
        ]);
        if inputs.lock.is_some() {
            cargo.arg("--locked");
        }
        match &target {
            Target::Lib => cargo.arg("--lib"),
            Target::Bin(name) => cargo.arg("--bin").arg(name),
            Target::Integration(name) => cargo.arg("--test").arg(name),
        };
        let output = cargo
            .args(["--", "--format", "pretty", "--exact"])
            .args(names.keys())
            .output();
        let results = output.map_err(|e| e.to_string()).and_then(|o| {
            let verdicts = interpret(&o, names.keys().map(String::as_str).collect())?;
            Ok((verdicts, o.stdout))
        });
        for (name, indices) in names {
            for index in indices {
                let item = &mut items[index];
                match &results {
                    Err(error) => item.set(Verdict::Uncertain, error.clone()),
                    Ok((results, stdout)) => match results.get(&name) {
                        Some(verdict) => item.set(
                            *verdict,
                            match verdict {
                                Verdict::Skip => "test ignored".into(),
                                Verdict::Fail => failure_detail(stdout, &name, root),
                                _ => "test passed".into(),
                            },
                        ),
                        None => item.set(Verdict::Skip, "test did not run".into()),
                    },
                }
            }
        }
    }
}

// Only describe a failure after the complete test summary has been validated.
// Keep its panic location and assertion, never the surrounding captured output.
fn failure_detail(stdout: &[u8], name: &str, root: &Path) -> String {
    let output = String::from_utf8_lossy(stdout);
    let header = format!("---- {name} stdout ----");
    let mut lines = output
        .lines()
        .skip_while(|line| *line != header)
        .skip(1)
        .take_while(|line| !line.starts_with("---- ") && *line != "failures:");
    let Some(panic) =
        lines.find(|line| line.starts_with("thread '") && line.contains(" panicked at "))
    else {
        return "test failed".into();
    };
    std::iter::once(panic)
        .chain(lines.take(3).take_while(|line| {
            !line.trim().is_empty()
                && !line.starts_with("note:")
                && !line.starts_with("stack backtrace:")
        }))
        .collect::<Vec<_>>()
        .join("\n")
        .replace(root.to_string_lossy().as_ref(), ".")
        .chars()
        .take(600)
        .collect()
}

fn interpret(
    output: &std::process::Output,
    selected: BTreeSet<&str>,
) -> std::result::Result<BTreeMap<String, Verdict>, String> {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let error = || {
        let stderr = String::from_utf8_lossy(&output.stderr);
        format!(
            "incomplete Cargo test results: {}",
            stderr.trim().chars().take(400).collect::<String>()
        )
    };
    let summary = Summary::parse(&stdout).ok_or_else(error)?;
    if output.status.success() != (summary.failed == 0) {
        return Err(error());
    }
    let mut actual = Summary::default();
    let mut results = BTreeMap::new();
    for line in stdout.lines() {
        let Some((name, result)) = line
            .strip_prefix("test ")
            .and_then(|s| s.split_once(" ... "))
        else {
            continue;
        };
        let verdict = match result {
            "ok" => {
                actual.passed += 1;
                Verdict::Pass
            }
            "FAILED" => {
                actual.failed += 1;
                Verdict::Fail
            }
            s if s == "ignored" || s.starts_with("ignored, ") => {
                actual.ignored += 1;
                Verdict::Skip
            }
            _ => return Err(error()),
        };
        let name = name.strip_suffix(" - should panic").unwrap_or(name);
        if !selected.contains(name) || results.insert(name.to_owned(), verdict).is_some() {
            return Err(format!("unexpected or ambiguous test result for {name}"));
        }
    }
    if summary != actual {
        return Err(error());
    }
    Ok(results)
}
