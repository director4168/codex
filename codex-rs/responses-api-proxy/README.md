<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-responses-api-proxy

#### 简要说明：

```
# Launch the proxy, dump request/response pairs to /tmp/proxy
cd path/to/codex/codex-rs
cargo build
echo $OPENAI_API_KEY | ./target/debug/codex-responses-api-proxy \
    --port 60001 \
    --dump-dir /tmp/proxy


# Add this to ~/.codex/config.toml:

[model_providers.codex-responses-api-proxy]
name = 'codex-responses-api-proxy'
base_url = 'http://127.0.0.1:60001/v1'
wire_api='responses'

[profiles.proxy]
model_provider = "codex-responses-api-proxy"


# Use it
codex -p proxy
```

# 详细文档

一个严格的 HTTP 代理（HTTP proxy），将 `POST /v1/responses` 转发到 OpenAI API
（`https://api.openai.com`）。默认使用 API 密钥（API key）进行身份验证，也可以使用
通过 GitHub Actions OIDC 获取的短期 OpenAI 凭据（credentials）。其他
请求均以 `403 Forbidden` 拒绝，但下文介绍的可选关闭
端点（endpoint）除外。

## API 密钥用法（默认）

**重要：** `codex-responses-api-proxy` 设计为由能够访问 `OPENAI_API_KEY` 的特权用户（privileged user）运行，以防止非特权用户查看或篡改该进程。不过，如果指定了 `--http-shutdown`，非特权用户_可以_向 `/shutdown` 发送 `GET` 请求来关闭服务器，因为非特权用户无法发送 `SIGTERM` 来终止该进程。

能够访问 `OPENAI_API_KEY` 的特权用户（即 `root` 或拥有 `sudo` 权限的用户）可运行以下命令启动服务器，因为 `codex-responses-api-proxy` 会从 `stdin` 读取身份验证令牌（auth token）：

```shell
printenv OPENAI_API_KEY | env -u OPENAI_API_KEY codex-responses-api-proxy --http-shutdown --server-info /tmp/server-info.json
```

随后，非特权用户可按如下方式运行 Codex，动态指定 `model_provider`：

```shell
PROXY_PORT=$(jq .port /tmp/server-info.json)
PROXY_BASE_URL="http://127.0.0.1:${PROXY_PORT}"
codex exec -c "model_providers.openai-proxy={ name = 'OpenAI Proxy', base_url = '${PROXY_BASE_URL}/v1', wire_api='responses' }" \
    -c model_provider="openai-proxy" \
    'Your prompt here'
```

非特权用户使用完毕后，可以使用 `curl` 关闭服务器（因为无法使用 `kill -SIGTERM`）：

```shell
curl --fail --silent --show-error "${PROXY_BASE_URL}/shutdown"
```

## GitHub Actions OIDC（OpenAI API）

代理可以用 GitHub Actions OIDC 身份换取短期 OpenAI
API 服务账户（service account）凭据。这样就不必在 GitHub 机密（secrets）中存储长期有效的
OpenAI API 密钥。这要求工作流（workflow）/作业（job）具有
`permissions: { id-token: write, contents: read }` 权限，并由 OpenAI 组织
所有者配置工作负载身份提供方（workload identity provider）和服务账户映射。
请参阅 [OpenAI GitHub Actions 联合身份验证指南](https://developers.openai.com/api/docs/guides/workload-identity-federation/github-actions)。
将提供方的受众（audience）设置为与工作流使用的值完全一致，并将
映射限制为可信的仓库、ref 和工作流声明（claims）。

在此模式下，stdin 提供的是 GitHub 的 `ACTIONS_ID_TOKEN_REQUEST_TOKEN`，**而不是**
签发的 GitHub OIDC JWT 或 OpenAI API 密钥。代理需要该请求
凭据，以便在长时间运行期间请求新的主体令牌（subject tokens）。

对于通过 npm 安装的代理，请使用 Node.js 24 或更新版本运行以下示例。
示例设置了 `NODE_OPTIONS=--disable-sigusr1`，以保护启动器的凭据
输入不被 Node 调试器访问。npm 包允许使用的某些较旧 Node 版本
不支持此选项，会在启动代理之前退出。若要在
不使用 Node.js 的情况下运行，请将示例中的 `codex-responses-api-proxy` 替换为
原生二进制文件的路径；保持相同的管道和环境处理方式。

通过 GitHub Actions 变量提供受众、提供方 ID 和服务账户 ID
（它们不是机密）。与 API 密钥示例一样，以特权用户身份
启动代理：

```bash
printenv ACTIONS_ID_TOKEN_REQUEST_TOKEN | (
  exec env -u ACTIONS_ID_TOKEN_REQUEST_TOKEN -u NODE_OPTIONS \
    NODE_OPTIONS=--disable-sigusr1 \
    codex-responses-api-proxy \
    --github-oidc \
    --oidc-audience "$OPENAI_WIF_AUDIENCE" \
    --identity-provider-id "$OPENAI_IDENTITY_PROVIDER_ID" \
    --service-account-id "$OPENAI_SERVICE_ACCOUNT_ID" \
    --github-oidc-request-url "$ACTIONS_ID_TOKEN_REQUEST_URL" \
    --http-shutdown --server-info /tmp/server-info.json
)
```

使用 `--github-oidc` 时，全部四个 OIDC 设置都是必需的；未使用该选项时，
这些设置均不被接受。如上所示，直接将可信 GitHub 运行器（runner）提供的
`ACTIONS_ID_TOKEN_REQUEST_URL` 传给 `--github-oidc-request-url`。
不要通过工作流输入、仓库内容或
不可信的子进程来设置或覆盖它。代理会将 GitHub 请求凭据发送到该
URL。它要求使用 HTTPS 并拒绝重定向，但不会验证目标地址是否
归 GitHub 所有。不要将其替换为 OIDC 签发者（issuer）或发现（discovery）URL。

在 OIDC 模式下，仅允许使用默认的 `https://api.openai.com/v1/responses` 上游（upstream），
并且令牌请求和 Responses 请求均禁用重定向。
Azure/自定义提供方 URL 在 API 密钥模式下仍可使用。

对于这两种凭据类型，都应使用真正的管道，如上面的示例所示。Bash
here-string 和 here-document 可能会创建包含
凭据且可进行随机定位的临时文件。如果在后台运行代理，不要用另一个 shell 包裹整个管道：
该 shell 在等待期间可能会保留原始的凭据环境。

代理会先执行一次初始交换，然后再写入服务器信息。它将
访问令牌（access token）保存在进程内存中，在令牌
过期前使用新的 GitHub JWT 续期，并将并发续期操作串行化。续期失败时，会以
HTTP 502 安全拒绝请求；它不会重复使用已过期的令牌，也不会重放 Responses POST 请求。它
会将失败结果共享给等待中的请求，并将后续交换尝试
延迟一秒；此后每次失败，延迟都会加倍，最长为 30 秒。交换成功
后会重置该延迟。如果 Responses 端点返回 401，代理
会透传该响应，并仅丢弃该请求所使用的凭据；
下一个请求可以获取新的凭据。

代理绝不会通过其本地 HTTP API 返回令牌。诊断信息中会隐藏令牌端点的错误
响应体以及包含凭据的 URL 错误。

**调用方责任：** 运行代理时，应沿用现有的特权进程
保护措施。在启动 Codex
或任何不可信子进程**之前**，从环境中移除 `ACTIONS_ID_TOKEN_REQUEST_TOKEN` 和
`ACTIONS_ID_TOKEN_REQUEST_URL`。代理无法为其他步骤清理父级 GitHub
运行器的环境。绝不要将 GitHub 或 OpenAI 持有者令牌（bearer tokens）
放入参数、Codex 配置、服务器信息文件、`GITHUB_OUTPUT` 或
`GITHUB_ENV` 中。保持与 API 密钥模式相同的权限分离（privilege separation）。OIDC
模式使用标记为敏感的 HTTP 头（HTTP headers），并将临时凭据
缓冲区清零；对于经由 HTTP/JSON 客户端传递的令牌，它不提供 API 密钥处理路径所具备的保证，即使用单次静态分配并经 mlock 锁定的内存。

## 行为

- 默认从 `stdin` 读取 API 密钥。使用 `--github-oidc` 时，改为读取 GitHub OIDC 请求凭据；详见上文。
- 在 API 密钥模式下，将头字段值格式化为 `Bearer <key>`，并尝试对保存该头字段的内存调用 `mlock(2)`，以防止其被换出到磁盘。
- 监听指定端口；如果未指定 `--port`，则监听临时端口（ephemeral port）。
- 仅接受完全匹配的 `POST /v1/responses`（不含查询字符串）。请求体会转发到配置的上游（默认为 `https://api.openai.com/v1/responses`），其中 `Authorization` 设置为所选 API 密钥或 OpenAI 访问令牌。所有原始请求头（传入的 `Authorization` 除外）都会转发到上游，`Host` 则被覆盖为上游主机。对于其他请求，除可选的关闭端点外，均返回 `403`。
- 可选择写入包含服务器信息的单行 JSON 文件，当前内容为 `{ "port": <u16>, "pid": <u32> }`。
- 可选择将请求/响应的 JSON 转储（dumps）写入某个目录。每个被接受的请求都会生成一对文件，共享相同的序号/时间戳前缀，例如 `000001-1846179912345-request.json` 和 `000001-1846179912345-response.json`。除 `Authorization` 及名称中包含 `cookie` 的头字段会被脱敏外，其余头字段值均完整写入转储。请求体和响应体在可能的情况下以解析后的 JSON 写入，否则以 UTF-8 文本写入。
- 可选的 `--http-shutdown` 会启用 `GET /shutdown`，以退出码 `0` 终止进程。这允许一个用户（例如 `root`）启动代理，再由主机上的另一个非特权用户将其关闭。

## 命令行接口（CLI）

```
codex-responses-api-proxy [--port <PORT>] [--server-info <FILE>] [--http-shutdown] [--upstream-url <URL>] [--dump-dir <DIR>]
  [--github-oidc --oidc-audience <AUDIENCE> --identity-provider-id <ID>
   --service-account-id <ID> --github-oidc-request-url <URL>]
```- `--port <PORT>`：在 `127.0.0.1` 上绑定的端口（port）。如果省略，则选择一个临时端口（ephemeral port）。
- `--server-info <FILE>`：如果设置，代理（proxy）会在开始监听后写入一行 JSON，内容为 `{ "port": <PORT>, "pid": <PID> }`。
- `--http-shutdown`：如果设置，则启用 `GET /shutdown`，以退出码 `0` 退出进程。
- `--upstream-url <URL>`：用于转发请求的绝对 URL（absolute URL）。默认为 `https://api.openai.com/v1/responses`。
- `--dump-dir <DIR>`：如果设置，则在此目录下为每次接受的代理调用写入一个请求 JSON 文件和一个响应 JSON 文件。文件名使用相同的序列号/时间戳前缀，便于关联每对文件。
- 在 API 密钥（API-key）模式下，身份验证（authentication）使用 `Authorization: Bearer <key>`；在 OIDC 模式下，使用 `Authorization: Bearer <OpenAI access token>`。

例如，对于 Azure（请确保你的部署接受 `Authorization: Bearer <key>`）：

```shell
printenv AZURE_OPENAI_API_KEY | env -u AZURE_OPENAI_API_KEY codex-responses-api-proxy \
  --http-shutdown \
  --server-info /tmp/server-info.json \
  --upstream-url "https://YOUR_PROJECT_NAME.openai.azure.com/openai/deployments/YOUR_DEPLOYMENT/responses?api-version=2025-04-01-preview"
```

## 注意事项

- 仅允许 `POST /v1/responses`。不允许任何查询字符串（query string）。
- 所有请求头（request header）都会转发给上游（upstream）调用（但会覆盖 `Authorization` 和 `Host`）。响应状态和内容类型（content-type）与上游保持一致。

## 安全加固细节

我们采取了谨慎的措施，限制对保留在内存中的 `OPENAI_API_KEY` 值的访问和复制：

- 我们利用 [`codex_process_hardening`](https://github.com/openai/codex/blob/main/codex-rs/process-hardening/README.md)，使 `codex-responses-api-proxy` 在标准进程加固（process hardening）技术的保护下运行。
- 启动时，我们在栈（stack）上分配一个 `1024` 字节的缓冲区（buffer），并将 `"Bearer "` 复制到缓冲区的开头。
- 然后，我们从 `stdin` 读取内容，并将其复制到缓冲区中 `"Bearer "` 之后的位置。
- 验证密钥匹配 `/^[a-zA-Z0-9_-]+$/`（且未超出缓冲区容量）后，我们从该缓冲区创建一个 `String`（因此数据现在位于堆（heap）上）。
- 我们使用 https://crates.io/crates/zeroize 将栈上分配的缓冲区清零，以免清零操作被编译器优化掉。
- 我们对 `String` 调用 `.leak()`，以便将其内容视为 `&'static str`，因为它会在进程剩余的生命周期内一直存在。
- 在 UNIX 上，我们对 `&'static str` 所指向的内存调用 `mlock(2)`。
- 在构建 HTTP 请求时使用 `&'static str` 时，我们使用 `HeaderValue::from_static()`，以避免复制 `&str`。
- 我们还对 `HeaderValue` 调用 `.set_sensitive(true)`，这在理论上会向 HTTP 协议栈（HTTP stack）的其他部分表明，应对该请求头给予“特殊保护”，以避免泄露：

https://github.com/hyperium/http/blob/439d1c50d71e3be3204b6c4a1bf2255ed78e1f93/src/header/value.rs#L346-L376