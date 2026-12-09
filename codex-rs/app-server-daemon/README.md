<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-app-server-daemon

> `codex-app-server-daemon` 目前处于实验阶段，在远程管理（remote management）流程仍在开发期间，
> 其生命周期契约（lifecycle contract）可能会发生变化。

`codex-app-server-daemon` 为桌面和移动应用等远程客户端所使用的、机器可读（machine-readable）的 `codex app-server`
生命周期命令提供支持。
它适用于通过 SSH 启动的 Codex 实例，包括应在启用 `remote_control` 的情况下
对外提供 app-server 的全新开发机器。

## 平台支持

守护进程（daemon）使用各平台特有的进程和文件锁定（file locking）原语，支持 Linux、macOS 和 Windows。
在 Windows 上启动时，需要使用非提权终端，
且其宿主必须允许分离的子进程（detached child processes）。

Windows 上的自动连接要求规范套接字地址（canonical socket address）不超过
AF_UNIX 的 108 字节限制（包括终止符）。如果较短的目录联接别名（junction alias）
解析后的地址超过此限制，则会回退到嵌入式服务器（embedded server）。请使用
更短的 `CODEX_HOME` 来共享守护进程；发现机制（discovery）不信任可变别名。

共享客户端使用守护进程启动时继承的环境。打开新终端
或在其中清除变量，并不会清除正在运行的守护进程的
环境；不提供按客户端隔离环境的功能。
设置了 `CODEX_EXEC_SERVER_URL` 的调用会跳过隐式守护进程连接，
以保留其执行器（executor）选择。如果隐式发现的守护进程无法
初始化连接，文本用户界面（TUI）会改为启动嵌入式服务器。显式指定的
`--remote` 端点（endpoint）仍为唯一依据，并会报告连接失败。

## 命令

```sh
codex app-server daemon start
codex app-server daemon restart
codex app-server daemon update
codex app-server daemon enable-remote-control
codex app-server daemon disable-remote-control
codex app-server daemon stop
codex app-server daemon version
codex app-server daemon bootstrap --remote-control
```

成功时，每条命令都会向标准输出（stdout）写入且仅写入一个 JSON 对象。使用方
应解析该 JSON，而不是依赖人类可读的文本。生命周期
响应会报告解析后确定的后端（backend）、套接字路径、本地命令行界面（CLI）版本，
以及正在运行的 app-server 版本（如适用）。

符合条件的受管守护进程（managed daemon）默认在五分钟后检查更新，此后每小时检查一次。
编辑 `CODEX_HOME/app-server-daemon/settings.json` 可更改此行为：

```json
{
  "remoteControlEnabled": false,
  "shutdownGraceSeconds": 60,
  "updater": { "autoUpdateEnabled": false, "updateIntervalMinutes": 120 }
}
```

以分钟为单位的正数间隔没有配置上限。`daemon restart` 会应用
启用状态；更新程序（updater）下一次等待时会读取新的间隔。此偏好设置
不影响显式执行的 `codex update` 命令或 `daemon update`。管理员
可以通过受管的 `requirements.toml`（或本地移动设备管理（MDM）策略；云端下发的要求无法设置此标志）
禁止自动和显式的守护进程更新：

```toml
[features]
daemon_updates = false
```

即使禁用了自动更新，`daemon update` 也会选择最新的稳定版本。
它还会使版本固定的或本地的受管软件包重新具备生产版本更新资格，
同时保留自动更新偏好设置。已发布的安装程序和发行版本支持迁移后，
旧版安装会迁移到专用根目录。JSON 会报告 `updated`、`noUpdate` 或 `unsupported`，
并包含已安装版本和正在运行的版本。正在运行的守护进程会重启，
因此正在执行或排队中的工作可能会被中断；已停止的守护进程则保持停止状态。
安装程序出错时会返回非零退出码。
更新程序使用已保存的网络设置；CLI 的 `-c` 覆盖设置不会传递给它。

对于所有受管 app-server 的关闭操作，包括显式停止、重启以及
由更新程序触发的重启，`shutdownGraceSeconds` 默认为 60，接受
0 到 300 之间的整数。设为零时，会在请求优雅退出（graceful exit）后立即强制关闭；
即使某个轮次（turn）仍在运行，最长五分钟的限制也会约束等待时间。

## 引导流程（Bootstrap flow）

对于全新的 Linux 或 macOS 机器：

```sh
curl -fsSL https://chatgpt.com/codex/install.sh | sh
$HOME/.codex/packages/standalone/current/codex app-server daemon bootstrap --remote-control
```

在 Windows 上，请使用非提权的 PowerShell 终端，且其宿主允许进程脱离（breakaway）：

```powershell
irm https://chatgpt.com/codex/install.ps1 | iex
$codexHome = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { Join-Path $HOME '.codex' }
& "$codexHome\packages\standalone\current\bin\codex.exe" app-server daemon bootstrap --remote-control
```

`bootstrap` 可以使用任何完整的 CLI 软件包。如果尚未安装守护进程软件包，
它会将发起调用的软件包复制到 `CODEX_HOME/packages/app-server-daemon`，
并打印安装消息，而不请求确认。已有的守护进程软件包
会被复用，包括旧版安装；如果所选软件包已损坏，不会将其
静默替换。单独一个可执行文件无法用于新安装。

它会将守护进程设置记录在 `CODEX_HOME/app-server-daemon/` 下，并将 app-server
作为由进程 ID 文件（pidfile）支持的分离进程启动。当启用了
自动更新、安装程序选择了稳定的 `latest` 渠道（channel），
且受管二进制文件支持更新程序命令时，它会启动一个分离的更新程序循环。

## 安装和更新情形

新的守护进程使用 `CODEX_HOME/packages/app-server-daemon/current/bin/codex`
（Windows 上为 `codex.exe`）。软件包包含可执行文件及其辅助程序。
仅针对守护进程的安装程序更新不会改动用户的 CLI 命令和 shell 配置。

此前启动的旧版守护进程会继续使用 `CODEX_HOME/packages/standalone/current`，
包括其中已有的扁平二进制文件布局。启动和计划更新会继续
使用该位置。显式的生产版本更新会先准备并验证一个
兼容的专用软件包，然后停止旧版更新程序和守护进程，
选择新软件包，并且仅在守护进程此前处于运行状态时才重启它。
旧的 CLI 软件包文件及其选择保持不变。

| 情形                                                                                       | 启动的内容                                                            | 此守护进程是否获取新的二进制文件？                                      | 正在运行的 app-server 最终是否会自行切换到更新的二进制文件？                                                                       |
| ----------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- | ------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| 已运行 latest 渠道安装程序；在启用自动更新的情况下使用 `start` 或 `bootstrap` | 受管二进制文件，以及分离的更新程序（如支持）                     | 如支持，平台的安装程序会按配置的频率运行。  | 如支持，正在运行的服务器会使用新的二进制文件重启，然后更新程序再替换自身。                                           |
| 安装程序选择了一个明确的发行版本；使用 `bootstrap`                                     | 仅启动受管二进制文件                                                    | 否；所选发行版本保持固定。                                    | 否；显式重启会使用所选的二进制文件。                                                                                             |
| 其他工具更新了受管二进制文件                                                         | 全新启动或显式重启会使用它；正在运行的服务器会被复用。 | 是，前提是 latest 渠道更新程序正在运行，并按配置的频率执行。 | 在变更期间一直运行的更新程序，会在下一次成功执行安装程序时比较二进制文件内容，并优先刷新服务器。 |

### 受管软件包

对于专用的以及保留的旧版守护进程安装：- 生命周期（lifecycle）命令使用所选的守护进程（daemon）软件包，不受调用它的命令行界面（CLI）版本影响；这些命令不会隐式替换现有软件包
- 支持 `bootstrap`
- 仅当稳定的最新通道（latest-channel）发行版已启用自动更新，且其受管二进制文件支持更新器（updater）命令时，受管的 `start`、`restart` 和 `bootstrap` 才会确保存在唯一一个脱离终端、以进程 ID（PID）记录为依据的更新器循环
- 安装程序会在记录 `current` 的同时记录最新通道选择；选择显式指定的发行版会清除此通道选择，即使该版本当前就是最新版本。更新器会在持有安装锁时再次检查通道选择，以防正在进行的更新覆盖新锁定的版本
- 对于在安装程序开始记录通道选择之前完成的安装，需要重新执行一次 `latest` 安装才能启用自动更新；在此之前，守护进程会继续提供 app-server 服务，但不会更新所选发行版
- 成功刷新后，如果 app-server 正在运行且受管二进制文件的内容已更改，更新器会先使用该二进制文件重启 app-server，然后才替换自身的进程映像（process image）
- 更新器循环不会在系统重启后自动恢复；重启后执行受管启动会再次启动它

### 带外更新（Out-of-band updates）

此守护进程不会监视任意可执行文件是否被替换。如果其他工具更新了受管二进制文件路径上的文件：

- 已在运行的更新器会在下一次成功执行计划内安装程序流程时发现受管二进制文件发生了变化；如果 app-server 正在运行，它会先刷新 app-server，待替换后的 app-server 成功启动后，再刷新自身
- 如果同版本二进制文件被替换时更新器未运行，之后执行受管启动会恢复更新器，但无法推断正在运行的服务器先前使用的可执行文件身份；请使用 `codex app-server daemon restart` 刷新服务器

## 生命周期语义

`start` 是幂等的（idempotent），会在 app-server 准备好通过 Unix 控制套接字（socket）响应正常的 JSON-RPC 初始化握手后返回。

`restart` 会停止任何受管守护进程，然后再次启动它。

`enable-remote-control` 和 `disable-remote-control` 会持久化启动设置，供后续启动使用。如果受管 app-server 已在运行，这两个命令会重启它，使新设置立即生效。

顶层命令 `codex remote-control start` 会为受管守护进程启用并持久化远程控制设置，覆盖已保存的禁用值。它会根据需要启动守护进程或对其执行引导初始化（bootstrap）。不带额外选项的 `codex remote-control` 会在满足条件时使用受管守护进程；`codex remote-control --no-daemon` 则运行单独的前台服务器。
`codex remote-control stop` 会停止受管守护进程，但不会清除已保存的远程控制偏好设置。
`daemon start` 和 `daemon restart` 使用该已保存的偏好设置。`daemon bootstrap` 根据 `--remote-control` 设置该偏好（省略时为禁用）。

`stop` 会先发送优雅终止（graceful termination）请求；如果配置的宽限期结束后进程仍在运行，则强制终止该进程。

所有会修改状态的生命周期命令均按 `CODEX_HOME` 串行执行，因此并发执行的 `start`、`restart`、`enable-remote-control`、`disable-remote-control`、`stop` 或 `bootstrap` 不会与另一个正在进行的生命周期操作发生竞争。

## 状态

守护进程将本地状态存储在 `CODEX_HOME/app-server-daemon/` 下：

- `settings.json`：用于存储远程控制启动设置和更新器偏好设置
- `app-server.pid`：用于存储 app-server 进程记录
- `app-server-updater.pid`：用于以 PID 记录为依据的独立更新器循环
- `daemon.lock`：用于守护进程范围内的生命周期操作串行化