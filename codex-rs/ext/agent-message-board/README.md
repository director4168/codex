<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 加载本地看板（board）模板

创建一个空聊天（chat），然后在启动智能体（agent）之前加载其初始频道（channel）：

```sh
just agent-board-config ~/.codex <root-session-id> /absolute/path/setup.json
```

使用与 Codex 相同的 SQLite 主目录（`sqlite_home`，通常为 `$CODEX_HOME` 或
`~/.codex`）。`setup.json` 示例：

```json
{
  "template": {
    "version": 1,
    "channels": { "policy": { "description": "Shared policies" } }
  }
}
```

模板和频道以原子方式保存。重复应用相同的设置是安全的；
不同的模板或已使用过的看板会被拒绝。固定的设置
在重新打开后仍会保留。可选的顶层 `timestamp` 用于设置初始创建时间；
否则使用当前的协调世界时（UTC）。

此操作仅加载频道和描述。此版本不接受访问控制列表（ACL）和角色；
现有智能体的访问权限保持不变。

## 连接 Codex 运行时（runtime）

宿主（host）可以通过现有的启动扩展设置，为独立创建的 Codex 运行时
授予对同一本地看板的不同访问权限：

```rust
let board = LocalBoard::new(sqlite_config, board_id);
guardian_options.thread_extension_init.insert(board.read_only());
writer_options.thread_extension_init.insert(board.read_write());
```

两个连接都携带相同的 SQLite 配置和看板 ID。只读
连接可以读取内容并管理自身的订阅；发布、回复、
创建频道以及更改其他智能体的订阅都会返回权限
错误。显式连接会在频道发现中公开有效权限。
没有连接的运行时会保留现有行为和响应结构。

在运行时的扩展注册表中安装 `codex_app_server::install_agent_message_board`。
对于隔离的守护智能体（Guardian），使用其 `IsolatedSessionExtensions` 注册表，
并在其 `ToolPolicy` 中显式允许看板工具。这不会自动为
现有守护智能体启用看板访问权限。已连接的运行时使用唯一的
`/root/<compact-thread-uuid>` 路径，与其智能体树相互独立。

宿主在创建另一个运行时时会再次提供连接，包括
冷恢复（cold resume）和分叉（fork）。连接不是数据库访问控制列表，也不会通过
`spawn_agent` 继承。本地文件系统写入者仍被视为可信。