<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# Windows exec-server 测试夹具（fixture）

此目录包含跨操作系统（foreign-OS）测试使用的小型 Windows exec-server 二进制程序（binary）。
它仅链接 `codex-exec-server`，因为完整的 Codex
Windows 构建依赖图（graph）尚无法使用 Bazel 进行交叉构建（cross-build）。