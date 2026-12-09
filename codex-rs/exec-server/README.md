<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-exec-server

`codex-exec-server` 是支撑 `codex exec-server` 和独立
`codex-exec-server` 可执行文件的库，它是一个小型
JSON-RPC 服务器，通过 `codex-utils-pty`
创建和控制子进程（subprocess）。

它提供：

- 命令行接口（CLI）入口点：`codex exec-server` 和 `codex-exec-server`
- Rust 客户端：`ExecServerClient`
- 一个包含共享请求/响应类型的小型协议模块

此包（crate）负责传输（transport）、协议以及文件系统/进程处理程序。
`codex-exec-server-cli` 包在这两个可执行文件之间共享启动逻辑。两者均
使用 `codex-arg0` 进行隐藏的文件系统、进程和平台沙箱（sandbox）分派。
独立可执行文件接受相同的执行器（executor）参数和 `-c` 配置
覆盖项，包括 `--listen stdio`。使用
`cargo build -p codex-exec-server-cli --bin codex-exec-server` 构建它。
标准发行包将其放在 `bin/` 中，与入口点并列，平台
沙箱资源则放在 `codex-resources/` 中。

## 命令元数据

启动时，初始子进程环境会将 `metadata.threadId` 暴露为 `CODEX_THREAD_ID`，
将 `metadata.toolCallId` 暴露为 `CODEX_TOOL_CALL_ID`。`exec_command` 提供
发起该执行操作的调用 ID，后续输入不会改变它。代码模式（Code-mode）使用
嵌套执行调用的 ID，而不是外层单元的 ID。

这些保留标签会覆盖继承的值、策略设置、叠加层（overlay）和
缓存快照（snapshot）。提供元数据（metadata）时，会清除未指定的字段；未提供元数据时，则保留
仅含线程的上下文，并取消设置调用 ID。快照捕获和验证辅助程序
保留可用的线程上下文，但省略调用 ID；新捕获的快照会排除
这两个 ID 的导出项。
调用 ID 会原样复制，包括空值；包含 NUL 的 ID 会被
省略。平台的进程环境大小限制仍然适用。

标签用于关联，而非授权（authorization）。Shell 启动过程、命令及
后代进程可以更改或移除它们；使用方必须处理标签缺失或不可用的情况。
这些保证要求执行器已更新：旧版执行器可能忽略
元数据，或恢复过时的快照值。

## 传输

服务器在线路上传输的是执行专用的 `codex-exec-server-protocol` 消息
封装（message envelope）。

命令行接口入口点支持：

- `ws://IP:PORT`（默认）
- `--remote URL --environment-id ID [--name NAME]`
- `forward --connect ws://HOST:PORT --remote URL --environment-id ID`

## 身份验证

直接监听的 WebSocket 监听器支持 app-server 的可选身份验证（authentication）标志，包括 `--ws-auth capability-token --ws-token-sha256 HEX`、令牌文件和签名持有者令牌（bearer token）；客户端在每次连接时发送 `Authorization: Bearer TOKEN`。
远程访问应使用受保护的传输或 TLS 代理；身份验证在建立连接时检查，这些标志不适用于 stdio、远程注册或转发。

app-server 客户端可以通过 `environment/add.authBearerToken`，或 `environments.toml` URL 条目中的 `auth_bearer_token` 提供原始令牌；省略时会保留不进行身份验证的行为。
令牌要求使用 `wss://` 或环回（loopback）目标，在诊断信息中会被隐去，并在重新连接时复用，不会自动刷新。

## 远程连接

远程模式会将本地 exec-server 注册到环境注册中心（environment registry），
然后以该环境的身份重新连接到服务提供的会合（rendezvous）WebSocket。
要独立于 Codex 登录提供注册凭据，请传入
`--registration-bearer-stdin`，并向执行器的标准输入（stdin）
写入一个以换行符结尾的持有者令牌。exec-server 只读取一次，并要求注册中心使用 HTTPS URL
或 HTTP 环回地址。对于轮换凭据，请使用
`--executor-credential-stdin`。本地配置
和插件仍来自通常的 Codex 主目录。
远程通信使用 Noise 中继契约（relay contract）；注册中心和运行控制端（harness）
必须支持该契约。
转发模式使用相同的注册流程和 Noise 中继，但会为每条经过身份验证的
运行控制端流打开一条到目标 exec-server 的独立 WebSocket 连接。
完整的消息载荷（payload）在两个方向上均原样传递；
转发器不解析远程过程调用（RPC）、不初始化会话，也不执行请求。
目标端负责会话 ID、进程和会话恢复。
任意一侧断开连接都会关闭另一侧的连接，并重置远程流。随后，
现有的运行控制端重连流程可以恢复目标端保留的会话。
转发器不会重放请求或持久化执行状态，因此恢复能力
受限于目标端的会话和进程输出保留情况。
它使用标准的 Codex ChatGPT 登录状态；如果
远程注册需要身份验证，请先运行 `codex login`。在 `CODEX_ACCESS_TOKEN` 中收到
Agent Identity JWT 的容器化调用方，可以通过
`--use-agent-identity-auth` 选择此身份验证路径；随后，Codex 会注册一个 Agent 任务，并在注册中心请求中发送
派生的 AgentAssertion 标头。

此外，API 用户也可以改用 `CODEX_API_KEY`；
Codex 会在注册请求中将其作为持有者令牌发送。例如：

```sh
CODEX_API_KEY="$OPENAI_API_KEY" \
codex exec-server \
  --remote ... \
  --environment-id "$ENVIRONMENT_ID"
```

托管在 AWS 上的注册中心可以对注册中心请求和执行器
WebSocket 握手使用 SigV4。请通过执行器
参数选择传输和身份验证方式，而不是使用 `config.toml` 设置：

```sh
codex exec-server \
  --remote https://example.com \
  --environment-id "$ENVIRONMENT_ID" \
  --remote-transport direct \
  --aws-sigv4 \
  --aws-profile development \
  --aws-region us-west-2 \
  --aws-service bedrock-mantle
```

Noise 仍是默认传输方式。直连（Direct）要求使用 `--aws-sigv4`，该参数
与 `--use-agent-identity-auth` 冲突，且不支持用于 Noise。
AWS 选项要求使用 `--aws-sigv4`；直连转发仍不受支持。
省略 `--aws-profile`
或 `--aws-region` 时，会使用 AWS SDK 的默认凭据链和区域链。签名服务默认为 `execute-api`。
直连模式通过 AWS 所有的
`/cloud/environment/{environment_id}/direct/register` 端点注册 `direct_jsonrpc_v1`，并通过经过身份验证的 WebSocket 传输
普通的 exec-server JSON-RPC。现有的 Codex Noise
注册端点保持不变。生产部署必须使用 TLS
（`https`/`wss`）。

直连注册 URL 必须在断开连接和暂时性
连接失败后仍可复用。执行器仅在
WebSocket 握手返回 `409 Conflict` 时刷新注册。握手返回 `408`、`429` 和 `5xx`
响应时，会使用当前注册信息进行退避重试；其他 `4xx` 响应
会使执行器停止。发放一次性连接 URL 的后端必须适配
这一契约。如果初始注册或注册刷新失败，
执行器会返回错误，而不会重试注册，这与 Noise 一致。

线路分帧（wire framing）：

- 本地 WebSocket：每条 WebSocket 消息包含一条 JSON-RPC 消息
- 直连远程 WebSocket：每条 WebSocket 消息包含一条 JSON-RPC 消息
- Noise 远程 WebSocket：承载加密载荷的二进制 protobuf 中继帧

## 远程中继消息格式

在远程模式下，运行控制端和环境通过会合服务，使用
`codex.exec_server.relay.v1.RelayMessageFrame` 进行通信；已纳入版本控制的模式定义（schema）位于
`src/proto/codex.exec_server.relay.v1.proto`。中继帧携带流
标识，以及由端点负责的可靠性元数据：

```text
version
stream_id
traceparent       // optional W3C parent on the first frame of a traced request
tracestate        // optional W3C vendor state paired with traceparent
body              // handshake | data | ack_frame | resume | reset | heartbeat
ack               // highest contiguous peer segment seq received
ack_bits          // bitset for peer segment seqs after ack
seq               // data only: segment sequence number
segment_index     // data only: 0-based index within message
segment_count     // data only: number of segments in message
payload           // handshake bytes or encrypted data record
next_seq          // resume only: next sender seq
reason            // reset only: reset reason
```

`stream_id` 标识环境 WebSocket 上的一个虚拟运行控制端/环境 JSON-RPC
会话。运行控制端生成一个 UUIDv4 `stream_id`；环境
根据 `stream_id` 对帧进行解复用（demultiplexing），并为每条流运行一个独立的 `ConnectionProcessor`。

使用分段（segment）级序列号来保障可靠性：

```text
seq = 0, 1, 2, 3, ...
```

使用连续的分段序列号范围来识别并拼接分段的
应用消息：

```text
message_start_seq = seq - segment_index
segment_index = 0
segment_count = 1
```

`message_start_seq` 由接收方推导，不在线路上传输。对于
未拆分的消息，`message_start_seq == seq`、`segment_index == 0` 且
`segment_count == 1`。

使用累积确认（cumulative acknowledgment）`ack` 加上固定大小的 `ack_bits`，而不是可变的确认范围：

```text
ack = highest contiguous received segment seq
bit i in ack_bits acknowledges seq = ack + 1 + i
```在每个出站帧（outbound frame）中冗余发送 `ack` 和 `ack_bits`。确认（ack）本身不需要再被确认。
确认、重试（retry）、重复抑制（duplicate suppression）、分段（segmentation）和
重组（reassembly）均由端点（endpoint）负责；会合服务（rendezvous）仅按 `stream_id` 路由中继帧（relay frame）。

## 生命周期（Lifecycle）

每个连接遵循以下顺序：

1. 发送 `initialize`。
2. 等待 `initialize` 响应。
3. 发送 `initialized`。
4. 调用进程或文件系统远程过程调用（RPC）。

默认情况下，请求按顺序执行。传入 `--concurrent-requests <COUNT>` 可
启用并发处理。

如果服务器收到除 `initialized` 以外的任何通知（notification），则会使用请求 ID `-1`
回复错误。

如果 WebSocket 连接关闭，服务器会终止该客户端连接下所有剩余的受管
进程（managed process）。

## 应用程序编程接口（API）

### `initialize`

初始握手（handshake）请求。

请求参数：

```json
{
  "clientName": "my-client"
}
```

响应：

```json
{
  "sessionId": "00000000-0000-4000-8000-000000000001",
  "environmentInfo": {
    "shell": { "name": "bash", "path": "/bin/bash" },
    "executorVersion": "1.2.3-alpha.4",
    "providerId": "sha256:fb4f62da3e84f6864dcec8ede7bc66f1c96ecaeaf55f8a786b85df994057c8ac",
    "cwd": "file:///workspace"
  }
}
```

`environmentInfo` 包含与 `environment/info` 返回内容相同的执行器（executor）元数据（metadata），
因此客户端无需再次请求即可使用这些信息。

`executorVersion` 是执行器的软件包发布版本，未知时为 `0.0.0`。

执行器在启动时使用 `codex_build_info::build_id(commit, target)` 缓存可选的
`providerId`，持续集成（CI）也可以针对显式指定的构建目标调用此函数。
这个不透明的兼容性键不包含软件包版本，
也不需要清单（manifest）。它标识的是标准构建配置，而非
可执行文件的确切字节内容。未写入构建标记的执行器和旧版执行器可能会省略它。

Rust 客户端会在客户端的整个生命周期内缓存这些元数据，包括会话
恢复期间。如果初始化时未提供这些元数据，则首次元数据请求会获取并
缓存 `environment/info`。

### `initialized`

客户端在收到成功的 `initialize` 响应后发送的握手确认
通知。

目前会忽略参数。发送任何其他通知方法都会被视为
无效请求。

### `process/start`

启动一个新的受管进程。

请求参数：

```json
{
  "processId": "proc-1",
  "argv": ["bash", "-lc", "printf 'hello\\n'"],
  "cwd": "file:///absolute/working/directory",
  "env": {
    "PATH": "/usr/bin:/bin"
  },
  "tty": true,
  "pipeStdin": false,
  "arg0": null
}
```

字段定义：

- `processId`：由调用方选择的、在该连接内标识此进程的稳定 ID。
- `argv`：命令向量（command vector）。不得为空。
- `cwd`：子进程工作目录的 `file:` 统一资源标识符（URI）。
- `env`：传递给子进程的环境变量。
- `tty`：为 `true` 时，创建由伪终端（PTY）支持的交互式进程。
- `pipeStdin`：为 `true` 时，保持非伪终端进程的标准输入（stdin）可通过 `process/write` 写入。
- `arg0`：可选的 argv0 覆盖值，会转发给 `codex-utils-pty`。

响应：

```json
{
  "processId": "proc-1"
}
```

行为说明：

- 重用已有的 `processId` 会被拒绝。
- 由伪终端支持的进程接受后续通过 `process/write` 进行的写入。
- 非伪终端进程会拒绝写入，除非 `pipeStdin` 为 `true`。
- 输出通过 `process/output` 异步流式传输。
- 退出通过 `process/exited` 异步报告。

### `process/read`

读取受管进程的缓冲输出和终端状态。

请求参数：

```json
{
  "processId": "proc-1",
  "afterSeq": null,
  "maxBytes": 65536,
  "waitMs": 1000
}
```

字段定义：

- `processId`：`process/start` 返回的受管进程 ID。
- `afterSeq`：可选的序列号游标（cursor）；提供时，仅返回更新的数据块（chunk）。
- `maxBytes`：可选的响应字节预算。
- `waitMs`：可选的长轮询（long-poll）超时时间，以毫秒为单位。

响应：

```json
{
  "chunks": [],
  "nextSeq": 1,
  "exited": false,
  "exitCode": null,
  "closed": false,
  "failure": null
}
```

### `process/write`

向运行中进程的标准输入写入原始字节。

请求参数：

```json
{
  "processId": "proc-1",
  "chunk": "aGVsbG8K"
}
```

`chunk` 是经 base64 编码的原始字节。在上面的示例中，其内容为 `hello\n`。

响应：

```json
{
  "status": "accepted"
}
```

行为说明：

- 向未知 `processId` 的写入会被拒绝。
- 向非伪终端进程的写入会被拒绝，除非该进程启动时启用了 `pipeStdin`。

### `process/terminate`

终止一个运行中的受管进程。

请求参数：

```json
{
  "processId": "proc-1"
}
```

响应：

```json
{
  "running": true
}
```

如果该进程已未知或已被移除，服务器会返回：

```json
{
  "running": false
}
```

## 通知

### `process/output`

来自运行中进程的流式输出数据块。

参数：

```json
{
  "processId": "proc-1",
  "seq": 1,
  "stream": "stdout",
  "chunk": "aGVsbG8K"
}
```

字段：

- `processId`：进程标识符
- `seq`：每个进程各自的输出序列号
- `stream`：`"stdout"`、`"stderr"` 或 `"pty"`
- `chunk`：经 base64 编码的输出字节

### `process/exited`

最终的进程退出通知。

参数：

```json
{
  "processId": "proc-1",
  "seq": 2,
  "exitCode": 0,
  "sandboxDenied": false
}
```

`sandboxDenied` 使流式客户端无需发出最终的 `process/read` 请求，
即可保留执行器侧的沙箱（sandbox）拒绝检测结果。当旧版服务器省略此字段时，
客户端可通过 `process/read` 获取该结果。

### `process/closed`

在进程输出关闭且进程句柄（handle）被
移除后发出的通知。

参数：

```json
{
  "processId": "proc-1",
  "seq": 3
}
```

## 文件系统 RPC

文件系统方法要求使用有效的 `file:` URI 字符串，对于无效或不可用的路径，
会返回 JSON-RPC 错误。原生绝对路径字符串会被拒绝；
调用方必须在发送请求前将其转换为 `file:` URI：

- `fs/readFile`
- `fs/open`、`fs/readBlock`、`fs/writeBlock` 和 `fs/close`（文件句柄；
  读取操作也为 `ExecutorFileSystem::read_file_stream` 提供底层支持）
- `fs/writeFile`
- `fs/createDirectory`
- `fs/getMetadataBatch`（需要 `fsMetadataBatch`，按输入路径的原始顺序为每个路径返回元数据或错误）
- `fs/getMetadata`
- `fs/canonicalize`
- `fs/readDirectory`
- `fs/remove`
- `fs/copy`

`fs/open.mode` 为 `read`（默认）或 `replace`（创建文件或截断文件以供写入）。
可写句柄需要 `fileWriteStreaming`；`fs/writeBlock` 在显式指定的 `offset` 处写入非空的
base64 `chunk`，大小最多为 1 MiB。

基于路径的文件系统请求接受可选的 `sandbox` 对象。当 `sandbox`
包含 `ReadOnly` 或 `WorkspaceWrite` 策略时，操作会在一个
隐藏的辅助进程（helper process）中运行，该进程由顶层 `codex` 可执行文件启动，
并通过共享的沙箱转换流程完成准备。辅助进程的请求和
响应通过标准输入/标准输出（stdout）传递。

## 错误

服务器会返回带有以下代码的 JSON-RPC 错误：

- `-32600`：无效请求
- `-32602`：无效参数
- `-32603`：内部错误

典型错误情况：

- 未知方法
- 参数格式错误
- `argv` 为空
- `processId` 重复
- 向未知进程写入
- 向非伪终端进程写入
- 文件系统操作被沙箱拒绝

## Rust 接口

该包（crate）导出：

- `ExecServerClient`
- `ExecServerError`
- `ExecServerClientConnectOptions`
- `RemoteExecServerConnectArgs`
- 进程和文件系统 RPC 的协议请求/响应结构体
- `DEFAULT_LISTEN_URL` 和 `ExecServerListenUrlParseError`
- `ExecServerRuntimeOptions`
- 用于嵌入 WebSocket 服务器的 `run_main()`
- 用于嵌入远程注册模式（remote registration mode）的 `RemoteEnvironmentConfig` 和 `run_remote_environment()`

调用方必须向 `run_main()` 传入 `ExecServerRuntimeOptions` 和显式配置的
`HttpClientFactory`。顶层 `codex exec-server` 命令
根据 `codex` 的 arg0 分派状态和启动标志构建运行时选项，
并从生效的 Codex 配置中解析其 HTTP 客户端工厂。
`RemoteEnvironmentConfig::new(...)` 还接受远程注册模式应使用的认证提供程序（auth provider）和 HTTP 客户端
工厂；命令行界面（CLI）会在启动远程模式之前，
根据 Codex 认证状态构建认证提供程序。

`--proxy-private-ips-via-upstream`（或
`CODEX_EXEC_SERVER_PROXY_PRIVATE_IPS_VIA_UPSTREAM=true`）允许获准访问的私有 IP
目标使用继承的上游代理（upstream proxy）。如果没有适用于请求协议的有效代理配置，
路由会回退为直接连接。这
包括代理设置未设置、格式错误或不受支持的情况。设置
`allow_upstream_proxy=false` 也会保持直接路由；环回（loopback）流量始终留在本地。
目标策略仍适用于所有路由。若要强制使用上游路由，
则需要单独的失败关闭（fail-closed）模式。选定上游代理后发生的连接失败
会作为错误返回，不会通过直接连接重试。

### 透明 TCP（Transparent TCP）在受管的 `requirements.toml` 中，将你已使用的网络策略（network policy）表
（`[permissions.network]`、`[network_proxy]` 或 `[experimental_network]`）中的
`enabled = true` 和 `transparent_tcp = true` 设置好。只使用一个表。必须启用受管 SOCKS5。

流量捕获（capture）默认关闭。通过配置请求启用时，控制器（controller）要求使用声明支持
`networkProxyTransparentTcp` 的 Linux 执行器（executor）。如果沙箱（sandbox）无法打开或配置
`/dev/net/tun`，则启动会在命令运行之前失败。要在执行器启动时启用此功能，请使用：

```sh
codex exec-server --linux-sandbox-transparent-tcp --tcp-upstream-proxy proxy:8088
```

执行器为不透明的 SOCKS 流量选择必须经过的明文 HTTP CONNECT 下一跳（next hop）。
HTTP 客户端保留其现有的代理配置。CONNECT 失败后绝不会尝试直连。
上游（upstream）负责解析主机名；如果禁用了本地绑定（local binding），或者
IP 拒绝/审核规则要求在本地解析，则使用主机名的隧道（named tunnels）会被拒绝。私有 IP 字面量（IP literals）还要求启用
`--proxy-private-ips-via-upstream`；环回地址（loopback）、链路本地地址（link-local）以及上游自身的地址均会被拒绝。
上游必须对其实际连接的地址执行策略。请参阅 [Linux 主机要求](../linux-sandbox/README.md#transparent-tcp)。

## 会话示例

初始化：

```json
{"id":1,"method":"initialize","params":{"clientName":"example-client"}}
{"id":1,"result":{"sessionId":"00000000-0000-4000-8000-000000000001","environmentInfo":{"shell":{"name":"bash","path":"/bin/bash"},"cwd":"file:///tmp"}}}
{"method":"initialized","params":{}}
```

启动进程：

```json
{"id":2,"method":"process/start","params":{"processId":"proc-1","argv":["bash","-lc","printf 'ready\\n'; while IFS= read -r line; do printf 'echo:%s\\n' \"$line\"; done"],"cwd":"file:///tmp","env":{"PATH":"/usr/bin:/bin"},"tty":true,"pipeStdin":false,"arg0":null}}
{"id":2,"result":{"processId":"proc-1"}}
{"method":"process/output","params":{"processId":"proc-1","seq":1,"stream":"stdout","chunk":"cmVhZHkK"}}
```

向进程写入数据：

```json
{"id":3,"method":"process/write","params":{"processId":"proc-1","chunk":"aGVsbG8K"}}
{"id":3,"result":{"status":"accepted"}}
{"method":"process/output","params":{"processId":"proc-1","seq":2,"stream":"stdout","chunk":"ZWNobzpoZWxsbwo="}}
```

终止进程：

```json
{"id":4,"method":"process/terminate","params":{"processId":"proc-1"}}
{"id":4,"result":{"running":true}}
{"method":"process/exited","params":{"processId":"proc-1","seq":3,"exitCode":0,"sandboxDenied":false}}
{"method":"process/closed","params":{"processId":"proc-1","seq":4}}
```