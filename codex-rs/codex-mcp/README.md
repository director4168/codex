<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# Codex MCP 运行时（runtime）

此包（crate）管理 Codex 的 MCP 连接、工具调用（tool calls）及其捕获的授权依据（authority）。

## 沙箱（sandbox）请求元数据（metadata）

MCP 服务器通过声明实验性的 `codex/sandbox-state` 能力（capability），
在工具调用中接收沙箱元数据。迁移期间，使用已弃用的能力名称
`codex/sandbox-state-meta` 也会启用同一约定。

Codex 在请求的 `_meta` 对象中提供以下条目：

| 键                        | 值                                                                                                                    |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `codex/sandbox-state`      | 传递给 `codex sandbox --sandbox-state-json` 的不透明策略（opaque policy）。                                                           |
| `codex/sandbox-state-meta` | 以已弃用名称提供的同一策略的完全相同副本。                                                              |
| `codex/sandbox-launcher`   | 可用时，这是一个包含绝对路径 `codexExecutable` 的对象，该路径指向 MCP 服务器主机上经过验证的完整 Codex 命令行界面（CLI）。 |

使用启动器（launcher）路径调用 `sandbox --sandbox-state-json`，将整个
状态值序列化为单个参数，后接 `--` 和要运行的命令。
该状态既不包含启动器发现数据，也不包含弃用消息。
请转发原始值，而不是将其反序列化后重新构造，以保留未知的策略字段。
这两个状态名称互为别名，并非两项独立的
策略；新的使用方应优先使用 `codex/sandbox-state`。

启动器元数据目前仅适用于本地标准输入输出（stdio）服务器。HTTP
端点（包括环回地址）或远程执行器并不意味着与执行框架（harness）共享
文件系统。当启动器路径未知、
无法表示为 UTF-8，或未通过缓存的能力探测（capability probe）时，Codex 会省略启动器。
启动器缺失并不授权执行 PATH 搜索或回退到无沙箱执行。需要启动器的服务器
必须默认拒绝（fail closed），或要求操作人员明确选择退出。

状态和启动器描述的是发起请求的那次调用。启动
长时间运行的子进程或缓存受策略约束的结果时，应同时保留二者；在复用之前，
若授权依据发生变化，必须拒绝复用。模型提供的工具参数不构成授权依据。
传输类型（wire types）请参阅 [`sandbox_metadata.rs`](src/sandbox_metadata.rs)，
执行环境选择请参阅 [`binding.rs`](src/binding.rs)。