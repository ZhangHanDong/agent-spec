# 用 AEL 表达跨里程碑约束

> **定位** 项目已有架构规则，或者同一承诺反复出现在多个里程碑时阅读。普通的 Markdown 验收可以跳过本章。
> [互动练习 · 移除一条证据，看看哪些规则还成立](../../docs/learn.html?lang=zh#assurance)

第一个里程碑交付连接池，第二个加重试，第三个改调度。不论功能怎么变，满员时都要拒绝新请求。
如果团队希望为这条规则长期维护归属、验证方法和变更记录，可以考虑把它交给 AEL。
已有可执行架构规格，指的就是项目已经把这类规则、适用范围和检查方法写进了工具能读取的配置。

## 怎样判断规则可执行

在 `scripts/check-ael.sh` 的隔离示例中，`pool` 组件声明要保持 `bounded` 不变量。
下面节选一项验证义务。程序可以从中找到目标文件、测试名、验证方法和适用范围。

```kcl
impl.Obligation("at_limit") {
    property = "Reject a ninth worker."
    critical = True
    scopes = ["native"]
    requires = [
        impl.Verify {
            verifier = impl.symbol("refuses_ninth", file = "tests/cap.rs")
            method = "integration_test"
            argument = "Check admission with all eight slots occupied."
        }
    ]
}
```

这里的 `tests/cap.rs` 属于脚本临时创建的项目，检查的是工作名额。第 4 章的连接池用的是库内单元测试。
两者边界相同，绑定位置不同。一个只有「不得超额」文字说明的架构图，还需要补上可以执行的验证义务。

## 用本地分支复现

使用有 `assurance` 功能的 AEL。示例路径对应本书验证过的本地分支，换环境时改成已审查的程序路径。
在 agent-spec 根目录准备好 Git、Cargo 和 jq。

```bash
cargo build --locked --bin agent-spec
export AEL_BIN="$HOME/Work/Consultation/ael/target/debug/ael"
"$AEL_BIN" assurance --evidence-schema
bash scripts/check-ael.sh "$AEL_BIN"
```

脚本先确认第 9 个请求被拒绝，再修改条件，让测试失败。原始结果记录 `fail`，AEL 会留下一个关键缺口。它只在临时仓库中用 `ael pin` 记录验证器的指纹。
如果第一条能力检查失败，先核对本地分支和构建产物，版本号相同也可能有不同的能力。

```mermaid
flowchart TD
    S["AEL 规格与验证器指纹"] --> P["按当前版本生成验收计划"]
    P --> T["agent-spec 定位并执行 Rust 测试"]
    T --> E["提交实际观察到的证据"]
    E --> V["AEL 判断各项义务是否满足"]
```

## 现有项目从哪里进入

确认项目已有经过审查的 `.ael/`、`.ael/ael.pins` 和 `Cargo.lock`。若在验证期间首次生成 Cargo 锁文件，输入会变化，需要核对后复验。
在该项目根目录运行下面的命令。先确认 `agent-spec` 和 `AEL_BIN` 都指向合适的程序。

```bash
agent-spec verify --ael "$AEL_BIN" --format json
```

这条路径支持 `native` 范围内带文件位置的 `unit_test` 和 `integration_test`。不带里程碑标识，也不用在 Rust 里重复写 `@spec`。
结果在 AEL 报告中查看。`status` 和 `report` 读取 Markdown 里程碑的记录，无法代替这份报告。

遇到 `cargo_test`、`cargo_clippy` 或 `node_test` 计划，沿用项目已审查的 AEL `check assurance collect` 和 `check assurance verify`。
如果还缺模型或证明，读[第 10 章](ch10-formal.md)。需要更新规格或验证器指纹时，先让维护者审查规则本身的变化。

## 读者关心的两个结果

交付一个重试功能时，你可能只关心“重试会不会占用第九个名额”。项目维护者则需要知道，
调度、回收等其他场景是否仍有缺口。先按本次交付选取主张，再看项目范围的完整结果。
AEL 自带的 Tokio 示例就有这种情况。任务的 4 个场景都得到了支持，全项目仍有 20 个关键缺口。

在 AEL 交付页打开完整的 JSON 报告，可以补充原始要求、实际改动和本次涉及的主张。
打包脚本 `scripts/assurance/delivery.mjs` 可以生成相同格式的 `ael-delivery/1`。
直接在 agent-spec 根目录验证这个过程需要 Node.js。

```bash
AEL_DIR="$HOME/Work/Consultation/ael"
bash scripts/check-ael.sh "$AEL_BIN" "$AEL_DIR/scripts/assurance/delivery.mjs"
```

正确的例子显示 1/1，改错后显示 0/1。测试也可能在准备数据时就崩溃，
所以普通失败保留为“证据不足”。只有能直接推翻规则的证据才能称为反例。
读入快照时还要核对版本，文件本身不能证明当前代码已经通过发布审批。

**版本说明** agent-spec 2.0.0-rc.2。`src/milestone/ael.rs` 的 `select`、`rust_bundle` 和 `verify`
对接本地 AEL 分支。本章以 AEL 0.3.0 分支 `6994c29` 的交付脚本和读取器为准。
