# Windows exec-server 测试夹具（fixture）

此目录包含跨操作系统（foreign-OS）测试使用的小型 Windows exec-server 二进制程序（binary）。
它仅链接 `codex-exec-server`，因为完整的 Codex
Windows 构建依赖图（graph）尚无法使用 Bazel 进行交叉构建（cross-build）。