# 附录 C 本书如何验证示例

想复核一句结论，可以从下面的文件和符号开始。本书以 agent-spec 2.0.0-rc.1 为基础，看板示例使用包含 `src/milestone/dashboard/` 的开发版源码。
核对示例时先运行 `target/debug/agent-spec --version`。下列函数名可以帮你定位实现。

## 案例和实现

| 对应章节 | 可核对的材料 | 核对方式 |
| --- | --- | --- |
| 1、2、4 | `examples/pool/`、`tests/onboarding.rs`、`tests/book.rs` | 运行示例，核对 Markdown 和 Rust 源码，检查带等号的变异。 |
| 3 | `skills/agent-spec/SKILL.md`、`install-skills.sh` | 对照路径选择与安装参数，区分技能指引和实际命令。 |
| 4、5 | `src/milestone/bindings.rs` 的 `resolve`、`runner.rs` 的 `execute` | 按声明查找测试，核对失败项。单调性练习可单独运行。 |
| 6、7 | `src/milestone/evidence.rs` 的 `read`、`graph.rs` 的 `architecture` | 实测输入变化前后状态，再比较两种关系。 |
| 3、6、7 | `tests/dashboard.rs`、`tests/dashboard.cjs`、`tests/site.cjs` | 核对多项目命令、任务分列、失败原因、证据过期和依赖图。 |
| 8 | `crates/rust-atlas/src/main.rs`、`examples/pool/src/lib.rs` | 语法搜索能找到声明。对照 SCIP 引用与函数调用处。 |
| 9、10 | `scripts/check-ael.sh`、`scripts/check-ael-formal.sh`、`scripts/formal/` | 在隔离项目复核反例和证据缺口。 |
| 11 | `.github/workflows/contract-guard.yml`、`src/milestone/main.rs` | 核对执行入口和退出码。 |
| 12 | `skills/agent-docs/` 和 `tests/agent_docs.py` | 在纯 Markdown 临时目录检查独立安装与文档检查。 |

## 重跑书稿检查

在仓库根目录执行。构建网页另需 mdBook 和 mdbook-mermaid。

```bash
cargo test --locked --test book
cargo test --locked --test onboarding test_capacity_example_detects_boundary_mutation
python3 tests/agent_docs.py
bash scripts/build-book.sh
```

第一条检查目录、图、版本、跨章路径及示例。第二条在独立副本中运行真实程序，验证旧结果会过期，边界错误会被发现。
第三条测试独立文档工具，第四条生成官网手册。结构检查通过后，还要在浏览器里核对图的含义和示例阅读顺序。

本仓库已有合同体系，因此保留 `REQ-MILESTONE-CORE` 和 `specs/task-milestone-core.spec.md` 对新版的检查。
旧版书稿由 `REQ-AGENT-SPEC-BOOK` 和 `specs/task-agent-spec-book.spec.md` 对应的七项测试检查。
新项目可以从[第 2 章的一份 Markdown](ch02-milestone.md)开始。

**版本说明** agent-spec 2.0.0-rc.1。AEL、TLC 和 Lean 的实际前置条件见[第 9 章](ch09-ael.md)和[第 10 章](ch10-formal.md)。本书没有假定每个用户都安装了这些程序。
