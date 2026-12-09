<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 用于 Python SDK 的 Codex CLI 运行时（Runtime）

供已发布的 `openai-codex` 使用的平台专用运行时包。

此包会在发布期间暂存，以便 SDK 能够锁定确切的 Codex CLI
版本，而无需将平台二进制文件检入代码仓库。

`openai-codex-cli-bin` 特意设计为仅提供 wheel 包。请勿为此包构建或发布
源码分发包（sdist）。