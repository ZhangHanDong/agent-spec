use super::{Language, Result};
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct Milestone {
    pub id: String,
    pub title: String,
    pub language: Language,
    pub goal: String,
    pub items: Vec<Item>,
    pub references: Vec<String>,
    pub digest: blake3::Hash,
}

pub struct Item {
    pub key: Option<String>,
    pub text: String,
    pub reviewed: bool,
}

fn valid_id(id: &str) -> bool {
    id.starts_with(char::is_alphanumeric)
        && id
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
}

/// Only the project's real directories may hold managed files.
pub fn directory(path: &Path, create: bool) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(meta) if meta.is_dir() => Ok(true),
        Ok(_) => Err(format!(
            "expected a directory, not a link or file: {}",
            path.display()
        )
        .into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if create {
                fs::create_dir(path)?;
            }
            Ok(create)
        }
        Err(e) => Err(e.into()),
    }
}

pub fn init(root: &Path, id: &str, title: &str, language: Language) -> Result<()> {
    if !valid_id(id) || title.trim().is_empty() || title.contains(char::is_control) {
        return Err("use a short id (letters, digits, - or _) and a one-line title".into());
    }
    let body = match language {
        Language::En => {
            "## Goal\nDescribe the user-visible outcome.\n\n## Acceptance\n- [ ] Describe one observable result.\n\n## References\n"
        }
        Language::Zh => {
            "## 目标\n描述用户能感受到的变化。\n\n## 验收\n- [ ] 写下一条可以观察的结果。\n\n## 相关文档\n"
        }
    };
    let dir = root.join("milestones");
    directory(&dir, true)?;
    let path = dir.join(format!("{id}.md"));
    let mut file = fs::File::create_new(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    write!(file, "# {title}\n\n{body}")?;
    Ok(())
}

impl Milestone {
    pub fn path(&self, root: &Path) -> PathBuf {
        root.join("milestones").join(format!("{}.md", self.id))
    }

    pub fn load(root: &Path, selected: Option<&str>) -> Result<Self> {
        let dir = root.join("milestones");
        if !directory(&dir, false)? {
            return Err("no milestones directory. Run 'agent-spec init' first".into());
        }
        let path = match selected {
            Some(id) if valid_id(id) => dir.join(format!("{id}.md")),
            Some(path) => root.join(path),
            None => {
                let mut paths = Vec::new();
                for entry in fs::read_dir(&dir)? {
                    let path = entry?.path();
                    if path.extension().is_some_and(|e| e == "md") {
                        paths.push(path);
                    }
                }
                if paths.len() != 1 {
                    return Err(format!(
                        "found {} milestones. Specify a milestone id",
                        paths.len()
                    )
                    .into());
                }
                paths.remove(0)
            }
        };
        let id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if !valid_id(id)
            || path.extension().is_none_or(|e| e != "md")
            || path.parent() != Some(&dir)
        {
            return Err("expected a milestone id or milestones/<id>.md".into());
        }
        let meta = path
            .symlink_metadata()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if !meta.is_file() {
            return Err(format!("expected a regular milestone file: {}", path.display()).into());
        }
        let raw = fs::read_to_string(&path)?;
        Self::parse(id, &raw).map_err(|e| format!("{}: {e}", path.display()).into())
    }

    fn parse(id: &str, raw: &str) -> Result<Self> {
        let mut lines = raw
            .lines()
            .enumerate()
            .map(|(i, l)| (i + 1, l.trim()))
            .filter(|(_, l)| !l.is_empty());
        let title = lines
            .next()
            .and_then(|(_, l)| l.strip_prefix("# "))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or("expected # Title")?;
        let mut language = Language::En;
        let mut goal = Vec::new();
        let mut items = Vec::new();
        let mut keys = BTreeSet::new();
        let mut references = Vec::new();
        let mut section = 0;
        for (n, line) in lines {
            if line.starts_with('#') {
                section = match (section, line) {
                    (0, "## Goal") => 1,
                    (0, "## 目标") => {
                        language = Language::Zh;
                        1
                    }
                    (1, "## Acceptance" | "## 验收" | "## 验收标准") => 2,
                    (2, "## References" | "## 相关文档") => 3,
                    _ => {
                        return Err(format!(
                            "line {n}: expected Goal, Acceptance, References in order"
                        )
                        .into());
                    }
                };
                continue;
            }
            if section == 1 {
                goal.push(line);
                continue;
            }
            let bullet = line
                .strip_prefix("- ")
                .or_else(|| line.strip_prefix("* "))
                .map(str::trim)
                .ok_or_else(|| format!("line {n}: expected a list item"))?;
            match section {
                2 => {
                    let item = Item::parse(bullet).map_err(|e| format!("line {n}: {e}"))?;
                    if let Some(key) = &item.key
                        && !keys.insert(key.clone())
                    {
                        return Err(format!("line {n}: duplicate acceptance key {key}").into());
                    }
                    items.push(item);
                }
                3 => references.push(bullet.to_string()),
                _ => return Err(format!("line {n}: expected ## Goal").into()),
            }
        }
        if section != 3 || goal.is_empty() || items.is_empty() {
            return Err(
                "include a goal, at least one acceptance item and a References heading".into(),
            );
        }
        Ok(Self {
            id: id.to_owned(),
            title: title.to_owned(),
            language,
            goal: goal.join("\n"),
            items,
            references,
            digest: blake3::hash(raw.as_bytes()),
        })
    }
}

impl Item {
    fn parse(bullet: &str) -> Result<Self> {
        let mut text = bullet;
        let mut key = None;
        let reviewed = bullet.starts_with("[x]") || bullet.starts_with("[X]");
        if reviewed || bullet.starts_with("[ ]") {
            if !bullet[3..].starts_with(char::is_whitespace) {
                return Err("follow a checkbox with a space and an outcome".into());
            }
            text = bullet[3..].trim();
            if text.starts_with('`') {
                return Err("choose a manual checkbox or a test key, never both".into());
            }
        } else if let Some(named) = bullet.strip_prefix('`') {
            let (id, rest) = named.split_once('`').ok_or("missing closing backtick")?;
            if !valid_id(id) || !rest.starts_with(char::is_whitespace) {
                return Err("expected a short test key followed by a space and the outcome".into());
            }
            key = Some(id.to_owned());
            text = rest.trim();
        }
        if text.is_empty() {
            return Err("acceptance item is empty".into());
        }
        Ok(Self {
            key,
            text: text.to_owned(),
            reviewed,
        })
    }
}
