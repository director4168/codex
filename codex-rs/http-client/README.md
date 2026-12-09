<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-http-client

`codex-http-client` 是 Codex 各 Rust 包（crate）共享的底层 HTTP 传输（HTTP transport）。它旨在统一负责工作区（workspace）中与 `reqwest` 的直接集成；产品包应使用此包中的类型，而不是自行构造 `reqwest::Client` 值。

集中构造客户端（client）可确保出站请求遵循相同的策略，并避免创建短生命周期的客户端，导致 reqwest 的连接池（connection pool）碎片化。具体而言，此包负责：

- 用于出站 HTTP 调用的请求、响应、流式传输（streaming）和传输类型；
- 通过 `CODEX_CA_CERTIFICATE` 和 `SSL_CERT_FILE` 处理自定义证书颁发机构（CA）；
- 显式的出站代理策略（outbound proxy policy），包括系统、代理自动配置（PAC）/Web 代理自动发现（WPAD）、环境和直连路由；
- 路由感知（route-aware）的客户端池化和重定向（redirect）处理；
- 跟踪标头（tracing header）注入和可选的请求诊断；以及
- 需要主动启用的 ChatGPT Cloudflare Cookie 存储（cookie store）。

另一个重要动机是为 `respect_system_proxy` 功能提供一致的支持。此功能不仅仅需要启用 reqwest 的默认代理行为：Codex 必须针对每个目标解析平台系统设置和 PAC/WPAD，在不混用路由的情况下池化连接，并独立解析重定向目标。

更高层的重试、服务器发送事件（SSE）和请求尝试遥测（request-attempt telemetry）策略仍由 `codex-client` 负责。

## 出站代理策略

根据应用程序的有效配置构造一个 `HttpClientFactory`，并将其传递给发起请求的组件。调用点（call site）不应独立检查功能标志（feature flag），也不应自行选择 `OutboundProxyPolicy::ReqwestDefault`。

工厂的策略有两种模式：

- `RespectSystemProxy` 针对完整的请求 URL 解析路由。首先考虑平台系统设置和 PAC/WPAD，其次是显式的代理环境变量，最后是直接连接。
- `ReqwestDefault` 保留传输层原有的代理行为。它用于禁用了系统代理支持的配置，而不是为新调用点提供方便的默认选项。

之所以存在这两种模式，是因为 `respect_system_proxy` 目前仍可配置。如果它升级为不可配置的内置行为，应用程序级的功能解析、策略选择，以及大多数与 `ReqwestDefault` 相关的条件性衔接代码都可以移除。路由感知实现仍然必不可少：系统和 PAC 的决策可能因完整 URL 而异，重定向可能选择不同的路由，而特殊的直连路由要求必须保持显式且可审计。

对于仅与一个已知目标通信的客户端，应只构建一次并保留它：

```rust
use codex_http_client::ClientRouteClass;

let client = http_client_factory.build_client(api_url, ClientRouteClass::Api)?;
let response = client.get(api_url).send().await?;
```

当客户端需要额外的共享配置时，使用 `HttpClientBuilder`：

```rust
use codex_http_client::ClientRouteClass;
use codex_http_client::HttpClientBuilder;

let client = HttpClientBuilder::new()
    .default_headers(default_headers)
    .build_respecting_outbound_proxy_policy(
        &http_client_factory,
        api_url,
        ClientRouteClass::Api,
    )?;
```

终结方法（terminal method）的命名刻意保持明确。产品流量通常应使用
`build_respecting_outbound_proxy_policy`。`build_direct` 仅限特殊用途，应保留给有文档说明的需求，例如封闭的本地测试夹具（hermetic local test fixture）、本地主机回调（localhost callback），或出口路由由其他机制单独处理的沙箱（sandbox）流量。采用传输层默认行为和自定义 CA 回退行为的终结方法属于已弃用的旧版兼容路径，不得用于新的产品流量。

## 路由感知池化

当组件可能向多个 URL 发送请求或跟随重定向时，使用长生命周期的 `RouteAwareClientPool`：

```rust
use codex_http_client::ClientRouteClass;
use codex_http_client::RouteAwareClientPool;

let client_pool =
    RouteAwareClientPool::new(http_client_factory.clone(), ClientRouteClass::Api);
let response = client_pool.get(request_url).send().await?;
```

在 `RespectSystemProxy` 模式下，代理选择可能取决于完整 URL，而不仅仅是其源（origin）。
因此，连接池会解析每个请求 URL，并按解析出的路由缓存最多 16 个传输客户端。这既保留了连接复用能力，又避免了意外通过绑定到错误路由的客户端发送针对某个 URL 的请求。

重定向也需要同样的处理。Reqwest 通常会在一次客户端执行过程中自行跟随重定向，这会跳过 Codex 针对重定向目标的路由选择。在 `RespectSystemProxy` 模式下，连接池会自行跟随重定向，解析每一跳，并在源发生变化时移除敏感标头。

不要为每个请求创建新的 `HttpClient`、`HttpClientFactory` 或 `RouteAwareClientPool`。
应将客户端或连接池存储在负责该流量的组件中，以便复用其连接。

## 敏感请求数据

普通客户端会输出包含请求 URL 和响应标头的调试诊断信息。对于这些值可能包含凭据（credentials）的端点（endpoint），请使用
`HttpClientFactory::build_client_without_request_logging` 或
`RouteAwareClientPool::new_without_request_logging`。对应的 ChatGPT Cookie 池构造函数是 `with_chatgpt_cloudflare_cookies_without_request_logging`。

封装（wrapper）的 `Debug` 实现会对请求 URL 和解析出的代理设置进行脱敏，但调用方仍应尽可能避免将秘密信息放入 URL 中。

## 适配更高层的客户端

使用传输抽象的代码应转换已配置的封装，而不是构造原始的 reqwest 客户端：

```rust
use codex_http_client::ClientRouteClass;
use codex_http_client::ReqwestTransport;

let client = http_client_factory.build_client(api_url, ClientRouteClass::Api)?;
let transport = ReqwestTransport::from_http_client(client);
```

如果现有封装接口无法支持某个用例，应扩展 `codex-http-client`，而不是向另一个第一方包添加直接的 `reqwest` 依赖。