# 写一份三段式里程碑

> **定位** 准备交付一个新结果时阅读。可以直接从这里开始，也可以沿用第 1 章的副本。
> [互动练习 · 点选三段规格，添加人工复核项](../../docs/learn.html?lang=zh#spec)

里程碑的名字由文件名决定。`milestones/capacity.md` 的标识是 `capacity`，即使把标题翻译成中文，
测试里的 `capacity/ninth` 也不必改。把「实现计数器」「重构连接表」留在执行计划，验收时只问用户最终能观察到什么。

## 先看完整文件

下面是 `examples/pool/milestones/capacity.md` 的全部内容。

```markdown
# Pool capacity

## Goal
Limit the pool to eight connections.

## Acceptance
- `eighth` Admit the eighth connection.
- `ninth` Reject the ninth connection.

## References
- [Pool implementation](../src/lib.rs)
```

目标限定要解决的事。验收项把目标拆成能独立失败的结果。相关文档告诉后来者到哪里查实现、接口说明或设计记录。
这里引用的函数只决定一次接入，若还要求多个请求并发时永不超额，就需要再写一条可观察的承诺，并提供能检查交错顺序的证据。

```mermaid
flowchart TD
    T["容量上限为 8"] --> A["最后一个空位能用"]
    T --> B["满员后拒绝新请求"]
    A --> C["eighth"]
    B --> D["ninth"]
    T -.查阅实现.-> R["src/lib.rs"]
```

## 在自己的项目里起草

切换到自己的项目根目录后执行下面的命令。若尚未安装，用第 1 章设置的 `"$cli"` 替换 `agent-spec`。
示例项目已经有这份文件，再执行 `init` 会报错并保留原文。

```bash
agent-spec init capacity --name "连接池容量" --lang zh
```

打开新文件，第一行保留一个一级标题。随后依次使用 `目标`、`验收`、`相关文档` 三个二级标题。
无需 YAML 头。目标不能为空，验收至少有一条，暂时没有链接也要保留最后一个标题。
验收和相关文档都用单行列表，详细讨论可以放进链接指向的文档。

## 哪些事交给人判断

测试能回答请求是否被拒绝。提示文案是否能让客户理解下一步怎么做，可以先留给人。

```markdown
- `ninth` 已有 8 个连接时拒绝新请求。
- [ ] 请值班同事确认提示文案能指导用户重试。
```

第一行的反引号内是自动检查的键，同一份文件里不可重复。第二行保持待确认，普通列表项也按待确认处理。
人确认后把 `[ ]` 改为 `[x]`，这项会计入 `reviewed`。每项只选一种标记。复选框后直接写测试键会报错。
修改文件后记得重新验证自动项，原因见[第 6 章「同一份结果还能用吗」](ch06-evidence.md)。

**版本说明** agent-spec 2.0.0-rc.2。`src/milestone/spec.rs` 中的 `init`、`Milestone::parse` 和 `Item::parse` 分别负责创建文件、检查段落和解析验收项。
