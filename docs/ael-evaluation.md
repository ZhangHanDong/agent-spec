# 用本地 AEL 分支做规格

**已有 AEL 的项目可以把验收条件和测试绑定只写在 AEL 里。**
`agent-spec verify --ael <BINARY>` 读取这个程序给出的验收计划，运行 Rust 测试，把结果交回同一程序判定。
普通项目仍可从[一份三段式里程碑](../milestones/milestone-core.md)开始。

本文以 `~/Work/Consultation/ael` 的本地分支 `6994c29`（AEL 0.3.0）为准。
该版本提供中英双语交付报告和 `scripts/assurance/delivery.mjs`。接入时核对构建产物的
`assurance --evidence-schema`，以及所用工作树里的脚本。版本号无法单独说明这两项能力。

## 按已有的验证方法选择入口

| 规格声明的方法 | 使用哪个入口 |
| --- | --- |
| `native` 下带文件路径的 `unit_test`、`integration_test` | `agent-spec verify --ael "$AEL_BIN"` 从绑定中定位测试，无需另写执行计划 |
| `cargo_test`、`cargo_clippy`、`node_test` | 有经过评审的执行计划时直接使用 AEL 的 `check assurance collect` 和 `check assurance verify` |
| `tlc`、`lean4` | 用项目自己的验证程序产生证据，按同一个版本和上下文交给 AEL 判定 |

按规格中声明的方法运行。两条路径的构建上下文可能不同，不要给已有证据换版本号。

## 运行

在 agent-spec 仓库中构建两个程序。该分支使用 Rust 1.100.1。已有编译好的 AEL 时，可直接设置 `AEL_BIN`。

```bash
cargo build --locked --bin agent-spec
AEL_DIR="$HOME/Work/Consultation/ael"
(cd "$AEL_DIR" && cargo build --locked -p ael-cli --no-default-features --bin ael --target-dir target)
AEL_BIN="$AEL_DIR/target/debug/ael"
"$AEL_BIN" assurance --evidence-schema
bash scripts/check-ael.sh "$AEL_BIN"
```

[隔离示例](../scripts/check-ael.sh)用 Git、Cargo 和 jq 在临时目录创建一个有 8 个名额的项目。
它先验证第 9 个请求被拒绝，再把 `active < 8` 改成 `active <= 8`。同一个测试应当抓到错误，
AEL 的结论应从 `verified_within_scope` 变为 `inconclusive`。脚本只在临时仓库里用 `ael pin` 生成 `.ael/ael.pins`，再创建基线提交。

在已有经过评审的 `.ael/`、`.ael/ael.pins` 和 `Cargo.lock` 的 Rust 项目中，直接执行以下命令。

```bash
target/debug/agent-spec verify --ael "$AEL_BIN" --code /path/to/project --format json
```

`--ael` 接受可执行文件路径，和里程碑参数互斥。项目无需创建 `milestones/` 或添加 `@spec` 注释。
命令不会运行 `ael pin`、接受规格变更或启动 AEL 守护进程。请只对可信代码和可信程序执行验证。

## 一条可验证的承诺

AEL 的 `Invariant` 表达“最多 8 人同时运行”。下面的绑定只承诺验证满员时的行为。
完整的组件、文件归属、测试和 KCL 写法见[隔离示例](../scripts/check-ael.sh)。

```kcl
impl.Bind(ref.invariant("bounded")) {
    obligations = [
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
    ]
}
```

单独的 `verified_by` 可以检查测试符号是否存在和锁定内容是否漂移。
要让执行结果参与验收，在 `obligations` 中声明属性、适用场景和验证方法。
即使上例通过，仍需另行设计并发请求同时到达时的测试。

## 证据如何流转

```mermaid
flowchart LR
    A["AEL 规格与验证器指纹"] --> B["assurance 结构检查与版本"]
    B --> C["agent-spec 运行指定的 Cargo 测试"]
    C --> D["版本 1 证据包"]
    D --> E["AEL 判定支持、反例和缺口"]
```

1. AEL 先做结构和只读检查。首次调用没有证据，退出码 1 且返回 `assurance` 时才进入测试。
   结构检查失败时保留原始诊断。未经确认的规格变更返回 3。
2. Rust 执行器只认 `native` 场景和 `symbol:相对路径#完整测试名`。用 `unit_test` 选择库或二进制中的测试，
   用 `integration_test` 选择 Cargo 集成测试。同一目标、同一完整名称只运行一次。
   这里约定 `native` 表示当前项目的默认 Cargo 测试配置。
3. 实际通过记为 `supports`。测试失败、跳过、重名、找不到测试、编译失败或结果不完整记为
   `inconclusive`。普通测试也可能在准备数据时提前崩溃。原始结果仍会保留 `fail`，确定存在反例需要额外依据。
   其他场景、文件锚点、标签和其他方法留给各自的证据提供方。
4. 两次调用使用相同的 `--context`，涵盖 Rust 源码、Cargo 配置、依赖锁文件和部分构建环境。
   执行期间这些输入或 AEL 版本变化会中断验收。首次生成 `Cargo.lock` 后需重新验证。
5. AEL 收到原版本的证据后给出结论。默认关心关键属性和反例，没有代码行覆盖率门槛。
   Rust 执行器不会补写独立复核或变异结果。需要这些证据的属性由 AEL 保留缺口。

本地结果和证据包按内容摘要存在 `.agent-spec/ael/`，建议加入目标项目的 Git 忽略列表。
标准错误输出证据包路径，`--format json` 的标准输出保留 AEL 报告。CI 应保留原始结果并验证来源。
新版 CLI 还会把最后一次完成评估的结果缓存到 `.agent-spec/ael/latest.report.json`。
打开 [AEL 保障视图](dashboard.md) 查看，或用 `status --dashboard --ael-report FILE` 指定项目内的最终报告。
普通里程碑的 `status`、`graph` 和 `report` 仍读取 Markdown 工作流。AEL 项目的架构和实体关系可以用
`ael inspect --mermaid` 查看。

## 把交付结果交给人读

在里程碑项目中，读 `agent-spec report <id>` 就能看到目标、待处理项和测试依据。
在使用 AEL 的项目中，直接用 AEL 的交付页打开完整的 `report.json`。读者可以切换中英文，
查看已验证场景和项目缺口。需要补充任务背景时，在页面上填写，或使用同一份 AEL 源码中的打包脚本。
都无需再跑一遍测试。

下例适用于已有 `invariant.bounded` 的工作名额示例。在项目根目录执行。
把输出放到项目外的全新目录，避免混入下一次输入。即使有缺口，也要保留退出码和完整报告。

```bash
run="$(mktemp -d)"
result=0
agent-spec verify --ael "$AEL_BIN" --format json > "$run/report.json" || result=$?
printf 'Verification exit %s, report %s\n' "$result" "$run/report.json"
jq -r '.assurance.claims[] | [.claim, .statement, .status] | @tsv' "$run/report.json"
```

确认报告状态为 `evaluated`，按真实需求选中主张，核对这次实际完成的修改，再运行以下命令。
原始要求可以摘自里程碑的目标。`--changes` 需要根据实际改动填写。多条主张可以重复传入 `--claim`。

```bash
node "$AEL_DIR/scripts/assurance/delivery.mjs" --run "$run" \
  --request "最多同时使用八个工作名额。" \
  --changes "满员时拒绝第九次申请，增加边界测试。" \
  --claim invariant.bounded > "$run/delivery.json"
```

`ael-delivery/1` 把任务说明和原始报告放在一起。脚本从报告复制运行指纹，拒绝未知或重复的主张。
导入文件只能读到当时的结果。任务内所有场景通过时，项目仍可能存在其他关键缺口。
交付说明由填写者提供，不能代替需求核准、当前版本复验或发布审批。CI 最终仍要检查原始的 `"$result"`。

要复现两份交付包的对照，在本仓库运行
`bash scripts/check-ael.sh "$AEL_BIN" "$AEL_DIR/scripts/assurance/delivery.mjs"`。
脚本在临时目录中核对通过时的 1/1 和故意改错后的 0/1，以及两次打包前后的报告内容和运行指纹。

## 已有 AEL 执行计划的项目

用 `"$AEL_BIN" check assurance collect --help` 确认本地版本支持原生执行。
如果名额示例的规格声明的是 `cargo_test`，对应的 `plan.json` 可以这样写。
计划只选择已声明的检查，测试目标 `test:cap` 对应 `tests/cap.rs`。

```json
{
  "version": 1,
  "inputs": ["src/lib.rs", "tests/cap.rs"],
  "checks": [{
    "claim": "invariant.bounded", "obligation": "at_limit", "scope": "native",
    "verifier": "symbol:tests/cap.rs#refuses_ninth",
    "runner": {
      "tool": "cargo_test", "package": "pool",
      "target": "test:cap", "test": "refuses_ninth"
    }
  }]
}
```

在项目根目录选择已评审的计划，指定一个尚不存在的结果目录。收集会运行项目代码，
回放会检查日志摘要和当前输入。

```bash
run_dir="$(mktemp -d)/run"
"$AEL_BIN" check assurance collect --plan plan.json --out "$run_dir" --json
"$AEL_BIN" check assurance verify "$run_dir" --json
```

实测中，给名额示例单独声明 `cargo_test` 并运行原生计划，修改源码后回放得到一条
过期记录，修改日志后回放报摘要不符。把边界故意改错后，原生执行器将非零退出记为
`inconclusive`。上面的 `integration_test` 路径保留测试失败的明细，提交相同的证据结论。
两者都阻止该关键项通过。

## 接入形式化检查

已有可信的项目验证程序时，给同一条命令加上 `--producer`。
例如，在已评审的 AEL 项目根目录运行以下命令。

```bash
agent-spec verify --ael "$AEL_BIN" --producer ./scripts/formal/check.py --format json
```

程序的路径由调用方明确指定，两个可执行文件的相对路径都按调用目录解析。验证程序
在项目根目录执行一次，标准输入是 AEL 返回的 `assurance` 对象，标准输出是一份
版本 1 证据包，诊断写到标准错误。程序要保留原来的 `revision`，只报告实际观察到的结果。
即使发现反例，也可以正常退出并在包中报告 `refutes`。程序异常退出、空包、版本不符
或运行期间 Rust 输入发生变化时，命令以退出码 2 停止。AEL 会独立检查每条记录。

没有传入 `--producer` 时，规格中的文件名和方法名不会启动外部验证程序。
只有形式化检查的项目也可以使用这个入口。未通过 AEL 结构检查时，测试和验证程序都不会启动。

如果 Rust 证据已用 AEL 原生计划收集，先检查 `report.json`。缺少形式化证据时
`collect` 可能返回 1。确认测试结果有效、缺口符合预期且证据包已完整写出后，
用同次运行的初始计划补齐证明。以下命令假定项目已审查过相应的验证脚本。

```bash
jq -e '.assurance' "$run_dir/before.json" | ./scripts/formal/check.py > "$run_dir/formal.json"
context=$(jq -er '.assurance.context' "$run_dir/before.json")
"$AEL_BIN" check assurance --context "$context" --json \
  --evidence "$run_dir/evidence.json" --evidence "$run_dir/formal.json"
```

最终以合并报告为准。原生 `verify` 只回放收集时保存的证据。

把模型配置、检查脚本和工具链声明放进 `verified_by`，让它们参与漂移检查。
见[两条不变量的实测示例](formal-verification.md)。

## 实测范围

用本地 AEL 0.3.0 的 `target/release/ael` 运行隔离示例。连接池测试拒绝第九个请求时，
AEL 确认可验证范围内的承诺。把比较符改成 `<=`，测试失败，AEL 记录一项关键缺口。
两种结果都经过该分支的 `scripts/assurance/delivery.mjs` 读取。

再运行 `scripts/check-ael-formal.sh`。单独提交 Rust 测试结果时，两个范围都缺少证据。
补齐 TLA+ 和 Lean 后两项都通过，移除必要的变异记录后只剩一项通过。
修改已绑定的 TLC 配置会触发 `drift/verifier-modified`。
脚本只在临时项目中写入 `.ael/ael.pins`。
本仓库没有初始化整仓 `.ael/`。本地分支的协议定义见 `schema/ael/impl/bind.k`、
`crates/ael-model/src/assurance.rs` 和 `crates/ael-cli/src/assurance.rs`。
