<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-api

基于 `codex-client` 中的通用传输层（generic transport）构建的 Codex/OpenAI 应用程序编程接口（API）类型化客户端（typed clients）。

- 提供 Responses 及相关 Codex API 的请求/响应模型（request/response models）和请求构建器（request builders）。
- 负责提供方配置（provider configuration，包括基础 URL、请求头、查询参数）、认证请求头注入（auth header injection）、重试调优和流空闲设置（stream idle settings）。
- 将服务器发送事件（SSE）流解析为 `ResponseEvent`/`ResponseStream`，包括速率限制快照（rate-limit snapshots）和 API 特定的错误映射。
- 作为供 `codex-core` 使用的传输协议层（wire-level layer）；更高层负责认证刷新和业务逻辑。

## 核心接口

此 Rust 包（crate）的公共接口刻意保持精简且统一：

- **Responses 端点（endpoint）**

  - 输入：
    - `ResponsesApiRequest` 用于请求体（`model`、`input`、`tools`、`parallel_tool_calls`、推理/文本控制项）。
    - `ResponsesOptions` 用于传输层/请求头相关设置（`conversation_id`、`session_source`、`extra_headers`、`compression`、`turn_state`）。
  - 输出：由 `ResponseEvent` 组成的 `ResponseStream`（两者均从 `common` 重新导出）。

- **记忆摘要端点**
  - 输入：`MemorySummarizeInput`（重新导出为 `codex_api::MemorySummarizeInput`）：
    - `model: String`。
    - `raw_memories: Vec<RawMemory>`（序列化为 `traces`，以保持传输协议兼容性）。
      - `RawMemory` 包含 `id`、`metadata.source_path` 和规范化的 `items`。
    - `reasoning: Option<Reasoning>`。
  - 输出：`Vec<MemorySummarizeOutput>`。
  - `MemoriesClient::summarize_input(&MemorySummarizeInput, extra_headers)` 封装了 JSON 编码以及重试/遥测（telemetry）机制的接入。

所有超文本传输协议（HTTP）细节（URL、请求头、重试/退避策略、SSE 分帧）均封装在 `codex-api` 和 `codex-client` 中。调用方使用协议类型构造提示词（prompts）/输入，并处理由 `ResponseEvent` 组成的类型化流或其他端点特定的响应值。