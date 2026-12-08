# Codex TUI 简体中文版本

此目录将终端交互界面的内置提示改为简体中文。覆盖登录和初始化、命令说明、输入框与快捷键、模型与权限选择、审批、会话管理、智能体和旁支对话、工作树、技能与插件、MCP、状态与用量、语音、导入向导、对话记录及反馈页面。

当前采用直接翻译界面字符串的方式，中文为默认显示语言，不需要配置语言选项。来自模型目录和功能目录的已知内置说明，在 `src/zh_cn.rs` 的显示层转换。

## 范围与约定

- 仅修改 `codex-rs/tui`。共享协议、核心执行逻辑和其他客户端保持原有语言与接口。
- `/model`、`/permissions` 等命令、快捷键名称、配置键、模型 ID、工具名、路径和用户内容保留原值。
- 模型回复、服务器动态错误、远程公告，以及第三方技能、插件和 MCP 提供的任意说明，不会自动翻译。未知目录内容原样显示。
- 服务器返回文本中用于解析的标记仍须保持英文，例如 `Reconnecting... `、`Script completed\n`、`Script error:`。应先解析，再翻译显示结果。
- 表格填充按终端显示宽度计算，复用 `src/width.rs` 的 `pad_to_width`。不能用字符串字节数或 Rust 格式串的字符数填充中文列。
- 超链接的字节偏移与终端列宽是两种不同的数据，不得混用。

常用术语：thread 为“会话”或“对话”，agent 为“智能体”，reasoning effort 为“推理强度”，worktree 为“工作树”，approval 为“审批”，credits 为“点数”。Token、MCP、API、ChatGPT、Codex 等技术名词保留。

## 验证

在 `codex-rs` 下运行：

```sh
cargo fmt -p codex-tui -- --check
cargo check --locked -p codex-tui
cargo test --locked -p codex-tui --lib
```

中文字符改变宽度和换行位置，因此快照必须由真实渲染测试重新生成并审阅，不能直接对 `.snap` 做文字替换。重点检查窄终端中的审批按钮、输入框底部提示、会话列表、插件状态列、状态页面和包含中文标签的超链接。

## 服务器构建

本次按要求使用 `server` 命令传输 lz4 项目归档，并在 `/home/_Codex/codex-main` 构建。工具链安装在 `/home/_Codex/build-tools`。仓库指定 Rust 1.99.1。

`codex-tui` 是独立 TUI 入口；主 `codex` CLI 也会使用同一个 TUI crate。构建独立入口：

```sh
cargo build --locked -p codex-tui --bin codex-tui
```

开发构建时可设置 `CARGO_INCREMENTAL=0`、`CARGO_PROFILE_DEV_DEBUG=0`，减少服务器磁盘占用。构建和测试的最终结果以实际日志为准。

## 本次交付验证记录

严格 TUI 库测试结果：

```text
test result: ok. 6608 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 475.50s
```

测试使用 `CI=1 INSTA_UPDATE=no`，并清除 `INSTA_FORCE_PASS` 与 `INSTA_FORCE_UPDATE`；没有自动更新快照。`cargo fmt -p codex-tui -- --check` 通过。

4 个忽略项分别是 Windows 专用 AltGr 测试，以及由父测试调用的 3 个 PTY 子进程入口。统计范围为 TUI 库测试，不代表整个仓库或各平台的所有测试。

Linux x86_64 程序使用 dev profile（未优化、关闭调试信息、已 strip），需要 glibc 2.39+、OpenSSL 3 和 UTF-8 终端。真实 PTY 已验证中文欢迎页、登录选项、方向键和 Ctrl+C 正常退出；未登录账号或发送实际模型请求。完整证据位于外层交付目录的 `validation/`。
