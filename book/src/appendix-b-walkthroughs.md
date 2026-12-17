# 附录 B 两次验收的完整路径

两次验收都从一个可能发生的错误出发。第一条路径检查产品行为，第二条检查验收工具自身能否给出可信的结论。

## 轨迹一 放进了第 9 个连接

1. 在[第 2 章](ch02-milestone.md)的 `milestones/capacity.md` 中找到 `ninth`。问清楚被拒绝的是第 9 次接入，此刻已占用 8 个名额。
2. 沿[第 4 章](ch04-bindings.md)的注释定位到 `src/lib.rs` 中的 `tests::refuses_ninth`。基线验证返回两项通过。
3. 按[第 1 章](ch01-first-run.md)把条件改成 `active <= 8`。读取记录，两项都过期。再次验证，`eighth` 通过，`ninth` 失败。
4. 打开[第 7 章](ch07-graphs.md)的任务图。确认只有对应承诺被推翻，恢复条件并复验。

```mermaid
sequenceDiagram
    participant D as 开发者
    participant V as agent-spec
    participant T as Rust 测试
    participant R as 本地记录
    D->>V: verify capacity
    V->>T: 执行两个测试
    T-->>V: 两项通过
    V->>R: 保存输入指纹和结果
    D->>V: 修改后查看状态
    V->>R: 核对输入
    V-->>D: stale
    D->>V: 再次验证
    V->>T: 用原来的两个断言
    T-->>V: 只有 ninth 失败
    V->>R: 保存本次结果
    V-->>D: 退出码 1
```

只看旧记录，最多能证明输入变过。只有后一次测试能指出多放了一个连接。这也解释了为什么不在读报告时偷偷重跑测试。

## 轨迹二 两项 Rust 测试通过，AEL 仍有缺口

[第 6 章](ch06-evidence.md)提出两项要求，过期结果不能放行，跳过的测试也不能放行。
[第 9 章](ch09-ael.md)介绍的 AEL 可以把不同验证方法绑定在一条义务上。
在 `scripts/formal/system.k` 中，`fresh` 要求 Rust 集成测试和 TLC 检查，`skip` 要求另一项 Rust 测试和 Lean 证明，两项还各有指定的变异实验。

准备好[第 10 章](ch10-formal.md)的工具、Git、jq 以及本地 `AEL_BIN`。在 agent-spec 根目录运行下面的命令。
第二个参数是即将创建的目录，选择一个尚不存在的路径。

```bash
cargo build --locked --bin agent-spec
out="$(mktemp -d)/results"
bash scripts/check-ael-formal.sh "$AEL_BIN" "$out"
ls "$out/.agent-spec"
```

```mermaid
flowchart TD
    P["同一份 AEL 验收计划"] --> R["两项 Rust 测试"]
    P --> M["TLC、Lean 和变异检查"]
    R --> B["同一版本的证据"]
    M --> B
    B --> A["只保留 Rust，支持 0/2"]
    B --> C["去掉一项变异结果，支持 1/2"]
    B --> D["证据完整，支持 2/2"]
```

`scripts/check-ael-formal.sh` 在临时仓库生成计划，执行测试和验证程序，再用不同的证据子集复评。
脚本显式指定 `--producer scripts/formal/check.py`，由这份经过审查的程序提交同一版本的 TLC、Lean 与变异结果。
只在规格里列出文件不会启动验证程序。
以下文件都在输出目录的 `.agent-spec/` 下。

| 文件 | 能回答的问题 |
| --- | --- |
| `rust-only.json` | 为什么两个集成测试都通过，仍缺两项独立检查？ |
| `without-mutation.json` | 去掉 Lean 的变异记录，哪项义务失去支持？ |
| `complete.json` | `fresh` 和 `skip` 在 `native` 范围内是否都有完整证据？可核对四条观察记录。 |
| `changed-config.json` | 改动 `Freshness.cfg` 后，为什么出现 `drift/verifier-modified`？ |

证据缺失与反例推翻规则是两种不同情况。这里去掉一个记录只能说明证据不足。
若验证器本身已改变，先检查变更是否合理，再决定能否接受新版本。

**版本说明** agent-spec 2.0.0-rc.2，AEL 使用本地具备 `assurance` 能力的分支。上表只描述本仓库这两项义务。
