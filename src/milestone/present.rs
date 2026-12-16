//! Human summaries. The receipt, JSON view and acceptance decision are unchanged.
use super::{
    Language,
    evidence::View,
    runner::{Outcome, Verdict},
};

impl Language {
    pub fn text<'a>(self, en: &'a str, zh: &'a str) -> &'a str {
        if self == Self::Zh { zh } else { en }
    }

    pub fn label(self, state: &'static str) -> &'static str {
        if self == Self::En {
            return state;
        }
        match state {
            "verified" => "验收通过",
            "failed" => "验收未通过",
            "pending" => "等待验收",
            "incomplete" => "验收未完成",
            "stale" => "证据已过期",
            "pass" => "测试通过",
            "fail" => "测试失败",
            "reviewed" => "人工已确认",
            "skip" => "未执行",
            "uncertain" => "无法判定",
            _ => state,
        }
    }
}

fn description(item: &Outcome, lang: Language) -> &'static str {
    match item.verdict {
        Verdict::Pending if item.key.is_none() => lang.text("Needs human review", "待人工确认"),
        Verdict::Pending => lang.text("Not yet tested", "尚未验证"),
        Verdict::Skip if item.test.is_none() => lang.text("No test bound", "缺少对应测试"),
        Verdict::Skip if item.detail == "test ignored" => lang.text("Test ignored", "测试被忽略"),
        Verdict::Uncertain if item.detail.starts_with("multiple ") => {
            lang.text("Ambiguous test", "测试绑定不唯一")
        }
        Verdict::Pass => lang.text("Test passed", "测试通过"),
        Verdict::Fail => lang.text("Test failed", "测试失败"),
        Verdict::Reviewed => lang.text("Confirmed by a person", "人工已确认"),
        Verdict::Skip => lang.text("Test did not run", "测试未执行"),
        Verdict::Uncertain => lang.text("Could not verify", "无法判定"),
        Verdict::Stale => lang.text("Evidence is stale", "证据已过期"),
    }
}

fn open(item: &Outcome) -> bool {
    !matches!(item.verdict, Verdict::Pass | Verdict::Reviewed)
}

fn evidence(view: &View<'_>, lang: Language) {
    if !view.items.iter().any(|i| i.key.is_some()) {
        return;
    }
    println!(
        "\n<details>\n<summary>{}</summary>\n",
        lang.text("Test evidence", "查看测试依据")
    );
    for item in &view.items {
        let Some(key) = &item.key else { continue };
        print!("- `{}/{key}` · {}", view.id, description(item, lang));
        if let (Some(test), Some(file)) = (&item.test, &item.source) {
            print!(" · `{file}` → `{test}`");
        }
        if item.verdict == Verdict::Uncertain {
            let detail = item
                .detail
                .replace(['\n', '\r'], " ")
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            print!(" · {detail}");
        }
        println!();
    }
    println!("\n</details>");
}

pub fn print(view: &View<'_>, lang: Language, markdown: bool) {
    let total = view.items.len();
    let remaining = total - view.passed - view.reviewed;
    if markdown {
        println!("# {}\n\n{}\n", view.title, view.goal);
    } else {
        println!("{}  {}", view.id, view.title);
    }
    let state = lang.label(view.state);
    let confirmed = view.passed + view.reviewed;
    let (passed, reviewed) = (view.passed, view.reviewed);
    let manual = view.items.iter().any(|i| i.key.is_none());
    match lang {
        Language::Zh => {
            print!("{state} · 已确认 {confirmed}/{total} 项");
            if manual {
                print!("（测试通过 {passed} 项，人工确认 {reviewed} 项）");
            }
            if remaining > 0 {
                print!("，剩余 {remaining} 项");
            }
        }
        Language::En => {
            print!("Milestone {state} · {confirmed}/{total} confirmed");
            if manual {
                print!(" ({passed} by tests, {reviewed} by people)");
            }
            if remaining > 0 {
                print!(" · {remaining} open");
            }
        }
    }
    println!();
    for unresolved in [true, false] {
        let mut items = view
            .items
            .iter()
            .filter(|i| open(i) == unresolved)
            .peekable();
        if items.peek().is_none() {
            continue;
        }
        if markdown {
            let title = if unresolved {
                lang.text("Still open", "还需处理")
            } else {
                lang.text("Confirmed outcomes", "已经确认")
            };
            println!("\n## {title}\n");
        }
        for item in items {
            let label = description(item, lang);
            if markdown {
                println!("- **{label}** · {}", item.text);
            } else {
                println!("  {label} · {}", item.text);
            }
        }
    }
    if remaining > 0 {
        let mut actions = Vec::new();
        for i in view.items.iter().filter(|i| open(i)) {
            let action = match i.verdict {
                Verdict::Pending if i.key.is_none() => lang.text(
                    "Ask a person to review the open items.",
                    "请由人核对待确认项。",
                ),
                Verdict::Skip if i.test.is_none() => {
                    lang.text("Bind the missing tests.", "为未绑定的验收项补上测试。")
                }
                Verdict::Skip => lang.text(
                    "Check why the selected test did not run.",
                    "检查测试未执行的原因。",
                ),
                Verdict::Fail => lang.text(
                    "Inspect the failing test before judging the behavior.",
                    "查看失败测试，确认哪项行为不符合预期。",
                ),
                Verdict::Uncertain => lang.text(
                    "Inspect the test bindings and build diagnostics.",
                    "检查测试绑定和构建信息。",
                ),
                Verdict::Stale => lang.text(
                    "Inputs changed. Verify the current version.",
                    "输入有变化，请重新验收当前版本。",
                ),
                _ => continue,
            };
            if !actions.contains(&action) {
                actions.push(action);
            }
        }
        if markdown {
            println!("\n## {}\n", lang.text("Next steps", "下一步"));
        } else {
            println!();
        }
        for a in actions {
            println!("- {a}");
        }
        if view.items.iter().any(|i| open(i) && i.key.is_some()) {
            println!(
                "- {} `agent-spec verify {}`",
                lang.text("From the project root, run", "在项目根目录运行"),
                view.id
            );
        }
    }
    if markdown {
        if !view.references.is_empty() {
            println!("\n## {}\n", lang.text("References", "相关文档"));
            for reference in view.references {
                println!("- {reference}");
            }
        }
        evidence(view, lang);
    }
}
