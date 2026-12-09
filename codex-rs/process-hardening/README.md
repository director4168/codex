<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-process-hardening

此包（crate）提供 `pre_main_hardening()`，旨在通过 `#[ctor::ctor]` 在 `main()` 之前调用，以执行各种进程加固（process hardening）步骤，例如：

- 禁用核心转储（core dumps）
- 在 Linux 和 macOS 上禁用 ptrace 附加（ptrace attach）
- 移除 `LD_PRELOAD` 和 `DYLD_*` 等危险的环境变量（environment variables）