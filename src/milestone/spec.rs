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
        return Err(language
            .text(
                "use a short id (letters, digits, - or _) and a one-line title",
                "请用字母或数字开头的简短标识，可包含 - 和 _，标题只能写一行。",
            )
            .into());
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
    let mut file = fs::File::create_new(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            format!(
                "milestones/{id}.md {}",
                language.text(
                    "already exists. Edit it or choose a different id.",
                    "已存在。请编辑原文件或换一个标识。"
                )
            )
        } else {
            format!("{}: {e}", path.display())
        }
    })?;
    write!(file, "# {title}\n\n{body}")?;
    Ok(())
}

impl Milestone {
    pub fn path(&self, root: &Path) -> PathBuf {
        root.join("milestones").join(format!("{}.md", self.id))
    }

    pub fn load(root: &Path, selected: Option<&str>, requested: Option<Language>) -> Result<Self> {
        let lang = requested.unwrap_or(Language::En);
        let dir = root.join("milestones");
        if !directory(&dir, false)? {
            return Err(lang
                .text(
                    "No milestones directory. Run 'agent-spec init demo' first.",
                    "没有 milestones 目录。可运行 agent-spec init demo --lang zh 创建第一份规格。",
                )
                .into());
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
                if paths.is_empty() {
                    return Err(lang
                        .text(
                            "No milestones found. Run 'agent-spec init demo' first.",
                            "没有里程碑。可运行 agent-spec init demo --lang zh 创建第一份规格。",
                        )
                        .into());
                }
                if paths.len() > 1 {
                    let n = paths.len();
                    return Err(match lang {
                        Language::En => format!("Found {n} milestones. Specify one id. For all projects use agent-spec status --dashboard --format json."),
                        Language::Zh => format!("找到 {n} 个里程碑，请指定一个标识。查看完整工作区请运行 agent-spec status --dashboard --format json。"),
                    }.into());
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
            return Err(lang
                .text(
                    "expected a milestone id or milestones/<id>.md",
                    "请指定里程碑标识或 milestones/<id>.md。",
                )
                .into());
        }
        let meta = path.symlink_metadata().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                format!("{} milestones/{id}.md", lang.text("Cannot find", "找不到"))
            } else {
                format!("{}: {e}", path.display())
            }
        })?;
        if !meta.is_file() {
            return Err(format!(
                "{} {}",
                lang.text("expected a regular milestone file:", "里程碑必须是普通文件"),
                path.display()
            )
            .into());
        }
        let raw = fs::read_to_string(&path)?;
        let diagnostic = requested.unwrap_or_else(|| {
            if raw.lines().any(|line| line.trim() == "## 目标") {
                Language::Zh
            } else {
                Language::En
            }
        });
        Self::parse(id, &raw, diagnostic).map_err(|e| format!("{}: {e}", path.display()).into())
    }

    fn parse(id: &str, raw: &str, lang: Language) -> Result<Self> {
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
            .ok_or(lang.text("expected # Title", "第一行应为 # 标题"))?;
        let mut language = Language::En;
        let mut goal = Vec::new();
        let mut items = Vec::new();
        let mut keys = BTreeSet::new();
        let mut references = Vec::new();
        let mut section = 0;
        for (n, line) in lines {
            let at = |reason: &str| match lang {
                Language::En => format!("line {n}: {reason}"),
                Language::Zh => format!("第 {n} 行 · {reason}"),
            };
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
                        return Err(at(lang.text(
                            "expected Goal, Acceptance, References in order",
                            "请按顺序写 ## 目标、## 验收、## 相关文档",
                        ))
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
                .ok_or_else(|| at(lang.text("expected a list item", "请用 - 或 * 开始列表项")))?;
            match section {
                2 => {
                    let item = Item::parse(bullet, lang).map_err(at)?;
                    if let Some(key) = &item.key
                        && !keys.insert(key.clone())
                    {
                        return Err(at(&format!(
                            "{} {key}",
                            lang.text("duplicate acceptance key", "验收标识重复")
                        ))
                        .into());
                    }
                    items.push(item);
                }
                3 => references.push(bullet.to_string()),
                _ => return Err(at(lang.text("expected ## Goal", "请先写 ## 目标")).into()),
            }
        }
        if section != 3 || goal.is_empty() || items.is_empty() {
            return Err(lang
                .text(
                    "include a goal, at least one acceptance item and a References heading",
                    "请写明目标、至少一项验收条件和 ## 相关文档 标题。",
                )
                .into());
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
    fn parse(bullet: &str, lang: Language) -> std::result::Result<Self, &'static str> {
        let mut text = bullet;
        let mut key = None;
        let reviewed = bullet.starts_with("[x]") || bullet.starts_with("[X]");
        if reviewed || bullet.starts_with("[ ]") {
            if !bullet[3..].starts_with(char::is_whitespace) {
                return Err(lang.text(
                    "follow a checkbox with a space and an outcome",
                    "请在复选框后加空格并写下验收条件",
                ));
            }
            text = bullet[3..].trim();
            if text.starts_with('`') {
                return Err(lang.text(
                    "choose a manual checkbox or a test key, never both",
                    "人工复选框和测试标识只能选一种",
                ));
            }
        } else if let Some(named) = bullet.strip_prefix('`') {
            let (id, rest) = named
                .split_once('`')
                .ok_or(lang.text("missing closing backtick", "测试标识缺少右侧反引号"))?;
            if !valid_id(id) || !rest.starts_with(char::is_whitespace) {
                return Err(lang.text(
                    "expected a short test key followed by a space and the outcome",
                    "请写简短的测试标识，空格后再写验收条件",
                ));
            }
            key = Some(id.to_owned());
            text = rest.trim();
        }
        if text.is_empty() {
            return Err(lang.text("acceptance item is empty", "验收条件不能为空"));
        }
        Ok(Self {
            key,
            text: text.to_owned(),
            reviewed,
        })
    }
}
