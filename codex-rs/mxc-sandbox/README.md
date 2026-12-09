<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 原生 Windows MXC 沙箱（sandbox）

此软件包（crate）通过当前的 Codex 可执行文件，将命令直接路由到 Microsoft 的公开 MXC V1 SDK，并继承标准输入输出（stdio）。它要求 Windows 进程安全环境（process security environment，PSEC）正常可用。它绝不会调用 MXC 的 AppContainer 分发器、编辑主机访问控制列表（ACL）、创建沙箱用户、运行初始化设置或请求权限提升。现有的 Codex Windows 沙箱仍作为独立的后端（backend）存在。

Windows 执行器（executor）在每个进程中记录一次 `codex.windows_mxc.available`，并附带 `available=true|false` 标签。此指标独立于后端选择，用于衡量运行时可用性。不受支持的 Windows 执行器会在执行前拒绝 MXC 请求。

`is_available()` 会缓存公开 SDK 的 ProcessContainer 探测结果。此探测检查 API 是否存在及其能力，而不创建安全环境；创建失败和特定请求的失败仍属于启动错误。当主机无法强制执行所请求的拒绝访问路径限制时，SDK 会拒绝这些请求。

包装器（wrapper）继承命令的管道或 ConPTY 控制台。MXC 以挂起状态创建子进程，在恢复其运行之前，将其分配给一个关闭时终止进程的作业（kill-on-close job），并在工作负载（workload）完成之前始终保留原生策略。文件系统权限来自规范化的 Codex 权限配置文件（permission profile），其中包括针对受保护元数据（metadata）的例外限制。受支持的托管网络访问允许 IPv4 和 IPv6 回环（loopback）客户端和服务器，包括专用代理监听器，同时拒绝直接向非回环地址出站的流量及一般的入站网络访问。
Win32k 调用和桌面句柄仍然可用，以支持 PowerShell 启动；剪贴板、输入注入以及桌面/系统控制限制仍然保留。

生成策略中的文件系统冲突由 BaseContainer 强制处理：等价的路径写法以及符号链接（symlink）/目录联接（junction）别名采用最严格的访问权限（`deny` > 只读 > 读写），而更具体的路径会覆盖祖先路径的授权。参见 [BaseContainer 路径优先级规则](https://github.com/microsoft/mxc/blob/main/docs/schema.md#overlapping-paths-for-windows-basecontainer)。

不要在卷（volume）展开之前或之后调用 MXC 共享的 `normalize_object_conflicts`。它的对象身份预检用于基于挂载的后端；当网络共享不支持 `FileIdInfo`，或无法打开受保护的拒绝访问路径以读取元数据时，此预检可能会拒绝原本可用的 Windows 策略。Codex 发送显式路径授权，不执行这种对象身份查询。公开 SDK 确实会对缺失路径执行元数据检查：立即失败会产生警告，而检查耗时超过五秒则会拒绝启动，包括网络共享响应缓慢或不可达的情况。
硬链接（hard link）名称保留各自独立的路径权限。获准访问的名称可以读取或修改与被拒绝访问或只读名称所指向的同一个文件。

在展开可写卷根目录之前，适配器（adapter）会检查是否有受限目录指向该根目录。例如，指向可写 `V:\` 的只读目录联接会阻止为 `V:\projects` 生成写入授权。根目录下的显式授权仍然有效。另一可写驱动器上的子目录联接如果指向该受限目录之下，也不会获得自动生成的写入授权。当拒绝访问规则通过另一条路径指向同一个可写卷时，适配器会在启动前拒绝请求。否则，诸如 `V:\.aws` 之类自动生成的只读授权可能会暴露被拒绝访问的根目录下的文件。这些检查使用策略构建期间存在的链接。

如果文件系统无法提供目录 ID，适配器会比较解析后的 NT 名称。不同的共享名称可能指向同一个目录。如果适配器无法区分可写卷和受限目录，它会报告这两条路径，并在启动前停止。卷展开之外的显式授权不需要进行目录身份比较。

## 选择与逐步推出（rollout）

`windows.sandbox = "mxc"` 是严格设置。默认关闭的 `features.prefer_mxc` 会在 MXC 可用时选择它用于本地执行，除非本地绑定被显式禁止；否则仍采用旧有配置和初始化设置。远程执行器保留其已配置的后端。命令失败绝不会触发后端回退（fallback）。
桌面端可以根据已保存的逐步推出决策，在下一次本地 Windows 启动时提供 `-c features.prefer_mxc=true`。开关变更需要在后续启动时才生效，回滚可能需要执行旧有的初始化设置。`config/read` 保留已配置的沙箱；`windowsSandbox/readiness` 则反映实际生效的本地选择。

## 启动契约（launch contract）

`create_command_args()` 与 Seatbelt 后端一样包装命令，使用执行器的 Codex 可执行文件作为原生 SDK 辅助程序（helper）。它携带一个带类型的请求：规范化的 `PermissionProfile`、策略当前工作目录（cwd）、代理上下文以及精确的 argv。辅助程序通过共享进程路径继承命令的当前工作目录、环境和标准输入输出；策略当前工作目录可以不同于命令当前工作目录。

Windows MXC 在包装器环境和显式子进程环境中均保留 `SystemDrive` 和 `LOCALAPPDATA`，使用主机上经过验证的非空值。调用方的覆盖值会以不区分大小写的方式被替换；如果主机值不可用，则会在启动前失败，并给出指明变量名称的诊断信息。
Windows 可能会将子进程的 `LOCALAPPDATA` 虚拟化为主机用户配置文件目录下的某个沙箱目录。

请求使用仅供启动器使用的环境分块，将 Windows 的命令行长度配额留给工作负载。载荷（payload）限制为 1,000,000 个 UTF-8 字节，每个分块限制为 4096 字节；辅助程序会在创建原生进程之前移除这些分块。使用 `codex sandbox windows` 可通过与执行时相同的准备路径进行调试。

## 限制与 Windows 验证

- 拒绝访问的通配模式（glob）使用现有的 Windows 沙箱解析器，在启动前将匹配的文件和目录展开为具体路径。这与现有 Windows 沙箱具有相同的快照语义和扫描限制。
- 原生拒绝访问路径依赖主机的能力探测。仅安装了某个 Windows 更新，并不能证明所有策略功能都已启用。
- 当 MXC 是执行器选定的后端时，托管网络会将 `allow_local_binding` 默认设为 `true`。应用托管要求后，若其实际值为 `false`，则属于配置错误：原生主机回环访问是双向的，而 MXC 的代理对端身份模式（proxy-peer identity mode）尚未集成到此处。
  `true` 允许本地服务器和直接主机回环连接，并移除代理额外的私有网络目标检查。代理域名规则仍适用于经代理转发的流量；直接 DNS 访问仍被拒绝。此默认值也适用于远程 Windows 执行器，且不会启用已禁用的网络。
- 只读卷根目录授权会递归生效，无需枚举子项。可写卷根目录授权不会递归生效，因此适配器会对根目录及其直接子项授予权限；命令运行期间新增的子项不会自动获得写入权限。
- 默认读取权限不包括与策略或命令当前工作目录无关的网络共享。仍支持显式读写授权。对于无关共享，既不会探测其对象身份，也不会枚举它们以授予隐式读取权限。
- 原生 API 将路径和环境值表示为 Unicode 字符串。非 Unicode 值会导致失败，而不是进行有损转换。
- 空的子进程环境仍使用 Windows 用户配置文件的默认值。如果只提供两个键，就会使其变成不完整的显式环境，因此在 SDK 选择默认值之前，会移除包装器的引导值。非空环境仍保持为显式环境，但这两个由主机拥有的值除外。
- 上游运行器（runner）会在前台进程退出时以及取消操作时终止剩余的后代进程。两个现有 Windows 后端都会在正常退出后保留后代进程，因此分离运行的服务器目前在 MXC 下会失去这种行为。要安全地保留后代进程，需要由生命周期更长的所有者持有原生策略和作业。
- 命令本身仍受 Windows 命令行长度限制。
- 可移植测试验证策略转换和包装器参数。实际的强制执行、嵌套访问覆盖、替代路径编码、目录联接和硬链接、受保护元数据、ConPTY 行为、进程树取消、代理隔离，以及与现有 Windows 和 Unix 沙箱的比较，都需要在受支持的 Windows 和相应平台主机上运行冒烟测试套件（smoke suite）。
  请测试常规的 `powershell.exe` 和 `pwsh.exe` 命令路径，而不只是 `cmd.exe`。

MXC 的 git 修订版本随工作区依赖一同固定。原生启动错误会直接返回，不会转储 SDK 的诊断缓冲区，因为其中可能包含命令或环境数据。