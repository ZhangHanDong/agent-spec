# 先跑一个会失败的例子

> **定位** 第一次试用时，从一个完整的小项目开始。准备好 Rust 和 Cargo 即可。
> [互动练习 · 先在浏览器里放行第 9 个连接，再恢复条件](../../docs/learn.html?lang=zh&case=ninth-fails#verify)

先猜一下，测试只检查第 8 个连接能否进入，能发现多放进来一个连接吗？
带着这个问题打开 `examples/pool`。它只有一个判断函数，输入是**当前已经占用的连接数**。

## 在自己的项目里先看进展

在项目根目录运行以下命令。第一条命令会安装稳定版。如果要保留 1.x 命令，先用下文的并行安装方式。
只看进度不会执行项目测试或新建文件。需要中文命令说明时运行 `agent-spec --lang zh --help`。

```bash
cargo install --locked agent-spec
agent-spec --version
agent-spec status --lang zh
```

如果目录为空，输入 `agent-spec init demo --lang zh`，编辑 `milestones/demo.md`，再运行 `agent-spec status demo`。
如果已有 `tasks.md`，先看清单完成数和受阻数。输入 `agent-spec status --dashboard --lang zh` 打开实时看板。
同一份验收记录可以在终端和浏览器里查看。未执行验证前，待确认项会保持开放。

仍在使用 1.x 命令的项目，可以先在单独的目录安装 2.0，保留原有命令。

```bash
cargo install --locked --version 2.0.0 --root "$HOME/.agent-spec-v2" agent-spec
"$HOME/.agent-spec-v2/bin/agent-spec" status --lang zh
```

旧项目的 `specs/`、`knowledge/` 和历史证据可以保留。在下节的 2.0 源码仓库运行
`cargo build --locked --features full --bin agent-spec-full`，原有契约检查改用生成的
`target/debug/agent-spec-full`。历史签字不会自动计入新里程碑。

## 在副本里运行

已有 2.0 源码的读者直接进入仓库。第一次获取源码时，用 `git clone --branch v2.0.0 https://github.com/ZhangHanDong/agent-spec.git` 克隆项目，进入 `agent-spec` 目录并确认根目录的 `Cargo.toml` 写着 `2.0.0`。
下列命令适用于 macOS 或 Linux。它们保留全局安装，在临时目录里做实验。

```bash
cargo build --locked --bin agent-spec
cli="$PWD/target/debug/agent-spec"
"$cli" --version
pool=$(mktemp -d)
cp -R examples/pool/. "$pool/"
target/debug/agent-spec verify capacity --code "$pool"
```

这次要读的文件是 `$pool/milestones/capacity.md`。`--code` 指定被检验的项目根目录。
对未改动的副本，实际输出如下。

```text
capacity  Pool capacity
Milestone verified · 2/2 confirmed
  Test passed · Admit the eighth connection.
  Test passed · Reject the ninth connection.
```

## 故意放进第 9 个连接

在同一终端继续。下面用 `sed` 在副本里多写一个等号，保留原文件作为备份。

```bash
sed -i.bak 's/active < 8/active <= 8/' "$pool/src/lib.rs"
target/debug/agent-spec status capacity --code "$pool"
target/debug/agent-spec verify capacity --code "$pool"
```

先看 `status`。旧结果已经过期，两项都显示 `Evidence is stale`，此时谁也不知道哪项会失败。
接着 `verify` 重新执行测试，退出码为 1。这正是本次实验预期看到的结果。

```text
capacity  Pool capacity
Milestone failed · 1/2 confirmed · 1 open
  Test failed · Reject the ninth connection.
  Test passed · Admit the eighth connection.

- Inspect the failing test before judging the behavior.
- From the project root, run `agent-spec verify capacity`
```

```mermaid
flowchart TD
    A["已有 7 个"] --> B["两种实现都接收第 8 个"]
    C["已有 8 个"] --> D["原实现拒绝第 9 个"]
    C --> E["加上等号后误收第 9 个"]
    style E fill:#fff0ec,stroke:#b64832,color:#742716
```

## 恢复，再验一次

把原内容重新写入源文件。这样会更新时间戳，Cargo 能察觉刚才的改动。

```bash
cat "$pool/src/lib.rs.bak" > "$pool/src/lib.rs"
target/debug/agent-spec verify capacity --code "$pool"
target/debug/agent-spec report capacity --code "$pool"
```

报告里应恢复为两项通过。若把带旧时间戳的备份直接移回原处，构建缓存可能仍指向错误的实现。
遇到源码与结果对不上时，按[第 6 章「检查构建缓存」](ch06-evidence.md)复核。

刚才的两个断言只检查了两个输入。它们对这一个等号非常敏感，尚未验证并发请求能否同时抢到最后一个空位。
先学会在[里程碑](ch02-milestone.md)里准确地写下这层区别。

**版本说明** agent-spec 2.0.0。示例见 `examples/pool/src/lib.rs` 的 `admits`，自动演练见 `tests/onboarding.rs` 的 `test_capacity_example_detects_boundary_mutation`。
