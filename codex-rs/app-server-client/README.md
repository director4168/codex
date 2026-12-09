<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-app-server-client

供对话式命令行界面（CLI）使用的共享进程内（in-process）app-server 客户端：

- `codex-exec`
- `codex-tui`

## 用途

此程序包（crate）集中管理进程内 `codex-app-server` 运行时（runtime）的启动和生命周期，使 CLI 客户端无需重复实现以下功能：

- app-server 引导（bootstrap）和初始化握手（initialize handshake）
- 内存中的请求/事件传输连接
- 围绕调用方提供的启动身份（startup identity）进行生命周期编排
- 优雅关闭（graceful shutdown）行为

## 启动身份

调用方在启动外观接口（facade）时，显式传入 app-server 的 `SessionSource` 和初始化时使用的 `client_info.name`。

这样可以使线程元数据（thread metadata）（例如 `thread/list` 和 `thread/read` 中的元数据）与发起操作的运行时保持一致，而不必将 TUI/exec 专属策略固化到共享客户端层中。

## 传输模型

进程内路径使用类型化通道（typed channels）：

- 客户端 -> 服务器：`ClientRequest` / `ClientNotification`
- 服务器 -> 客户端：`InProcessServerEvent`
  - `ServerRequest`
  - `ServerNotification`
  - `LegacyNotification`

外部传输边界（stdio/websocket）仍使用 JSON 序列化（serialization），但进程内热路径（hot path）采用类型化传输。

在内部，类型化请求仍通过 JSON-RPC 结果封装（result envelope）接收 app-server 响应。这是有意为之：进程内路径旨在移除进程边界的同时保留 app-server 的语义，而不是引入第二套响应契约（response contract）。

## 引导行为

客户端外观接口启动的是已完成初始化的进程内运行时，但线程引导仍遵循正常的 app-server 流程：

- 调用方发送 `thread/start` 或 `thread/resume`
- app-server 立即返回类型化响应
- 更丰富的会话元数据可能稍后以 `SessionConfigured` 旧版事件（legacy event）的形式到达

因此，TUI 和 exec 等交互界面可能需要一个短暂的引导阶段，以便将启动响应数据与后续事件进行协调。

## 背压与关闭

- 命令队列和嵌入式运行时保持有界，默认使用 `DEFAULT_IN_PROCESS_CHANNEL_CAPACITY`。
- 外观接口的本地消费者事件队列无界，并保持通知顺序。这使工作线程能够在调用方等待请求完成期间持续从有界运行时中取出事件，防止未读通知阻塞该请求的响应。
- `shutdown()` 执行有时间限制的优雅关闭，超时后则强制中止。