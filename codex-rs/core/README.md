<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-core

此软件包（crate）实现了 Codex 的业务逻辑，供各种使用 Rust 编写的 Codex 用户界面（UI）使用。

## Wine-exec 集成测试

在 x86-64 Linux 上，运行
`bazel test //codex-rs/core:core-all-wine-exec-test`，针对 Windows 执行服务器（exec server）运行共享测试套件。

本地执行以宿主操作系统为目标，Docker 以 Linux 为目标，Wine exec 以
Windows 为目标。请根据测试的依赖条件选择跳过宏（skip macro）：

- `skip_if_target_windows!`：Windows 目标平台行为。
- `skip_if_host_windows!`：Windows 宿主平台限制。
- `skip_if_remote!`：仅适用于本地的测试行为。
- `skip_if_no_remote_env!`：仅适用于远程的测试行为。
- `skip_if_wine_exec!`：Wine 专用测试运行器（runner）的技术债务。

## 依赖项

请注意，`codex-core` 假定环境中存在某些辅助工具。目前的支持矩阵如下：

### macOS

要求存在 `/usr/bin/sandbox-exec`。

使用 workspace-write 沙箱（sandbox）策略时，Seatbelt 配置文件（profile）允许
在配置的可写根目录（writable roots）下写入，同时将 `.git`（目录或
指针文件）、解析后的 `gitdir:` 目标以及 `.codex` 保持为只读。

网络访问和文件系统读写根目录由
`SandboxPolicy` 控制。Seatbelt 接收解析后的策略并强制执行。

Seatbelt 还保留了旧版默认偏好设置读取权限
（`user-preference-read`），以满足由 cfprefs 支撑的 macOS 行为的需要。

### Linux

当 `arg0` 为 `codex-linux-sandbox` 时，要求包含 `codex-core` 的二进制文件运行等效于 `codex sandbox` 的操作。详情请参阅 `codex-arg0` 软件包。

Linux 沙箱同时接受旧版 `sandbox_mode` 配置和权限
配置文件。Bubblewrap 强制执行文件系统限制，并为托管代理路由（managed proxy routes）提供网络
命名空间（network namespace）。即使设置了 `features.use_legacy_landlock`，托管路由
也会选择 bubblewrap。如果没有托管路由，且策略限制文件系统写入，辅助程序
就会拒绝使用旧版 Landlock。在具有完整
磁盘写入权限时，它可以在进程内施加网络限制。

只要可用，Linux 沙箱辅助程序就会优先使用 `PATH` 中找到的第一个不在
当前工作目录内的 `bwrap`。如果 `bwrap` 存在，但
版本过旧、不支持 `--argv0`，辅助程序会继续使用系统 bubblewrap，并
为内部重新执行（re-exec）切换到不使用 `--argv0` 的兼容路径。如果
缺少 `bwrap`，则会回退到 Codex 随附的 `codex-resources/bwrap`
二进制文件，且 Codex 会通过其常规通知路径显示启动警告，而不是
直接由沙箱辅助程序打印。
当 bubblewrap 无法创建用户命名空间（user namespaces）时，Codex 也会显示启动警告。
WSL2 使用常规的 Linux bubblewrap 路径。WSL1 不支持
bubblewrap 沙箱隔离，因为它无法创建所需的用户
命名空间，因此，对于会进入 bubblewrap 路径的沙箱化 shell 命令，Codex 会在调用 `bwrap` 之前
将其拒绝。

### Windows

Windows 仍然支持旧版 `SandboxPolicy` / `sandbox_mode` 配置。
旧版 `read-only` 和 `workspace-write` 策略隐含完整的
文件系统读取权限；精确的可读根目录（readable roots）则由拆分式
文件系统策略（split filesystem policies）表示。

提权的 Windows 沙箱还支持：

- 旧版 `ReadOnly` 和 `WorkspaceWrite` 行为
- 需要精确的可读根目录、精确的可写
  根目录，或在可写根目录下额外划定只读例外区域（read-only carveouts）的拆分式文件系统策略
- 当拆分式文件系统策略请求平台默认设置时，由后端管理的、基本执行所需的系统读取根目录，例如
  `C:\Windows`、`C:\Program Files`、`C:\Program Files (x86)` 和
  `C:\ProgramData`

未提权的受限令牌（restricted-token）后端仍然支持旧版 `ReadOnly` 和 `WorkspaceWrite` 行为所使用的旧版完整读取
Windows 模型。它还
支持一个范围有限的拆分式文件系统子集：具有完整读取权限的拆分式策略，其
可写根目录仍与旧版 `WorkspaceWrite` 根目录集合一致，但在这些可写根目录下增加了额外的
只读例外区域。

新的 `[permissions]` / 拆分式文件系统策略在 Windows 上仍受支持，
但前提是所选 Windows 后端能够直接强制执行这些策略，或者这些策略能够
与旧版 `SandboxPolicy` 模型往返转换而不改变语义。
对于需要直接显式划定不可读例外区域（`none`），或
需要在只读例外区域下重新开放可写后代路径的策略，系统仍会采取失败时拒绝（fail closed）的方式，
而不是降低强制执行力度后继续运行。

### 所有平台

当 `arg1` 为 `--codex-run-as-apply-patch` 时，要求包含 `codex-core` 的二进制文件模拟虚拟
`apply_patch` 命令行界面（CLI）。详情请参阅
`codex-arg0` 软件包。

## 本地 MCP OAuth 凭据

当宿主为 MCP 服务器提供身份验证时，请在 `config.toml` 中设置以下
顶层选项。

```toml
mcp_oauth_credentials_store = "disabled"
```

这会在连接和重新连接时跳过本地 MCP OAuth 凭据查找。
Codex 会使用为该服务器提供的请求头（headers）或持有者令牌（bearer token）。显式的本地
OAuth 登录和令牌保存操作会返回存储已禁用错误。删除令牌
会跳过本地存储，从而保留现有凭据。技能（Skill）依赖项
安装会跳过自动登录步骤。默认策略为 `"auto"`。

企业 MCP 服务器可以在设为 `"disabled"` 时使用已登录账户的授权（grant）。
Codex 会跳过回退到已保存企业授权的操作，并在
退出登录时保留该授权。

## 运行时身份验证（实验性）

运行时身份验证（runtime authentication）默认关闭。要启用它，请在 `config.toml` 中设置：

```toml
[features.runtime_agent_instances]
enabled = true
mode = "dual_header"
```

`dual_header` 会发送现有的行为主体（actor）凭据和一个新生成的智能体断言（agent assertion）。
`assertion_only` 仅发送断言。后者需要后端支持；
注册失败时不会回退到仅携带凭据的请求。非 OpenAI
提供商和第三方 MCP 身份验证保持现有行为不变。

`requirements.toml` 中的同名表会固定启用状态和模式。与之冲突的
显式模式会被拒绝。旧的布尔值 `runtime_agent_instances = true`
仍然有效，除非要求中固定了模式，否则使用默认模式（`dual_header`）。
仅向能够理解类型化要求（typed requirements）的客户端版本下发这些要求。

运行框架（harness）拥有运行时（runtime）及其仅保存在内存中的签名密钥（signing key）。常规令牌
刷新会复用该运行时；凭据来源或行为主体上下文发生变化时，则需要新的
运行时。选择运行时身份验证后，旧版 `AgentIdentity`
凭据会迁移为同一行为主体的已保存 OAuth 凭据，并移除
持久化的签名密钥。如果不存在匹配的行为主体凭据，则需要通过受支持的
方式登录。常规凭据加载不会执行此迁移。

云配置包（cloud-config bundle）和要求的获取操作会保留其仅限特定端点的
引导身份验证（bootstrap authentication），包括运行时初始化之后的刷新操作。