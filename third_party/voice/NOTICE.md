<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# Codex 发布包中的原生语音库（Native voice libraries）

包含语音功能的 Codex 发布包内含动态链接（dynamically linked）的 GStreamer 和 GLib
库、选定的插件（plugins），以及它们依赖的原生库。这些
组件各自拥有独立的版权和许可证。其声明与本文件一同存放在
`licenses/` 中：GStreamer 和 GLib 对应 `LGPL-2.1.txt`，
libintl 对应 `proxy-libintl.txt`，另有 `libffi.txt`、PCRE2 对应的 `PCRE2.md` 和 `sljit.txt`、
`Opus.txt` 以及 `zlib.txt`。GVDB 随 GLib 一同包含在内，采用 LGPL 许可证。

确切的上游版本（upstream versions）、源码归档 URL 和 SHA-256 摘要（digests）记录在
本声明旁的 `sources.json` 中。相应的构建、运行时投影（runtime projection）
和打包脚本位于公开的 Codex 源码树中的
`third_party/voice/` 下。本包的源码提交（source commit）记录在
`manifest.json` 中。原生库在各平台专用的运行时（runtime）目录中保持为
独立的动态库。替换库必须与本包兼容，
且在 macOS 上必须具有有效的代码签名（code signatures）。`sources.json` 中列出的构建工具
是构建输入，而非随包附带的运行时库。

## Microsoft Visual C++ 运行时（Windows）

Windows 发布包还包含未经修改的 Microsoft Visual C++ 运行时动态链接库（DLL）
`bin/vcruntime140.dll`，该路径相对于发布包中的本声明文件。
其版权归 Microsoft Corporation 所有，受 Microsoft 适用的软件许可
条款约束，与开源音频库分开授权。`windows-crt.json`
记录了其版本、官方下载地址、哈希值（hashes）和再分发（redistribution）参考资料。
其他组件的 Apache 和 LGPL 许可证并不授予此 DLL 的使用许可。
Microsoft 的运行时条款和单独的开发者再分发条款适用于
该 Microsoft 组件；仅运行时条款本身并不授予再分发权。
仅包含零售版可再分发文件；保留了 Microsoft 签名。
应用本地运行时（app-local runtime）的安全更新必须随 Codex 更新一同交付。

Microsoft 提供以下许可条款和再分发信息：

- [Visual C++ v14 可再分发组件及运行时许可条款](https://visualstudio.microsoft.com/license-terms/vs2026-ga-visualcpp-v14-redist-runtime/)
- [Visual C++ 可再分发组件下载和支持信息](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist?view=msvc-170)
- [Visual Studio 2026 再分发信息](https://learn.microsoft.com/en-us/visualstudio/releases/2026/redistribution)