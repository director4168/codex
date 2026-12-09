<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-network-proxy

`codex-network-proxy` 是 Codex 的本地网络策略执行代理（network policy enforcement proxy）。它运行：

- 一个 HTTP 代理（默认 `127.0.0.1:3128`）
- 一个 SOCKS5 代理（默认 `127.0.0.1:8081`，默认启用）

在 Windows 上，受管 HTTP 监听器（listener）优先使用端口 `3128-3159`，SOCKS5 监听器优先使用端口
`8081-8112`。显式配置的端口会被优先尝试。如果所有首选端口都被占用，
代理会保留现有的临时回环（loopback）端口回退机制。

它执行允许/拒绝策略（allow/deny policy），并提供用于只读网络访问的“受限”（limited）模式。

## 快速入门

### 1) 配置

`codex-network-proxy` 从 Codex 合并后的 `config.toml` 中读取配置（通过 `codex-core` 的配置加载机制）。

网络设置位于所选权限配置档（permissions profile）下。配置示例：

```toml
default_permissions = "workspace"

[permissions.workspace.network]
enabled = true
proxy_url = "http://127.0.0.1:3128"
# SOCKS5 listener (enabled by default).
enable_socks5 = true
socks_url = "http://127.0.0.1:8081"
enable_socks5_udp = true
# When `enabled` is false, the proxy no-ops and does not bind listeners.
# When true, respect HTTP(S)_PROXY/ALL_PROXY for upstream requests (HTTP(S) proxies only),
# including CONNECT tunnels in full mode.
allow_upstream_proxy = true
# By default, non-loopback binds are clamped to loopback for safety.
# If you want to expose these listeners beyond localhost, you must opt in explicitly.
dangerously_allow_non_loopback_proxy = false
mode = "full" # default when unset; use "limited" for read-only mode
# HTTPS MITM is enabled automatically when `mode = "limited"` or when MITM hooks are configured.
# The CA private key remains in proxy memory. When MITM is active, spawned commands receive CA
# bundle env vars pointing at immutable public files under $CODEX_HOME/proxy/ so common HTTPS
# clients trust the managed CA.

# If false, local/private networking is rejected. Explicit allowlisting of local IP literals
# (or `localhost`) is required to permit them.
# Hostnames that resolve to local/private IPs are still blocked even if allowlisted.
# Clients that always bypass proxies for loopback, such as Go's `net/http`, remain blocked by
# the operating-system sandbox when local binding is disabled.
# Omitted: true for MXC, false elsewhere. MXC rejects an effective false.
# allow_local_binding = false

# DANGEROUS (macOS-only): bypasses unix socket allowlisting and permits any
# absolute socket path from `x-unix-socket`.
dangerously_allow_all_unix_sockets = false

# Hosts must match the allowlist (unless denied).
# Use exact hosts or scoped wildcards like `*.openai.com` or `**.openai.com`.
# The global `*` wildcard is rejected.
# If no domain entries are marked `allow`, the proxy blocks requests until an allowlist is configured.
[permissions.workspace.network.domains]
"*.openai.com" = "allow"
"localhost" = "allow"
"127.0.0.1" = "allow"
"::1" = "allow"
"evil.example" = "deny"

# MITM hooks match HTTPS requests after CONNECT is terminated.
[permissions.workspace.network.mitm.hooks.github_write]
host = "api.github.com"
methods = ["POST", "PUT"]
path_prefixes = ["/repos/openai/"]
action = ["strip_auth"]

# Named actions can be shared across hooks and overridden by higher-precedence config layers.
[permissions.workspace.network.mitm.actions.strip_auth]
strip_request_headers = ["authorization"]

# macOS-only: allows proxying to a unix socket when request includes `x-unix-socket: /path`.
[permissions.workspace.network.unix_sockets]
"/tmp/example.sock" = "allow"
```

### 2) 运行代理

在 Codex 权限配置档中，使用限定作用域的钩子（hook）或凭据替换（credential substitution）之前，
请在 `[permissions.<profile>.network.mitm]` 中设置 `version = 2`。
旧版客户端会拒绝此表键，因此回滚不会在无提示的情况下启用无条件请求头注入（header injection）。

代理也可以在没有完整 Codex 权限配置档的情况下运行。将网络策略放入
独立的 JSON 文件：

```json
{
  "network": {
    "enabled": true,
    "proxy_url": "http://127.0.0.1:3128",
    "enable_socks5": false,
    "enable_socks5_udp": false,
    "allow_upstream_proxy": false,
    "allow_local_binding": false,
    "mode": "full",
    "mitm": false,
    "domains": {
      "api.example.com": "allow"
    }
  }
}
```

`mitm` 默认为 `false`。`mitm_ca` 默认为 `None`，未设置时会在序列化的 JSON 中
省略。受限模式或配置了 `mitm_hooks` 时，会自动启用 HTTPS 中间人代理（MITM）。将 `mitm` 设置为
`true` 可显式启用它。代理要求 `network.enabled = true`。两种模式都会拒绝未知的策略字段。
独立文档可以包含顶层 `metadata` 值，并省略 `constraints`。

```bash
cargo run -p codex-network-proxy -- --config /path/to/network-proxy.json
```

受管宿主必须传入 `--strict`，该参数会拒绝每个有类型定义的层级中的未知字段，并要求
显式提供 `constraints` 对象。库调用方使用 `StaticNetworkProxyConfig::from_slice_strict`
执行相同的检查。

### 3) 将客户端指向代理

对于 HTTP(S) 流量：

```bash
export HTTP_PROXY="http://127.0.0.1:3128"
export HTTPS_PROXY="http://127.0.0.1:3128"
export WS_PROXY="http://127.0.0.1:3128"
export WSS_PROXY="http://127.0.0.1:3128"
```

对于 SOCKS5 流量（当 `enable_socks5 = true` 时）：

```bash
export ALL_PROXY="socks5h://127.0.0.1:8081"
```

### 4) 了解阻止行为 / 调试

请求被阻止时，代理会返回 `403`，并包含：

- `x-proxy-error`：以下值之一：
  - `blocked-by-allowlist`
  - `blocked-by-denylist`
  - `blocked-by-method-policy`
  - `blocked-by-policy`

在“受限”模式下，只允许 `GET`、`HEAD` 和 `OPTIONS`。HTTPS `CONNECT` 请求以及
位于 `:443` 的 HTTPS SOCKS5 TCP 目标需要通过中间人代理来执行受限模式的请求方法策略；否则
它们会被阻止。在受限模式下，SOCKS5 UDP 和非 HTTPS 的 SOCKS5 TCP 仍会被阻止。

Websocket 客户端通常通过 HTTPS `CONNECT` 为 `wss://` 建立隧道；这些 CONNECT 目标仍会
经过相同的主机允许列表（allowlist）/拒绝列表（denylist）检查。

### 上游请求的工具调用归因

受管执行器（executor）可以将 `CODEX_TOOL_CALL_ATTRIBUTION_PROXY` 设置为上游代理（upstream proxy）的
HTTP(S) URL，该代理会读取并移除 `x-openai-internal-tool-call-id`。选中该端点时，
执行作用域内的代理会将控制器的工具调用 ID 附加到明文 HTTP 请求或
外层 HTTPS CONNECT 上。请在执行器进程的环境中设置此选项。未设置时
会禁用归因（attribution）。直接连接的目标和其他上游代理不会收到归因请求头。

## 库 API

`codex-network-proxy` 可以通过精简的 API 作为库嵌入：

```rust
use codex_network_proxy::{NetworkProxy, NetworkDecision, NetworkPolicyRequest};

let proxy = NetworkProxy::builder()
    .http_addr("127.0.0.1:8080".parse()?)
    .policy_decider(|request: NetworkPolicyRequest| async move {
        // Example: auto-allow when exec policy already approved a command prefix.
        if let Some(command) = request.command.as_deref() {
            if command.starts_with("curl ") {
                return NetworkDecision::Allow;
            }
        }
        NetworkDecision::Deny {
            reason: "policy_denied".to_string(),
        }
    })
    .build()
    .await?;

let handle = proxy.run().await?;
handle.shutdown().await?;
```

启用 Unix 套接字（unix socket）代理（`unix_sockets` 或
`dangerously_allow_all_unix_sockets`）时，代理绑定地址的覆盖设置仍会被限制为回环地址，
以避免代理成为远程访问本地守护进程的桥梁。

### 策略钩子（执行策略映射）

代理提供策略钩子（`NetworkPolicyDecider`），可覆盖仅由允许列表导致的阻止。
嵌入应用提供 `command` 和 `exec_policy_hint` 字段时，该钩子会接收这些字段。这使得
核心组件可以将执行批准映射为网络访问权限，例如，如果用户已在某个会话中批准 `curl *`，
决策器便可以自动允许来自该命令的网络请求。

**重要：** 显式拒绝规则始终优先。决策器只能覆盖
`not_allowed`（未命中允许列表），不能覆盖 `denied` 或 `not_allowed_local`。

## OTEL 审计事件（嵌入式/受管）

当 `codex-network-proxy` 嵌入受管 Codex 运行时（runtime）时，策略决策会发出
兼容 OTEL 的结构化事件，其 `target=codex_otel.network_proxy`。

事件名称：

- `codex.network_proxy.policy_decision`
  - 每次策略决策（`domain` 和 `non_domain`）都会发出。
  - 对于主机策略评估（`evaluate_host_policy`），`network.policy.scope = "domain"`。
  - 对于模式防护/代理状态检查（包括 Unix 套接字防护路径和 Unix 套接字允许决策），`network.policy.scope = "non_domain"`。

通用字段：- `event.name`
- `event.timestamp`（RFC3339 UTC，毫秒精度）
- 可选元数据（metadata）：
  - `conversation.id`
  - `app.version`
  - `user.account_id`
- 策略/网络：
  - `network.policy.scope`（`domain` 或 `non_domain`）
  - `network.policy.decision`（`allow`、`deny` 或 `ask`）
  - `network.policy.source`（`baseline_policy`、`mode_guard`、`proxy_state`、`decider`）
  - `network.policy.reason`
  - `network.transport.protocol`
  - `server.address`
  - `server.port`
  - `http.request.method`（缺失时默认为 `"none"`）
  - `client.address`（缺失时默认为 `"unknown"`）
  - `network.policy.override`（仅当 decider 的允许决策覆盖基线策略的 `not_allowed` 时为 `true`）

Unix 套接字（Unix socket）阻断路径审计使用哨兵端点值（sentinel endpoint values）：

- `server.address = "unix-socket"`
- `server.port = 0`

审计事件有意避免记录完整的 URL/路径/查询数据。

## 平台说明

- 通过 `x-unix-socket` 请求头进行 Unix 套接字代理**仅支持 macOS**；其他平台会
  拒绝 Unix 套接字请求。
- HTTPS 隧道（tunneling）通过 Rama 的 `rama-tls-rustls` 使用 rustls；这可避免混合 TLS 依赖图中出现 BoringSSL/OpenSSL 符号
  冲突。

## 安全说明（重要）

本节介绍 `codex-network-proxy` 实现的防护措施，以及它能够合理
保证的边界。

- 允许列表（allowlist）优先策略：如果 `domains` 中没有 `allow` 条目，则在配置允许列表之前，请求都会被阻止。
- 域名模式（domain patterns）：支持精确主机名，`*.example.com` 仅匹配子域名，`**.example.com` 匹配根域名及其子域名；仅在编译允许列表时显式启用全局通配符（wildcard）`*`，才会接受它，否则将拒绝。
- 在域名模式中，`?` 恰好匹配一个字节，包括点号。例如，
  `api?.example.com` 匹配 `api1.example.com`，但不匹配 `api.example.com` 或 `api12.example.com`。
  它可以在允许和拒绝条目中与 `*`、`*.` 和 `**.` 组合使用。
  匹配基于 UTF-8 字节进行，且不区分 ASCII 大小写；不会在 Unicode
  域名与 IDNA/Punycode 之间进行转换。以 Punycode 形式传入的国际化域名必须
  使用其 Punycode 写法进行匹配。
- 拒绝优先：`domains` 中标记为 `deny` 的条目始终覆盖允许列表。
- 本地/私有网络防护：当 `allow_local_binding = false` 时，代理会阻止环回（loopback）
  地址以及常见的私有/链路本地（link-local）地址范围。必须将本地 IP 字面量（IP literals）（或 `localhost`）
  显式加入允许列表，才能允许访问；解析到本地/私有 IP 的主机名即使
  已加入允许列表，仍会被阻止（尽力而为的 DNS 查询）。
- 受限模式（limited mode）强制执行：
  - 仅允许 `GET`、`HEAD` 和 `OPTIONS`
  - HTTPS `CONNECT` 请求以及位于 `:443` 的 HTTPS SOCKS5 TCP 目标需要中间人代理（MITM），以便代理能够
    强制执行受限模式下的方法策略；SOCKS5 UDP 和非 HTTPS 的 SOCKS5 TCP 仍会被阻止
- 监听器（listener）安全默认设置：
  - HTTP 代理监听器会限制非环回地址绑定，除非通过
    `dangerously_allow_non_loopback_proxy` 显式启用
- 启用 Unix 套接字代理时，所有代理监听器都会被强制绑定到环回地址，以免
  代理成为远程访问本地守护进程的桥梁。
- `dangerously_allow_all_unix_sockets = true` 会完全绕过 Unix 套接字允许列表（仍然
  仅支持 macOS，且仅支持绝对路径）。请仅在严格受控的环境中使用。
- `enabled` 在运行时强制生效；为 false 时，代理不执行任何操作，也不绑定监听器。
  局限性：

- 如果不将解析得到的 IP 一直固定到
  传输层，就很难完全防止 DNS 重绑定（DNS rebinding）。如果你的威胁模型（threat model）包含恶意 DNS，还应在更低
  层强制实施网络出站（network egress）控制（例如防火墙 / VPC / 企业代理策略）。

### 原生 AWS 签名与精确机密替换

受信任的 `aws_sigv4` 动作将 `placeholder_access_key_id` 与真实的
`access_key_id`、`secret_access_key` 以及可选的 `session_token` 配对。后面
三项引用代理进程中的文件或环境变量。在启动时解析它们，
并通过替换代理安装实例来轮换它们。

对于本地 Codex，在
`config.toml` 的 `[features]` 下启用 `credential_masking = true`，并在
代理动作中设置 `placeholder_access_key_id = "CODEXMASKEDWORKSPACE"`。本地托管命令会在其标准 AWS 环境中收到虚拟访问密钥、机密密钥，以及
临时凭证所需的会话令牌（session token）。
空的 AWS 环境会选择唯一配置的配对。如果有多个配对，
请将 `AWS_ACCESS_KEY_ID` 设置为所需的占位符（placeholder）。不相关的访问密钥或
显式设置的 `AWS_PROFILE` 会保留各自的选择。继承的已配置
凭证副本会在子进程环境变量值和受保护的 shell 快照中进行掩码处理。
基于文件的凭证需要通过文件系统权限阻止子进程访问。
AWS CLI 或 SDK 使用虚拟机密密钥进行签名。在精确匹配的
主机、方法和路径钩子（hook）授权请求后，代理会识别
SigV4 凭证作用域（credential scope）中的占位符，并针对配置的 HTTPS
端口（默认为 443）、区域和服务重新签名。虚拟 ID 用于选择配对，
且对工作负载（workload）可见。未签名的请求以及使用其他凭证的请求
会保留其原始 AWS 身份，并遵循普通的网络和钩子策略。
如果占位符匹配，但作用域无效或签名不受支持，则请求会被拒绝。

重新签名会保留客户端时间戳和已签名请求头，并在配置了真实
会话令牌时进行替换。AWS SDK 会在请求头修改后对转发的字节进行签名。
字面载荷（literal payloads）采用 30 秒截止时间，默认
缓冲区上限为 8 MiB（最大 16 MiB）。显式使用 `UNSIGNED-PAYLOAD` 时会以流式传输，
不使用签名缓冲区。OpenSearch Serverless 要求使用字面载荷哈希。
经过掩码处理的预签名 URL（presigned URLs）、SigV4a、AWS 签名流以及声明的尾部字段（trailers）均会被拒绝。

注入的请求头还可以设置 `placeholder`，要求整个请求头值精确
匹配后才替换机密。值缺失、不匹配或
重复时，均采取失败即拒绝（fail closed）的处理方式。这种形式要求使用 HTTPS 端口 443，且不能
修改路由或消息定界（framing）请求头。解析后的机密请求头和签名请求头
在诊断信息中被标记为敏感。请求体替换可通过 `body_secret_substitution` 使用，其中包含 `replacements`
（每项包含一个精确的 `placeholder` 和一个受信任的 `secret` 来源）、`port`
和 `max_body_bytes`。标记必须是不透明的 ASCII 值，长度为 16–256 字节。
输入和展开后的输出均受大小限制（默认 8 MiB，最大 16 MiB），每个
解析后的凭证上限为 64 KiB，最多可替换 65,536 处匹配。
搜索工作量按最坏情况下的字节比较量计算，上限为 256 MiB；
请求可能在达到请求体大小限制之前就超过此限制。
压缩载荷、尾部字段、提供的载荷完整性请求头以及 AWS
流式签名均采用失败即拒绝的处理方式。支持跨 HTTP 请求体分块拆分的标记；
重叠的
绑定或匹配位置会被拒绝。替换按字节精确执行，不进行
JSON/表单转义或正则表达式解释。调用方必须选择
适合载荷编码的标记。内容长度会重新计算，
SigV4 则在替换后执行，从而对实际传输的请求体计算哈希。
每个请求最多只能匹配一个签名动作和一个请求体替换动作；
请将请求体绑定合并到一个动作中，以避免转换顺序产生歧义。

所有原生缓冲阶段共享八个请求槽位，等待时间上限为五秒。
每个租约（lease）都会跟随已准备好的请求体，直到请求体被消费或丢弃；即使
上游连接缓慢，16 MiB 的请求体上限也能限制所保留的内存。