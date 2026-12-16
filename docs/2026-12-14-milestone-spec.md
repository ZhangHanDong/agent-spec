# 一份里程碑规格能替 agent-spec 省掉什么

**建议一个里程碑只维护一份规格，写目标、验收和相关文档。** 人决定对用户的承诺，Agent 拆任务、定顺序、找反例，工具记录每项验收的证据。小修复如果没有改变已有承诺，补回归测试即可。

## 2.0 试点结果

交付给人读的部分留在 `agent-spec`。报告保留目标原文，先列未完成项，再列已确认的行为，读者可以展开测试依据。
中文里程碑自动使用中文标签。`--lang en` 或 `--lang zh` 不改变判定和 JSON。
长期的可执行规则交给 AEL，交付页分别显示本次任务和整个项目的结果。
文档工程可以[独立安装](../skills/agent-docs/SKILL.md)，普通文档目录也能直接使用。

从[一份真实里程碑](../milestones/milestone-core.md)开始，运行 `target/debug/agent-spec verify milestone-core`。验收项共用一个 Cargo 测试目标。`status`、`report` 和 `graph` 在找不到 Cargo 的环境里仍能读出一致的结果。任务图显示验收进度，架构图直接读取 Rust 模块声明。详见[2.0 用法](../README.md)。

下文的三个反例已纳入回归。修复后复测全部 406 组 YAML 输入，337 组逐字节往返，69 组在写入前报告冲突。我们在独立副本里分别引入“检查时覆写文件”和“忽略的测试算通过”两处错误，相应的测试均能发现错误。

`agent-spec` 和 [Rust Atlas](../crates/rust-atlas/README.md) 在同一个 Cargo 工作区维护。日常用 `agent-spec graph` 看任务和模块。要查引用、调用路径或变更影响时，加装 Atlas 即可。两个命令都用 `--code` 指向同一个项目，验收无需先建图。

在仓库里用 `--atlas`、`--formal`、`--docs` 选择附加工具。单独使用文档工程可选 `--docs-only`。
TLA+ 和 Lean 工具按需另装。已有 AEL 规格的项目可以直接用[本地 AEL 分支做验收](ael-evaluation.md)。
公开发布的 `agent-spec` 包只含里程碑 CLI、核心测试和必要的包文件。
仓库中维护既有合同和档案的命令保留在不发布的 `crates/contract-tools`。

## 1.4 基线与最初方案

以下保留改造前的分析与备选方案。基线为本地 agent-spec 1.4.0（`2483398`）与 pstack 镜像（`dc4938d`）。实验均在独立副本中完成。

1.4.0 的 `--help` 列出 29 个顶层命令（不含 `help`）。借鉴 pstack 的[先做减法](https://github.com/backnotprop/pstack/blob/dc4938dcef15a2b1417cc5457a2e3a5b1bdade37/skills/principle-subtract-before-you-add/SKILL.md#L9-L18)，最初考虑保留原命令，只在首页教 `init → lifecycle → explain`。Agent 开工前用 `contract` 读规格，CI 用 `guard`。

要让减负真正生效，试点时需要同步修改两条写作规则。

- 将 [每次变更创建合同](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/README.md#L967-L976) 改为按对外交付的结果划分里程碑。同一承诺可以跨多个 PR，任务拆分留在开发计划里。
- 将 [异常场景数量要求](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/AGENTS.md#L496-L503) 改为按风险选反例。例如一次可能覆盖用户文件的检查，必须能用测试发现误写。只改内部函数名时，无需新增一组场景。

## 先看一份里程碑

以 [YAML 导出任务](../specs/task-intent-compiler-yaml-export.spec.md) 为例，下一次修复可以只让人审下面这几行。**这是建议的评审格式，1.4.0 还不能直接执行。** 其中冲突时拒绝写入是建议新增的行为。

```markdown
# 让导出的 YAML 可以安全地交给下游

## 目标
使用方可以重新导入每一份成功导出的 v1 YAML，原始需求保持不变。

## 验收
- 成功导出后再导入、导出，两份 YAML 逐字节相同。
- 两个节点映射到同一 ID 时返回非零，指出两个来源，不创建或覆盖目标文件。
- `--check` 在内容一致时返回 0，漂移时返回非零，两种情况都保留目标 YAML 的原内容。

## 相关文档
- [YAML 方言和字段映射](../docs/intent-compiler/yaml-frontend-v1.md)
- [已接受的导出需求](../knowledge/requirements/req-intent-compiler-yaml-export.md)
```

留在规格里的决策，应当是换个实现就可能改变用户结果的决策。比如，遇到重名时自动改名会改变下游 ID，拒绝写入则保留旧文件。逐步操作可以交给 Agent，字段映射只在方言文档维护。显式指定 [`--provenance`](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/main.rs#L5092-L5104) 时，检查成功仍会写入单独的清单。

## 复杂度来自哪里

我用 `requirements plan --gate` 取活动集合，再用 `parse --format json` 逐份统计。下面的数字只描述这个仓库，不包含路线图和归档任务。

| 观察 | 对设计的影响 |
| --- | --- |
| 46 份任务规格共 6,514 行，488 个场景都有选择器。每份规格对应一个不同的需求 | 普通功能先写一份里程碑。需要跨版本治理时再保留独立需求 |
| 把任务映射到需求后，69 条任务依赖中有 65 条与需求依赖同向重合 | 先在图上合并同向边并标明来源。[排期](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_knowledge/requirement_plan.rs#L362-L371)和 [`graph`](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/main.rs#L7806-L7819) 读取不同的边，统一读取逻辑后再去重。另 4 条单独核对 |
| 47 条需求中，9 条因缺少需求层场景而阻塞，对应的任务规格已有 57 个场景 | 计划是否就绪、行为是否已验证分开显示，避免为了消除提示再写一遍场景 |
| 按 [CI 调用顺序](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/.github/workflows/contract-guard.yml#L93-L140) 只测 YAML 合同，`guard`、`explain`、`lifecycle` 各启动 8 次 Cargo。另查一次 [`requirements status`](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_knowledge/status.rs#L200-L207) 又启动 8 次 | 运行一次，保存完整结果。评审摘要直接读取这次运行的证据 |

例如 [YAML 导出需求](../knowledge/requirements/req-intent-compiler-yaml-export.md) 已接受，任务的 8 个场景也全部通过。此时 `requirements status` 同时显示 `verified`、`work unit: blocked` 和 `0/14 MUST clauses covered`。三者分别来自[当前验证](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_knowledge/status.rs#L156-L206)、[需求层场景](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_knowledge/work_units.rs#L64-L91)和[条款显式归属](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_knowledge/requirement.rs#L135-L175)。最后一项无法说明代码行覆盖率，也无法证明这些行为都没测过。

**现版能减到什么程度？** 我把 133 行的 YAML 任务缩成 43 行，保留需求链接、依赖、目标、文档链接，以及每项的 `Scenario / Test / When / Then`。在 `--min-score 0.7 --review-mode strict` 下，8 个原测试全部通过，lint 提示分组和验证元数据。实验省去了独立的决策、边界、前置条件和测试层级，也没有检查改动路径。对照稿只能用来比较测试执行，不能直接替换原合同。

在本仓库写现版 Task Contract，保留 `spec: task`、`name`、[`satisfies`](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/main.rs#L4021-L4043) 和 [`---` 分隔符](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_parser/parser.rs#L51-L64)，沿用 `## 意图`、`## 验收标准` 和必要边界。实测在意图下写 `### 相关文档`，`contract` 会保留链接。[解析器](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_parser/parser.rs#L123-L140)拒绝未知的一级、二级标题，普通列表也过不了[场景和测试绑定检查](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_lint/linters.rs#L437-L529)。

## 让测试去找能推翻承诺的输入

现有 [lint 的 coverage](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_lint/pipeline.rs#L294-L302) 衡量规格约束，[CI](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/.github/workflows/contract-guard.yml#L43-L52) 运行 Rust 测试。两者都没有规定全仓代码行覆盖率。建议保留已有回归套件，把新增测试预算花在以下三条性质上。

| 不变量 | 本次实测 | 建议保留的检查 |
| --- | --- | --- |
| 通过的测试必须实际执行 | 临时 crate 中一个选择器只命中一个 `#[ignore]` 测试。Cargo 报告 0 passed、1 ignored，严格模式仍把该项判为通过 | **单元测试**覆盖通过、失败、零匹配、全忽略和构建失败。另用真实 crate 验证全忽略归为 `skip` |
| 每次成功导出都可以往返 | 45 条已接受需求中，16 条因条款 ID 或字符限制在首次导出时被拒绝。其余 29 条单独往返成功。两两组合共 406 组，337 组字节一致，69 组导出成功却无法导入 | **属性测试**生成单文档与多文档、同名与异名节点。可表示的输入必须成功，冲突输入必须在写入前报错 |
| `--check` 保留目标 YAML 的内容 | 我在副本中让漂移分支先覆写文件再返回原错误。导出模块原有 8 个测试全部通过，额外的字节比对抓住了这个变异。原版与恢复版均保留原内容 | 在[漂移测试](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_knowledge/yaml_export.rs#L730-L747)中比对调用前后的字节。改动写入分支时做**定向变异测试** |

第一处误判来自[按 `running N` 汇总数量](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_verify/test_verifier.rs#L196-L235)。它把被忽略的测试也算进去了。建议按实际测试结果判定，输出无法解析时报告 `uncertain`。严格模式只改变[待人工复核的处理](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_gateway/lifecycle.rs#L229-L252)。当前验证器还会[把同一测试的结论复制到所有步骤](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_verify/test_verifier.rs#L100-L125)，因此多写一条 `Then` 并不会自动多出一个断言。

第二处可用两条真实需求复现。[导出器](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_knowledge/yaml_export.rs#L128-L145)去掉文档前缀后，[代码图](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/knowledge/requirements/req-code-graph-ir.md#L32)和[质量规划](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/knowledge/requirements/req-quality-planning.md#L34)各有一条变为 `negative`。[导入器](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_knowledge/yaml_frontend.rs#L950-L965)要求节点 ID 全局唯一。以下命令只写临时目录，最后一步在基线上报告 `duplicate node id`。

```bash
out=$(mktemp -d)
agent-spec requirements export --knowledge knowledge \
  --id REQ-CODE-GRAPH-IR --id REQ-QUALITY-PLANNING --out "$out/pair.yaml"
agent-spec requirements import --from "$out/pair.yaml" --out "$out/requirements"
```

406 组只穷举了这 29 条需求的两两组合，无法推算生产故障率。日常回归保留最小反例，修改方言时再跑组合测试。借鉴 pstack 的[行为测试](https://github.com/backnotprop/pstack/blob/dc4938dcef15a2b1417cc5457a2e3a5b1bdade37/skills/principle-test-behavior-not-implementation/SKILL.md#L9-L16)和[真实操作验证](https://github.com/backnotprop/pstack/blob/dc4938dcef15a2b1417cc5457a2e3a5b1bdade37/skills/create-verification-skill/SKILL.md#L27-L31)，从 CLI 观察退出码、错误和副作用。评审时解释哪些错误改动逃过了测试，无需设全仓变异分数。

## 两张图各回答一个问题

**任务图回答下一步做什么。** pstack 的[多阶段计划](https://github.com/backnotprop/pstack/blob/dc4938dcef15a2b1417cc5457a2e3a5b1bdade37/skills/poteto-mode/playbooks/multi-phase-plan.md#L5-L8)先列依赖，再给每步配证据。建议采用这个顺序，性能检查只跟随明确的性能承诺。下面两个修复可以独立推进，箭头表示先后依赖。

```mermaid
flowchart LR
    A["69 组导入失败"] --> B["写入前查重"]
    C["模拟覆写未检出"] --> D["补文件内容断言"]
    B --> E["复验往返与只读"]
    D --> E
```

**架构图回答验收结论从哪里来。** 建议由 `lifecycle` 汇总证据。任务图显示进度，架构图用同一批证据标出本次涉及的模块。虚线表示按需补充的上下文。

```mermaid
flowchart LR
    M["里程碑规格"] --> V["lifecycle 验收"]
    T["测试与人工复核"] --> V
    V --> R["结果与证据"]
    R --> P["评审摘要与任务图"]
    R --> H["受影响模块图"]
    G["模块清单或 Atlas"] -.-> H
```

复用 [`graph` 的依赖边](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/main.rs#L7806-L7816)和 [Wiki 的模块清单](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_wiki/architecture.rs#L17-L60)。默认只画当前里程碑、直接依赖和有证据关联的模块。缺少关联时标明未知，图过期时标明待刷新。两张图都从已有数据生成。

## 迁移顺序

1. **先修验收误判。** 全忽略、零匹配、无法解析、人工未决都不能自动关闭里程碑。按 pstack 的[纠错顺序](https://github.com/backnotprop/pstack/blob/dc4938dcef15a2b1417cc5457a2e3a5b1bdade37/skills/correct/SKILL.md#L17-L26)，让导入和导出共享 ID 唯一性检查，免去每个新合同重复声明这条规则。
2. **让报告停止重复跑测试。** 先让同一次 CI 的 [`explain`](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/main.rs#L3190-L3199) 从完整验证报告生成摘要。[`guard`](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/main.rs#L2856-L2874) 与 [`lifecycle`](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/main.rs#L2393-L2404) 的风险检查不同，分别计算最终结论。只在规格、代码、变更集、测试参数和复核模式一致时复用执行证据，过期则重验。
3. **用一个新里程碑试行短格式。** 先用 `contract` 从老合同生成三段预览，再给新文件显式启用简版。需要机器验证时，为验收项取稳定短名，例如 `roundtrip`，在测试旁标注 `// @spec: yaml-export/roundtrip`。建议把绑定解析成显式选择器，供验证、追踪和测试义务共用。当前 [`@spec` 按名称取首个匹配](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/spec_verify/test_verifier.rs#L166-L194)，[追踪读取显式选择器](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/src/main.rs#L2559-L2569)。新模式要拒绝歧义，缺证据就标待验证。
4. **把专用能力留给需要的项目。** 多团队共享需求、跨版本追溯或高风险变更继续使用 Knowledge Liveness Layer（KLL）和完整合同。已有仓库保留治理规则。Atlas 和 Wiki 按需提供代码上下文。先验证日常路径无需建图，再评估拆分[当前直接依赖](https://github.com/ZhangHanDong/agent-spec/blob/2483398da89bd392186849bb865aae969667ac0a/Cargo.toml#L20-L33)的收益。

试点成功的标准很具体。人只维护一份里程碑，已知反例都能阻止误验收，查看同一次运行的摘要不会再次启动 Cargo。三项都成立，再考虑缩减默认模板和命令帮助。
