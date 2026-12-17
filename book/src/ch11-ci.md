# 在 CI 中复用同一次结果

> **定位** 本地已能验收，现在要让评审者在持续集成（CI）里看到失败原因。先了解[报告和过期结果](ch06-evidence.md)。

有时流水线最后一步打印了一份漂亮的报告，整个任务也显示成功，报告里却有失败项。
原因可能很简单。`verify` 返回了 1，后面的 `report` 成功读取结果，返回了 0。脚本只保留了最后一个命令的退出码。

## 保留第一次验证的结论

下面是一个在 agent-spec 仓库根目录可运行的 Bash 脚本。它调用一次 `verify`，即使某项失败也继续尝试生成报告。
如果验证本身出现输入或运行错误，直接保留错误并停止，避免把更早的记录当成本次报告。

```bash
set -eu
cli=target/debug/agent-spec
project=examples/pool
result=0
"$cli" verify capacity --code "$project" || result=$?
if [ "$result" -gt 1 ]; then
  exit "$result"
fi
"$cli" report capacity --code "$project"
"$cli" graph capacity --code "$project"
exit "$result"
```

验证不通过时，脚本最后仍返回 1。读取报告或绘图本身报错时，`set -e` 也会让任务失败。
若要在本地试验，请保存为单独的脚本再运行，避免末尾的 `exit` 关闭交互终端。

```mermaid
flowchart TD
    V["verify 一次"] -->|0 或 1| J["本地验收记录"]
    V -->|输入或运行错误| E["保留错误并停止"]
    J --> R["report 给评审者"]
    J --> G["graph 给任务摘要"]
    R --> F["保留验证退出码"]
    G --> F
```

## 结果属于哪次运行

让验证、报告和图使用同一工作目录、同一个包和同一构建环境。若把步骤分到不同机器，新的工作目录默认没有原来的记录。
只需要让人阅读时，可以直接保存本次生成的报告和图。需要机器继续处理时，保存同次 `verify --format json` 的输出。

把 `.agent-spec/milestones/` 加入项目的 Git 忽略规则，提交里程碑、相关代码与测试。
日常验收关注这次变更可能破坏的承诺。团队仍可另跑整个工作区的回归测试，或保留既有的合同检查。
在评审摘要中分开说明这几项结果，避免两项边界通过被读成所有构建都通过。

**版本说明** agent-spec 2.0.0-rc.2。退出码分支见 `src/milestone/main.rs` 的 `run`。本仓库的 `.github/workflows/contract-guard.yml` 用独立步骤展示 `milestone-core` 的报告和图。
