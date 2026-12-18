use super::Result;
use super::runner::{self, Outcome, Verdict};
use super::spec::{Milestone, directory};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::Path;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    schema: u8,
    id: String,
    fingerprint: String,
    results_digest: String,
    items: Vec<Outcome>,
}

#[derive(Serialize)]
pub struct View<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub goal: &'a str,
    pub references: &'a [String],
    pub items: Vec<Outcome>,
    pub state: &'static str,
    pub passed: usize,
    pub reviewed: usize,
}

impl View<'_> {
    pub fn verified(&self) -> bool {
        self.state == "verified"
    }
}

// Detect damaged or partially edited local evidence. This is a checksum,
// not an authenticated record.
fn results_digest(items: &[Outcome]) -> Result<String> {
    Ok(blake3::hash(&serde_json::to_vec(items)?)
        .to_hex()
        .to_string())
}

pub(crate) fn save(path: &Path, receipt: &impl Serialize) -> Result<()> {
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&tmp)?;
    let result = (|| -> Result<()> {
        serde_json::to_writer_pretty(&mut file, receipt)?;
        writeln!(file)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

fn load(path: &Path) -> Result<Option<Receipt>> {
    match path.symlink_metadata() {
        Ok(meta) if meta.is_file() => {
            Ok(Some(serde_json::from_slice(&fs::read(path)?).map_err(
                |e| format!("invalid receipt {}: {e}. Run verify again", path.display()),
            )?))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Ok(_) => Err(format!("expected a regular receipt file: {}", path.display()).into()),
        Err(e) => Err(e.into()),
    }
}

fn valid_items(spec: &Milestone, stored: &[Outcome]) -> bool {
    stored.len() == spec.items.len()
        && stored.iter().zip(&spec.items).all(|(out, item)| {
            out.text == item.text
                && out.key == item.key
                && match (&item.key, out.verdict) {
                    (None, Verdict::Pending) => !item.reviewed,
                    (None, Verdict::Reviewed) => item.reviewed,
                    (Some(_), Verdict::Pass | Verdict::Fail) => {
                        out.test.as_ref().is_some_and(|t| !t.is_empty()) && out.source.is_some()
                    }
                    (Some(_), Verdict::Skip | Verdict::Uncertain) => true,
                    _ => false,
                }
        })
}

pub fn read<'a>(root: &Path, spec: &'a Milestone, verify: bool) -> Result<View<'a>> {
    let state_dir = root.join(".agent-spec");
    let dir = state_dir.join("milestones");
    let exists = directory(&state_dir, verify)? && directory(&dir, verify)?;
    let path = dir.join(format!("{}.json", spec.id));
    let mut items: Vec<_> = spec
        .items
        .iter()
        .map(|item| Outcome {
            key: item.key.clone(),
            text: item.text.clone(),
            test: None,
            source: None,
            verdict: if item.reviewed {
                Verdict::Reviewed
            } else {
                Verdict::Pending
            },
            detail: if item.key.is_some() {
                "run verify"
            } else {
                "manual check"
            }
            .into(),
        })
        .collect();
    let mut stale = false;
    if verify {
        let before = runner::inputs(root, Some(spec))?;
        runner::run(root, spec, &before, &mut items);
        let after = runner::inputs(root, Some(spec))?;
        // A first Cargo invocation may create Cargo.lock. An existing lock is pinned.
        if before.source != after.source
            || (before.lock.is_some() && before.lock != after.lock)
            || spec.digest != blake3::hash(&fs::read(spec.path(root))?)
        {
            return Err("inputs changed during verification. Run verify again".into());
        }
        let receipt = Receipt {
            schema: 1,
            id: spec.id.clone(),
            fingerprint: after.fingerprint(),
            results_digest: results_digest(&items)?,
            items,
        };
        save(&path, &receipt)?;
        items = receipt.items;
    } else if exists && let Some(receipt) = load(&path)? {
        if receipt.schema != 1 || receipt.id != spec.id {
            return Err("receipt version or milestone mismatch. Run verify again".into());
        }
        if receipt.fingerprint != runner::inputs(root, Some(spec))?.fingerprint() {
            stale = true;
            for item in items.iter_mut().filter(|i| i.key.is_some()) {
                item.set(Verdict::Stale, "inputs changed, run verify again".into());
            }
        } else if receipt.results_digest != results_digest(&receipt.items)?
            || !valid_items(spec, &receipt.items)
        {
            return Err("receipt does not match acceptance items. Run verify again".into());
        } else {
            items = receipt.items;
        }
    }
    let passed = items.iter().filter(|i| i.verdict == Verdict::Pass).count();
    let reviewed = items
        .iter()
        .filter(|i| i.verdict == Verdict::Reviewed)
        .count();
    let state = if stale {
        "stale"
    } else if passed + reviewed == items.len() {
        "verified"
    } else if items.iter().any(|i| i.verdict == Verdict::Fail) {
        "failed"
    } else if items
        .iter()
        .any(|i| matches!(i.verdict, Verdict::Skip | Verdict::Uncertain))
    {
        "incomplete"
    } else {
        "pending"
    };
    Ok(View {
        id: &spec.id,
        title: &spec.title,
        goal: &spec.goal,
        references: &spec.references,
        items,
        state,
        passed,
        reviewed,
    })
}
