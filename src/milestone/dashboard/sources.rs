use super::{Language, Options, Result, assurance};
use crate::runner::{Outcome, Verdict};
use crate::{ael, evidence, graph, spec};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

mod overview;
mod roadmap;
pub(crate) use overview::overview;

pub(super) struct Workspace {
    roadmap: Option<PathBuf>,
    pub(super) roots: Vec<PathBuf>,
    project_count: usize,
    entry: Option<PathBuf>,
    extra: Vec<PathBuf>,
    reports: Vec<PathBuf>,
    publish: bool,
    language: Option<Language>,
}

#[derive(Serialize)]
pub(super) struct Snapshot {
    schema: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    roadmap: Option<roadmap::Roadmap>,
    updated_at: u64,
    projects: Vec<Project>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    examples: Vec<Project>,
    #[serde(skip)]
    pub(super) language: Language,
}

#[derive(Serialize)]
struct Project {
    name: String,
    groups: Vec<Group>,
    issues: Vec<Issue>,
    ael_reports: Vec<assurance::Report>,
    ael_issues: Vec<Issue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    architecture: Option<graph::Graph>,
    #[serde(skip_serializing_if = "Option::is_none")]
    architecture_error: Option<String>,
}

#[derive(Serialize)]
struct Issue {
    path: PathBuf,
    message: String,
}

impl Issue {
    fn new(root: &Path, path: &Path, error: Box<dyn std::error::Error>) -> Self {
        Self {
            path: path.into(),
            message: error
                .to_string()
                .replace(root.to_string_lossy().as_ref(), "."),
        }
    }
}

impl Snapshot {
    pub(super) fn prepare_publication(&mut self) -> Result<()> {
        let mut has_data = false;
        for project in &mut self.projects {
            if let Some(issue) = project.issues.iter().chain(&project.ael_issues).next() {
                return Err(format!(
                    "{}: {}: {}",
                    project.name,
                    issue.path.display(),
                    issue.message
                )
                .into());
            }
            if let Some(message) = &project.architecture_error {
                return Err(format!("{}: {message}", project.name).into());
            }
            has_data |= !project.groups.is_empty()
                || !project.ael_reports.is_empty()
                || project.architecture.is_some();
            for report in &mut project.ael_reports {
                report.redact();
            }
            for group in &mut project.groups {
                match group {
                    Group::Milestone {
                        items, references, ..
                    } => {
                        references.clear();
                        for item in items {
                            item.detail.clear();
                        }
                    }
                    Group::Markdown { items, .. } | Group::Json { items, .. } => {
                        for item in items {
                            item.detail = None;
                        }
                    }
                }
            }
        }
        if let Some(plan) = &mut self.roadmap {
            plan.redact();
            has_data |= plan.has_tasks();
        }
        if !has_data {
            return Err("no dashboard sources to publish".into());
        }
        Ok(())
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Group {
    Milestone {
        path: PathBuf,
        id: String,
        title: String,
        goal: String,
        references: Vec<String>,
        state: &'static str,
        items: Vec<Outcome>,
    },
    Markdown {
        path: PathBuf,
        title: String,
        items: Vec<Task>,
    },
    Json {
        #[serde(skip_serializing_if = "Vec::is_empty")]
        modules: Vec<Module>,
        path: PathBuf,
        title: String,
        items: Vec<Task>,
    },
}

// A task feed cannot assert any of the runner's verdicts.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Feed {
    title: String,
    tasks: Vec<Task>,
    #[serde(default)]
    modules: Vec<Module>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Module {
    name: String,
    #[serde(default)]
    depends_on: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Task {
    text: String,
    status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    test: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<String>,
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    line: Option<usize>,
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    section: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Todo,
    InProgress,
    Blocked,
    Done,
    Review,
    Accepted,
}

impl Workspace {
    pub fn new(root: PathBuf, args: &Options, language: Option<Language>) -> Result<Self> {
        let mut roots = vec![root];
        for dir in &args.project {
            let dir = dir
                .canonicalize()
                .map_err(|e| format!("{}: {e}", dir.display()))?;
            if !roots.contains(&dir) {
                roots.push(dir);
            }
        }
        let project_count = roots.len();
        for dir in &args.example {
            let dir = dir
                .canonicalize()
                .map_err(|e| format!("{}: {e}", dir.display()))?;
            if roots[..project_count].contains(&dir) {
                return Err("an example cannot also be a workspace project".into());
            }
            if !roots.contains(&dir) {
                roots.push(dir);
            }
        }
        for dir in &roots {
            if !dir.is_dir() {
                return Err(format!("expected a project directory: {}", dir.display()).into());
            }
        }
        let mut extra = Vec::new();
        for file in &args.tasks {
            let path: PathBuf = file
                .components()
                .filter(|c| *c != Component::CurDir)
                .collect();
            if !path.components().all(|c| matches!(c, Component::Normal(_)))
                || !matches!(
                    path.extension().and_then(|s| s.to_str()),
                    Some("md" | "json")
                )
                || path.to_str().is_none()
            {
                return Err(
                    "--tasks expects a project-relative .md or .json file without '..'".into(),
                );
            }
            extra.push(path);
        }
        let mut reports = Vec::new();
        for file in &args.ael_report {
            let path: PathBuf = file
                .components()
                .filter(|c| *c != Component::CurDir)
                .collect();
            if path
                .components()
                .any(|c| !matches!(c, Component::Normal(_)))
                || path.extension().is_none_or(|e| e != "json")
                || path.to_str().is_none()
            {
                return Err(
                    "--ael-report expects a project-relative .json file without '..'".into(),
                );
            }
            reports.push(path);
        }
        if let Some(path) = &args.entry
            && (path
                .components()
                .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
                || path.extension().is_none_or(|e| e != "rs"))
        {
            return Err("--entry expects a project-relative Rust file".into());
        }
        if let Some(path) = &args.roadmap
            && (!path
                .components()
                .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
                || !path.extension().is_some_and(|s| s == "json")
                || path.to_str().is_none())
        {
            return Err("--roadmap expects a project-relative .json file without '..'".into());
        }
        Ok(Self {
            roadmap: args.roadmap.clone(),
            roots,
            project_count,
            entry: args.entry.clone(),
            extra,
            reports,
            publish: args.publish,
            language,
        })
    }

    pub fn read(&self) -> Snapshot {
        self.snapshot(true)
    }

    fn snapshot(&self, include_architecture: bool) -> Snapshot {
        let mut language = self.language;
        let mut projects = Vec::new();
        for (i, root) in self.roots.iter().enumerate() {
            let example = i >= self.project_count;
            let mut project = Project {
                name: root
                    .file_name()
                    .unwrap_or(root.as_os_str())
                    .to_string_lossy()
                    .into_owned(),
                groups: vec![],
                issues: vec![],
                ael_reports: vec![],
                ael_issues: vec![],
                architecture: None,
                architecture_error: None,
            };
            if projects
                .iter()
                .any(|other: &Project| other.name == project.name)
            {
                project.name = format!("{} ({})", project.name, i + 1);
            }
            if root.canonicalize().as_deref().ok() != Some(root) {
                project.issue(
                    root,
                    Path::new("."),
                    "project directory moved or unavailable".into(),
                );
                projects.push(project);
                continue;
            }
            let mut files = BTreeSet::new();
            if example {
                // Only an explicitly chosen example directory opts into sample files.
                // Never mix an example with the project's cached AEL verdict.
                if let Err(e) = project.load_example_files(root, &mut files) {
                    project.issue(root, Path::new("."), e);
                }
            } else if i == 0 && !self.reports.is_empty() {
                project.load_reports(root, &self.reports);
            } else if !self.publish {
                project.discover_reports(root);
            }
            if include_architecture {
                let entry = if i == 0 { self.entry.as_deref() } else { None };
                match graph::dependencies(root, entry) {
                    Ok(graph) => project.architecture = graph,
                    Err(e) => {
                        project.architecture_error =
                            Some(e.to_string().replace(root.to_string_lossy().as_ref(), "."))
                    }
                }
            }
            if i == 0 {
                files.extend(self.extra.iter().cloned());
            }
            for folder in [
                "",
                "milestones",
                "tasks",
                "specs",
                "openspec/changes",
                ".kiro/specs",
            ] {
                if let Err(e) = discover(root, folder, &mut files) {
                    project.issue(root, Path::new(folder), e);
                }
            }
            let mut project_language = language;
            let mut seen = BTreeSet::new();
            for file in files {
                let path = match source_path(root, &file) {
                    Ok(path) => path,
                    Err(e) => {
                        project.issue(root, &file, e);
                        continue;
                    }
                };
                if !seen.insert(path.clone()) {
                    continue;
                }
                match project.load(root, &path, &mut project_language) {
                    Ok(group) => project.groups.push(group),
                    Err(e) => project.issue(root, &path, e),
                }
            }
            if !example {
                language = project_language;
            }
            projects.push(project);
        }
        let examples = projects.split_off(self.project_count);
        let roadmap = self.roadmap.as_ref().map(|file| {
            match roadmap::read(&self.roots[..self.project_count], &projects, file) {
                Ok(plan) => plan,
                Err(error) => {
                    projects[0].issue(&self.roots[0], file, error);
                    // A broken plan must never switch the UI to raw, double-counted rows.
                    roadmap::Roadmap::default()
                }
            }
        });
        Snapshot {
            schema: 1,
            roadmap,
            updated_at: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            projects,
            examples,
            language: language.unwrap_or(Language::En),
        }
    }
}

// Check every path component, including on refresh. Never recurse through the worktree.
fn directory(root: &Path, relative: &Path) -> Result<bool> {
    let mut dir = root.to_owned();
    for part in relative {
        dir.push(part);
        if !spec::directory(&dir, false)? {
            return Ok(false);
        }
    }
    Ok(true)
}

// Resolve spelling aliases on case-insensitive volumes only after rejecting links.
fn source_path(root: &Path, path: &Path) -> Result<PathBuf> {
    let file = root.join(path);
    if !directory(root, path.parent().unwrap_or(Path::new("")))?
        || !file.symlink_metadata()?.is_file()
    {
        return Err("expected a regular file inside the project".into());
    }
    Ok(file.canonicalize()?.strip_prefix(root)?.to_path_buf())
}

fn discover(root: &Path, folder: &str, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    let base = Path::new(folder);
    if !directory(root, base)? {
        return Ok(());
    }
    for entry in fs::read_dir(root.join(base))? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let path = base.join(name);
        match folder {
            "" if name.eq_ignore_ascii_case("tasks.md") => {
                files.insert(path);
            }
            "milestones" | "tasks" if name.ends_with(".md") => {
                files.insert(path);
            }
            "specs" | ".kiro/specs" | "openspec/changes"
                if !(folder == "openspec/changes" && name == "archive")
                    && entry.file_type()?.is_dir() =>
            {
                let file = path.join("tasks.md");
                match root.join(&file).symlink_metadata() {
                    Ok(_) => {
                        files.insert(file);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e.into()),
                }
            }
            _ => {}
        }
    }
    Ok(())
}

impl Project {
    fn load_example_files(&mut self, root: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
        let mut reports = Vec::new();
        for entry in fs::read_dir(root)? {
            let name = entry?.file_name();
            let Some(name) = name.to_str() else { continue };
            if name == "dashboard.json" {
                files.insert(name.into());
            } else if name.starts_with("ael.") && name.ends_with(".json") {
                reports.push(name.into());
            }
        }
        reports.sort();
        self.load_reports(root, &reports);
        Ok(())
    }

    fn discover_reports(&mut self, root: &Path) {
        let dir = Path::new(".agent-spec/ael");
        let paths = [PathBuf::from(ael::LATEST_REPORT), dir.join("report.json")];
        match directory(root, dir) {
            Ok(true) => {
                let available: Vec<_> = paths.into_iter().filter(|file| {
                    !matches!(root.join(file).symlink_metadata(), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
                }).collect();
                self.load_reports(root, &available);
            }
            Ok(false) => {}
            Err(e) => self.ael_issues.push(Issue::new(root, dir, e)),
        }
    }

    fn load_reports(&mut self, root: &Path, files: &[PathBuf]) {
        let mut seen = BTreeSet::new();
        for file in files {
            let path = match source_path(root, file) {
                Ok(path) if !seen.contains(&path) => path,
                Ok(_) => continue,
                Err(e) => {
                    self.ael_issues.push(Issue::new(root, file, e));
                    continue;
                }
            };
            seen.insert(path.clone());
            match assurance::Report::read(root, path) {
                Ok(report) => self.ael_reports.push(report),
                Err(e) => self.ael_issues.push(Issue::new(root, file, e)),
            }
        }
    }

    fn issue(&mut self, root: &Path, path: &Path, error: Box<dyn std::error::Error>) {
        self.issues.push(Issue::new(root, path, error));
    }

    fn load(&mut self, root: &Path, path: &Path, language: &mut Option<Language>) -> Result<Group> {
        if path.parent() == Some(Path::new("milestones"))
            && path.extension().is_some_and(|s| s == "md")
        {
            let spec =
                spec::Milestone::load(root, Some(path.to_str().ok_or("invalid path")?), *language)?;
            language.get_or_insert(spec.language);
            let (state, items) = match evidence::read(root, &spec, false) {
                Ok(view) => (view.state, view.items),
                Err(e) => {
                    self.issue(root, path, e);
                    // A broken receipt must not remove the work from the denominator.
                    let items = spec
                        .items
                        .into_iter()
                        .map(|item| Outcome {
                            key: item.key,
                            text: item.text,
                            verdict: if item.reviewed {
                                Verdict::Reviewed
                            } else {
                                Verdict::Pending
                            },
                            test: None,
                            source: None,
                            detail: "evidence unavailable".into(),
                        })
                        .collect();
                    ("unavailable", items)
                }
            };
            return Ok(Group::Milestone {
                path: path.into(),
                id: spec.id,
                title: spec.title,
                goal: spec.goal,
                references: spec.references,
                state,
                items,
            });
        }
        let text = fs::read_to_string(root.join(path))?;
        if path.extension().is_some_and(|ext| ext == "json") {
            let feed: Feed = serde_json::from_str(&text)?;
            let mut seen = BTreeSet::new();
            if feed.title.trim().is_empty()
                || feed.tasks.iter().any(|t| {
                    t.text.trim().is_empty()
                        || t.id
                            .as_ref()
                            .is_some_and(|id| id.trim().is_empty() || !seen.insert(id))
                })
            {
                return Err(
                    "provide a title, task text and unique nonempty IDs when present".into(),
                );
            }
            let names: BTreeSet<_> = feed.modules.iter().map(|m| &m.name).collect();
            if names.len() != feed.modules.len()
                || feed.modules.iter().any(|m| {
                    m.name.trim().is_empty()
                        || m.depends_on.iter().any(|other| !names.contains(other))
                })
            {
                return Err(
                    "module names must be unique and dependencies must name declared modules"
                        .into(),
                );
            }
            return Ok(Group::Json {
                modules: feed.modules,
                path: path.into(),
                title: feed.title,
                items: feed.tasks,
            });
        }
        Ok(markdown(path, &text))
    }
}

fn markdown(path: &Path, text: &str) -> Group {
    let mut title = None;
    let mut section = None;
    let mut items = Vec::new();
    let mut fence = None;
    let mut comment = false;
    for (index, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = raw.trim();
        if let Some((ch, width)) = fence {
            if line.len() >= width && line.chars().all(|c| c == ch) {
                fence = None;
            }
            continue;
        }
        if comment || line.starts_with("<!--") {
            comment = !line.contains("-->");
            continue;
        }
        if let Some(ch @ ('`' | '~')) = line.chars().next() {
            let width = line.chars().take_while(|c| *c == ch).count();
            if width >= 3 {
                fence = Some((ch, width));
                continue;
            }
        }
        if let Some(heading) = line.strip_prefix("# ") {
            title.get_or_insert_with(|| heading.trim().to_owned());
            section = None;
        } else if line.starts_with("##") {
            section = Some(line.trim_start_matches('#').trim().to_owned());
        } else if let Some((status, body)) = checkbox(line) {
            items.push(Task {
                text: body.to_owned(),
                status,
                line: Some(index + 1),
                section: section.clone(),
                id: None,
                detail: None,
                source: None,
                test: None,
            });
        }
    }
    let fallback = if path
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("tasks.md"))
    {
        path.parent().and_then(Path::file_name)
    } else {
        path.file_stem()
    };
    Group::Markdown {
        path: path.into(),
        title: title.unwrap_or_else(|| {
            fallback
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned()
        }),
        items,
    }
}

fn checkbox(line: &str) -> Option<(Status, &str)> {
    let (bullet, rest) = line.split_once(char::is_whitespace)?;
    if !matches!(bullet, "-" | "*" | "+") {
        let number = bullet.strip_suffix(['.', ')'])?;
        if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
    }
    let (mark, rest) = rest.trim_start().strip_prefix('[')?.split_once(']')?;
    // Kiro puts an asterisk immediately after a checkbox for optional work.
    let rest = rest.strip_prefix('*').unwrap_or(rest);
    if !rest.starts_with(char::is_whitespace) || rest.trim().is_empty() {
        return None;
    }
    let body = rest.trim();
    let status = match mark {
        "x" | "X" if body.starts_with("[ACCEPTED]") => Status::Accepted,
        "x" | "X" => Status::Done,
        "?" => Status::Review,
        "-" | "~" => Status::InProgress,
        "!" => Status::Blocked,
        " " if body.starts_with("[BLOCKED]") => Status::Blocked,
        " " => Status::Todo,
        _ => return None,
    };
    Some((status, body))
}
