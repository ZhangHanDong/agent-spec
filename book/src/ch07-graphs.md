# 两张图回答两个问题

> **定位** 想快速看进度或了解代码布局时阅读。准备好第 1 章的副本即可，无需安装 Atlas。
> [互动练习 · 沿任务图追查第 9 个连接为什么失败](../../docs/learn.html?lang=zh&case=ninth-fails#graph)

评审会的第一个问题通常是「还有哪一项没通过」。接着，负责修复的人会问「先打开哪个文件」。
两种问题需要的图不同。默认 CLI 可以直接把结果输出为 Mermaid，放进支持这种图的 Markdown 文档即可查看。

## 哪项承诺失效了

```bash
target/debug/agent-spec graph capacity --code "$pool"
```

图的根节点是里程碑，下面每个节点是一条验收项。以下是[第 1 章](ch01-first-run.md)引入错误后、恢复实现之前的实际输出。
如果你已经修好了代码，看到的应是两项通过。

```mermaid
flowchart LR
    N0["failed｜Pool capacity"]
    style N0 fill:#FFF0EC,stroke:#B64832,color:#742716
    N1["pass｜Admit the eighth connection."]
    style N1 fill:#EAF8F1,stroke:#348265,color:#124B3D
    N2["fail｜Reject the ninth connection."]
    style N2 fill:#FFF0EC,stroke:#B64832,color:#742716
    N0 --> N1
    N0 --> N2
```

这里的分支表示一个目标有两条验收项，不涉及执行顺序。每个节点还写了状态，黑白打印也能看清。
刚刚编辑过代码又没有复验时，两条边界都可能显示 `stale`。

## 从哪个文件读起

```bash
target/debug/agent-spec graph capacity --kind architecture --code "$pool"
target/debug/agent-spec graph --kind architecture --entry src/milestone/main.rs
```

第一条命令在修复后的副本里画出下图。第二条命令回到 agent-spec 仓库，指定默认 CLI 的入口，
可以看到 `bindings`、`evidence`、`runner` 等直接声明的模块。

```mermaid
flowchart LR
    N0["verified｜Pool capacity"]
    style N0 fill:#EAF8F1,stroke:#348265,color:#124B3D
    N1["src/lib.rs"]
    N2["src/lib.rs"]
    N3["tests"]
    N0 -.-> N1
    N2 --> N3
```

图里两次出现 `src/lib.rs`。虚线指向当前记录提到的测试文件，实线表示入口文件声明了 `tests` 模块。
两个节点在这里恰好指向同一个文件。若只关心模块声明，省去 `capacity` 即可。

默认入口是包内存在的 `src/lib.rs` 和 `src/main.rs`。每个入口最多展开 12 个直接模块，多出的会标出数量。
它只读语法，带条件的模块也可能出现。要找谁调用了 `admits`，先从源码着手，有必要再读[第 8 章](ch08-atlas.md)。

想沿着导入关系继续读，可以在[第 6 章的实时看板](ch06-evidence.md#同时跟进多个里程碑)里选当前仓库，打开「架构」，选择 `runner`。
右侧能看到它显式导入的同级模块，例如 `bindings`。这里虚线表示模块声明，实线表示直接导入。
看板每个 Rust 入口最多展示 128 个直接模块，其他语言的项目可以通过 JSON 清单提供模块依赖。

**版本说明** agent-spec 2.0.0-rc.3。两种关系分别见 `src/milestone/graph.rs` 的 `tasks` 和 `architecture`。`Graph::mermaid` 会缩短长标签，完整文本可用 `--format json` 读取。
