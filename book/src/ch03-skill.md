# 让 Agent 按需选工具

> **定位** 已有代码项目、准备和 Agent 协作时阅读。无需事先了解各个可选模块。
> [互动练习 · 换一种任务，看 Agent 选择哪个工具](../../docs/learn.html?lang=zh#skill)

同一个连接池，问「现在通过了几项」和「请验证这个修复」会触发不同的操作。
前一句只需要读当前记录。后一句需要执行测试，可能触发项目的构建脚本。
安装一个入口 Skill 后，可以让 Agent 先看任务，再决定要读哪一份指引。

## 安装一个入口

已经安装 2.0 CLI 时，在 agent-spec 仓库根目录用 `bash install-skills.sh --codex --skills-only`
只复制入口技能。Claude Code 用户省略 `--codex`。需要形式化验证指引时可加 `--formal`。
这个模式不编译 CLI，也不会替换现有命令。

如果还没安装 CLI，在同一目录选下面一条命令。两条都会安装 2.0 CLI，可能替换当前的 `agent-spec`。
只想写文档时可以直接使用[独立安装](ch12-docs.md)。

```bash
# Codex
bash install-skills.sh --codex

# Claude Code
bash install-skills.sh
```

默认复制一个 `agent-spec` 技能。Codex 读 `$CODEX_HOME/skills`，未设置时使用 `~/.codex/skills`。
Claude Code 使用 `~/.claude/skills`。可用 `AGENT_SPEC_SKILLS_DIR` 指定其他目标。
重新打开会话后，先用 `agent-spec --version` 确认命令行解析到了 2.0.0。

## 怎样向 Agent 提问

| 给 Agent 的任务 | 期待看到的动作 |
| --- | --- |
| 「用 $agent-spec 看 examples/pool 的进度。只读，不要跑测试。」 | 看 `status` 或 `report`。没有记录就说明尚未验证。 |
| 「用 $agent-spec 打开当前仓库和 examples/pool 的实时看板。」 | 用 `--example examples/pool` 把示例单列在同一看板。要把另一个真实项目计入进度时用 `--project DIR`。 |
| 「有人能建立第 9 个连接。复现并修好，别改变上限。」 | 先找 `ninth`，复现失败，修复后再验证。沿用原里程碑。 |
| 「新增一个可配置的上限，列出要验收的结果。」 | 先确认默认值、合法范围和超限行为。目标明确后再写新规格。 |

在本章的互动练习中选「跟进多个项目」，点击「打开看板示例」。
[第 6 章](ch06-evidence.md#同时跟进多个里程碑)说明如何区分清单完成与验收通过，以及如何用 CLI 跟进本地项目。

```mermaid
flowchart TD
    Q["读任务与项目约定"] --> R{"需要新证据吗？"}
    R -->|不需要| S["查看状态、报告或跨项目看板"]
    R -->|需要| T["找已有承诺和最小反例"]
    T --> B["里程碑测试"]
    T --> A["已有 AEL 规则"]
    Q -->|撰写文档| C["agent-docs"]
```

## 何时再装工具

看不清调用关系时，安装参数加 `--atlas`。需要编写模型或证明时，加 `--formal` 获取专项指引，
TLC、Lean 和 AEL 程序仍由项目准备。同时使用文档工程可加 `--docs`，仅安装文档工具可用 `--docs-only`。参数可以组合，不会给每个任务自动增加检查。

Skill 是 Agent 读取的操作指引。具体执行仍由 Agent 按任务和授权选择，CLI 不会因为目录里多了一个技能就启动它。
想知道选择是否合适，可以让 Agent 在交付时说明测试覆盖的承诺、没检查的部分及仍须人判断的事项。

**版本说明** agent-spec 2.0.0。入口在 `skills/agent-spec/SKILL.md`，按需读取的文件在同目录的 `references/`。安装范围由 `install-skills.sh` 决定。
