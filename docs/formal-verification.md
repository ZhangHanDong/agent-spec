# 给两条关键规则加上形式化检查

日常验收仍使用[里程碑](../milestones/milestone-core.md)或已有的
[AEL 规格](ael-evaluation.md)。遇到很难用少量测试穷尽的问题，再让
[agent-spec-formal](../skills/agent-spec-formal/SKILL.md) 帮项目建立一项专用检查。
如果一个最小反例就能说清行为，直接保留回归测试。

本仓库的[专用 Skill](../.claude/skills/verify-milestone-evidence/SKILL.md)
只检查下面两条规则。两项检查可以分开执行。

| 需要回答的问题 | 检查范围 | 如何确认检查有效 |
| --- | --- | --- |
| 读状态时，旧结果能否误报通过？ | [TLA+ 模型](../scripts/formal/Freshness.tla)枚举一次通过的测试和至多一次改变输入指纹的编辑 | 移除读取时的比较，必须找到过期结果被接受的路径 |
| 跳过的测试能否计为通过？ | [Lean 定理](../scripts/formal/Acceptance.lean)检查任意长度的有效结果列表 | 将跳过算作通过后，只含一个跳过项的列表就能违反同一个性质 |

## 按需运行

从本仓库根目录执行。两项都需要 Python 3 和 Cargo。第一项用 JDK 17 和 TLC 2.16，
将 `TLA2TOOLS` 指向可信的本地 `tla2tools.jar`。第二项用 Lean 4.31.0，
可以通过 `LEAN_BIN` 指定可执行文件。检查不依赖 Node、pstack 或 Atlas。

```bash
scripts/formal/check.py --local fresh
scripts/formal/check.py --local skip
```

要一次运行两项，使用 `scripts/formal/check.py --local`。它会运行对应的
[Rust 测试](../tests/milestone.rs)，在新建的 `.agent-spec/formal/run-*/` 中保存
工具日志、两张状态图和一张引理依赖图。每次运行都会打印自己的目录。

### TLA+ 发现的最短反例

下面是关闭读取检查后的四步反例。实际操作顺序对应
[`evidence.rs` 中的 `read`](../src/milestone/evidence.rs)。

```mermaid
flowchart LR
    A[复查输入] --> B[修改源码]
    B --> C[保存旧快照]
    C --> D[读取状态误报通过]
    style D fill:#ffe7e5,stroke:#bd241b,color:#722220
```

正常配置下，下一次 `status` 会返回 `stale` 并清空通过数。原来的 `verify`
报告它刚验证过的快照。快照和保存之间仍可能发生修改。

[枚举程序](../scripts/formal/Reachable.java)用 TLC 的求值接口计算初始状态、
后继状态和安全不变量，按广度优先查找最短反例。两种配置各有 9 个可达状态、
12 条转换，图中省略 3 个终态自环。该模型假设快照读取可靠且保存成功，
不覆盖多个写入者、修改后还原、崩溃恢复或活性。

### Lean 证明的范围

`acceptance_iff` 证明，在结果合法且计数不溢出的前提下，验收通过当且仅当
证据未过期且每项都是通过或已人工复核。`skipped_never_verifies` 排除任何包含
跳过项的列表。检查程序会核对传递依赖的公理，并从 Lean 声明提取本地引理间的直接依赖。
这张图省略库定理和证明步骤。Rust 的执行结果另由集成测试确认。

## 用本地 AEL 分支复现

准备好两种工具、Git、jq 和已构建的 AEL 后，在本仓库根目录执行。

```bash
cargo build --locked --bin agent-spec
export AEL_BIN="$HOME/Work/Consultation/ael/target/debug/ael"
bash scripts/check-ael-formal.sh "$AEL_BIN"
```

[演示脚本](../scripts/check-ael-formal.sh)只在临时仓库创建
[示例规格](../scripts/formal/system.k)和 AEL 的 `.ael/ael.pins`。可传第二个参数指定一个
尚不存在的输出目录，保留 `.agent-spec/` 下的证据、判定和图。它一次执行两条测试
和两项形式化检查，再让 AEL 重新判定不同的证据子集。

| 交给 AEL 的材料 | 获支持的承诺 | 结果 |
| --- | --- | --- |
| 只有 Rust 测试 | 0/2 | 两项关键检查缺少证据 |
| 测试、模型、证明及变异结果 | 2/2 | 声明范围内通过 |
| 只去掉 Lean 的变异记录 | 1/2 | `mutation_not_killed` |
| 修改已绑定的 `Freshness.cfg` 后复用原证据 | 拒绝复用 | `drift/verifier-modified` |

## 代码变了怎么办

对照[上次审查的文件摘要](../scripts/formal/sources.sha256)，检查步骤顺序、判定分支和测试。
先在副本里复现错误变体，再确认正常实现通过。确认代码与模型仍一致后，才更新摘要。
这项检查能提示模型可能过期。它不能证明模型与 Rust 实现等价，也不会替项目签署人工复核。
