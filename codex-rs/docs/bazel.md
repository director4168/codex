<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-rs 中的 Bazel

本仓库使用 Bazel 构建 `codex-rs` 下的 Rust 工作区（workspace）。
Cargo 仍然是包（crate）和特性（feature）的权威来源，而 Bazel
则提供密封构建（hermetic builds）、工具链（toolchains）和跨平台构建产物（artifacts）。

截至 6/1/2026，这套配置仍处于实验阶段，我们正在持续提升其稳定性。

## 总体结构

- `../MODULE.bazel` 定义 Bazel 依赖和 Rust 工具链。
- `rules_rs` 通过 `crate.from_cargo(...)` 从 `codex-rs/Cargo.toml` 和
  `codex-rs/Cargo.lock` 导入第三方包，并在
  `@crates` 下提供这些包。
- `../defs.bzl` 提供 `codex_rust_crate`，它封装了 `rust_library`、
  `rust_binary` 和 `rust_test`，使 Bazel 构建目标（targets）与 Cargo 约定保持一致。
  它提供了一组合理的默认配置，适用于大多数第一方包，但在某些情况下
  可能需要调整。
- 各个包的 `codex-rs/*/BUILD.bazel` 通常使用 `codex_rust_crate`；
  如果包需要额外的编译时或运行时数据，
  或者其他定制，则会做一些调整。

## 在本地运行 Bazel

仓库根目录的 `justfile` 提供了常用的 Bazel 入口：

```bash
just bazel-test
just bazel-clippy
```

常规的本地 `bazel` 和 `just` 调用都在本地运行。已纳入版本控制的
Bazel 配置未定义第三方远程缓存（remote cache）或远程执行（remote execution）
端点。

## 持续调整配置

添加或更改 Rust 依赖时，照常更新 Cargo.toml/Cargo.lock。
然后从仓库根目录刷新 Bzlmod 锁文件（lockfile）：

```bash
just bazel-lock-update
```

此命令会运行 `bazel mod deps --lockfile_mode=update`，并在需要时更新 `MODULE.bazel.lock`。
请将该锁文件的更改与 Cargo 锁文件的更新一并提交。

要在本地验证锁文件是否一致（与持续集成（CI）运行的检查相同），请使用：

```bash
just bazel-lock-check
```

在某些情况下，上游包可能需要补丁，或者需要在 `../MODULE.bzl` 中添加 `crate.annotation`，
才能在 Bazel 的沙箱（sandbox）中构建，或更好地支持交叉编译（cross-compilation）。如果遇到问题，
欢迎联系 zbarsky 或 mbolin。

添加新的包或二进制程序时：

1. 照常将其添加到 Cargo 工作区。
2. 创建一个调用 `codex_rust_crate` 的 `BUILD.bazel`（示例可参考附近的包）。
3. 如果依赖需要特殊处理（编译时/运行时数据、用于集成测试（integration tests）的额外二进制程序、
   环境变量等），你可能需要调整
   `codex_rust_crate` 的参数来进行配置。
   一种常见的定制方式是设置 `test_tags = ["no-sandbox]`，让测试在
   沙箱之外运行。应尽量避免这样做，但在某些情况下这是必要的，例如
   测试本身使用 Seatbelt 时（沙箱也使用它，而且它不能嵌套）。
   为了限制影响范围，可以考虑将此类测试隔离到单独的包中。

如果遇到构建问题，不确定如何进行适当的定制，欢迎联系 zbarsky 或 mbolin。

## 参考资料

- Bazel 概述：https://bazel.build/
- Bzlmod（模块系统）：https://bazel.build/external/overview
- rules_rust：https://github.com/bazelbuild/rules_rust
- rules_rs：https://github.com/bazelbuild/rules_rs