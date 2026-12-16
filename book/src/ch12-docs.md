# 独立使用文档工程

> **定位** 写教程、命令参考或评审手册时阅读。本章只需要 Python 3.9 以上版本和一个可以写入的目录。
> [互动练习 · 给同一个连接池选择不同读者](../../docs/index.html?lang=zh#documentation)

用户看到「第九个连接被拒绝」，接下来想知道什么时候重试。维护者看到同一句话，
可能想知道该改哪个判断条件。为这两位读者写的页面应该不同。

把 `skills/agent-docs/` 整个目录复制到别处，写作指引、检查清单和命令仍能一起使用。
项目里可以只有 Markdown 文件。

## 先选一个读者

| 读者的问题 | 可用的文档类型 |
| --- | --- |
| 第一次使用，怎样跑通一个例子？ | `tutorial` 教程 |
| 连接池满了，怎样重试？ | `how-to` 操作指南 |
| 哪个返回值代表已经满员？ | `reference` 参考手册 |
| 为什么限制连接数？ | `explanation` 原理说明 |
| 改上限时要检查哪些调用路径？ | `internals` 内部实现 |
| 为什么选择拒绝新请求？ | `adr` 架构决策记录 |
| 后续提交怎样测试边界？ | `code-standard` 编码规范 |
| 哪里能找到上述页面？ | `landing` 导览页 |

```mermaid
flowchart LR
    Q["读者遇到什么问题"] --> K["选文档类型"]
    K --> W["写操作和可观察结果"]
    W --> L["检查草稿和本地链接"]
    L --> R["实际跟做，预览排版"]
    R -->|发现遗漏| W
    R -->|能独立完成任务| P["加入导航"]
```

## 在空目录练习

下面在仓库根目录保存命令路径，然后切到临时目录。整个练习无需 Cargo、里程碑或 AEL。

```bash
docs="$PWD/skills/agent-docs/scripts/agent-docs"
work="$(mktemp -d)"
cd "$work"
"$docs" new how-to docs/retry.md --title "满员后怎样重试" --lang zh
"$docs" check docs
```

第一次检查返回 1。新建的页面有目标、前置条件、操作步骤、验证结果和常见问题，
每一节都留有 `待定`。重复运行 `new` 会拒绝覆盖已有页面。打开 `docs/retry.md`，把草稿改成可操作的内容。

可以用一个纯文字练习检验这份指南。假设有 8 张名额卡片，全部已用，读者手里有第 9 个请求。
先让读者归还一张卡，再重试一次。检查点是「请求成功，已用卡片数重新变为 8」。
如果没有归还卡片就重试，请求仍被拒绝。写明这是模拟练习，真实的并发行为还需要测试。

```bash
"$docs" check docs/retry.md --json
```

草稿标记消失、本地文件链接有效时，输出中能看到 `"findings": []`。
再故意加入一个指向不存在文件的链接，确认报告能指出行号，修正后重复检查。
`--external available` 会额外使用已安装的 Harper、markdownlint-cli2 和 lychee。
后者可能访问网络，只在可信项目中启用。

## 交给另一个人试读

从目录或 README 进入这份指南，按步骤实际操作一次。在窄屏下看命令和表格是否可读。
如果读者仍然不知道何时重试，先修正文案。自动检查只能发现一部分问题。

需要长期使用时，在仓库根目录运行 `bash install-skills.sh --codex --docs-only`。
默认命令位于 `~/.local/bin/agent-docs`。使用 Claude Code 时去掉 `--codex`。
也可以把文档工作单独交给 Agent，例如「用 $agent-docs 检查这份重试指南。
指出读者无法独立完成的步骤，核对示例和链接」。

**版本说明** 本章随 agent-spec 2.0.0-rc.1 提供。独立命令位于 `skills/agent-docs/scripts/agent-docs`，
隔离安装和草稿检查见 `tests/agent_docs.py`。
