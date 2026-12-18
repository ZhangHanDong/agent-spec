//! Display the evaluator's decisions without executing verifiers or opening
//! referenced artifacts. Deserialize only fields used by the dashboard.
use crate::{Result, ael, runner};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub(super) struct Report {
    path: PathBuf,
    // Only agent-spec's reserved cache has a comparable Rust input context.
    context_match: Option<bool>,
    selected_claims: Vec<String>,
    #[serde(flatten)]
    report: Evaluation,
}

#[derive(Deserialize, Serialize)]
struct Evaluation {
    status: String,
    assurance: Option<Assessment>,
    #[serde(default)]
    diagnostics: Vec<Diagnostic>,
}

#[derive(Deserialize, Serialize)]
struct Diagnostic {
    message: String,
}

#[derive(Deserialize, Serialize)]
struct Assessment {
    revision: String,
    context: Option<String>,
    require_complete: bool,
    passed: bool,
    coverage: Coverage,
    claims: Vec<Claim>,
    observations: Vec<Observation>,
}

#[derive(Deserialize, Serialize)]
struct Coverage {
    claims: usize,
    obligations: usize,
    scopes: usize,
    evaluated_scopes: usize,
    supported_scopes: usize,
    refuted_scopes: usize,
    conflicting_scopes: usize,
    critical_gaps: usize,
    stale_records: usize,
    #[serde(default)]
    undeclared_claims: usize,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    VerifiedWithinScope,
    PartiallyVerified,
    Unverified,
    Inconclusive,
    Refuted,
    ConflictingEvidence,
}

#[derive(Deserialize, Serialize)]
struct Claim {
    claim: String,
    statement: String,
    critical: bool,
    status: Status,
    obligations: Vec<Obligation>,
    #[serde(default)]
    declared_gaps: Vec<String>,
    #[serde(default)]
    assumptions: Vec<String>,
    #[serde(default)]
    challenged_assumptions: Vec<String>,
}

#[derive(Deserialize, Serialize)]
struct Obligation {
    id: String,
    property: String,
    critical: bool,
    status: Status,
    scopes: Vec<Scope>,
}

#[derive(Deserialize, Serialize)]
struct Scope {
    scope: String,
    status: Status,
    checks: Vec<Check>,
}

#[derive(Deserialize, Serialize)]
struct Check {
    method: String,
    verifier: String,
    status: Status,
    #[serde(default)]
    argument: String,
    #[serde(default)]
    independent_review: bool,
    #[serde(default)]
    mutations: Vec<String>,
    gaps: Vec<String>,
    observations: Vec<usize>,
}

#[derive(Deserialize, Serialize)]
struct Observation {
    validity: String,
    revision: String,
    record: Record,
}

#[derive(Deserialize, Serialize)]
struct Record {
    claim: String,
    obligation: String,
    scope: String,
    method: String,
    verifier: String,
    result: String,
    producer: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reviewer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    artifact: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    mutations: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Delivery {
    revision: String,
    claims: Vec<String>,
}

impl Assessment {
    // Check references, never derive a new verdict or merge separate runs.
    fn validate(&self, selected: &[String]) -> Result<()> {
        let c = &self.coverage;
        let keys: BTreeSet<_> = self.claims.iter().map(|c| &c.claim).collect();
        let obligations = self.claims.iter().flat_map(|c| &c.obligations);
        if self.revision.trim().is_empty()
            || c.claims != self.claims.len()
            || keys.len() != c.claims
            || c.obligations != obligations.clone().count()
            || c.scopes != obligations.flat_map(|o| &o.scopes).count()
            || c.supported_scopes > c.evaluated_scopes
            || c.evaluated_scopes > c.scopes
            || selected.iter().any(|k| !keys.contains(k))
            || selected.iter().collect::<BTreeSet<_>>().len() != selected.len()
        {
            return Err("inconsistent AEL coverage or claim selection".into());
        }
        for claim in &self.claims {
            for obligation in &claim.obligations {
                for scope in &obligation.scopes {
                    for check in &scope.checks {
                        for &idx in &check.observations {
                            let observation = self
                                .observations
                                .get(idx)
                                .ok_or("missing AEL observation")?;
                            let record = &observation.record;
                            if record.claim != claim.claim
                                || record.obligation != obligation.id
                                || record.scope != scope.scope
                                || record.method != check.method
                                || record.verifier != check.verifier
                            {
                                return Err("AEL observation belongs to another check".into());
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl Report {
    pub(super) fn read(root: &Path, path: PathBuf) -> Result<Self> {
        let mut input: serde_json::Value = serde_json::from_slice(&fs::read(root.join(&path))?)?;
        let mut selected_claims = Vec::new();
        if let Some(format) = input.get("format") {
            if format != "ael-delivery/1" {
                return Err("expected a final AEL report or ael-delivery/1".into());
            }
            let task: Delivery = serde_json::from_value(input["task"].take())?;
            input = input["report"].take();
            if input["assurance"]["revision"] != task.revision || task.claims.is_empty() {
                return Err("invalid AEL delivery revision or selection".into());
            }
            selected_claims = task.claims;
        }
        let report: Evaluation = serde_json::from_value(input)?;
        let mut context_match = None;
        match &report.assurance {
            Some(a) if report.status == "evaluated" => {
                a.validate(&selected_claims)?;
                if path == Path::new(ael::LATEST_REPORT) {
                    let fingerprint = runner::inputs(root, None)?.fingerprint();
                    context_match = Some(a.context.as_deref() == Some(&fingerprint));
                }
            }
            None if report.status == "readonly_spec_blocked"
                || (report.status == "evaluated" && !report.diagnostics.is_empty()) => {}
            _ => return Err("expected a final AEL assurance report".into()),
        }
        Ok(Self {
            path,
            context_match,
            selected_claims,
            report,
        })
    }

    pub(super) fn redact(&mut self) {
        self.report.diagnostics.clear();
        if let Some(a) = &mut self.report.assurance {
            for observation in &mut a.observations {
                observation.record.artifact = None;
                observation.record.reviewer = None;
            }
        }
    }
}
