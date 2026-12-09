<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# ThreadManager 示例

这是一个小型的一次性运行二进制程序（one-shot binary），使用
`codex-core-api` 中的 `ThreadManager` 启动一个 Codex 线程（thread），
提交单个用户轮次（user turn），并打印最终的助手消息（assistant message）。

身份验证（authentication）使用 `CODEX_HOME` 下配置的凭据存储（credential storage），包括
`cli_auth_credentials_store`、`mcp_oauth_credentials_store` 和
`features.secret_auth_storage`。程序会遵循本地托管身份验证要求和身份验证
路由设置。这也适用于 `cargo run` 构建。其他
执行设置仍使用示例的内置配置。

```sh
cargo run -p codex-thread-manager-sample -- "Say hello"
```

使用 `--model` 覆盖已配置的默认模型（model）：

```sh
cargo run -p codex-thread-manager-sample -- --model gpt-5.2 "Say hello"
```

也可以通过管道将提示词（prompt）传入标准输入（stdin）：

```sh
printf 'Say hello\n' | cargo run -p codex-thread-manager-sample
```