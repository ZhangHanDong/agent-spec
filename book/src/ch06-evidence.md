# 查看进度看板、报告和过期证据

> **定位** 评审改动或排查验收结果时阅读。沿用[第 1 章](ch01-first-run.md)的 `$pool` 副本。
> [互动练习 · 查看一份已经过期的记录，亲手复验](../../docs/learn.html?lang=zh&case=stale#verify)

有人发来「两项通过」的报告。此后代码又改过一次。你想知道现在能否交付，第一步可以只读已有证据。

```bash
target/debug/agent-spec status capacity --code "$pool"
target/debug/agent-spec report capacity --code "$pool"
```

`status` 适合扫一眼。`report` 保留目标原文，先列出还需处理的事项，再列出已确认的行为。
若还有缺口，读完「下一步」就知道该补测试、重新验证，还是请人复核。
中文里程碑用 `## 目标`，默认显示中文标签。英文里程碑也可加 `--lang zh`。
切换语言只会改变工具提供的标签，读者仍然能看到原话。

例如，在第 1 章故意放行第 9 个连接之后，`report capacity --lang zh` 的正文会包含以下内容。

```markdown
# Pool capacity

Limit the pool to eight connections.

验收未通过 · 已确认 1/2 项，剩余 1 项

## 还需处理

- **测试失败** · Reject the ninth connection.

## 已经确认

- **测试通过** · Admit the eighth connection.

## 下一步

- 查看失败测试，确认哪项行为不符合预期。
- 在项目根目录运行 `agent-spec verify capacity`
```

展开「查看测试依据」，可以核对 `capacity/ninth` 绑定的实际测试
`src/lib.rs` 中的 `tests::refuses_ninth`。读报告不会重跑测试。
两条验收项可以由同一个测试提供证据，所以这里统计确认的验收项数。

给自动化程序使用时加 `--format json`，输出字段不随语言改变。
`passed` 统计自动通过的项，`reviewed` 统计人工勾选的项。跳过的测试标记为 `skip`，不计入通过数。只有证据没有过期且两者合计等于全部验收项时，里程碑才是 `verified`。

## 同时跟进多个里程碑

在[官网示例](../../docs/index.html?lang=zh#dashboard)中打开看板，选择「需关注」。
发布演练中的重试任务受阻，点开卡片可以找到外部工具记录的测试名、位置和原因。
从「架构」进入 `Pool`，选择 `Retry`，检查它依赖的模块。

也可以下载离线看板，打开 HTML 文件，点「打开文件」选择本机的 Markdown 或 JSON 文件。
这一步只读取选中的文件。要查看正在变化的项目和测试记录，请使用本机服务。

在带有「AEL 保障」的新版看板中，搜索「允许重试」，展开连接释放后的并发检查。
用顶栏的「中文 / EN」切换语言，再点「查看报告原文」核对 `release` 对应的规则。
这里的关键缺口由 AEL 报告给出，勾选任务不会补齐证据。

不带标识运行 `agent-spec status`，可以先看本项目的进度。多个里程碑按未通过项在前的顺序列出。
清单完成数和 AEL 报告数量单独展示。指定 `agent-spec status capacity` 仍只看该里程碑。
单里程碑 JSON 使用 `agent-spec status capacity --format json`，查看完整工作区使用 `agent-spec status --dashboard --format json`。

用 `status --dashboard` 可以在本机跟进多个项目。点击总览中的 AEL 报告数量可以查看保障详情。
`--example` 可以将演示数据与工作区进度分开。
先在当前仓库中运行 `cargo build --locked`，确认 `target/debug/agent-spec status --help` 列出 `--example`。

```bash
target/debug/agent-spec status --dashboard --lang zh --port 8765 \
  --entry src/milestone/main.rs --example examples/pool
```

打开终端给出的地址。点左栏「示例」下的 `pool`，找到受阻的重试任务，再点「返回工作区」。
确认示例中的任务和报告没有进入本仓库的进度或快照。要把另一个真实项目计入总览，使用 `--project DIR`。
如果要观察第 1 章的副本，把最后的 `examples/pool` 换成 `"$pool"`。
只有副本中的验收记录会随那次练习更新。用 `Ctrl+C` 停止本机服务，关闭前可以导出离线快照。

普通任务清单的 `[x]` 只表示工作已完成。它计入总进度，仍在「待验收」一列。
里程碑里的人工确认、有效的测试通过或外部清单明确记录的验收才进入「已通过」。
同一页能看多个项目，顶端的完成率不能代替任一里程碑的验收结论。

如果 `status --help` 列出 `--roadmap`，可以按交付阶段查看同一项工作。
在仓库根目录运行 `target/debug/agent-spec status --dashboard --code examples/pool --roadmap roadmap.json`。
展开 `pool.admit`，可以看到两个边界测试和一项人工检查。它们合起来只对应一个交付任务。
其他项目也可以关联[路线图和已有清单](https://github.com/ZhangHanDong/agent-spec/blob/main/docs/dashboard.md#沿用-markdown-清单)。
对于只依赖人工检查的任务，确认共享检查不会让待开发的任务自动交付。

## 同一份结果还能用吗

`verify` 把这次结果写到项目的 `.agent-spec/milestones/capacity.json`。三种只读视图会核对当前输入。
只要有自动项，除了里程碑原文，还要考虑 Rust 源码、Cargo 清单和锁文件、工具链声明及部分编译环境变量。
同一包里与连接池无关的 Rust 文件改动也可能触发过期。

```mermaid
flowchart TD
    R["读取里程碑"] --> S{"有验收记录吗？"}
    S -->|没有| P["自动项等待验证"]
    S -->|有| F{"输入指纹一致吗？"}
    F -->|否| X["stale"]
    F -->|是| D{"记录与验收项匹配吗？"}
    D -->|否| E["报告记录错误"]
    D -->|是| V["展示逐项结果"]
```

`stale` 表示旧记录不能解释当前状态。它没有指出哪一个测试会失败。`verify` 再跑一次才能回答。
在记录保存前如果检测到已有输入变化，验证会报错。保存后再改，则在下次读取时识别。

文档链接只提供线索。若只改了链接指向的说明文字、外部服务或测试数据，指纹未必变化。
评审这类改动时应主动复核。记录里的校验和可发现意外损坏，不能证明谁运行过测试或批准过变更。

## 检查构建缓存

用旧备份覆盖源文件时，可能同时带回较早的修改时间。实测中，文件内容已经恢复，Cargo 仍复用了含错误条件的测试程序。
遇到这种矛盾，可以选一个全新的构建目录复验，保留原缓存用于排查。

```bash
CARGO_TARGET_DIR="$(mktemp -d)" target/debug/agent-spec verify capacity --code "$pool"
```

在本例里，恢复 `active < 8` 后这次隔离构建应得到两项通过。
输入指纹回答「记录对应哪些文件」，构建缓存还会影响「测试程序实际编译了什么」。
[附录 A](appendix-a-reference.md)列出其他状态及应对方法。要把同一份结果交给 CI，见[第 11 章](ch11-ci.md#保留第一次验证的结论)。

**版本说明** agent-spec 2.0.0。文件收集见 `src/milestone/runner.rs` 的 `inputs`。记录校验和状态计算见 `src/milestone/evidence.rs` 的 `read` 与 `valid_items`，人读报告见 `src/milestone/present.rs`。
