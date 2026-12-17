# 何时用 TLA+ 和 Lean

> **定位** 已有一个具体的验证缺口时阅读。本章用 agent-spec 自己的两条规则做实验。可以不接 AEL。
> [互动练习 · 省略一次读取校验，观察误报通过的路径](../../docs/learn.html?lang=zh&case=tlc#assurance)

一个测试能展示「改完源码再读状态」，但如果改动恰好落在最后一次核对和保存记录之间呢？
另一个测试能展示「只有一个跳过项」，但把跳过项混在任意长度的结果列表里呢？
前一个问题关心操作顺序，后一个问题关心一条对所有列表成立的性质。

## TLA+ 枚举编辑时机

`Freshness.tla` 把状态简化为执行阶段和输入是否改变。假设测试通过、最多编辑一次，而且这次编辑一定改变指纹。
检查的是「读到 `verified` 时，输入仍与验证时一致」。把读取时的指纹比较关掉，模型给出下面的反例。

```mermaid
flowchart TD
    A["Finish · 复查输入一致"] --> B["Edit · 修改源码"]
    B --> C["Publish · 保存旧快照"]
    C --> D{"Read · 读取时比较指纹？"}
    D -->|比较| E["stale"]
    D -->|跳过| F["误报 verified"]
    style F fill:#fff0ec,stroke:#b64832,color:#742716
```

在这个模型里，两种配置各有 9 个可达状态、12 条转换。保留检查时没有发现违反规则的状态，关掉检查时发现一个。
这解释了[第 6 章](ch06-evidence.md)为何要求读取时也核对输入。模型没有覆盖多写入者、改完又还原、构建缓存或崩溃恢复。

## Lean 检查任意长度的结果列表

`Acceptance.lean` 用自然数表示计数。`acceptance_iff` 证明，当且仅当结果未过期，且每一项都为 `pass` 或 `reviewed` 时，
计数规则允许通过。由此可以推出 `skipped_never_verifies`。若刻意把 `skip` 算作通过，只含一个 `skip` 的列表就能推翻新规则。

这个证明讨论数学定义。回到 Rust，还要核对每项只有一种有效结果，计数不会溢出，实际程序确实按同一规则计数。
因此仓库保留了对应的集成测试。

## 只运行需要的检查

从项目根目录运行。两项都需要 Python 3 和 Cargo。第一项使用 JDK 17 和 TLC 2.16，
需设置 `TLA2TOOLS` 指向可信的 `tla2tools.jar`。第二项使用 Lean 4.31.0，可用 `LEAN_BIN` 指定程序。

```bash
scripts/formal/check.py --local fresh
scripts/formal/check.py --local skip
```

每条命令都会打印本次的输出目录。查看其中的日志、状态图或引理依赖图。
脚本也核对实现和测试文件的摘要。若实现改变，先复核模型的假设是否仍成立，再更新对应记录。

要把结果交给已有的 AEL 计划，参见[附录 B 的第二次验收](appendix-b-walkthroughs.md)。
`--formal` 安装的是辅助编写模型和证明的技能，使用者仍须选定具体规则与工具。

**版本说明** agent-spec 2.0.0-rc.2。模型、定理和执行入口位于 `scripts/formal/`，与 `tests/milestone.rs` 中的过期和忽略测试相互核对。
