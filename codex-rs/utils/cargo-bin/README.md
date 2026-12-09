<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-utils-cargo-bin 运行时文件（runfiles）策略

我们禁用基于目录的运行时文件策略，并在所有平台上采用清单（manifest）策略。这既能避免 Windows 路径长度问题，也能确保所有平台上的本地构建和远程构建行为一致。Bazel 设置 `RUNFILES_MANIFEST_FILE`，而 `codex-utils-cargo-bin` 辅助函数使用 `runfiles` 包（crate）通过该清单解析运行时文件。

函数行为：

- `cargo_bin`：读取 `CARGO_BIN_EXE_*` 环境变量（由 Cargo 或 Bazel 设置），并在存在 `RUNFILES_MANIFEST_FILE` 时通过运行时文件清单解析这些变量的值。不处于运行时文件环境中时，它只接受 `CARGO_BIN_EXE_*` 中的绝对路径，否则返回错误。
- `find_resource!`：供测试使用，用于定位相对于调用方包的测试夹具（fixtures）。Bazel 使用 `codex_bazel` 编译此辅助函数，选择运行时文件查找方式，而不嵌入构建工作节点的 Cargo 源码目录。运行时文件缺失时会产生错误。Cargo 构建保留了在运行时文件不可用时使用相对于 `CARGO_MANIFEST_DIR` 的路径的回退机制。
- `resolve_cargo_runfile`：为 Cargo 构建保留源码目录查找方式；Bazel 构建则返回不支持该操作的错误。这也能防止 `repo_root` 回退到构建工作节点的源码目录。

背景资料：

- https://bazel.build/docs/runfiles
- https://bazel.build/docs/runfiles#runfiles-manifest