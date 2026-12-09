<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 原生语音源码输入（Native voice source inputs）

此阶段为私有捆绑的、基于 GStreamer 的音频运行时（audio runtime）固定并准备源码，包括其原生依赖项（native dependencies）和构建工具。此阶段不会编译原生库（native libraries）、将其链接到 Codex，也不会启用语音功能。

`sources.json` 记录了 11 个归档文件（archives）的版本、URL 和 SHA-256 摘要（digests）：

| 用途 | 源码 |
| --- | --- |
| GStreamer 框架和插件源码 | `gstreamer`、`gst-plugins-base`、`gst-plugins-good` |
| 配套原生库 | `glib`、`libffi`、`pcre2`、`zlib`、`proxy-libintl` |
| 音频编解码器（audio codec） | `opus` |
| 构建工具，而非运行时库 | `meson`、`ninja` |

GLib 的归档文件中还包含 `gvdb`；清单中记录了它，但不单独获取。
这些输入不包含原生构建所需的完整平台工具链（toolchain）。

Bazel 使用标准 `http_archive` 规则，从该清单（manifest）中获取、校验、解包并缓存归档文件。在仓库根目录运行：

```sh
bazel build //third_party/voice:sources
```

如需不使用 Bazel 进行离线准备，请使用 Python 3.12 或更新版本，以及一个已有的归档文件目录，其中的文件名必须与清单匹配：

```sh
python3 third_party/voice/prepare_sources.py --archives /path/to/archives --output /path/to/new-sources
python3 -m unittest discover -s third_party/voice -p 'test_*.py'
```

适配器（adapter）会校验归档文件的摘要和边界，然后使用 Python 的 `tarfile` 数据过滤器（data filter）进行解压。在支持链接的环境中，它会保留链接；在无法创建链接时（包括 Windows 上），则会复制链接在归档文件中指向的目标。它会拒绝使用已有的输出目录，并清理不完整的输出。`prepared.json` 记录的是准备成功这一事实，而非解压后的目录树在后续编辑后的完整性。

常规命令行界面（CLI）构建不会运行上述任一路径。Bazel 的 `:sources` 目标（target）标记为 `manual`，因此通配符构建（wildcard builds）不会获取这些归档文件。`:source_inputs` 为独立使用方导出清单和适配器；`:sources` 提供带有 Bazel 构建元数据（metadata）的已解压归档文件。这两个目标都不会编译库。

校验和（checksums）用于确认输入的身份，并不代表安全性认可或许可证批准。原生编译、最终的 Cargo/Bazel 链接、已安装软件包、最低操作系统（OS）支持以及双工音频（duplex audio）验证仍属于独立阶段。这些输入不会建立与 Rust 使用方共享的 Opus 构建，也不会减少依赖项数量。

Rust `opus` 0.4.0 可通过 Socket 获取。添加 Rust 传输依赖项和建立共享的 Opus 构建仍是独立的集成工作。

## 原生开发输入（Native development inputs）

私有原生持续集成（CI）作业还会从同一个经过检查的安装前缀目录（prefix）生成 `sdk.tar.gz`。
其中包含头文件（包括目标的 GLib 配置）、开发用库名称、导入库/静态库（import/static libraries）以及 pkg-config 元数据。`sdk.json` 记录目标、源码提交（source commit）、固定的清单以及每个导出文件的哈希值（hash）。
共享库（shared-library）的字节内容必须与原生检查回执（native inspection receipt）匹配；其他开发文件的哈希值则在导出时计算。这属于来源追溯（provenance），而非真实性检查（authenticity check）。

Meson 使用其标准选项生成可重定位（relocatable）的 pkg-config 元数据。
使用方必须将 `PKG_CONFIG_LIBDIR` 限定在软件开发工具包（SDK）内，清空 `PKG_CONFIG_PATH`，并且对 libffi/PCRE2/zlib 元数据也使用 `pkg-config --define-prefix`。仅导出必需的原生元数据；采集端的 Opus 使用 `opusic-sys`。SDK 导出不会更改原生库的加载器路径（loader paths）。这些构建输入不能替代独立的运行时投影（runtime projection），并且绝不会复制到用户的 Codex 软件包中。
辅助程序（helper）的最终链接和软件包移动后的执行仍是独立的集成工作；导出 SDK 不会启用语音功能。

Rust GStreamer 绑定（bindings）还会链接 GLib 的 GIO 库。其 pkg-config 元数据包含在 SDK 中，运行时准备会将其加载器标识（loader identity）与七个插件一起视为显式依赖根（dependency root）。GIO 来自同一个固定的 GLib 构建；它不是另一个源码包，也不是 GStreamer 插件。其传递性导入（transitive imports）必须满足相同的私有库和系统导入检查要求。

## 原生构建配方（Native build recipe）

`bazel build //third_party/voice:native_prefix` 会运行同一套配方，使用 Bazel 声明的源码归档文件、C/C++ 编译器和 SDK 标志（flags）、LLVM ranlib、CMake、Make、pkg-config 以及 Python。它支持 x64/ARM64 上匹配的原生 macOS 和 Linux GNU 2.28 工具链目标；Windows 继续使用下述独立配方。macOS 最低版本由选定的 CcToolchain 决定。这个手动目标不属于常规的通配符 CLI 构建。
Mac libffi 的部分链接（partial links）需要使用 Command Line Tools 中 Apple 的 `/usr/bin/ld`；仍然使用 LLVM 编译器和常规的最终链接标志。

根配置为所有 foreign_cc Make 使用方（包括 pkg-config 的引导构建（bootstrap））注册现有的、固定版本的已构建 Make 工具链，而不是选择宿主机（host）的 Make。
该配方仍需要宿主机的标准 Unix 工具和 `/bin/bash`；
它并非完全封闭的构建（hermetic build）。

该目标导出原始 `prefix.tar` 和 `built.json` 回执（`receipt` 输出组（output group））。这些是构建输入，而不是可重定位的 SDK 或运行时软件包。
该目标不提供 Rust GStreamer 构建脚本注解（build-script annotations），也不更改辅助程序的加载器路径。上游（upstream）构建失败日志会显示在动作输出（action output）中。

`build_native.py` 使用相同的归档文件，在新的输出目录中运行未经修改的上游构建系统。Unix 构建接受重复传入的 `--c-flag=...`、`--cxx-flag=...`、`--link-flag=...`，以及可选的 `--ar`/`--ranlib` 输入。
Windows 上会拒绝这些覆盖设置；环境中的标志仍会被忽略。
Libffi 使用编译器响应文件（response files），确保字面定义在经过 configure、递归 Make 和 libtool 时保持不变。响应文件路径不得需要 shell 引号引用。
其 Autoconf 配方无法保留包含空白字符的标志，因此会拒绝这些标志。
为 libffi 声明的归档器（archiver）和 ranlib 路径不得需要 shell 引号引用。
请显式指定目标以及已有的编译器、CMake、make、pkg-config 和 shell 路径。它要求使用匹配的原生宿主机：x64 或 ARM64 上的 GNU Linux、macOS 或 Windows MSVC。

在 macOS 上，使用 `--deployment-target` 指定现有发行版的部署目标（deployment target）；不能将宿主操作系统版本用作默认值。
Windows 需要常规的 Visual Studio SDK 环境、Cygwin GNU make、bash/cygpath、供上游 libffi 使用的 Automake 1.18 标准 `ar-lib`、原生 Windows pkgconf，以及指向 NMake 的 `--bootstrap-make`。
该配方不会安装这些构建先决条件，也不会修补上游源码。
可选的 `--windows-build-inputs <json>` 参数记录对以下输入的显式选择：上述工具、特定于目标的 MSVC 汇编器（assembler）、链接器（linker）、库管理器（library manager）、检查器（inspector）、Windows SDK 资源/清单工具、Python，以及包含文件/库根目录。
现有私有 CI 驱动程序会从其已配置好的 VS/Cygwin 环境中提供此输入。在此模式下，配方会检查所列工具是否解析到选定的文件，将 MSVC 排在 Cygwin 的另一个 `link.exe` 之前，并排除继承而来的无关 PATH 和 SDK 条目。构建回执中会保留确切的选择结果。
该 JSON 使用 `schemaVersion: 1`、`target`、`tools`（角色到绝对文件路径的映射）、`systemRoot`，以及由绝对目录组成的 `INCLUDE`/`LIB` 数组。CLI 工具参数必须与记录的选择一致。若不提供此参数，独立配方会继续使用常规的 Visual Studio 环境。

这只是选择已安装的输入；它不会计算其支持文件的哈希值、将构建置于沙箱（sandbox）中、提供 Bazel Windows 提供程序（provider），也不会发布构建工具。
这些仍需要完整且已声明的编译器/引导构建闭包（closure），以及经批准且可公开读取的输入。现有私有 Cygwin 发布资产无法满足公开自行构建的访问要求。不会为了掩盖这一缺口而禁用任何 Windows 支持。
私有 CI 引导流程会在使用前校验官方 Cygwin 安装程序和原生 pkgconf MSI 的哈希值。它还会根据固定的归档文件和成员哈希值校验保留的 Cygwin 软件包快照，然后使用签名元数据离线安装该快照。已安装的软件包/版本集合必须与快照清单完全匹配。
MSI 通过管理提取方式解压到作业存储中，不进行系统安装。
Cygwin 在 ARM64 上通过 x64 模拟运行；编译器探测结果和生成的动态链接库（DLL）仍必须与实际原生目标匹配。原生 pkgconf 会重定位 libffi 的 POSIX 前缀元数据；CI 会拒绝残留的 Cygwin 路径。这些是构建先决条件，而不是随产品分发的运行时组件，也不能证明语音功能可用。

CMake 库使用相对安装运行路径（runpaths）（Linux 上为 `$ORIGIN`，Mac 上为 `@loader_path`），在 Mac 上使用 `@rpath` 安装名称（install names）。Linux Meson 链接使用 `$ORIGIN:$ORIGIN/..`，与 `lib/` 中的库以及 `lib/gstreamer-1.0/` 中的插件相匹配。Mac Meson 和 libffi 仍需要在打包时修正；这些选项并不能让每个 Mac 库在安装时都具备可重定位性。输出位于 `prefix/` 下，构建工具位于 `tools/` 下，日志存放在它们旁边。
`build-state.json` 记录已完成的命令和失败情况；只有所有构建/安装命令均成功时，
`built.json` 才会存在。构建失败时会保留日志，重试时必须使用新的输出目录。
CMake 编译器识别日志以及记录的工具/配置输入仍属于构建溯源信息（build provenance）。

构建配方（recipe）禁用了可选插件（plugin）和 Meson 的回退依赖解析（fallback dependency resolution），
并将 pkg-config 限制在此前缀目录（prefix）内。只有系统应用二进制接口（ABI）库/框架可以保留为外部依赖；
运行时闭包检查（runtime closure inspection）必须独立验证这一点。
`//third_party/voice:build_inputs` 向 Bazel 提供构建配方和源代码输入。
无论是此文件组（filegroup）还是成功的前缀目录构建，都不能证明最终的 Cargo/Bazel
链接、私有运行时的安全加载或已安装的支持语音的 Codex 软件包。

## 私有 macOS 运行时投影

`macos_runtime.py --prefix <extracted-prefix> --receipts <native-ci-receipts>
--target <macOS-triple> --output <fresh-directory>` 会先验证原生构建凭据（native receipt）、
源清单（source manifest）、逐文件摘要（digest）和 Mach-O 架构，然后再投影（projection）
七个明确指定的插件及其声明的库依赖。它会移除 SDK 别名和构建机器上的运行时搜索路径（runpath），
将私有导入改写为相对于各加载器（loader）的路径，并且仅重新生成开发用的临时签名（ad-hoc signature）。
输入保持不变。
输出目录必须是新目录，且位于输入目录之外；失败时只移除该新输出目录。
`runtime.json` 记录源文件和转换后文件的标识信息。
Xcode 的 `xcrun llvm-objdump` 检查 Mach-O 头和加载命令（load command）；
准备工具读取其输出并强制执行软件包依赖策略，而不是自行解码二进制结构。
路径仍由 `install_name_tool` 改写。
`runtime.py` 负责共享的凭据检查、依赖选择、经验证的复制和清理；
各平台负责自身的二进制格式和加载器变更。输出范围约束使用文件系统身份（filesystem identity）进行判断，
并在转换前再次检查复制的字节，确保输入变更不会悄然导致源凭据失效。

这只是开发用载荷（payload），并非已签名的分发包，也不能证明音频行为。
仅动态加载的依赖、原生辅助程序链接、LGPL 声明、
生产签名/公证（notarization）、Windows/Linux 加载和安全审批仍是独立要求。
投影不会启动任何麦克风、设备、插件扫描器或后端。
请在 macOS 上使用 Python 3.12 或更新版本运行其原生重定位测试（relocation test）。

## 私有 GNU Linux 运行时准备

`linux_runtime.py` 接受相同的前缀目录、凭据、目标和输出参数。
它直接读取有边界限制的 ELF64 头、段和动态表，并接受
x64/ARM64 GNU Linux 库。共享的 Python 协调器选择七个插件及其声明的依赖，
而不更改它们的字节。原生构建必须已生成相对于软件包的运行时搜索路径；
旧的绝对路径会被拒绝，并提示重新构建。输出保留 `lib/gstreamer-1.0/`，
以使这些相对路径保持有效。加载器审计/过滤依赖（audit/filter dependency）
以及包含路径的导入会被拒绝。原生测试需要 Python 3.12、C 编译器
和 `patchelf`；后者用于构造格式错误的输入，准备期间不需要它，也不会随运行时一起分发。
输出仅供开发使用，使用主机的 glibc，并不能证明支持 musl 或最低 glibc 版本，
也不能证明仅动态加载的依赖闭包、辅助程序加载策略或可用的语音功能。

## 准备 Bazel 的原生构建输出

`bazel build //third_party/voice:native_runtime` 使用现有的平台检查和准备代码，
准备选定的 Mac 或 GNU Linux 前缀目录归档。
它检查已完成构建的凭据，记录当前工作区的构建提交（commit），
检查实际库文件，并准备经过验证的副本。这些凭据描述
构建输入和检查情况；它们不是签名或发布批准。

此手动目标（manual target）需要与独立平台准备工具相同的主机检查/签名工具。
它不会链接 Rust、更改 Windows 构建、组装命令行界面（CLI）
软件包或启用语音。准备好的运行时是这些后续步骤的输入。

`native_sdk` 输出从同一个经过检查的构建中导出现有的开发 SDK。
Unix Bazel Rust 绑定（binding）保留上游的 pkg-config 版本检查，
并将其限制为仅使用此 SDK 和声明的 pkg-config 可执行文件。
受支持的 `system-deps` 搜索路径覆盖设置将链接指向 `native_link` 准备好的库；
其 GStreamer 链接器标志（linker flag）覆盖设置会移除 SDK 的绝对 rpath。
标准 CcInfo 提供相对的 Bazel 运行时搜索路径和显式的运行文件（runfiles）。
规范 ABI 名称和开发别名保持在一起，包括传递性原生依赖（transitive native dependency）。
不使用主机库回退或版本探测绕过机制。
插件及其清单会导出到这些相同的规范库旁边；
绑定和插件导入必须解析到每个库的同一个实际副本。
Cargo 仍使用显式提供的 SDK；Windows MSVC 和最终安装的
辅助程序加载器路径仍属于独立的打包步骤。这不会启用语音。

## 私有 Windows 运行时准备

`windows_runtime.py` 对 x64/ARM64 MSVC 构建前缀目录接受相同的参数。
MSVC 现有的 `dumpbin` 读取 PE 头、依赖和导出；Python
适配器应用软件包策略，而不遍历二进制结构。
它检查有边界限制的 PE32+ 导入表，使用不区分大小写的 DLL 标识，
并将七个插件及其声明的依赖复制到一个私有的 `bin/`
目录中，而不更改 DLL 字节。不支持延迟导入（delayed import）、托管 DLL（managed DLL）
和转发导出（forwarded export），并会拒绝它们。原生测试需要 MSVC 和 Python 3.12；
这些测试仅使用 DLL 目录和 System32 搜索标志来加载移动后的 DLL。
此开发用载荷要求已安装 Windows 通用 CRT（Universal CRT）和匹配的
Microsoft Visual C++ 运行时（`VCRUNTIME140.dll`）。后者
并非保证存在的操作系统组件。发布再分发/许可、Authenticode
策略和实际的辅助程序加载仍是独立要求；此脚本
不会安装或再分发 Microsoft 运行时文件，也不会启用语音。
# Windows Bazel 输入和动作

名为 `native_prefix_windows_{x86_64,aarch64}`、
`native_runtime_windows_{x86_64,aarch64}` 和
`native_link_windows_{x86_64,aarch64}` 的目标使用现有的原生构建配方、
运行时检查和 SDK 导出。这些目标仅适用于 MSVC。它们要求
在匹配架构的原生 Windows 环境中执行；它们不是交叉构建（cross build）。
通用的 Rust 使用方别名会在这些输入之后单独接入。

请显式提供完整的已安装 Cygwin/pkgconf 仓库。对于公开的
Windows 构建，`.github/scripts/setup-voice-windows.ps1 -Target
x86_64-pc-windows-msvc -SnapshotArchive <path>`（位于
codex-internal 的 `public/` 下）会验证固定的归档以及每个输入的大小和 SHA-512
摘要，然后依据其已签名的元数据运行离线安装程序。ARM64 使用
`aarch64-pc-windows-msvc`，并通过仿真运行相同的 Cygwin x64 工具。
安装后的工具目录树保留在持续集成（CI）临时目录中，绝不会添加到
Codex 软件包中。上游镜像的已签名元数据会随时间变化，因此
必须单独提供归档快照。私有 CI 使用其现有的固定归档来验证此
公开引导流程（bootstrap）。公开发布 CI 从
`voice-cygwin-snapshot.json` 指定的公开 `openai/codex` 发布版本中获取
相同的、通过哈希固定的构建输入。该发布版本还以
`cygwin-build-sources.tar` 提供相应的上游源代码归档，并单独固定
其大小和 SHA-256。这些 Cygwin 工具仅在构建执行器（build runner）上运行；
两个归档均不包含在用户的 Codex 软件包中。

默认的
`windows_installed_tools` 标签设置（label setting）为空，如果某个 Windows 动作（action）
需要它，就会失败。这样可使常规的公开依赖查询不依赖私有
环境配置；它不会从请求的 Windows 构建中悄然省略工具。
该模块不会下载已安装的工具目录树，也不会接受编译器许可协议。

环境配置完成后，原生 PowerShell 调用如下：

```powershell
$hostArch = $env:PROCESSOR_ARCHITEW6432
if (-not $hostArch) { $hostArch = $env:PROCESSOR_ARCHITECTURE }
bazel build //third_party/voice:native_link_windows_x86_64 `
  --platforms=//:local_windows_msvc `
  --inject_repository="voice_windows_tools=$env:VOICE_WINDOWS_BAZEL_REPOSITORY" `
  --//third_party/voice:windows_installed_tools=@voice_windows_tools//:tools `
  --action_env="SystemRoot=$env:SystemRoot" --host_action_env="SystemRoot=$env:SystemRoot" `
  --action_env="PROCESSOR_ARCHITECTURE=$hostArch" --host_action_env="PROCESSOR_ARCHITECTURE=$hostArch"
```在原生 ARM64 Windows 上使用 `native_link_windows_aarch64`。现有的 MSVC 许可证接受要求仍然适用。`SystemRoot` 必须是构建动作（action）的固定值，不能使用继承形式 `--action_env=SystemRoot`；Bazel 分析阶段无法检查该继承值。构建动作会验证 Windows 命令目录，并根据已声明的输入构造工具搜索路径，而不是使用开发者的 PATH 条目。

编译器（compiler）、软件开发工具包（SDK）、Python 和 CMake 输入使用现有的固定版本仓库（pinned repositories）。CMake 和 Cygwin 在 ARM64 上通过仿真以 x64 架构执行；编译器、软件开发工具包中的工具、Python 和 pkgconf 则与原生架构匹配。支持文件、头文件（include files）和库文件（library files）均完整声明，安装后的入口点（entrypoints）必须与提供的目标/架构清单（target/architecture manifest）匹配，并且属于该已声明的文件树。这并不会使调用方提供的文件成为经过认证的输入：这项责任仍由预配（provisioning）环节承担。这些构建工具绝不能进入交付的 Codex 包。

Windows 链接输入将软件开发工具包中的导入库（import libraries）与相应的已准备好的动态链接库（DLLs）配对。动态链接库、插件（plugins）和回执（receipt）仍保留在常规的 native-link 运行文件（runfiles）布局中；Windows 不会接收任何 ELF 或 Mach-O 运行时搜索标志（runtime-search flags）。此能力仍需在真实的原生 x64/ARM64 环境中执行 Bazel 并完成使用方验证，才能确立完整的 Windows 语音支持。现有的直接原生构建方案在 Windows 上通过，并不能证明这条新的 Bazel 输入与执行路径有效。