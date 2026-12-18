//! AEL owns the plan and the gate. Only CLI arguments can select executables.
use super::bindings::{self, Bindings, Selection, Target};
use super::runner::{self, Outcome, Verdict};
use super::{Language, Result, SummaryFormat, spec};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

pub(crate) const LATEST_REPORT: &str = ".agent-spec/ael/latest.report.json";

#[derive(Deserialize)]
struct Claim {
    claim: String,
    obligations: Vec<Obligation>,
}
#[derive(Deserialize)]
struct Obligation {
    id: String,
    property: String,
    scopes: Vec<Scope>,
}
#[derive(Deserialize)]
struct Scope {
    scope: String,
    checks: Vec<Check>,
}
#[derive(Deserialize)]
struct Check {
    method: String,
    verifier: String,
}

struct Report {
    code: u8,
    json: Value,
}

impl Report {
    fn save(&self, root: &Path) -> Result<()> {
        spec::directory(&root.join(".agent-spec"), true)?;
        spec::directory(&root.join(".agent-spec/ael"), true)?;
        crate::evidence::save(&root.join(LATEST_REPORT), &self.json)
    }

    fn show(self, format: SummaryFormat, lang: Language) -> ExitCode {
        let assessment = &self.json["assurance"];
        match format {
            SummaryFormat::Json => println!("{}", self.json),
            SummaryFormat::Text if assessment.is_null() => {
                let heading = if self.code == 3 {
                    lang.text("AEL changes need review", "AEL 规格变更需要人工复核")
                } else {
                    lang.text("AEL blocked verification", "AEL 结构检查未通过")
                };
                eprintln!("{heading}");
                for d in self.json["diagnostics"].as_array().into_iter().flatten() {
                    if let Some(message) = d["message"].as_str() {
                        eprintln!("- {message}");
                    }
                }
            }
            SummaryFormat::Text => {
                let c = &assessment["coverage"];
                let result = if self.code == 0 {
                    lang.text("AEL checks passed", "AEL 检查通过")
                } else {
                    lang.text("AEL checks did not pass", "AEL 检查未通过")
                };
                print!("{result}");
                if let (Some(supported), Some(total), Some(gaps)) = (
                    c["supported_scopes"].as_u64(),
                    c["scopes"].as_u64(),
                    c["critical_gaps"].as_u64(),
                ) {
                    match lang {
                        Language::Zh => {
                            print!(" · 已验证 {supported}/{total} 个场景，关键缺口 {gaps} 个")
                        }
                        Language::En => {
                            print!(" · {supported}/{total} cases supported · {gaps} critical gaps")
                        }
                    }
                }
                println!();
                let mut claims: Vec<_> = assessment["claims"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .collect();
                claims.sort_by_key(|claim| claim["status"] == "verified_within_scope");
                for claim in claims {
                    let name = claim["statement"]
                        .as_str()
                        .or_else(|| claim["claim"].as_str())
                        .unwrap_or("?");
                    let state = match claim["status"].as_str() {
                        Some("verified_within_scope") => {
                            lang.text("Verified within scope", "已验证声明范围")
                        }
                        Some("refuted") => lang.text("Counterexample", "发现反例"),
                        Some("conflicting_evidence") => {
                            lang.text("Conflicting evidence", "证据冲突")
                        }
                        Some("partially_verified") => lang.text("Partially verified", "部分验证"),
                        Some("inconclusive") => lang.text("Inconclusive", "证据不足"),
                        _ => lang.text("Unverified", "尚未验证"),
                    };
                    println!("  {state} · {name}");
                    for o in claim["obligations"].as_array().into_iter().flatten() {
                        if o["status"] != "verified_within_scope"
                            && let Some(property) = o["property"].as_str()
                        {
                            println!("    - {property}");
                        }
                    }
                }
            }
        }
        ExitCode::from(self.code)
    }
}

fn assess(root: &Path, binary: &Path, context: &str, bundles: &[PathBuf]) -> Result<Report> {
    let mut cmd = Command::new(binary);
    cmd.current_dir(root).env("AEL_NO_DAEMON", "1").args([
        "assurance",
        "--json",
        "--context",
        context,
    ]);
    for file in bundles {
        cmd.arg("--evidence").arg(file);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("{}: {e}", binary.display()))?;
    let Some(code @ (0 | 1 | 3)) = output.status.code() else {
        return Err(format!(
            "ael assurance ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    };
    let json: Value = serde_json::from_slice(&output.stdout)?;
    let assessment = &json["assurance"];
    if assessment.is_null() {
        if code == 0 || !json["diagnostics"].is_array() {
            return Err("expected an AEL assurance report".into());
        }
    } else if json["status"] != "evaluated"
        || assessment["context"] != context
        || assessment["passed"] != (code == 0)
        || code == 3
        || assessment["revision"]
            .as_str()
            .is_none_or(|r| r.trim().is_empty())
    {
        return Err("inconsistent AEL assurance report or context".into());
    }
    Ok(Report {
        code: code as u8,
        json,
    })
}

// Match file, complete libtest name and actual Cargo target kind. A plan string
// never becomes a command, a Cargo argument or a file to read.
fn symbols(root: &Path, files: &BTreeSet<PathBuf>) -> Result<Bindings> {
    let mut selected = Bindings::new();
    for (symbol, candidates) in bindings::resolve(root, Selection::Symbols, files)? {
        for binding in candidates {
            let method = match binding.target {
                Target::Integration(_) => "integration_test",
                Target::Lib | Target::Bin(_) => "unit_test",
            };
            selected
                .entry(format!("{method}:symbol:{symbol}"))
                .or_default()
                .push(binding);
        }
    }
    Ok(selected)
}

fn store(root: &Path, kind: &str, value: &Value) -> Result<PathBuf> {
    let dir = root.join(".agent-spec").join("ael");
    spec::directory(&root.join(".agent-spec"), true)?;
    spec::directory(&dir, true)?;
    let bytes = serde_json::to_vec_pretty(value)?;
    let path = dir.join(format!("{}.{kind}.json", blake3::hash(&bytes)));
    match fs::File::create_new(&path) {
        Ok(mut f) => f.write_all(&bytes)?,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            if !path.symlink_metadata()?.is_file() || fs::read(&path)? != bytes {
                return Err(format!("invalid AEL artifact: {}", path.display()).into());
            }
        }
        Err(e) => return Err(e.into()),
    }
    Ok(path)
}

#[derive(Default)]
struct Checks {
    files: BTreeSet<PathBuf>,
    items: Vec<Outcome>,
    records: Vec<Value>,
}

// Other scopes and methods stay open for their own producers.
fn select(plan: &Value) -> Result<Checks> {
    let mut checks = Checks::default();
    for claim in Vec::<Claim>::deserialize(&plan["claims"])? {
        for obligation in claim.obligations {
            for scope in obligation
                .scopes
                .into_iter()
                .filter(|s| s.scope == "native")
            {
                for check in scope.checks {
                    if !matches!(check.method.as_str(), "unit_test" | "integration_test") {
                        continue;
                    }
                    let Some((file, _)) = check
                        .verifier
                        .strip_prefix("symbol:")
                        .and_then(|s| s.split_once('#'))
                    else {
                        continue;
                    };
                    checks.files.insert(PathBuf::from(file));
                    checks.items.push(Outcome {
                        key: Some(format!("{}:{}", check.method, check.verifier)),
                        text: obligation.property.clone(),
                        verdict: Verdict::Pending,
                        test: None,
                        source: None,
                        detail: String::new(),
                    });
                    checks.records.push(json!({
                        "claim": claim.claim, "obligation": obligation.id, "scope": scope.scope,
                        "method": check.method, "verifier": check.verifier, "producer": "agent-spec"
                    }));
                }
            }
        }
    }
    Ok(checks)
}

fn rust_bundle(root: &Path, revision: &Value, context: &str, checks: Checks) -> Result<PathBuf> {
    let Checks {
        items, mut records, ..
    } = checks;
    let artifact = store(
        root,
        "results",
        &json!({
            "revision": revision, "context": context, "items": items
        }),
    )?;
    for (record, item) in records.iter_mut().zip(items) {
        record["result"] = json!(match item.verdict {
            Verdict::Pass => "supports",
            // A libtest failure may be a setup panic. Only a producer with
            // a specific observation can assert a counterexample.
            _ => "inconclusive",
        });
        record["artifact"] = json!(artifact.strip_prefix(root)?);
    }
    store(
        root,
        "evidence",
        &json!({
            "version": 1, "revision": revision, "records": records
        }),
    )
}

// Pass the unmodified assurance object through a file descriptor. A producer
// can write its response before reading stdin without blocking on a full pipe.
fn produce(root: &Path, program: &Path, plan: &Value) -> Result<Value> {
    let input = fs::File::open(store(root, "plan", plan)?)?;
    let output = Command::new(program)
        .current_dir(root)
        .stdin(input)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("producer {}: {e}", program.display()))?;
    if !output.status.success() {
        return Err(format!("producer {} failed ({})", program.display(), output.status).into());
    }
    let bundle: Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("invalid AEL producer output: {e}"))?;
    if bundle["version"] != 1
        || bundle["revision"] != plan["revision"]
        || bundle["records"].as_array().is_none_or(Vec::is_empty)
    {
        return Err("expected a nonempty AEL v1 evidence bundle for the original revision".into());
    }
    // Only AEL validates individual records, mutations and review requirements.
    Ok(bundle)
}

fn executable(path: &Path) -> Result<PathBuf> {
    path.canonicalize()
        .map_err(|e| format!("{}: {e}", path.display()).into())
}

pub fn verify(
    root: &Path,
    binary: &Path,
    producer: Option<&Path>,
    format: SummaryFormat,
    lang: Language,
) -> Result<ExitCode> {
    let binary = executable(binary)?;
    let producer = producer.map(executable).transpose()?;
    // A blocked or interrupted run must not leave a previous green report in
    // the dashboard. Preserve immutable evidence bundles and user exports.
    let latest = root.join(LATEST_REPORT);
    if spec::directory(&root.join(".agent-spec"), false)?
        && spec::directory(&root.join(".agent-spec/ael"), false)?
    {
        match latest.symlink_metadata() {
            Ok(meta) if meta.is_file() => fs::remove_file(&latest)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            _ => return Err("expected a regular AEL dashboard report".into()),
        }
    }
    let inputs = runner::inputs(root, None)?;
    let context = inputs.fingerprint();
    let initial = assess(root, &binary, &context, &[])?;
    let plan = &initial.json["assurance"];
    if plan.is_null() {
        return Ok(initial.show(format, lang));
    }
    if initial.code != 1 || plan["observations"] != json!([]) {
        return Err("expected a fresh AEL plan without observations".into());
    }
    let revision = &plan["revision"];
    let mut checks = select(plan)?;
    if checks.items.is_empty() && producer.is_none() {
        eprintln!("{}", lang.text(
            "No file-qualified native unit_test or integration_test bindings for agent-spec. \
             Use 'ael assurance collect' with a reviewed runner plan or supply a trusted producer.",
            "没有可定位的原生 Rust 测试。请用已评审的 AEL 执行计划收集证据，或指定可信的验证程序。"
        ));
        initial.save(root)?;
        return Ok(initial.show(format, lang));
    }
    let ensure_fresh = || -> Result<()> {
        if runner::inputs(root, None)?.fingerprint() != context {
            return Err(
                "Rust inputs or Cargo.lock changed during verification. Run verify again".into(),
            );
        }
        Ok(())
    };
    let mut bundles = Vec::new();
    if !checks.items.is_empty() {
        runner::execute(
            root,
            "ael",
            &inputs,
            symbols(root, &checks.files),
            &mut checks.items,
        );
        ensure_fresh()?;
        bundles.push(rust_bundle(root, revision, &context, checks)?);
    }
    if let Some(program) = producer {
        let evidence = produce(root, &program, plan)?;
        ensure_fresh()?;
        bundles.push(store(root, "evidence", &evidence)?);
    }
    for bundle in &bundles {
        eprintln!(
            "{} · {}",
            lang.text("AEL evidence", "AEL 证据"),
            bundle.display()
        );
    }
    let result = assess(root, &binary, &context, &bundles)?;
    let final_plan = &result.json["assurance"];
    if !final_plan.is_null() && final_plan["revision"] != *revision {
        return Err("AEL revision changed during verification. Run verify again".into());
    }
    ensure_fresh()?;
    result.save(root)?;
    Ok(result.show(format, lang))
}
