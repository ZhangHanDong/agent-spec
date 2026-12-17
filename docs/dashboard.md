# 用看板跟进多个项目

打开看板可以先看每个里程碑还剩多少项，点「需关注」找到受阻的任务，再从「验收证据」查看实际失败的断言。
已有 Markdown 任务清单的项目可以直接接入，不需要建立里程碑或配置 Rust 项目。

## 先试一份清单

在官网点「看板」打开示例。想在断网时使用，可以在「如何跟进多个项目？」下点「下载离线看板」。
下载的 HTML 文件可直接在浏览器打开。左下角可以切换中英文。
点「打开清单」，选择一份或多份 UTF-8 的 `.md`、`.json` 文件。
浏览器只在当前页面读取选择的内容，刷新页面会回到原来的示例或快照。

把下面几行保存为 `tasks.md`，观察四个阶段的区别。

```markdown
# 连接池上线

- [ ] 记录高峰期的连接数
- [-] 调整重试间隔
- [!] 等待压测环境
- [?] 请运维核对超时提示
- [x] 写好容量限制说明
- [x] [ACCEPTED] 产品负责人已确认满员提示
```

这份清单的完成率是 2/6，未完成 4 项。勾选的两项中，只有最后一项明确记录了验收。
用 `/` 聚焦搜索，输入「重试」定位原文。点击任务可以复制文件名和行号。

## 让页面跟着项目更新

看板从 RC2 开始提供。安装时请指定版本，再到有里程碑或任务清单的项目根目录启动看板。

```bash
cargo install --locked --version 2.0.0-rc.2 agent-spec
agent-spec status --dashboard --lang zh
```

如果要同时查看本仓库和连接池示例，请在 RC2 源码根目录构建一次。以下示例使用本地二进制。

```bash
cargo build --locked
target/debug/agent-spec status --dashboard --lang zh \
  --entry src/milestone/main.rs --project examples/pool
```

打开终端打印的本机地址。左栏可以分别查看 agent-spec 和 pool。选择「架构」后，
在下拉框中选 `runner`，可以沿导入关系定位 `bindings` 和 `spec`。
用 `Ctrl+C` 退出。想保留固定书签，可指定 `--port 8765`，下次启动仍使用同一端口。

看板监听项目文件和 `.agent-spec/milestones/` 下的验收记录。
收到通知后重新读取，页面可见时每 10 秒再核对一次。也可以点刷新按钮。
连接中断会显示上次读取时间和断开提示。只有在另一个终端主动运行 `verify` 才会更新测试证据。
如果改过 Rust 源码，先看证据是否过期，再决定是否复验。

| 用途 | 参数 |
| --- | --- |
| 指定主项目 | `--code DIR`，默认为当前目录 |
| 加入其他项目 | 重复 `--project DIR`，每个目录独立发现清单 |
| 补充任务文件 | 重复 `--tasks FILE`，相对于主项目根目录 |
| 指定主项目的 Rust 入口 | `--entry FILE`，相对于主项目根目录 |
| 保存单文件网页 | `--output FILE`，写到当前目录的指定路径，拒绝覆盖，`-` 表示标准输出 |
| 给工具读取 | `--format json`，一次性输出 `schema`、`updated_at` 和 `projects` |

`--output`、`--format json` 和 `--port` 三选一。省略时在 `127.0.0.1` 的可用端口启动服务。
看板不接受单个里程碑 ID。只想在终端查一项时用 `status <id>`。

## 读取哪些文件

| 来源 | 默认发现路径 |
| --- | --- |
| agent-spec 里程碑 | `milestones/*.md` |
| 常规任务清单 | `tasks.md`、`TASKS.md`、`tasks/*.md` |
| Spec Kit 布局 | `specs/*/tasks.md` |
| OpenSpec 布局 | `openspec/changes/*/tasks.md`，跳过 `archive` |
| Kiro 布局 | `.kiro/specs/*/tasks.md` |

只读取这些位置和显式指定的文件。`--tasks` 不接受绝对路径、`..` 或指向其他文件的符号链接。
同一路径只读一次。清单按行识别复选框，支持嵌套列表，也支持 `*`、`+` 和有序列表。
围栏代码块及以 HTML 注释开头的注释块会跳过。父任务和子任务各算一项。
跨文件表达同一目标的两条记录也分别统计，请避免重复导出同一份计划。

## 如何理解进度和验收

| 看板阶段 | Markdown 任务 | 外部 JSON 状态 | 里程碑结果 |
| --- | --- | --- | --- |
| 待开发 | `[ ]` | `todo` | 无 |
| 开发中 | `[-]`、`[~]`、`[!]` 或 `[ ] [BLOCKED]` | `in_progress`、`blocked` | `fail` 需要修复 |
| 待验收 | `[?]` 或普通 `[x]` | `review`、`done` | `pending`、`skip`、`uncertain`、`stale` |
| 已通过 | `[x] [ACCEPTED]` | `accepted`，标为外部确认 | `pass` 或 `reviewed` |

总进度以任务和验收项的数量为分母。清单完成、外部确认、测试通过和人工确认各计一次。
里程碑里的人工复选框沿用[原有验收规则](../book/src/ch06-evidence.md)。
只有当前的测试证据可以显示「测试通过」。单独导入清单不会读取本机证据。

「需关注」包括受阻、测试失败、未执行、无法判定和证据过期。
来源读取失败时，页面提示错误并隐藏整体百分比。测试记录损坏时保留原验收项。
`--format json` 的读取错误保存在每个项目的 `issues` 中，架构解析错误单独放在 `architecture_error`。
查看进度的退出码不代表验收结论。

## 接入其他语言或 SDD 工具

让已有工具导出一个 JSON 文件即可。以下示例有一个待验收的任务和两个模块。
`test`、`source` 和 `detail` 用来回看外部记录。页面只展示这些文字。

```json
{
  "title": "登录流程",
  "tasks": [
    {
      "id": "T01",
      "text": "拒绝过期令牌",
      "status": "review",
      "test": "reject_expired_token",
      "source": "tests/login.py:42",
      "detail": "等待评审刷新令牌的边界条件。"
    }
  ],
  "modules": [
    {"name": "Web", "depends_on": ["API"]},
    {"name": "API"}
  ]
}
```

必填字段为非空 `title`、`tasks` 数组和每个任务的 `text`、`status`。
如提供 `id`，同一份清单内应唯一。`modules` 可省略，依赖只能指向该清单里声明的模块。
单独导入模块时提供空的 `tasks` 数组。可参考[完整清单示例](../examples/pool/dashboard.json)。
示例中的发布任务和依赖为演示数据。

```bash
target/debug/agent-spec status --dashboard --code examples/pool \
  --tasks dashboard.json --output target/pool-progress.html
```

Rust 默认从 `src/lib.rs` 和 `src/main.rs` 读取直接声明的模块。
虚线表示声明，实线表示同级模块中显式的 `use crate::…` 或 `use super::…` 导入。
每个入口最多展示 128 个直接模块。宏展开、条件编译的实际选择、间接调用和自定义 `#[path]` 文件内的导入不在这张图的范围内。
需要进一步追踪调用方时，可以按需使用 [Rust Atlas](../crates/rust-atlas/README.md)。

## 分享前检查范围

实时页面的「导出快照」保留左栏所选项目或清单及项目架构。搜索和状态筛选只影响显示。
HTML 内嵌任务正文、引用、测试位置和已有的失败摘要，可能包含业务信息。
分享前请核对内容。本机服务只绑定回环地址，无身份认证，适合在个人开发机上使用。
