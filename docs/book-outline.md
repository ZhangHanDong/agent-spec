# agent-spec 2.0 中文手册写作与验收

读者从一个会失败的例子出发，学会判断验收缺什么证据。全书用两个案例讲清操作、原因和适用边界。
正文 12 个短章，全书约 7,000 到 10,000 个汉字，代码、命令输出和标识符另计。
字数用于控制阅读负担。每章只回答一个具体问题。

| 事项 | 约定 |
| --- | --- |
| 版本 | agent-spec 2.0.0-rc.1。进度看板使用[开发版](dashboard.md)，引用按文件和函数定位。 |
| 稿件 | [目录](../book/src/SUMMARY.md)决定章节顺序，正文位于 `book/src/`。 |
| 格式 | 使用中文全角标点，命令和输出保持原样。章首说明读者目标和前置条件，章末列出适用版本与可查实现。 |
| 核对 | [附录 C](../book/src/appendix-c-sources.md)列出来源。对照 `src/milestone/`、测试、脚本与示例验证。 |
| 验收 | [核心需求](../knowledge/requirements/req-milestone-core.md)与[核心合同](../specs/task-milestone-core.spec.md)覆盖 2.0 手册。 |
| 归档 | 1.x 的[原目录](../book/v1/src/SUMMARY.md)、19 章和 4 个附录保留在 `book/v1/`，沿用[旧书合同](../specs/task-agent-spec-book.spec.md)。 |

## 内容分工

| 部分 | 章节 | 主问题与材料 |
| --- | --- | --- |
| 跑通一次验收 | 1 到 3 | 从 `examples/pool` 复现边界回归，理解 Markdown 格式与 Skill 的选择。 |
| 守住关键行为 | 4 到 6 | 解释绑定、属性与变异、证据过期。在看板中区分清单完成与验收通过。 |
| 看任务与架构 | 7 到 8 | 任务状态、模块声明、调用引用各能说明什么。区分语法图和带语义的索引。 |
| 验证长期规则 | 9 到 10 | 用本地 AEL 做判定。把过期读取交给 TLA+，把任意长度的计数性质交给 Lean。 |
| 团队使用 | 11 到 12 | 保留验证退出码，复用报告，单独使用 agent-docs 选择读者、起草和检查文档。 |
| 附录 | A 到 C | 速查、两条跨章节验收路径、案例来源与复现实验。 |

旧书的历史版本、命令和输出保留在仓库内。官网只构建当前手册，搜索索引只包含新版章节。

## 本地构建

安装 mdBook 和 mdbook-mermaid 后，在仓库根目录运行下列命令。

```bash
cargo test --locked --test book
cargo test --locked --test onboarding
python3 tests/agent_docs.py
bash scripts/build-site.sh
```

从 `docs/index.html` 进入 `docs/book/index.html`，核对示例、交互教程和独立文档包。页面由
[Pages 工作流](../.github/workflows/static.yml)构建，生成的 HTML 留在本地。
