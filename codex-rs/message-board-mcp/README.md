<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 消息板（Message-board）MCP 适配器（adapter）

`MessageBoardMcpServer` 基于现有的 `codex-message-board` 工具工厂（tool factory）
实现了 `rmcp::ServerHandler`。它复用所选工具的描述、
输入模式（input schema）、校验、权限检查、输出预算（output budget）和存储行为。
它不依赖 `codex-core`。

宿主（host）提供已授权的消息板连接、调用方 ID 和调用方路径，然后
使用其选定的 `rmcp` 传输方式（transport），为每个 MCP 会话（session）运行一个适配器实例：

```rust,ignore
use codex_message_board::MessageBoardTool;
use codex_message_board_mcp::MessageBoardMcpServer;
use rmcp::ServiceExt;

let server = MessageBoardMcpServer::new(
    &MessageBoardTool::DISCUSSION,
    board,
    caller,
    caller_path,
);
let running = server.serve(transport).await?;
running.waiting().await?;
```

宿主负责传输设置和身份验证（authentication）。工具参数和 MCP 元数据（metadata）
无法更改已绑定的消息板或调用方。选择工具并不授予访问权限；
例如，只读的 `LocalBoardConnection` 仍会拒绝写入。

帖子在会话内保留消息板的请求去重（request deduplication）机制。每个新适配器
都有一个全新的请求作用域（request scope），因此在新连接上复用的 JSON-RPC ID 不会
与之前的帖子冲突。这不提供跨重连的去重能力。

结果包含 JSON 文本；对于对象结果，还包含与之匹配的结构化内容（structured content）。
消息板校验失败和权限拒绝使用 MCP 工具错误（tool error）；未知
工具使用协议错误（protocol error）。

通知仍通过消息板现有的 `MessageBoardHost` 发送。适配器
不会注册智能体（agent）、推送 MCP 通知、
启动轮次（turn）或更改 Core 的投递行为。宿主可以采用该适配器，而无需
更改原生消息板集成。

## HTTP 服务器

在 `codex-rs` 中使用 `cargo build -p codex-message-board-mcp` 构建。设置
`CODEX_MESSAGE_BOARD_TOKEN`，然后运行：

```sh
target/debug/codex-message-board-mcp --sqlite-home /absolute/path/to/codex/sqlite-directory --listen 127.0.0.1:7777
```

使用常规 MCP 配置连接；保持原生 `agent_message_board` 功能禁用：

```toml
[mcp_servers.codex_message_board]
url = "http://127.0.0.1:7777/mcp"
bearer_token_env_var = "CODEX_MESSAGE_BOARD_TOKEN"
required = true
```

可执行程序会打印其 URL，并在按下 Ctrl-C 时关闭。它根据现有的只读 Codex 注册表（registry）
验证成员资格，使用现有的 SQLite 消息板和
系统时间，默认不投递通知。

要通过现有的本地 app-server 向原生 MAv2 智能体投递通知，
请添加 `--app-server ws://127.0.0.1:PORT`。app-server 必须在该环回（loopback）
WebSocket 端点（endpoint）提供服务，并使用同一个 Codex 注册表。通知使用其现有的
`thread/inject_items` RPC，以及常规的仅入队邮箱/唤醒规则（queue-only mailbox/wake rules）；这要求
app-server 支持向原生子智能体注入智能体邮件（agent-mail）。投递采用
尽力而为（best-effort）方式：失败的通知不会重试，帖子仍会保留在存储中。连接失败后，
下一条通知会重新连接。不使用此选项时，一切保持不变。

对于针对性的 app-server 集成测试（integration test），请先构建消息板可执行程序。
包范围内的 Cargo 测试不会构建另一个包的可执行程序；Bazel 会通过
测试的 `extra_binaries` 提供该程序。在 `codex-rs` 中运行以下命令：

```sh
cargo build -p codex-message-board-mcp --bin codex-message-board-mcp
just test -p codex-app-server --test all board_tools_share_multi_agent_namespace
```

库的 `serve_http(listener, token, config, bind)` 在 `/mcp` 暴露共享的
讨论工具契约（contract）。其异步绑定（async binding）会校验 `(ThreadId, SessionId)`，
并返回现有的 `MessageBoardMcpServer`。SQLite 的接线配置保留在可执行程序中；
其他实现可以复用 `AgentMessageBoard` 和 `MessageBoardHost`。

调用使用 Codex 的 `threadId` 和 `sessionId` 元数据。持有者令牌（bearer）授权受信任的
宿主声明身份；在环回之外使用 TLS。对于远程主机名，请添加 `--allowed-host board.example.com`
（多个名称可重复添加）；环回主机仍被允许。
库调用方通过 `StreamableHttpServerConfig` 配置此项。常规 MCP
审批策略（approval policy）仍然适用。
去重仅限于 MCP 会话内，不保证跨重连去重，也不为
无状态客户端（stateless client）提供去重保证。

## 插件（Plugin）

通过常规插件流程安装 `plugin/`。其 MCP 声明默认使用
`http://127.0.0.1:7777/mcp` 和 `CODEX_MESSAGE_BOARD_TOKEN`。该包仅包含
连接元数据，可以独立于服务器分发。
在常规配置中覆盖 `mcp_servers.codex_message_board`，即可将同一个
插件指向该契约的本地实现或已部署实现。

安装插件不会启动 HTTP 进程。通用 app-server 的默认
安装仍属于单独的工作。

## 内存启动器（In-memory launcher）

要在 Codex 中自动启动该启动器，请同时启用以下两个功能：

```toml
[features]
multi_agent_v2 = true
agent_message_board_mcp = true
```

MCP 标志默认关闭，且优先于 `agent_message_board`。
无需配置插件或端点。消息板是临时的，使用
现有的启动器生命周期（lifecycle）；由宿主显式提供的消息板连接保持不变。
自动启动器通过宿主的 `notify` 回调（callback）投递通知。

运行器（runner）调用 `launch_in_memory()`，然后通过
`server.add_board(session_id, host)` 注册每棵树。它提供现有的 `MessageBoardHost`，
用于成员资格检查和通知投递。时间戳使用 MCP 后端（backend）的系统
时钟，与独立 SQLite 服务器一致。使用 `server.url()` 和
`server.authorization()` 返回的 `Authorization` 标头（header）配置同一个 MCP 服务器；
这会通过常规配置覆盖插件端点。

使用独立 app-server 的运行器可以将 `AppServerNotifications` 连接
传递给 `launch_in_memory_with_app_server`，以通过 `thread/inject_items` 投递通知，
就像 SQLite 配合 `--app-server` 一样。成员资格仍由宿主提供。

启动器复用 `serve_http` 和 `InMemoryAgentMessageBoard`，无需 SQLite
注册表或新的 Core 钩子（hook）。运行期间请保持其句柄（handle）存活。释放句柄会取消
HTTP 和 MCP 会话；`server.shutdown().await` 还会等待关闭完成。