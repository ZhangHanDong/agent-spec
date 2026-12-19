# 附录 A 命令与状态速查

默认 CLI 有五条命令。以下假设当前目录是要验收的项目，文件为 `milestones/capacity.md`。
换项目时加 `--code PATH`。只有一份里程碑时，可以在查看或验证命令中省略标识。

| 想做什么 | 命令 | 会运行测试吗 |
| --- | --- | --- |
| 创建中文模板 | `agent-spec init capacity --lang zh` | 否。文件已存在时保留原文。 |
| 收集当前证据 | `agent-spec verify capacity` | 有绑定时运行。 |
| 看项目总览 | `agent-spec status --lang zh` | 否。空目录显示起步指引。 |
| 看单个里程碑 | `agent-spec status capacity` | 否。 |
| 读取完整工作区 JSON | `agent-spec status --dashboard --format json` | 否。读取一次即退出。 |
| 打开[进度看板](ch06-evidence.md#同时跟进多个里程碑) | `agent-spec status --dashboard` | 否。加 `--output progress.html` 可导出快照。 |
| 画任务图 | `agent-spec graph capacity` | 否。 |
| 画模块图 | `agent-spec graph --kind architecture` | 否。 |
| 读评审报告 | `agent-spec report capacity` | 否。 |

除了 `init`，以上命令都可以加 `--format json`。看板默认提供本机网页，其他命令默认输出文本、Mermaid 或 Markdown。
`graph --entry` 只适用于架构图，文件路径相对于 `--code`。已有 AEL 规则时，参见[第 9 章](ch09-ael.md)。

语言选项 `--lang zh` 和 `--lang en` 控制模板、摘要与图中的状态文案。默认跟随 `## 目标` 或 `## Goal`。
JSON 结果保留原始字段与状态值。单独写文档请看[第 12 章](ch12-docs.md)。

## 单项结果

| `verdict` | 如何理解 | 接下来做什么 |
| --- | --- | --- |
| `pending` | 还没验证或等待人工确认 | 先辨别该项属于哪一种。 |
| `reviewed` | 文件中已人工勾选 | 复核确认范围。 |
| `pass` | 绑定的测试通过 | 读断言，确认它确实覆盖承诺。 |
| `fail` | 对应测试运行并失败 | 复现失败后修复实现。 |
| `skip` | 无绑定、忽略或测试没有执行 | 检查绑定和条件编译。 |
| `uncertain` | 绑定冲突、构建出错或结果不完整 | 先排除不确定的原因。 |
| `stale` | 旧记录与输入不一致 | 重新验证当前版本。 |

## 整体状态与退出码

读取有效记录后，依次判断输入是否过期、全部项是否满足、是否有失败、是否有跳过或不确定。
对应的整体状态依次是 `stale`、`verified`、`failed`、`incomplete`，其余为 `pending`。
比如一项失败、另一项跳过，整体显示 `failed`，仍要处理跳过的那项。

Markdown 路径下，`verify` 返回 0 表示验收完成，1 表示未完成或未通过，2 表示参数、输入或运行错误。
`status` 返回 0 只代表成功读取。AEL 的结论查看 `assurance`，保留它自己的诊断。

**版本说明** agent-spec 2.0.0。参数来自 `src/milestone/main.rs` 的 `Action`，状态来自 `runner.rs` 的 `Verdict` 和 `evidence.rs` 的 `read`。
