# 用 Atlas 找调用者

> **定位** 当[直接模块图](ch07-graphs.md)回答不了谁会受影响时阅读。本章使用可选程序 `rust-atlas`。
> [互动练习 · 查看连接池的两个调用位置](../../docs/learn.html?lang=zh&case=callers#graph)

如果只看连接池示例，打开 `src/lib.rs` 就能找到两个测试。换成有多个同名函数的大项目，
文本搜索得到的一长串 `admits` 可能属于不同类型。此时值得建立代码索引，把问题缩小到一个符号和它的调用者。

## 先找声明

在仓库根目录构建独立的 Atlas 命令，然后为示例副本建图。已经安装 `--atlas` 时也可以直接用 `rust-atlas`。

```bash
cargo build --locked -p rust-atlas --features cli --bin rust-atlas
target/debug/rust-atlas build --code "$pool"
target/debug/rust-atlas check --code "$pool"
target/debug/rust-atlas search admits --code "$pool" --limit 5
```

在匹配结果中找到 `pool::admits`，再打开位置对应的代码确认。默认图保存在副本的 `.agent-spec/graph/`。
`check` 报告语法层是否过期。已有索引时先查新鲜度，源码有变动再显式 `build`。
只读任务中若没有合适的图，可以直接查源码并说明范围。

## 再追调用

语法可以告诉你函数在哪里声明。要把一次调用准确连到目标函数，还需要语义信息。
本例使用与当前代码、构建配置相匹配的 SCIP 符号索引。如果已安装支持 `scip` 的 rust-analyzer，在当前副本里生成它。先看生成日志是否有缺失的目标或依赖。

```bash
SCIP_INDEX="$pool/index.scip"
rust-analyzer scip "$pool" --output "$SCIP_INDEX" --exclude-vendored-libraries
target/debug/rust-atlas build --code "$pool" --scip "$SCIP_INDEX"
target/debug/rust-atlas status --code "$pool"
target/debug/rust-atlas refs pool::admits --code "$pool"
```

核对 `status` 中语法和 SCIP 两层的状态，再看 `refs` 的来源和位置。在本例的索引里可以确认两条直接调用。

```mermaid
flowchart TD
    A["tests::admits_eighth"] -->|传入 7| F["pool::admits"]
    B["tests::refuses_ninth"] -->|传入 8| F
```

对更大的改动，`impact` 适合反向追踪依赖，`flow` 用来检查两个已知符号之间有没有路径。
没有找到边时，先核查索引覆盖了哪些目标、宏和条件编译分支。缺少完整语义信息时，不能据此断言无人调用。

**回到验收。** 图帮我们选择先检查哪些调用点。判断满员时是否真的拒绝，仍要看[边界测试](ch04-bindings.md)的执行结果。
索引更新与里程碑验收互相独立。

**版本说明** agent-spec 2.0.0-rc.1 与同仓的 rust-atlas 0.4.0-rc.1。可用命令见 `crates/rust-atlas/src/main.rs` 的 `Action`，只读查询参数见 `run`。
