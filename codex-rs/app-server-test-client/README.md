<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 应用服务器（App Server）测试客户端

运行和调用 `codex app-server` 的快速入门指南。

## 快速入门

在 `<reporoot>/codex-rs` 下运行。

```bash
# 1) Build debug codex binary
cargo build -p codex-cli --bin codex

# 2) Start websocket app-server in background
cargo run -p codex-app-server-test-client -- \
  --codex-bin ./target/debug/codex \
  serve --listen ws://127.0.0.1:4222 --kill

# 3) Call app-server (defaults to ws://127.0.0.1:4222)
cargo run -p codex-app-server-test-client -- model-list
```

`send-message` 和 `send-message-v2` 以交互方式处理 `request_user_input` 服务器请求。
当 Codex 提出问题时，选择一个编号选项（如果提供自由作答选项，也可选择 `o`），
客户端就会发送回答，并继续以流式方式接收同一轮次（turn）的输出。

## 测试由 Codex 管理的 Amazon Bedrock 登录

`test-login --amazon-bedrock` 会初始化实验性应用服务器 API，发送包含 Amazon Bedrock API 密钥（API key）的
`account/login/start` 请求，并等待
`account/login/completed` 和 `account/updated` 通知。登录会替换当前的主凭据（primary credential），
并设置 `model_provider = "amazon-bedrock"`，因此测试时请使用隔离的 `CODEX_HOME`。

```bash
export CODEX_HOME="$(mktemp -d)"
printf 'cli_auth_credentials_store = "file"\n' > "$CODEX_HOME/config.toml"

cargo build -p codex-cli --bin codex
cargo run -p codex-app-server-test-client -- \
  --codex-bin ./target/debug/codex \
  test-login \
  --amazon-bedrock \
  --api-key "<BEDROCK_API_KEY>" \
  --region us-west-2
```

测试客户端会在出站请求日志中对 `apiKey` 进行脱敏。登录后，使用相同的 `CODEX_HOME` 启动一个新的 Codex
进程，以验证它是否使用了已持久化的托管凭据（managed credential）。

## 测试退出登录

`test-logout` 会初始化应用服务器，发送 `account/logout` 请求，并等待由此产生的
`account/updated` 通知。它使用当前生效的 `CODEX_HOME`，因此测试凭据清理时，请将其指向
一个隔离目录。

```bash
cargo run -p codex-app-server-test-client -- \
  --codex-bin ./target/debug/codex \
  test-logout
```

## 测试插件分析（Plugin Analytics）

`plugin-analytics-smoke` 命令通过一个
应用服务器连接，测试 `plugin/installed`、插件启用/禁用配置写入，
以及结构化插件提及（structured plugin mention）。分析数据会捕获到本地 JSONL 文件中，
不会发送到分析后端。模型轮次使用一个通过环回（loopback）地址访问的 Responses
API 服务器。

所选插件必须已在远程安装并启用，且当前生效的
Codex 配置档案（profile）必须已完成身份验证。对于全新的本地缓存，该命令会
在已安装的远程包（bundle）完成同步期间重试临时轮次（ephemeral turn）。

```bash
# Build a debug Codex binary; analytics capture is unavailable in release builds.
cargo build -p codex-cli --bin codex

cargo run -p codex-app-server-test-client -- \
  --codex-bin ./target/debug/codex \
  plugin-analytics-smoke \
  --plugin-id linear@openai-curated-remote
```

使用 `--capture-file /tmp/plugin-analytics.jsonl` 选择输出路径。
该命令会分别验证一个 `codex_plugin_disabled`、`codex_plugin_enabled` 和
`codex_plugin_used` 事件，确认其包含预期的本地及远程插件标识
和能力元数据（capability metadata）。每个事件的 `plugin_id` 中包含本地 ID，
`remote_plugin_id` 中包含后端 ID。启用和禁用事件来自
对临时配置的成功写入；该命令不会更改
远程启用状态。它会打印事件，并保留 JSONL 文件
以供检查。它不会安装或卸载插件，也不会修改
配置档案的持久化配置。

### 测试远程安装和卸载分析

`plugin-analytics-mutation-smoke` 是一个手动调用、在真实环境中执行的冒烟测试（smoke test）。它
会访问已配置的远程插件 API，并临时更改当前
账号的插件安装状态。它不会由 `cargo test`、`just test`
或持续集成（CI）运行。

选择一个当前账号可用且尚未
安装的远程插件。如果插件已经安装，该命令会拒绝运行；否则，它会安装插件，
验证 `codex_plugin_installed`，卸载插件，再
验证 `codex_plugin_uninstalled`，并确认已恢复到原来的
未安装状态。

状态变更事件的 `plugin_id` 中包含本地 Codex ID，`remote_plugin_id`
中包含后端 ID。

`--remote-plugin-id` 接受后端 ID，例如 `plugins~Plugin_...`，而不是
本地的 `<plugin>@<marketplace>` ID。

```bash
cargo run -p codex-app-server-test-client -- \
  --codex-bin ./target/debug/codex \
  plugin-analytics-mutation-smoke \
  --remote-plugin-id <REMOTE_PLUGIN_ID> \
  --confirm-account-mutation \
  --capture-file /tmp/plugin-mutation-analytics.jsonl
```

分析数据使用正常的队列、归约（reduction）、批处理和序列化流程，
但调试捕获目标会阻止通过网络发送分析数据。该
命令会打印以下最终状态之一：

- `PASS`：安装和卸载事件验证通过，且插件已卸载。
- `FAIL-CLEAN`：验证失败，但已恢复到原来的
  未安装状态。
- `FAIL-LOCAL-CACHE`：后端的插件已卸载，但本地清理报告了
  错误。
- `FAIL-DIRTY`：清理失败，插件仍显示为已安装。
- `FAIL-UNKNOWN`：命令无法验证最终的安装状态。

如果结果表明有残留或状态不确定，请使用以下命令重试清理：

```bash
cargo run -p codex-app-server-test-client -- \
  --codex-bin ./target/debug/codex \
  plugin-remote-uninstall \
  --remote-plugin-id <REMOTE_PLUGIN_ID> \
  --confirm-account-mutation
```

清理不需要捕获分析数据，也不需要调试版 Codex 二进制文件。当
冒烟测试使用全局 `--config` 覆盖项时，其打印的恢复命令会保留
这些覆盖项，以便清理针对同一后端和账号执行。

## 监视原始入站流量（Raw Inbound Traffic）

初始化连接，然后打印每条入站 JSON-RPC 消息，直到你按
`Ctrl+C` 停止：

```bash
cargo run -p codex-app-server-test-client -- watch
```

## 测试会话线程（Thread）的重新加入行为

使用上面的命令构建并启动应用服务器。应用服务器日志会写入 `/tmp/codex-app-server-test-client/app-server.log`

### 1) 获取会话线程 ID

创建至少一个会话线程，然后列出会话线程：

```bash
cargo run -p codex-app-server-test-client -- send-message-v2 "seed thread for rejoin test"
cargo run -p codex-app-server-test-client -- thread-list --limit 5
```

从 `thread-list` 输出中复制一个会话线程 ID。

### 2) 在轮次进行期间重新加入（两个终端）

终端 A：

```bash
cargo run --bin codex-app-server-test-client -- \
  resume-message-v2 <THREAD_ID> "respond with thorough docs on the rust core"
```

终端 B（在终端 A 仍接收流式输出时）：

```bash
cargo run --bin codex-app-server-test-client -- thread-resume <THREAD_ID>
```