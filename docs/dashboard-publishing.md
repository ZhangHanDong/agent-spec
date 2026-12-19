# 自动发布项目看板

把模板放进使用 agent-spec 的**业务项目**。每次推送到 `main` 或手动运行时，流水线会读取这个项目的任务和已有证据，生成可独立打开的 `index.html`。不需要常驻服务。请根据项目修改分支名。

| 目标 | 要复制的文件 | 放到业务项目的位置 |
| --- | --- | --- |
| GitHub Pages | [GitHub 工作流](../examples/dashboard/github-pages.yml) | `.github/workflows/agent-spec-dashboard.yml` |
| GitCode 流水线制品和独立站点 | [GitCode 工作流](../examples/dashboard/gitcode.yml) | `.gitcode/workflows/agent-spec-dashboard.yml` |

两套模板都从指定的 agent-spec 源码构建 CLI，业务项目可以只有 Markdown 或 JSON。
首次使用请核对所选提交包含 [action.yml](../action.yml) 和 [生成脚本](../scripts/build-dashboard.sh)。
GitHub 和 GitCode 模板固定在正式版 `v2.0.0`。GitHub 工作流也可以写
`uses: ZhangHanDong/agent-spec@v2`，跟进 2.x 的稳定版本。
若项目要求不可变引用，请把 GitHub 的 `@v2.0.0` 和 GitCode 的 `AGENT_SPEC_REF` 固定到同一个经审核的完整提交号。
GitCode 可以将 `AGENT_SPEC_REPO` 换成可访问的同版本镜像。

## 直接使用接入包

也可以从官网「如何自动发布自己项目的看板？」下载对应的 ZIP，或在 agent-spec 源码根目录生成两份接入包。

```bash
python3 scripts/package-dashboard.py
ls target/agent-spec-dashboard-*.zip
```

把选中的 ZIP 解压到业务项目根目录。下列命令只需执行其中一条。`-n` 保留已有文件，若有重名请先核对版本。

```bash
unzip -n /path/to/agent-spec-dashboard-github.zip
unzip -n /path/to/agent-spec-dashboard-gitcode.zip
```

包内的模板已切换到本地源码。请把新增的工作流和同级 `actions/agent-spec/` 目录一起提交，
包括隐藏的 `.github/` 或 `.gitcode/` 前缀。建议先用 `git status --short --untracked-files=all` 检查范围。
流水线不需要从 GitHub 拉取 agent-spec，首次编译仍需从 Cargo 仓库或缓存取得依赖。
更新时，请同步更换工作流和配套源码，再恢复项目自己的输入设置。

## 先预览会发布的内容

在 agent-spec 源码根目录试跑以下命令。真实项目把 `--code` 换成自己的目录，按需移除可选文件。
输出路径必须是新文件。打开生成的页面，在地址末尾加 `?view=ael&lang=zh` 可直达 AEL 保障视图。

```bash
cargo build --locked --bin agent-spec
target/debug/agent-spec status --dashboard --publish --lang zh \
  --code examples/pool --tasks dashboard.json \
  --ael-report ael.sample.json --output target/pool-site.html
```

- 发布内容包括[默认发现的任务和里程碑](dashboard.md)、目标、状态、项目名、模块图、测试名和相对路径。
  指定报告后还会包含主张、验证义务、场景、验证器、证据提供方和报告指纹。交付包中未选作交付项的主张也在报告内。
- 发布模式省略里程碑引用、失败日志、任务 `detail`、AEL 诊断文本、证据文件路径和复核人。不会自动选取任何本地 AEL 文件。
  请检查保留下来的描述、文件名和标识符。项目资料不适合公开时，使用受控的制品下载或内部站点。
- 发布目录只有 `index.html`。模板不会上传源码目录、原始报告或 `.agent-spec/`。页面不请求本机的 `/data.json`。
  搜索、筛选、切换语言和导入文件在浏览器内完成。筛选不删除页面内嵌的数据。
- 没有数据或来源读取失败时，生成命令会报错。比如指定的报告不存在、任务文件格式错误、架构解析失败。
  这样不会用残缺的网页替换先前部署。

## GitHub Pages

1. 在业务仓库的 **Settings → Pages → Build and deployment → Source** 选择 **GitHub Actions**。
2. 复制上表的工作流。默认从仓库根目录读取，中文显示。需要额外数据时，在 `id: dashboard` 对应的 `with` 中设置下表的输入。
3. 推送到目标分支，或在 **Actions → Project dashboard** 手动运行。打开 `github-pages` 环境返回的站点地址。
   构建作业只有仓库读取权限，部署作业单独使用 `pages: write` 和 `id-token: write`。

**已有官网的仓库请复用原来的部署作业。** 新建第二条整站部署流程会替换同一站点。
可以把下列步骤放在构建官网之后、上传 Pages 制品之前。这里假设官网目录为 `public/`。

```yaml
- uses: ZhangHanDong/agent-spec@v2.0.0
  id: dashboard
  with:
    lang: zh
- name: Include the dashboard in the existing site
  env:
    DASHBOARD: ${{ steps.dashboard.outputs.path }}
  run: |
    mkdir -p public/dashboard
    cp "$DASHBOARD/index.html" public/dashboard/index.html
```

看板随后位于原站点的 `dashboard/` 子路径。仅需离线文件时，可把输出 `path` 交给 `actions/upload-artifact`。
完整的 Pages 部署步骤见 [GitHub 自定义工作流说明](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages)。

## GitCode

1. 在业务仓库开通 [GitCode 流水线](https://docs.gitcode.com/docs/help/home/org_project/pipeline/quick-start/)，复制上表模板。
   构建需要 Bash、Git 和 Rust stable。自托管 Runner 还需能拉取 agent-spec 源码和 Cargo 锁定的依赖。
2. 推送或手动运行后，从[流水线制品](https://docs.gitcode.com/docs/help/home/org_project/pipeline/writing-pipelines/upload-download-artifacts/)下载
   `agent-spec-dashboard`。解压后打开 `index.html`。单独的 `agent-spec-checks` 保存构建版本和验收状态。
   无需站点令牌即可使用下载模式。
3. 需要在线浏览时，准备一个**独立的** GitCode 站点仓库，初始化目标分支，并配置静态托管从该分支根目录读取 `index.html`。
   可选用支持 Git 推送的 [Static Space](https://docs.gitcode.com/docs/help/home/ai-community/ai-space/)，按其要求配置并激活。
   普通代码仓库能保存 HTML 文件，在线地址由所选的静态托管服务提供。
4. 在业务项目的流水线设置添加下表变量。启用推送前，确认只有受信任的分支和人员能使用部署凭据。

| 类型 | 名称 | 说明 |
| --- | --- | --- |
| 变量 | `DASHBOARD_SITE_URL` | 独立站点的 HTTPS 克隆地址，如 `https://gitcode.com/team/project-site.git`。留空时仅保留制品 |
| 变量 | `DASHBOARD_SITE_BRANCH` | 已有站点分支，默认 `main` |
| 密钥 | `DASHBOARD_SITE_USER` | 有权限更新站点的账户 |
| 密钥 | `DASHBOARD_SITE_TOKEN` | 仅授予目标仓库所需写权限的令牌。请勿放进克隆地址或提交到 YAML |

[发布脚本](../scripts/publish-gitcode-dashboard.sh)只修改根目录的 `index.html`。已有同名文件会更新。
其他文件和 Space 配置保留，内容相同不产生提交。推送使用快进更新，分支并发变更时请重新运行。
凭据只传给发布步骤，不会传给测试或构建命令。

## 项目输入与验收状态

| GitHub Action 输入 | GitCode 构建步骤的环境变量 | 用途 |
| --- | --- | --- |
| `root` | `DASHBOARD_ROOT` | 工作区内的项目目录，默认 `.` |
| `lang` | `DASHBOARD_LANG` | `zh` 或 `en` |
| `tasks` | `DASHBOARD_TASKS` | 额外的 Markdown 或 JSON 清单，每行一个相对于项目的路径 |
| `roadmap` | `DASHBOARD_ROADMAP` | 按交付阶段显示任务，指定项目内的[路线图 JSON](dashboard.md#按交付阶段查看任务) |
| `entry` | `DASHBOARD_ENTRY` | Rust 模块图入口，相对于项目 |
| `ael-report` | `DASHBOARD_AEL_REPORTS` | 项目内的最终 AEL 报告或 `ael-delivery/1`，每行一个路径 |
| `verify` | `DASHBOARD_VERIFY` | 要实际验收的里程碑 ID，每行一个。会运行项目测试 |
| `ael-bin` | `DASHBOARD_AEL_BIN` | Runner 上可信 AEL 程序的路径。执行 `verify --ael` 并选取新报告 |

默认不会执行项目测试。新检出的仓库通常还没有本地验收记录。需要真实的里程碑结果时，请显式填写 `verify`，
并在前置步骤中准备项目依赖。需要额外证据提供方时，在受信任的步骤运行[项目自己的验证流程](ael-evaluation.md)，
将最终报告放在项目目录内，用 `ael-report` 指定它。保留该步骤自身的退出状态。
上传已有报告只展示其当时的判定，不能证明当前提交已通过。

Action 的 `path` 输出指向独立站点目录。`verification` 只记录本次明确请求的检查，取值为
`skipped`、`passed` 或 `failed`。验收返回普通未通过且有可读结果时，两套模板先发布页面，再将流水线标记为失败。
验证工具异常、结构检查阻止运行或没有有效报告时，构建停止。不要把 HTML 生成成功当成验收通过。
