# 把验收项绑到真实测试

> **定位** 手里已有[第 2 章的里程碑](ch02-milestone.md)，现在要让 `verify` 找到正确的 Rust 测试。
> [互动练习 · 试着删掉注释、忽略测试或重复绑定](../../docs/learn.html?lang=zh#binding)

`ninth` 是验收项的名字。Rust 函数叫 `refuses_ninth`。两者靠一行注释关联，这样就能单独改进测试名称和实现。
下面是示例项目完整的 `src/lib.rs`。请留意传给函数的两个数字。

```rust
/// Whether a pool with this many active connections can accept one more.
pub fn admits(active: u32) -> bool {
    active < 8
}

#[cfg(test)]
mod tests {
    use super::admits;

    // @spec: capacity/eighth
    #[test]
    fn admits_eighth() {
        let allowed = admits(7);
        assert!(allowed);
    }

    // @spec: capacity/ninth
    #[test]
    fn refuses_ninth() {
        let allowed = admits(8);
        assert!(!allowed);
    }
}
```

## 从一行注释到一次执行

把 `// @spec: capacity/ninth` 放在测试上方。斜杠左侧来自文件名，右侧来自验收项的键。
已有 8 个连接时调用 `admits(8)`，第 9 个连接能否进入取决于这次调用。

```mermaid
flowchart TD
    K["capacity/ninth"] --> M["查找测试注释"]
    M --> C["从 Cargo 目标追踪模块声明"]
    C --> N["库测试 tests::refuses_ninth"]
    N --> X["用完整名字精确运行"]
    X --> V["记录实际结果"]
```

CLI 读取 Cargo 元数据，沿已声明的模块查找测试，并按目标和完整测试名组织执行。
同一个包里可以有两个叫 `refuses_ninth` 的函数，模块路径不同就能区分。把带注释的函数复制到未声明的文件里，不能让它参加验收。

一个键只绑定一个测试。若两项确实共享同一个场景，可以在同一个测试上方各写一行标记。
这时一次执行能为两项提供结果。若需要区分哪一个承诺失效，像连接池这样拆成两个测试更容易定位。

在自己的项目根目录运行 `agent-spec verify capacity`。如果两项自动检查通过，另有一项人工复核尚未完成，整体仍为 `pending`。

## 找不到测试时查什么

| 观察 | 优先检查 |
| --- | --- |
| `skip`，找不到绑定 | 核对文件名、键和注释中的空格。确认文件属于可编译目标。 |
| `skip`，测试被忽略或没有运行 | 查 `#[ignore]`、条件编译和测试发现结果。 |
| `uncertain`，绑定有冲突 | 检查同一个键是否被写在两个函数上，或同名声明无法区分。 |
| `uncertain`，Cargo 未给出完整结果 | 先在同一个包编译测试，读取第一条构建错误。 |

优先使用普通 Cargo 包下的 `src/lib.rs`、`src/main.rs` 或 `tests/名称.rs`。
工作区的虚拟根目录可能没有自己的包，`--code` 应指向声明测试的包。
遇到宏生成的名字、自定义测试框架或复杂的模块路径，先确认真实测试能被发现，再决定是否需要独立运行器。

**版本说明** agent-spec 2.0.0-rc.1。`src/milestone/bindings.rs` 的 `resolve` 和 `Modules::items` 负责定位，`src/milestone/runner.rs` 的 `execute` 负责执行。
