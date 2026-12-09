<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-tools

`codex-tools` 是一个共享支持包（crate），用于在 `codex-core` 之外构建、适配和执行
模型可见的工具。

目前，此包负责承载面向宿主（host）的工具模型和辅助功能，这些内容已不再
需要放在 `core/src/tools/spec.rs` 或 `core/src/client_common.rs` 中：

- 聚合宿主模型，例如 `ToolSpec`、`ConfiguredToolSpec`、
  `LoadableToolSpec`、`ResponsesApiNamespace` 和
  `ResponsesApiNamespaceTool`
- 组装工具集时使用的宿主发现模型，包括
  可发现工具模型和请求安装插件的辅助功能
- 宿主适配器（adapter），例如模式清理（schema sanitization）、MCP/动态工具转换、代码模式（code-mode）
  增强以及图像细节级别归一化
- 共享的可执行工具契约（contract），例如 `ToolExecutor`、`ToolCall` 和
  `ToolOutput`

这次提取是一个更长期迁移过程的第一步。目标并不是
一次性将整个 `core/src/tools` 移入此包。相反，计划是
以便于审查的增量逐步剥离可复用部分，同时将
对兼容性敏感的编排（orchestration）保留在 `codex-core` 中，直到周边
边界准备就绪。

## 愿景

随着时间推移，此包应当承载由多个使用方共享的
宿主侧工具机制，例如：

- 宿主可见的聚合工具模型
- 工具集规划和发现辅助功能
- 将 MCP 和动态工具适配为 Responses API 格式的功能
- 不依赖 `codex-core` 的代码模式兼容垫片（compatibility shim）
- 多个包需要的其他职责范围明确的宿主实用功能

相应的非目标同样重要：

- 不要过早将 `codex-core` 的编排移到这里
- 不要将 `Session` / `TurnContext` / 审批流程 / 运行时执行
  逻辑引入此包，除非已先将这些依赖拆分为
  稳定的共享接口
- 不要让此包变成无关辅助代码的大杂烩

## 迁移方法

预期的迁移方式如下：

1. 将由扩展负责的可执行工具编写功能保留在 `codex-extension-api` 中。
2. 当宿主侧规划/适配辅助功能不再需要与 `codex-core`
   保持耦合时，将其移到这里。
3. 在更新下游调用点期间，将对兼容性敏感的适配器保留在 `codex-core` 中。
4. 只有在包边界清晰且可独立测试后，才提取更高层的宿主基础设施。

## 包约定

此包从一开始就应采用比 `core/src/tools` 更严格的结构，以便
始终易于扩展：

- `src/lib.rs` 应始终仅包含导出。
- 业务逻辑应放在 `foo.rs` 这样的具名模块文件中。
- `foo.rs` 的单元测试应放在同级的 `foo_tests.rs` 中。
- 实现文件应通过以下方式接入测试：

```rust
#[cfg(test)]
#[path = "foo_tests.rs"]
mod tests;
```

如果此包开始积累需要依赖 `codex-core` 运行时状态的代码，
这就意味着应先重新审视提取边界，再继续向这里添加
更多内容。