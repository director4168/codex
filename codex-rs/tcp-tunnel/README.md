<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# SSH 门户（portal）传输（transport）

将 `codex tcp-tunnel --environment-id ENV` 用作 OpenSSH 的 `ProxyCommand`。辅助程序（helper）优先使用 QUIC/HTTP/3，在 250 ms 后启动 TLS/HTTP/2，并选择首个通过身份验证且被已验证网关（gateway）接受的 CONNECT。传输、凭据（credential）获取和准入（admission）共用一个十秒的连接建立时限。SSH 字节绝不会跨传输重放。

当标准 HTTPS 代理（proxy）设置选定代理时，辅助程序会使用该路由，而不会尝试直接使用 QUIC。它遵循 `HTTPS_PROXY`、`ALL_PROXY`、`NO_PROXY` 和受支持的操作系统代理配置，通过隧道连接到网关，并在发送准入凭据之前验证网关的 TLS 证书。直接 TCP 连接会在解析得到的地址之间竞速，直到 TLS 和 HTTP/2 就绪。

原生 OAuth 会自动回退（fallback）。不要设置 `--transport`（默认值
为 `auto`）。如果 HTTP/3 CONNECT 被阻止，TCP 尝试仍可能成功。
如果 HTTP/2 CONNECT 也被阻止，辅助程序会通过 WebSocket 重试一次。
被阻止是指收到 405、501，或带有 `Server: Zscaler/...` 的 403。普通的 401 或
403 会终止连接建立。如果 TLS 选择 HTTP/1.1，辅助程序会直接使用 WebSocket。
所有尝试共用相同的网关、代理、TLS 信任配置、凭据以及十秒
时限。显式指定的 HTTP 代理仍必须允许建立通往网关的外层隧道。

诊断时，`--transport websocket` 可强制进行协议升级（upgrade），而
`--transport connect` 会将辅助程序限制为仅使用 H3/H2。

协议升级通过向 `/v1/tcp-tunnel` 发送 GET 请求完成，请求带有原生 OAuth 标头（header）和
`portals-tcp-v1` 子协议（subprotocol）。每条二进制消息最多承载 64 KiB。
空的二进制消息表示该方向的流结束（EOF）。任一端都可以先结束
写入。远端 EOF 会关闭通往 SSH 的管道（pipe），而尚未完成的上传
会继续进行。两个方向都结束后，网关会关闭 WebSocket。

桌面端使用相同的标准输入输出（stdio）通道，并使用位于私有目录中的一次性 `--token-file`。OAuth 使用环境 ID 和已发布端口。旧版 JWT 准入使用 `--target IP:PORT`，并始终使用 CONNECT。辅助程序仅在验证网关后才会读取并删除令牌文件（token file）。每个辅助程序进程均由 SSH 管理。多路复用（multiplexing）由 OpenSSH ControlMaster 负责。

在 Linux 上，运行 `codex-rs/tcp-tunnel/tests/real-ssh.sh`，通过真实的 OpenSSH 服务器和 HTTP/3 隧道，验证完整上传以及本地标准输入（stdin）仍保持打开时的远端退出。它需要 OpenSSH、Python、`timeout` 和常规 Rust 测试工具。