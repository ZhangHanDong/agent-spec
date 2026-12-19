# 用看板跟进多个项目

打开看板可以先看每个里程碑还剩多少项，点「需关注」找到受阻的任务，再从「验收证据」查看实际失败的断言。
已有 Markdown 任务清单的项目可以直接接入，不需要建立里程碑或配置 Rust 项目。

## 先试一份清单

在官网点「看板」打开示例。想在断网时使用，可以在「如何跟进多个项目？」下点「下载离线看板」。
下载的 HTML 文件可直接在浏览器打开。新版看板的顶栏有「中文 / EN」切换按钮，手机和离线页面也能使用。
点「打开文件」，选择一份或多份 UTF-8 的 `.md`、`.json` 文件。新版看板也可以打开 AEL 保障报告。
浏览器只在当前页面读取选择的内容，刷新页面会回到原来的示例或快照。

把下面几行保存为 `tasks.md`，观察四个阶段的区别。

```markdown
# 连接池上线

- [ ] 记录高峰期的连接数
- [-] 调整重试间隔
- [!] 等待压测环境
- [?] 请运维核对超时提示
- [x] 写好容量限制说明
- [x] [ACCEPTED] 产品负责人已确认满员提示
```

这份清单的完成率是 2/6，未完成 4 项。勾选的两项中，只有最后一项明确记录了验收。
用 `/` 聚焦搜索，输入「重试」定位原文。点击任务可以复制文件名和行号。

## 让页面跟着项目更新

安装稳定版后，在项目根目录执行后两条命令。先读一次进度，再打开实时看板。

```bash
cargo install --locked agent-spec
agent-spec status --lang zh
agent-spec status --dashboard --lang zh
```

终端和看板按同一套规则读取里程碑、任务清单与本地 AEL 报告。仅有清单也能使用。
空项目可以运行 `agent-spec init demo --lang zh`，或直接写一份 `tasks.md`。
总览中有 AEL 报告时，点击数量即可查看结论。读取失败时，点击错误数量可以定位报告。
终端读取到损坏的来源会提示路径并返回 2。看板保留可读内容，显示来源错误。

`status --format json` 仍然读取单个里程碑。脚本要读取全部来源时用 `status --dashboard --format json`。

要在一个入口查看本仓库和示例，请先按 `Ctrl+C` 停止上面的服务，再从 2.0 仓库根目录启动。

```bash
agent-spec status --dashboard --lang zh --port 8765 \
  --entry src/milestone/main.rs --example examples/pool
```

打开 `http://127.0.0.1:8765/`。默认显示真实工作区。左栏「示例」下的 `pool` 可以单独查看任务、架构和 AEL 保障。
点「返回工作区」回到原来的视图和筛选。示例里的受阻任务和证据缺口只影响示例本身。
用 `Ctrl+C` 退出。保留一个书签即可，换视图时无需再启动服务。

`--project DIR` 会把另一个项目计入工作区。`--example DIR` 把演示材料单列在左栏，两者都可以重复指定。
示例目录沿用常规清单和里程碑规则，另读取目录顶层的 `dashboard.json` 和 `ael.*.json`，忽略缓存的 AEL 报告。
例如，把几份最终报告分别命名为 `ael.complete.json` 和 `ael.partial.json`，放在同一个示例目录里，就能对照查看。
工作区和示例各自导出快照。命令行使用 `--output` 或 `--publish` 时要省略 `--example`。

看板监听项目文件、`.agent-spec/milestones/` 下的验收记录和 `.agent-spec/ael/` 下的报告。
收到通知后重新读取，页面可见时每 10 秒再核对一次。也可以点刷新按钮。
连接中断会显示上次读取时间和断开提示。只有在另一个终端主动运行 `verify` 才会更新测试证据。
如果改过 Rust 源码，先看证据是否过期，再决定是否复验。

| 用途 | 参数 |
| --- | --- |
| 指定主项目 | `--code DIR`，默认为当前目录 |
| 加入其他项目 | 重复 `--project DIR`，每个目录独立发现清单 |
| 单独查看示例 | 重复 `--example DIR`，JSON 输出中单列为 `examples`，不计入 `projects` |
| 补充任务文件 | 重复 `--tasks FILE`，相对于主项目根目录 |
| 指定主项目的 Rust 入口 | `--entry FILE`，相对于主项目根目录 |
| 保存单文件网页 | `--output FILE`，写到当前目录的指定路径，拒绝覆盖，`-` 表示标准输出 |
| 读取 AEL 报告 | `--ael-report FILE`，相对于主项目，可重复指定 |
| 准备发布 | `--publish --output FILE`，只带入指定的 AEL 报告，省略运行细节，来源错误时停止 |
| 给工具读取 | `--format json`，一次性输出 `schema`、`updated_at` 和 `projects` |

`--output`、`--format json` 和 `--port` 三选一。省略时在 `127.0.0.1` 的可用端口启动服务。
看板不接受单个里程碑 ID。只想在终端查一项时用 `status <id>`。

## 读取哪些文件

| 来源 | 默认发现路径 |
| --- | --- |
| agent-spec 里程碑 | `milestones/*.md` |
| 常规任务清单 | `tasks.md`、`TASKS.md`、`tasks/*.md` |
| Spec Kit 布局 | `specs/*/tasks.md` |
| OpenSpec 布局 | `openspec/changes/*/tasks.md`，跳过 `archive` |
| Kiro 布局 | `.kiro/specs/*/tasks.md` |

只读取这些位置和显式指定的文件。`--tasks` 不接受绝对路径、`..` 或指向其他文件的符号链接。
同一路径只读一次。清单按行识别复选框，支持嵌套列表，也支持 `*`、`+` 和有序列表。
围栏代码块及以 HTML 注释开头的注释块会跳过。父任务和子任务各算一项。
跨文件表达同一目标的两条记录也分别统计，请避免重复导出同一份计划。

## 如何理解进度和验收

| 看板阶段 | Markdown 任务 | 外部 JSON 状态 | 里程碑结果 |
| --- | --- | --- | --- |
| 待开发 | `[ ]` | `todo` | 无 |
| 开发中 | `[-]`、`[~]`、`[!]` 或 `[ ] [BLOCKED]` | `in_progress`、`blocked` | `fail` 需要修复 |
| 待验收 | `[?]` 或普通 `[x]` | `review`、`done` | `pending`、`skip`、`uncertain`、`stale` |
| 已通过 | `[x] [ACCEPTED]` | `accepted`，标为外部确认 | `pass` 或 `reviewed` |

总进度以任务和验收项的数量为分母。清单完成、外部确认、测试通过和人工确认各计一次。
里程碑里的人工复选框沿用[原有验收规则](../book/src/ch06-evidence.md)。
只有当前的测试证据可以显示「测试通过」。单独导入清单不会读取本机证据。

「需关注」包括受阻、测试失败、未执行、无法判定和证据过期。
来源读取失败时，页面提示错误并隐藏整体百分比。测试记录损坏时保留原验收项。
`--format json` 的读取错误保存在每个项目的 `issues` 中，架构解析错误单独放在 `architecture_error`。
查看进度的退出码不代表验收结论。

## AEL 保障视图

在上面的看板中选「示例」下的 `pool`，再选「AEL 保障」。两条主张和三种场景是演示数据。
先看每份报告顶部的 AEL 判定、已支持场景和关键缺口。在工作区中，`?view=ael&lang=zh` 可直接打开真实项目的保障视图。
展开一条主张，可以看到它要求满足的规则。AEL 把每条规则称为「验证义务」。
连接池示例中的「连接释放后允许重试」标识为 `release`。旧的 TLC 记录支持重试行为，但当前版本仍缺少并发场景的证据。
搜索「允许重试」、`release` 或 `Retry.tla` 都能定位这条规则。

在顶栏切换语言时，搜索词、筛选和已展开的检查会保留。点「查看报告原文」核对原始表述。
看板内置连接池和本仓库自举报告的双语说明。其他项目的规则直接显示报告中的 `property`。
相同标识可以有不同含义，改过的规则也会显示作者原文。切换语言不会改写证据或判定。

在 [agent-spec 的自举规格](../scripts/formal/system.k)中，`fresh` 要求下次查看状态时识别过期证据，
`skip` 要求跳过的测试不得计入通过数。看到 `skip` 旁边的「范围内已验证」，表示已验证这条计数规则。
另见[第 10 章的两个反例](../book/src/ch10-formal.md)。

在自己的项目中，按[验证指南](ael-evaluation.md)运行可信的 AEL。以下两条命令可以在不同终端运行。

```bash
agent-spec verify --ael "$AEL_BIN"
agent-spec status --dashboard --lang zh
```

- 默认逐项目查看 `.agent-spec/ael/latest.report.json` 和 `.agent-spec/ael/report.json`。
  第一份是 CLI 缓存，下一次验证开始时撤下前一次结果，完成评估后原子写入。首次结构检查就被阻止时没有新的评估缓存。
  第二份可放自行导出的报告。不会遍历历史目录或根据 `*.evidence.json`、`*.results.json` 推测结论。
- 可重复使用 `--ael-report FILE` 替换主项目的默认选择。接受项目内的最终 AEL JSON 和 `ael-delivery/1`。
  交付包中选中的主张标为「交付项」，覆盖数字和判定仍属于整份报告。路径规则与 `--tasks` 相同。
  离线页面用「打开文件」读取本地报告，也可以同时选择任务清单。
- 最新缓存会核对 Rust 输入指纹。输入变化后只展示历史结果。外部报告标为未核对本地输入。
  所有视图均保留 AEL 当时记录的证据时效。看板不会重新验证 AEL 规格、执行验证器或打开证据中引用的文件。
- 每份报告独立计数。AEL 判定采用报告的 `assurance.passed`，覆盖范围和里程碑进度分别展示。
  错误的索引、错配的交付版本和无效输入会出现在 `ael_issues`，可读的报告在 `ael_reports`。
  重新导出整个项目时包含这些报告，单独导出任务清单时移除报告。

## 按交付阶段查看任务

使用 `--roadmap` 按交付阶段分组。省略此选项时保留项目视图。
先停止上面的服务，再从仓库根目录试用[连接池路线图](../examples/pool/roadmap.json)。

```bash
agent-spec status --dashboard --lang zh --port 8765 --code examples/pool --roadmap roadmap.json
```

列表里只有一条任务 `pool.admit`。点开可以看到第八和第九个连接的验收条件，以及一项高峰期检查。
两个测试都通过后，任务进入待验收。将检查的 `status` 改为 `accepted` 表示负责人已确认。
必需测试失败、跳过、无法判定或过期时，任务回到「需关注」，原开发状态仍可在详情中查看。

### 配置关联

路线图是主项目内的 JSON 文件，路径限制与 `--tasks` 相同。使用 `version: 1` 和 `phases` 数组。
每个阶段提供唯一的 `id`、`title` 和整数 `order`，按数字从小到大显示。其余数组可省略。

- `tasks` 中每个任务有稳定的 `id`、阶段 `phase`、标题 `title`、开发状态 `status`。各类 ID 在同类中唯一，不能含空白。
- `requires` 中的每项指定 `milestone` 和 `key`。可用 `project` 限定主项目 `.`、子项目相对路径或外部项目的目录名。用 `--project` 加入其他项目。省略 `project` 时只匹配唯一的验收键。
- 顶层 `checks` 为每项人工检查声明 `id`、`title` 和 `status`。任务的 `checks` 按 ID 引用它们。状态取值见上表。
- `optional` 和 `optional_checks` 分别引用可选测试与人工检查，其结果不影响交付。错误或歧义引用会在任务上提示，修复关联后再判断交付。
- 没有必需证据的任务需要显式标为 `accepted`。带有必需证据的任务要等所有必需测试通过和人工检查确认。受阻的任务不能交付。

如果只要求人工检查，任务本身还要进入 `done`、`review` 或 `accepted` 才能交付。
这样，确认一项共享检查时，待开发和开发中的任务会保留原状态。

两个外部项目的目录同名时，`project` 无法区分它们。看板会提示歧义，调整 `--project` 顺序不会改变结果。
省略 `project` 时，如果某个项目、里程碑目录或对应的里程碑读取失败，看板会把任务标为「需关注」。
可以用 `project` 指定能正常读取的唯一来源。其他里程碑的读取错误不会影响这项关联。

### 沿用 Markdown 清单

每个任务对应一个唯一的验收键时，可以用阶段的 `source` 和顶层 `check_lists` 直接引用主项目已加载的清单。
未自动发现的清单需要用 `--tasks` 加入。下面的配置可替换示例中的路线图。

```json
{
  "version": 1,
  "phases": [{"id": "P0", "order": 0, "title": "容量", "source": "tasks/dev.md"}],
  "check_lists": ["tasks/qa.md"]
}
```

在 `tasks/dev.md` 中用 `里程碑/键` 作为任务 ID。移动里程碑到已选的其他包时保留这个 ID。

```markdown
- [-] capacity/eighth 允许第八个连接
- [ ] capacity/ninth 拒绝第九个连接
```

在 `tasks/qa.md` 中用检查 ID 开头，末尾列出关联任务。用空格或制表符分隔各个 `@任务ID`。
普通 `[x]` 只记录完成，明确确认时才写 `[x] [ACCEPTED]`。将 `[ ] [BLOCKED]` 或 `[x] [ACCEPTED]` 放在 ID 前面，任务和检查的 ID 都保持不变。

```markdown
- [ ] load 核对高峰期的监控记录 @capacity/eighth @capacity/ninth
```

两个任务共享这项检查，汇总只计一次。未关联的证据在全部阶段的「验收证据」中单列。
加上 `--format json` 可以读取 `roadmap.totals` 及各阶段的 `totals`，分别统计任务交付、测试通过和人工确认。
每个任务的 `requires` 和 `optional` 是本次快照内的 `roadmap.evidence` 数组下标，人工检查按 ID 查询 `roadmap.checks`。
原始项目数据保留在 `projects`。跨快照追踪任务请使用任务 ID。
只有主项目及 `--project` 选中的项目能为路线图提供证据。`--example` 中即使有同名的验收键也不会参与匹配。
选中一个阶段再导出，快照仍包含全部阶段和真实项目的源数据及报告。用 `--publish` 生成公开页面时，项目和路线图都会移除测试日志。

## 接入其他语言或 SDD 工具

让已有工具导出一个 JSON 文件即可。以下示例有一个待验收的任务和两个模块。
`test`、`source` 和 `detail` 用来回看外部记录。页面只展示这些文字。

```json
{
  "title": "登录流程",
  "tasks": [
    {
      "id": "T01",
      "text": "拒绝过期令牌",
      "status": "review",
      "test": "reject_expired_token",
      "source": "tests/login.py:42",
      "detail": "等待评审刷新令牌的边界条件。"
    }
  ],
  "modules": [
    {"name": "Web", "depends_on": ["API"]},
    {"name": "API"}
  ]
}
```

必填字段为非空 `title`、`tasks` 数组和每个任务的 `text`、`status`。
如提供 `id`，同一份清单内应唯一。`modules` 可省略，依赖只能指向该清单里声明的模块。
单独导入模块时提供空的 `tasks` 数组。可参考[完整清单示例](../examples/pool/dashboard.json)。
示例中的发布任务和依赖为演示数据。

```bash
target/debug/agent-spec status --dashboard --code examples/pool \
  --tasks dashboard.json --output target/pool-progress.html
```

Rust 默认从 `src/lib.rs` 和 `src/main.rs` 读取直接声明的模块。
虚线表示声明，实线表示同级模块中显式的 `use crate::…` 或 `use super::…` 导入。
每个入口最多展示 128 个直接模块。宏展开、条件编译的实际选择、间接调用和自定义 `#[path]` 文件内的导入不在这张图的范围内。
需要进一步追踪调用方时，可以按需使用 [Rust Atlas](../crates/rust-atlas/README.md)。

## 分享前检查范围

实时页面的「导出快照」保留左栏所选项目或清单及项目架构。启用路线图时，即使选中单个阶段也会导出全部阶段和全部项目的原始数据。搜索和状态筛选只影响显示。
HTML 内嵌任务正文、引用、测试位置和已有的失败摘要，可能包含业务信息。
分享前请核对内容。本机服务只绑定回环地址，无身份认证，适合在个人开发机上使用。

要自动发布到 GitHub Pages 或 GitCode，请按[发布指南](dashboard-publishing.md)配置。
普通离线快照包含更多调试信息。流水线用 `--publish`，排除运行日志和未选择的 AEL 报告。
