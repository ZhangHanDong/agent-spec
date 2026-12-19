//! Keep the five commands and their argument constraints in the derive definitions.
use super::Cli;
use clap::{Arg, CommandFactory, FromArgMatches, error::ErrorKind};

fn chinese_help(arg: Arg) -> Arg {
    let text = match arg.get_id().as_str() {
        "code" => "项目根目录。只有运行 Rust 测试才需要 Cargo.toml",
        "lang" => "模板和提示的语言。默认跟随里程碑标题语言",
        "id" => "用作里程碑文件名的简短标识",
        "name" => "里程碑标题，默认使用标识",
        "milestone" => "里程碑标识或 milestones/<id>.md",
        "format" => "输出格式",
        "dashboard" => "打开本地看板。加 --format json 读取一次工作区后退出",
        "project" => "加入另一个项目目录，可重复指定",
        "example" => "单独查看示例目录，不计入项目进度，可重复指定",
        "tasks" => "读取项目内的 Markdown 或 JSON 任务清单，可重复指定",
        "ael_report" => "读取项目内的 AEL 最终报告或交付文件，可重复指定",
        "roadmap" => "按项目内的 JSON 路线图查看各阶段交付情况",
        "entry" => "项目内的 Rust 架构图入口文件",
        "publish" => "分享前省略运行日志和未指定的 AEL 报告。来源错误时停止生成",
        "output" => "导出独立 HTML 到新文件，- 表示标准输出",
        "port" => "本机端口，默认由系统选择",
        "ael" => "使用可信的本地 AEL 程序执行保障计划",
        "producer" => "运行明确选择的可信程序，为 AEL 提供额外证据",
        "kind" => "绘制任务图或架构图",
        _ => return arg,
    };
    arg.help(text)
}

pub(super) fn parse() -> Cli {
    // Clap renders help before it returns parsed arguments. Inspect only the global
    // language option and let Clap validate the original command line unchanged.
    let mut args = std::env::args_os().skip(1).take_while(|a| a != "--");
    let mut next_is_lang = false;
    let zh = args.any(|arg| {
        let selected = arg == "--lang=zh" || (next_is_lang && arg == "zh");
        next_is_lang = arg == "--lang";
        selected
    });
    let mut command = Cli::command();
    if zh {
        command = command
            .about("用一份 Markdown 里程碑查看目标、进展和验收证据。")
            .after_help("先看进展  agent-spec status --lang zh\n创建规格  agent-spec init demo --lang zh\n打开看板  agent-spec status --dashboard --lang zh")
            .mut_args(chinese_help)
            .mut_subcommands(|cmd| {
                let about = match cmd.get_name() {
                    "init" => "创建 milestones/<id>.md，保留已有文件",
                    "status" => "查看项目总览或单个里程碑，使用 --dashboard 打开看板",
                    "verify" => "运行绑定测试并保存证据。验收未完成时返回 1",
                    "report" => "阅读验收报告，不执行测试",
                    "graph" => "绘制验收任务或 Rust 模块依赖图",
                    _ => return cmd,
                };
                cmd.about(about).mut_args(chinese_help)
            });
    }
    let mut matches = command.try_get_matches().unwrap_or_else(|e| {
        if zh && e.use_stderr() && e.kind() != ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand {
            eprintln!("请检查命令和参数。运行 agent-spec --lang zh --help 查看用法。");
        }
        e.exit()
    });
    Cli::from_arg_matches_mut(&mut matches).unwrap_or_else(|e| e.exit())
}
