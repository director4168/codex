<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 私有语音辅助进程基础

`codex-voice-host` 为拟议的捆绑式语音进程建立基于继承管道（inherited pipe）的生命周期（lifecycle），并负责 WebRTC 协商（negotiation）和需主动启用的本地设备。
它不会在终端用户界面（TUI）中启用语音功能。现有命令行界面（CLI）保持不变。

帧（frame）由一个大端序（big-endian）u32 长度字段和其后最多 128 KiB 的 JSON 组成。会话描述协议（SDP）内容
限制为 64 KiB，并在诊断信息中进行脱敏。父进程（parent）
发送 `hello`，其中包含协议 `1` 和辅助进程（helper）的精确 `buildCommit`，然后
接收 `ready`。随后，它发送 `close`，并在进程退出前接收 `closed`。
在 `ready` 之后，父进程可以发送一次 `initializeRuntime`。`runtimeReady` 表示
实体软件包中的 GStreamer 库和七个显式指定的插件（plugin）已初始化；
这并不意味着音频会话已经启动。运行时（runtime）文件缺失或无效会导致
辅助进程退出，且不返回就绪响应或原始原生诊断信息（native diagnostics）。
如果初始化失败或超过时限，客户端会终止辅助进程。
未知字段、不兼容的构建、无效的顺序以及超大帧都会触发故障关闭（fail closed），
且不会回显输入。即使主工作线程（worker）无法继续推进，遇到文件结束（EOF）也会退出。

在 `ready` 之后，`startTransport` 收集生成一个 `offer`；`applyAnswer` 仅在
有序的 `oai-events` 通道打开时返回 `transportReady`。此过程可以在
未初始化原生音频的情况下运行，且不能证明音频已就绪。
协商有时限；`close` 会在确认退出前拆除对等连接（peer）。
UDP 和 TCP 对等连接测试使用真实套接字（socket），不使用后端（backend）或音频设备。

在原生初始化和传输协商完成后，`openDevices` 会打开
默认麦克风和扬声器，初始状态为静音（muted）且输出受抑制（suppressed）。`setAudioControls`
会使之前排队的音频失效。设备错误或队列溢出（queue overflow）会终止辅助进程。
启动阶段的回调（callback）会输出静音，且不收集参考信号（reference），直到工作线程开始提供服务。
取消静音后，采集（capture）会等待后续回调的设备时间戳（timestamp），
并拒绝在该截止时间之前采集的缓冲区（buffer），包括跨越该时间的缓冲区。
这可能会丢弃语音起始部分；它依赖后端的时间戳估算，
无法建立精确的物理静音边界。
在 Linux 上，两个流在 48 kHz 时均以 80 ms 为目标，在其他采样率下以 50 ms 为目标。
其他平台以 10 ms 为目标。两者均保持在设备支持的范围内，
且不超过 8,192 帧的队列预算。未知或不兼容的范围会被拒绝；
不会回退到无界的默认值。后端交付的回调数据量可能小于
请求值，因此采集信号和已渲染参考信号会跨回调将采样打包到
完整的 256 帧队列槽位中，且不进行内存分配。每个数据块保留
其最早采样的时间戳。当代次（generation）变化
或采集回调被拒绝时，包括静音以及采集时间戳无效或倒退的情况，未填满的数据块会被丢弃。
打包保留的采样数少于 256 个（48 kHz 时为 5.33 ms；8 kHz 时为 32 ms）；
交付还需要等待下一次回调。扬声器渲染仍然是即时的。
选定的回调必须为打包和 5 ms 服务间隔留出余量，以免采集数据
在一秒时过期。队列的采样容量所覆盖的时长必须大于该服务
间隔。
处理滞后仍可能导致队列溢出。在设备打开之前，工作线程会阻塞
等待命令，而不是轮询。
`devicesOpened` 仅确认设备已打开。采集现在先使用 Rubato 重采样（resampling）、
Sonora 回声/噪声/增益处理（echo/noise/gain processing）和 20 ms Opus 编码，再发送实时传输协议（RTP）数据。
静音会重置保留的采集历史，并拒绝延迟到达的取消静音前缓冲区。
接收/解码流水线（pipeline）和 TUI 连接仍属于后续阶段。

采集编码器（encoder）使用 `opus 0.4.0` 及其捆绑的 `opusic-sys` 构建，
这需要 CMake 和 C 编译器。它与运行时用于解码器（decoder）的 Opus
副本相互独立；最终的符号绑定（symbol binding）和打包验证必须覆盖这两个副本。

Cargo 的 Linux 构建需要可由 pkg-config 发现的 ALSA 开发依赖
（例如 Debian/Ubuntu 上的 `libasound2-dev`）。Bazel 通过 `alsa-sys` 使用声明的 `alsa_lib`
源码目标；macOS 使用 CoreAudio，Windows 使用 WASAPI。
CPAL 及其原生链接依赖仅属于辅助进程。生成依赖闭合的
Linux 分发包仍然需要准备好的 ALSA 软件开发工具包（SDK）/运行时/配置
闭包（closure）；源码构建成功并不能构成这方面的打包证明。

Bazel 使用 `STABLE_GIT_COMMIT` 为二进制文件写入构建标记（stamp）。Cargo 构建者必须提供
同一变量；未写入标记的源码构建通过 `--build-commit` 报告 `dev`，
这不是可用于分发的构建标识。客户端/控制 crate 没有原生音频
依赖。`VoiceHost` 仅解析实体软件包中的
`codex-resources/voice/bin/codex-voice-host[.exe]`，过滤子进程环境，
并通过 `codex-utils-pty` 负责进程清理。其运行时必须保持存活，
才能回收被丢弃的辅助进程；显式 `close` 会等待进程退出。

对于私有可行性验证产物（artifact），`third_party/voice/assemble_package.py` 会将
现有的已验证软件包复制到新的输出位置，并添加辅助进程。请提供
`--package`、`--helper`、`--voice-target`、`--build-commit`、`--output` 和
`--runtime <prepared-runtime>`。
Linux MUSL 应用需要相同架构的 GNU 辅助进程；其他目标必须匹配。
软件包版本必须以 `+<build-commit>` 结尾。清单（manifest）记录声明的
构建来源（provenance）和文件哈希（hash），而非真实性认证或二进制架构证明。
所需运行时包括平台准备工具选定的库，
以及位于辅助进程旁的 `runtime.json`。组装工具会检查目标、
固定的源码清单、插件列表、相对路径和文件哈希，然后再次检查
复制后的哈希。它在 macOS 上保留 `lib/` 和 `plugins/`，在 Linux 上保留 `lib/` 和
`lib/gstreamer-1.0/`，在 Windows 上保留共享的 `bin/`。未列出的文件
不会被复制。软件包清单会记录每个包含的运行时文件，以及
未经改动的运行时回执（receipt）。
不再支持仅组装辅助进程：原生绑定（native bindings）要求在辅助进程进入 `main` 之前
就提供共享库（shared libraries），生命周期调用也不例外。

这里接受的是开发运行时回执，而非经过真实性认证的发行版。它
不会重复执行原生加载器（native loader）检查，也不会建立对构建输入的信任。
辅助进程仅打开实体软件包中的路径。父进程将 GStreamer 搜索
路径固定为空，禁用注册表（registry）更新和派生进程（forking），并将其注册表指向
操作系统（OS）的空设备（null device）。Windows 加载仅使用 DLL 所在目录和 System32。原生
库会一直保持加载状态，直到辅助进程退出，即使仅完成部分初始化也是如此，
因为 GStreamer 会注册进程全局回调。小型私有 C 应用二进制接口（ABI）
引导层（bootstrap）既不会向父进程暴露原生指针，也不会将原生库
链接到常规 Codex 中。现有的 `libloading` 依赖提供操作系统加载功能。
媒体/隐私控制、完整的媒体绑定层以及实际音频验证仍属于
集成阶段；打包后的生命周期调用需要准备好的运行时。

被忽略的 `packaged_runtime` 集成测试（integration test）使用为
宿主平台准备的真实库。在 `codex-rs` 中运行
`CODEX_TEST_VOICE_RUNTIME=/absolute/prepared/runtime just test -p codex-voice-host --test packaged_runtime --run-ignored all`。
它会将运行时与真实辅助进程一起复制并迁移到新位置，检查客户端
初始化和关闭，并拒绝重复初始化。这需要
单独提供原生依赖；常规持续集成（CI）不会运行此被忽略的测试。它测试的是
辅助进程加载，而非麦克风、扬声器、后端或发行版行为。