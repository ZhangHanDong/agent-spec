//! The roadmap may link records already loaded by the dashboard. A reference
//! never selects a new root, opens a source file or supplies a test verdict.
use super::{Group, Outcome, Project, Result, Status, Task, Verdict, source_path};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::value::RawValue;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan<'a> {
    version: u8,
    #[serde(borrow)]
    phases: Vec<&'a RawValue>,
    #[serde(default, borrow)]
    tasks: Vec<&'a RawValue>,
    #[serde(default, borrow)]
    checks: Vec<&'a RawValue>,
    #[serde(default)]
    check_lists: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Phase {
    id: String,
    title: String,
    order: i64,
    #[serde(default)]
    source: Option<String>,
    #[serde(skip_deserializing)]
    items: Vec<Row>,
    #[serde(skip_deserializing)]
    totals: Totals,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Requirement {
    project: Option<String>,
    milestone: String,
    key: String,
}

// Display names may be suffixed in selection order. Selectors must remain
// stable, even when a selected project yields no readable evidence.
struct Source<'a> {
    selector: String,
    project: &'a Project,
}

impl<'a> Source<'a> {
    fn new(primary: &Path, root: &Path, project: &'a Project) -> Self {
        let selector = if root == primary {
            ".".to_owned()
        } else if let Ok(path) = root.strip_prefix(primary) {
            path.to_string_lossy().replace('\\', "/")
        } else {
            root.file_name()
                .unwrap_or(root.as_os_str())
                .to_string_lossy()
                .into_owned()
        };
        Self { selector, project }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Work {
    id: String,
    phase: String,
    title: String,
    status: Status,
    #[serde(default)]
    requires: Vec<Requirement>,
    #[serde(default)]
    checks: Vec<String>,
    #[serde(default)]
    optional: Vec<Requirement>,
    #[serde(default)]
    optional_checks: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Check {
    id: String,
    title: String,
    status: Status,
    #[serde(skip_deserializing)]
    source: String,
    #[serde(skip_deserializing)]
    line: usize,
}

#[derive(Serialize)]
struct Proof {
    project: String,
    milestone: String,
    path: PathBuf,
    #[serde(flatten)]
    result: Outcome,
}

#[derive(Serialize)]
struct Row {
    id: String,
    text: String,
    source: String,
    line: usize,
    development: Status,
    status: &'static str,
    // Indices into this snapshot's evidence table, never used as task IDs.
    requires: BTreeSet<usize>,
    optional: BTreeSet<usize>,
    checks: BTreeSet<String>,
    optional_checks: BTreeSet<String>,
    problems: Vec<String>,
}

#[derive(Default, Serialize)]
struct Totals {
    tasks: usize,
    delivered: usize,
    evidence: usize,
    passed: usize,
    checks: usize,
    confirmed: usize,
}

#[derive(Default, Serialize)]
pub(super) struct Roadmap {
    phases: Vec<Phase>,
    totals: Totals,
    evidence: Vec<Proof>,
    checks: BTreeMap<String, Check>,
    unlinked: Vec<usize>,
    unlinked_checks: Vec<String>,
}

// One index for invalid-reference diagnostics, even with prettified JSON.
struct Lines<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            starts: text.match_indices('\n').map(|(i, _)| i + 1).collect(),
        }
    }

    fn parse<T: DeserializeOwned>(&self, value: &'a RawValue) -> Result<(usize, T)> {
        // All borrowed elements are subslices of this exact input.
        let start = value.get().as_ptr() as usize - self.text.as_ptr() as usize;
        let line = 1 + self.starts.partition_point(|offset| *offset <= start);
        Ok((
            line,
            serde_json::from_str(value.get()).map_err(|e| format!("line {line}: {e}"))?,
        ))
    }
}

fn list<'a>(project: &'a Project, source: &str) -> Result<&'a [Task]> {
    project
        .groups
        .iter()
        .find_map(|group| match group {
            Group::Markdown { path, items, .. } if path == Path::new(source) => {
                Some(items.as_slice())
            }
            _ => None,
        })
        .ok_or_else(|| format!("unknown checklist {source}, select it with --tasks").into())
}

fn named(item: &Task, source: &str, line: usize) -> Result<(String, String)> {
    let text = match item.status {
        Status::Accepted => item.text.strip_prefix("[ACCEPTED]"),
        Status::Blocked => item.text.strip_prefix("[BLOCKED]"),
        _ => None,
    }
    .unwrap_or(&item.text)
    .trim_start();
    let (id, title) = text
        .split_once(char::is_whitespace)
        .ok_or_else(|| format!("{source}:{line}: expected ID and title"))?;
    Ok((id.to_string(), title.trim().to_string()))
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && !id.chars().any(char::is_whitespace)
}

fn add_check(checks: &mut BTreeMap<String, Check>, check: Check) -> Result<()> {
    if !valid_id(&check.id) || check.title.trim().is_empty() || checks.contains_key(&check.id) {
        return Err(format!(
            "{}:{}: duplicate or invalid check {}",
            check.source, check.line, check.id
        )
        .into());
    }
    checks.insert(check.id.clone(), check);
    Ok(())
}

impl Row {
    fn delivery(&self, plan: &Roadmap) -> &'static str {
        if !self.problems.is_empty()
            || self.requires.iter().any(|&i| {
                !matches!(
                    plan.evidence[i].result.verdict,
                    Verdict::Pending | Verdict::Pass
                )
            })
            || self
                .checks
                .iter()
                .any(|key| plan.checks[key].status == Status::Blocked)
        {
            return "attention";
        }
        if self.development == Status::Blocked {
            return "blocked";
        }
        let tested = self
            .requires
            .iter()
            .all(|&i| plan.evidence[i].result.verdict == Verdict::Pass);
        let confirmed = self
            .checks
            .iter()
            .all(|key| plan.checks[key].status == Status::Accepted);
        // A shared signoff cannot by itself finish planned or ongoing work.
        let ready = !self.requires.is_empty()
            || self.development == Status::Accepted
            || (!self.checks.is_empty()
                && matches!(self.development, Status::Done | Status::Review));
        if tested && confirmed && ready {
            return "delivered";
        }
        if tested && !self.requires.is_empty() {
            return "review";
        }
        match self.development {
            Status::Todo => "todo",
            Status::InProgress => "in_progress",
            _ => "review",
        }
    }
}

impl Roadmap {
    pub(super) fn has_tasks(&self) -> bool {
        self.totals.tasks > 0
    }

    pub(super) fn redact(&mut self) {
        // Proofs contain their own copies, including unlinked outcomes.
        for proof in &mut self.evidence {
            proof.result.detail.clear();
        }
    }

    fn link(&self, r: &Requirement, sources: &[Source<'_>]) -> std::result::Result<usize, String> {
        let name = format!(
            "{}:{}/{}",
            r.project.as_deref().unwrap_or("*"),
            r.milestone,
            r.key
        );
        if let Some(selector) = &r.project
            && sources
                .iter()
                .filter(|s| &s.selector == selector)
                .nth(1)
                .is_some()
        {
            return Err(format!("ambiguous project for {name}"));
        }
        // A failed read can hide a second match. Unrelated files and
        // projects outside an explicit selector cannot affect this key.
        let path = PathBuf::from(format!("milestones/{}.md", r.milestone));
        for source in sources {
            if r.project.as_ref().is_some_and(|p| p != &source.selector) {
                continue;
            }
            if let Some(issue) = source.project.issues.iter().find(|issue| {
                issue.path == Path::new(".")
                    || issue.path == Path::new("milestones")
                    || issue.path == path
            }) {
                return Err(format!(
                    "unavailable evidence {name} in {}:{}",
                    source.selector,
                    issue.path.display()
                ));
            }
        }
        let mut found = self.evidence.iter().enumerate().filter(|(_, e)| {
            e.milestone == r.milestone
                && e.result.key.as_deref() == Some(&r.key)
                && r.project.as_ref().is_none_or(|p| p == &e.project)
        });
        match (found.next(), found.next()) {
            (Some((idx, _)), None) => Ok(idx),
            (None, _) => Err(format!("missing evidence {name}")),
            _ => Err(format!("ambiguous evidence {name}")),
        }
    }

    fn totals<'a>(&self, rows: impl Iterator<Item = &'a Row>) -> Totals {
        let mut total = Totals::default();
        let mut proofs = BTreeSet::new();
        let mut checks = BTreeSet::new();
        for row in rows {
            total.tasks += 1;
            total.delivered += usize::from(row.status == "delivered");
            proofs.extend(row.requires.union(&row.optional).copied());
            checks.extend(row.checks.union(&row.optional_checks));
        }
        total.evidence = proofs.len();
        total.passed = proofs
            .into_iter()
            .filter(|&i| self.evidence[i].result.verdict == Verdict::Pass)
            .count();
        total.checks = checks.len();
        total.confirmed = checks
            .into_iter()
            .filter(|key| self.checks[*key].status == Status::Accepted)
            .count();
        total
    }
}

pub(super) fn read(roots: &[PathBuf], projects: &[Project], path: &Path) -> Result<Roadmap> {
    let root = &roots[0];
    if root.canonicalize()?.as_path() != root {
        return Err("project root changed".into());
    }
    let path = source_path(root, path)?;
    let file = path.to_string_lossy();
    let text = std::fs::read_to_string(root.join(&path))?;
    let config: Plan<'_> = serde_json::from_str(&text)?;
    if config.version != 1 {
        return Err("expected roadmap version 1".into());
    }
    let mut plan = Roadmap::default();
    let sources: Vec<_> = projects
        .iter()
        .zip(roots)
        .map(|(project, path)| Source::new(root, path, project))
        .collect();
    plan.collect_evidence(&sources);
    plan.populate(config, &text, &file, &sources)?;
    Ok(plan)
}

impl Roadmap {
    fn collect_evidence(&mut self, sources: &[Source<'_>]) {
        for source in sources {
            for group in &source.project.groups {
                if let Group::Milestone {
                    id, path, items, ..
                } = group
                {
                    for item in items {
                        self.evidence.push(Proof {
                            project: source.selector.clone(),
                            milestone: id.clone(),
                            path: path.clone(),
                            result: item.clone(),
                        });
                    }
                }
            }
        }
    }

    fn populate(
        &mut self,
        config: Plan<'_>,
        text: &str,
        file: &str,
        sources: &[Source<'_>],
    ) -> Result<()> {
        let project = sources[0].project;
        let lines = Lines::new(text);
        let mut work = Vec::new();
        for raw in config.phases {
            let (line, phase) = lines.parse::<Phase>(raw)?;
            if !valid_id(&phase.id)
                || phase.title.trim().is_empty()
                || self.phases.iter().any(|p| p.id == phase.id)
            {
                return Err(format!("line {line}: duplicate or invalid phase {}", phase.id).into());
            }
            if let Some(source) = &phase.source {
                for item in list(project, source)? {
                    let line = item.line.unwrap_or_default();
                    let (id, title) = named(item, source, line)?;
                    let (milestone, key) = id
                        .split_once('/')
                        .ok_or_else(|| format!("{source}:{line}: expected milestone/key"))?;
                    let requires = vec![Requirement {
                        project: None,
                        milestone: milestone.into(),
                        key: key.into(),
                    }];
                    work.push((
                        source.clone(),
                        line,
                        Work {
                            id,
                            title,
                            status: item.status,
                            phase: phase.id.clone(),
                            requires,
                            checks: vec![],
                            optional: vec![],
                            optional_checks: vec![],
                        },
                    ));
                }
            }
            self.phases.push(phase);
        }
        self.phases.sort_by_key(|p| p.order);
        for raw in config.tasks {
            let (line, item) = lines.parse::<Work>(raw)?;
            work.push((file.to_string(), line, item));
        }
        for raw in config.checks {
            let (line, mut check) = lines.parse::<Check>(raw)?;
            check.source = file.to_string();
            check.line = line;
            add_check(&mut self.checks, check)?;
        }
        let mut indices = BTreeMap::new();
        for (index, (source, line, t)) in work.iter().enumerate() {
            if !valid_id(&t.id)
                || t.title.trim().is_empty()
                || indices.insert(t.id.clone(), index).is_some()
            {
                return Err(format!("{source}:{line}: duplicate or invalid task {}", t.id).into());
            }
        }
        for source in config.check_lists {
            for item in list(project, &source)? {
                let line = item.line.unwrap_or_default();
                let (id, body) = named(item, &source, line)?;
                let mut title = body.as_str();
                while let Some((prefix, token)) = title.rsplit_once(char::is_whitespace) {
                    let Some(target) = token.strip_prefix('@') else {
                        break;
                    };
                    let Some(&index) = indices.get(target) else {
                        return Err(format!("{source}:{line}: unknown task {target}").into());
                    };
                    work[index].2.checks.push(id.clone());
                    title = prefix.trim_end();
                }
                if title.split_whitespace().any(|word| word.starts_with('@')) {
                    return Err(format!(
                        "{source}:{line}: expected a title followed by @task references"
                    )
                    .into());
                }
                add_check(
                    &mut self.checks,
                    Check {
                        id,
                        title: title.to_owned(),
                        line,
                        source: source.clone(),
                        status: item.status,
                    },
                )?;
            }
        }

        let mut used = BTreeSet::new();
        let mut checked = BTreeSet::new();
        for (source, line, t) in work {
            let mut row = Row {
                id: t.id,
                text: t.title,
                source,
                line,
                development: t.status,
                status: "todo",
                requires: BTreeSet::new(),
                optional: BTreeSet::new(),
                checks: BTreeSet::new(),
                optional_checks: BTreeSet::new(),
                problems: vec![],
            };
            for (refs, dest) in [
                (t.requires, &mut row.requires),
                (t.optional, &mut row.optional),
            ] {
                for r in refs {
                    match self.link(&r, sources) {
                        Ok(i) => {
                            dest.insert(i);
                            used.insert(i);
                        }
                        Err(reason) => row
                            .problems
                            .push(format!("{}:{line}: {reason}", row.source)),
                    }
                }
            }
            for (refs, dest) in [
                (t.checks, &mut row.checks),
                (t.optional_checks, &mut row.optional_checks),
            ] {
                for id in refs {
                    if self.checks.contains_key(&id) {
                        checked.insert(id.clone());
                        dest.insert(id);
                    } else {
                        row.problems
                            .push(format!("{}:{line}: unknown check {id}", row.source));
                    }
                }
            }
            row.optional.retain(|id| !row.requires.contains(id));
            row.optional_checks.retain(|id| !row.checks.contains(id));
            row.status = row.delivery(self);
            let phase = self
                .phases
                .iter_mut()
                .find(|p| p.id == t.phase)
                .ok_or_else(|| format!("{}:{line}: unknown phase {}", row.source, t.phase))?;
            phase.items.push(row);
        }
        self.unlinked = (0..self.evidence.len())
            .filter(|i| !used.contains(i))
            .collect();
        self.unlinked_checks = self
            .checks
            .keys()
            .filter(|key| !checked.contains(*key))
            .cloned()
            .collect();
        for i in 0..self.phases.len() {
            self.phases[i].totals = self.totals(self.phases[i].items.iter());
        }
        self.totals = self.totals(self.phases.iter().flat_map(|p| &p.items));
        Ok(())
    }
}
