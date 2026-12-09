<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 工作负载身份断言（Workload identity assertions）

此程序包（crate）将断言交换为短期有效的 OpenAI 访问令牌（access token）。
交换机制会将访问令牌缓存在内存中，并在需要刷新时重新获取断言。
登录程序包根据进程环境选择并固定来源。

默认仍从文件获取：设置 `OPENAI_FEDERATION_RULE_ID` 和指向绝对路径的
`OPENAI_IDENTITY_TOKEN_FILE`。每次交换都会重新打开该文件。

若要在 Unix 上通过 SPIFFE 工作负载 API（Workload API）获取断言，请为持有凭据的
Codex 进程配置以下环境变量：

```sh
export OPENAI_FEDERATION_RULE_ID="<federation-rule-id>"
export OPENAI_IDENTITY_TOKEN_SOURCE="spiffe"
export SPIFFE_ENDPOINT_SOCKET="unix:///run/spire/agent.sock"
export OPENAI_SPIFFE_AUDIENCE="<audience-accepted-by-the-federation-rule>"
export OPENAI_SPIFFE_ID="spiffe://example.org/workload"
```

如果代理（agent）恰好返回一个 JWT-SVID，则 `OPENAI_SPIFFE_ID` 为可选项。
在 SPIFFE 模式下，必须取消设置 `OPENAI_IDENTITY_TOKEN_FILE`。仅在环境中存在
`SPIFFE_ENDPOINT_SOCKET` 并不会启用工作负载身份认证。
不支持 TCP 端点（endpoint）。远程 app-server 部署需要在负责认证的主机上提供该
套接字（socket）。

Codex 调用标准的 `FetchJWTSVID` 远程过程调用（RPC），并携带 SPIFFE 安全元数据（metadata）。
它会将 JWT-SVID 保留在内存中用于交换，并在后续获取时重新连接。
连接和请求的总耗时上限为十秒。
令牌端点仍负责验证签名和有效期。
代理可能会重复使用 JWT-SVID；启用断言重放保护（assertion replay protection）的部署
必须相应地配置其签发方（issuer）。

代理的工作负载证明策略（workload-attestation policy）控制哪些进程可以获取
该身份。此功能不会向沙箱化工具授予套接字权限，
也不会将持有者令牌（bearer token）绑定到主机。OpenAI 专用的 WIF 设置会从
模型启动的环境中移除；标准 SPIFFE 端点变量对其他工作负载
仍保持现有行为。