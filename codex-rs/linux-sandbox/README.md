<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-linux-sandbox

此包（crate）负责生成：

- 一个用于 Linux 的 `codex-linux-sandbox` 独立可执行文件，随 Node.js 版 Codex 命令行界面（CLI）一同分发
- 一个库包，将该可执行文件的业务逻辑暴露为 `run_main()`，以便
  - `codex-exec` CLI 可以检查其 arg0 是否为 `codex-linux-sandbox`，如果是，则按 `codex-linux-sandbox` 的方式执行
  - `codex` 多工具 CLI 也应具备同样的行为

此辅助程序使用 bubblewrap 进行文件系统（filesystem）和命名空间（namespace）隔离，并使用 seccomp
进行系统调用（syscall）过滤。`src/seccomp.rs` 设置 `PR_SET_NO_NEW_PRIVS` 并安装
seccomp 过滤器；它还保留了旧版 Landlock 文件系统实现。
`src/linux_run_main.rs` 通过 `LinuxSandboxCommand` 协调这些阶段。
端到端（End-to-end）测试覆盖位于 `tests/suite/sandbox.rs` 及其他测试套件模块中。

### 透明 TCP（Transparent TCP）

```sh
codex sandbox --transparent-tcp --permission-profile db -- psql -h pg.example
```

Rust 沙箱（sandbox）辅助程序内置 TCP 协议栈（TCP stack）。Codex 会自动启动它。
Linux 主机需要在 `PATH` 中提供发行版的 `bwrap`，支持用户和网络命名空间、IPv6，
并具有对 `/dev/net/tun` 的读写权限。
对于原生数据库端口，请使用完整的托管 SOCKS5 模式。透明 TCP 默认使用
进程 ID（PID）隔离，在专用环境中还支持 exec-server 的
`--linux-sandbox-pid-namespace=inherit`。
有关代理配置、执行器范围的流量捕获和 HTTP CONNECT 路由，请参阅 [exec-server 设置](../exec-server/README.md#transparent-tcp)。

私有 DNS 存根（DNS stub）将最多 8,192 个名称映射到 `198.18.0.0/15`
和 `fdc0:de00::/96` 中的固定地址。中继（relay）将原始名称和端口发送给归属的代理；
字面地址（包括 hosts 文件中的条目）会作为 IP 地址进行检查。未知的
合成地址会被拒绝。环回（Loopback）流量保持在本地。每个桥接（bridge）允许 128 个并发
连接。当 TCP 协议栈已满时，客户端会重试用于建立连接的 SYN。中继通过私有命名空间 TCP 表中的
两个端点及其索引节点（inode）来识别每个原生套接字（socket）。关闭该
套接字会取消其等待批准的连接，即使其他客户端正在使用相同的
目标地址也是如此。仅关闭写入端的客户端仍可接收回复。通用 UDP、
QUIC、ICMP、旧版 Landlock 和 procfs 回退机制不在此模式的支持范围内。

启用 PID 隔离时，中继运行在命名空间的 PID 1 进程中。当它
退出时，内核会终止该 PID 命名空间中的其余进程。
启用 PID 继承时，监督进程（supervisor）将中继和命令作为独立的
子进程运行。清理行为取决于哪个进程先退出。

- 如果中继先终止，监督进程会向命令的
  进程组及命令本身发送 `SIGKILL`。已脱离该进程组的后代进程可能
  继续存活。
- 如果监督进程先终止，中继和命令会收到
  父进程终止时触发的 `SIGKILL`。后台后代进程即使
  仍处于命令的进程组中，也可能继续存活。这是
  PID 继承模式在启动器终止时的一项现有限制。

关闭透明 TCP 时，只要可用，Codex 就会优先使用 `PATH` 中找到的、
位于当前工作目录之外的第一个 `bwrap`。如果 `bwrap`
存在但版本过旧，不支持
`--argv0`，辅助程序会继续使用系统 bubblewrap，并在内部重新执行（re-exec）时切换到
不使用 `--argv0` 的兼容路径。如果缺少 `bwrap`，
辅助程序会回退到 Codex 随附的 `codex-resources/bwrap`
二进制文件。
缺少 `bwrap` 时，Codex 还会显示启动警告，让用户知道它
正在回退到随附的辅助程序。当 bubblewrap 无法创建用户命名空间时，Codex
也会通过相同的启动警告路径发出提示。WSL2 遵循常规的
Linux bubblewrap 路径。WSL1 不支持 bubblewrap 沙箱隔离，因为
它无法创建所需的用户命名空间，因此 Codex 会拒绝执行那些
将进入 bubblewrap 路径的沙箱化 shell 命令。

**当前行为**

- 仍然支持旧版 `sandbox_mode` 配置，并会在
  沙箱执行前将其转换为 `PermissionProfile`。
- Bubblewrap 是默认的文件系统沙箱。
- 如果 `PATH` 中存在位于当前工作目录之外的 `bwrap`，
  辅助程序就会使用它。
- 如果 `bwrap` 存在但版本过旧，不支持 `--argv0`，辅助程序会在
  内部重新执行时使用不带 `--argv0` 的兼容路径。
- 如果缺少 `bwrap`，辅助程序会回退到随附的
  `codex-resources/bwrap` 路径。
- 如果缺少 `bwrap`，Codex 还会显示启动警告，而不是
  由沙箱辅助程序直接打印。
- 如果 bubblewrap 无法创建用户命名空间，Codex 会显示启动警告，
  而不是等到运行时沙箱失败。
- WSL2 使用常规的 Linux bubblewrap 路径。
- WSL1 不支持 bubblewrap 沙箱隔离；Codex 会在调用 `bwrap` 之前，
  拒绝执行需要使用 bubblewrap 路径的沙箱化 shell 命令。
- 文件系统受限的执行需要 bubblewrap。这些策略会拒绝使用旧版 Landlock
  选项，因为它无法隔离 app-server 的 Unix 套接字。
  升级时请禁用 `features.use_legacy_landlock`。
- Bubblewrap 会保留 `PermissionProfile` 中嵌套的只读和拒绝访问
  文件系统规则。
- 托管代理路由需要 bubblewrap 的网络命名空间，即使设置了
  `features.use_legacy_landlock` 也是如此。
- 启用 bubblewrap 时，辅助程序会在建立文件系统视图后，在进程内应用
  `PR_SET_NO_NEW_PRIVS` 和 seccomp 过滤器。受限
  网络策略会阻止网络系统调用；文件系统受限但网络
  不受其他限制的策略仍会阻止 `AF_VSOCK` 套接字。所有过滤
  模式都会阻止 `io_uring`，以防绕过套接字族限制。
- 启用 bubblewrap 时，默认通过 `--ro-bind / /` 将文件系统设为只读。
- 启用 bubblewrap 时，通过 `--bind <root> <root>` 叠加可写根目录。
- 启用 bubblewrap 时，可写根目录下受保护的子路径（例如
  `.git`、
  解析后的 `gitdir:` 和 `.codex`）会通过 `--ro-bind` 重新设为只读。
- 启用 bubblewrap 时，重叠的拆分策略
  条目会按路径的具体程度依次应用，使范围更小的可写子路径
  能够在范围更大的只读或拒绝访问父路径下重新开放访问，同时范围更小的拒绝访问子路径
  仍然优先。例如，`/repo = write`、`/repo/a = none`、`/repo/a/b = write`
  会使 `/repo` 保持可写，拒绝访问 `/repo/a`，并将 `/repo/a/b` 重新开放为
  可写。
- 启用 bubblewrap 时，不可读的通配模式（glob）条目会在
  启动沙箱之前展开，匹配的文件会在 bubblewrap 中被屏蔽：

  ```text
  Prefer:   rg --files --hidden --no-ignore --glob <pattern> -- <search-root>
  Fallback: internal globset walker when rg is not installed
  Failure:  any other rg failure aborts sandbox construction
  ```

  用户可以为每个权限配置文件（permissions profile）设置扫描深度上限：

  ```toml
  [permissions.workspace.filesystem]
  glob_scan_max_depth = 2

  [permissions.workspace.filesystem.":workspace_roots"]
  "**/*.env" = "none"
  ```- 启用 bubblewrap 时，对于可写根目录（writable roots）内路径中含有符号链接（symlink）的受保护路径，以及不存在的受保护路径，
  会通过在符号链接或第一个缺失的路径组件上挂载 `/dev/null` 来阻止访问。
- 启用 bubblewrap 时，辅助程序（helper）会通过 `--unshare-user` 显式隔离用户命名空间（user namespace）。
  默认情况下，它还会通过 `--unshare-pid` 创建 PID 命名空间（PID namespace）。
- 启用 bubblewrap 且网络受限但未使用代理路由（proxy routing）时，辅助程序还会
  通过 `--unshare-net` 隔离网络命名空间（network namespace）。
- 在托管代理模式（managed proxy mode）下，辅助程序使用 `--unshare-net` 和内部的
  TCP->UDS->TCP 路由桥，使工具流量只能到达已配置的代理
  端点（endpoint）。
- 在托管代理模式下，路由桥运行后，seccomp 允许在隔离的网络命名空间内使用 IP 套接字（socket），
  并阻止创建新的独立 `AF_UNIX`
  套接字，除非已授予 `dangerously_allow_all_unix_sockets` 权限。Unix 套接字
  对仍被允许用于相关进程之间的通信。
- 启用 bubblewrap 时，默认通过 `--proc /proc` 挂载一个全新的 `/proc`。
  使用 PID 隔离的透明 TCP（Transparent TCP）需要此挂载，如果挂载失败则中止启动。
  使用 PID 继承时，它会使用现有的 `/proc` 视图，并在启动命令前检查
  中继是否能够看到套接字标识。
  在其他模式下，如果该挂载被拒绝，它会保留继承的 `/proc`，并仍然创建
  PID 命名空间，从而保留现有的回退机制（fallback）。`--no-proc` 也会保留
  继承的 `/proc`，而不会禁用 PID 隔离。在这些情况下，沙箱（sandbox）内的进程 ID
  可能与 `/proc` 暴露的进程 ID 不同。默认调用
  不会传递新的辅助程序标志，因此仍与旧版辅助程序兼容。
- 在以受信任方式配置专用环境时，可以启动
  `codex exec-server --linux-sandbox-pid-namespace=inherit`。这项仅限启动时使用的
  设置同时适用于进程辅助程序和文件系统辅助程序；仓库配置和
  命令环境变量无法启用它。辅助程序会收到新的
  `--inherit-pid-namespace` 选项，该选项需要更新后的辅助程序；请将
  辅助程序与启动标志一起部署。
  继承模式会同时复用调用方的 PID 命名空间和 `/proc`，省略
  `--unshare-pid` 和 `--as-pid-1`。这会保留进程查找能力，但也允许
  沙箱中的命令向其他具有相同用户 ID（UID）的进程发送信号，包括执行器。
  使用 `:minimal` 时，现有的 `/proc` 会以只读方式进行绑定挂载（bind mount），保留其
  容器屏蔽规则（mask）；随后再应用显式的文件系统拒绝规则。
  文件系统、用户、进程间通信（IPC）、网络、seccomp 的限制以及现有容器的 `/proc` 屏蔽规则
  仍然有效。默认的 `isolate` 模式保留 PID 隔离。

**注意事项**

- 命令行接口（CLI）入口为 `codex sandbox`；宿主操作系统（host OS）会选择沙箱后端（backend）。