# 一份规格完成里程碑验收

## 目标

让项目只写一份 Markdown 就能说明交付目标、验证关键承诺、查看进度与架构。

## 验收

- `minimal` 初始化只建三段规格，保留已有文件。
- `cli` 默认帮助只列五条命令。
- `standalone` 默认构建不引入 Atlas 或代码图提供器。
- `once` 共用测试只跑一次，读报告时不重跑。
- `readable` 读报告就能看到原始目标、未完成的验收项和下一步，展开可核对测试。
- `no-false-pass` 缺失、忽略、冲突或构建失败均不通过。
- `identity` 只接受实际编译目标中声明的测试。
- `fresh` 规格、源码或依赖变动后旧结果失效。
- `graphs` 不建索引也能画出任务图和模块图。
- `ael` 直接用 AEL 验收，共用测试只跑一次。
- `producer` 显式接入外部验证时，由 AEL 合并同一版本的测试和验证证据。

## 相关文档

- [使用指南](../README.md)
- [设计和实测反例](../docs/2026-12-14-milestone-spec.md)
- [用本地 AEL 分支验收](../docs/ael-evaluation.md)
- [用 TLA+ 和 Lean 检查关键规则](../docs/formal-verification.md)
