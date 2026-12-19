//! Plain `status` reads the same bounded sources as the board, without starting a server.
use super::{Group, Language, Options, PathBuf, Result, Status, Verdict, Workspace};
use crate::{evidence::View, present};

pub(crate) fn overview(root: PathBuf, options: Options, language: Option<Language>) -> Result<()> {
    let workspace = Workspace::new(root, &options, language)?;
    let mut snapshot = workspace.snapshot(false);
    let lang = snapshot.language;
    let mut project = snapshot.projects.remove(0);
    let problems: Vec<_> = project
        .issues
        .iter()
        .chain(&project.ael_issues)
        .map(|issue| format!("  {} · {}", issue.path.display(), issue.message))
        .collect();
    if !problems.is_empty() {
        return Err(format!(
            "{}\n{}",
            lang.text(
                "Some sources could not be read. Check the files below.",
                "部分来源无法读取，请检查以下文件。"
            ),
            problems.join("\n")
        )
        .into());
    }

    let reports = project.ael_reports.len();
    let mut milestones = Vec::new();
    let (mut lists, mut total, mut complete, mut blocked) = (0, 0, 0, 0);
    for group in &mut project.groups {
        match group {
            Group::Milestone {
                id,
                title,
                goal,
                references,
                state,
                items,
                ..
            } => {
                milestones.push(View {
                    id,
                    title,
                    goal,
                    references,
                    state,
                    passed: items.iter().filter(|i| i.verdict == Verdict::Pass).count(),
                    reviewed: items
                        .iter()
                        .filter(|i| i.verdict == Verdict::Reviewed)
                        .count(),
                    items: std::mem::take(items),
                });
            }
            Group::Markdown { items, .. } | Group::Json { items, .. } => {
                lists += 1;
                total += items.len();
                complete += items
                    .iter()
                    .filter(|i| matches!(i.status, Status::Done | Status::Accepted))
                    .count();
                blocked += items.iter().filter(|i| i.status == Status::Blocked).count();
            }
        }
    }

    let board = lang.text(
        "agent-spec status --dashboard",
        "agent-spec status --dashboard --lang zh",
    );
    if milestones.is_empty() && lists == 0 && reports == 0 {
        println!("{}", lang.text(
            "No milestones, task lists or AEL reports found.\nCreate a milestone with agent-spec init demo\nOr add a checklist to tasks.md and run agent-spec status.",
            "尚未发现里程碑、任务清单或 AEL 报告。\n创建第一份里程碑请运行 agent-spec init demo --lang zh\n也可以在 tasks.md 写一条清单，再运行 agent-spec status --lang zh。"
        ));
        return Ok(());
    }
    if let [view] = milestones.as_slice() {
        present::print(view, lang, false);
        if lists == 0 && reports == 0 {
            return Ok(());
        }
    } else if !milestones.is_empty() {
        milestones.sort_by_key(View::verified);
        println!("{}", lang.text("Milestones", "里程碑"));
        for view in &milestones {
            println!(
                "  {} · {} · {}/{} · {}",
                view.id,
                lang.label(view.state),
                view.passed + view.reviewed,
                view.items.len(),
                view.title
            );
        }
        println!(
            "{} agent-spec report {}",
            lang.text("Inspect with", "查看详情请运行"),
            milestones[0].id
        );
    }
    if lists > 0 {
        match lang {
            Language::Zh => println!("清单已完成 {complete}/{total} 项 · 受阻 {blocked} 项"),
            Language::En => println!("{complete}/{total} tasks complete · {blocked} blocked"),
        }
    }
    if reports > 0 {
        println!(
            "{} {reports}",
            lang.text("AEL reports:", "AEL 保障报告数量")
        );
    }
    println!(
        "{} {board}",
        lang.text("Open the dashboard with", "打开看板请运行")
    );
    Ok(())
}
