<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-client

在 `codex-http-client` 之上构建的高层请求策略（request policy），不包含任何 Codex/OpenAI API 专用逻辑。

- 提供重试工具（retry utilities）（`RetryPolicy`、`RetryOn`、`run_with_retry`、`backoff`），供调用方接入单次调用（unary call）和流式调用（streaming call）。
- 提供 `sse_stream` 辅助函数，将字节流（byte stream）转换为原始的服务器发送事件（SSE）`data:` 帧，并支持空闲超时（idle timeout）和向上暴露流错误。
- 定义供高层客户端使用的请求遥测回调（request telemetry callback）。
- 暂时重新导出底层 HTTP 类型，以便使用方逐步迁移到 `codex-http-client`。