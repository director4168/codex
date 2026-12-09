<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# argument-comment-lint

独立的 [Dylint](https://github.com/trailofbits/dylint) 库，用于强制要求
Rust 实参注释（argument comment）严格采用 `/*param*/` 格式。

在可能的情况下，优先使用自说明的 API（self-documenting API），而不是在调用点（call site）堆积注释。如果
某个调用点不加注释就会呈现为 `foo(false)` 或 `bar(None)`，请先考虑使用
枚举（enum）、具名辅助函数（named helper）、新类型（newtype）或其他符合 Rust 惯用风格的 API 形式，
仅当较小且保持兼容性的改动更合适时，才使用实参注释。

它提供两项静态检查（lint）：

- `argument_comment_mismatch`（默认为 `warn`）：验证已有的
  `/*param*/` 注释是否与解析出的被调用函数（callee）的形参（parameter）名称匹配。
- `uncommented_anonymous_literal_argument`（默认为 `allow`）：标记
  `None`、`true`、`false` 和数值字面量（literal）等匿名的类字面量实参，
  前提是这些实参前面没有 `/*param*/` 注释。

字符串和字符字面量不受此限制，因为它们在调用点通常已经具有
自说明性。

当方法名称与解析出的形参名称匹配时，方法唯一的非 `self` 实参
也不受此限制。例如，当 `.enabled(false)` 解析为
`fn enabled(self, enabled: bool)` 时，它已经具有自说明性。显式提供的
实参注释仍会接受不匹配检查。

## 行为

给定：

```rust
fn create_openai_url(base_url: Option<String>, retry_count: usize) -> String {
    let _ = (base_url, retry_count);
    String::new()
}
```

以下写法会通过检查：

```rust
create_openai_url(/*base_url*/ None, /*retry_count*/ 3);
```

以下写法会触发 `argument_comment_mismatch` 警告：

```rust
create_openai_url(/*api_base*/ None, 3);
```

以下写法仅在启用 `uncommented_anonymous_literal_argument` 时触发警告：

```rust
create_openai_url(None, 3);
```

## 开发

一次性安装所需工具：

```bash
rustup toolchain install nightly-2026-08-20 \
  --component llvm-tools-preview \
  --component rustc-dev \
  --component rust-src
rustup run nightly-2026-08-20 cargo install --locked \
  cargo-dylint@6.3.0 dylint-link@6.3.0
```

运行静态检查编译单元（crate）的测试：

```bash
cd tools/argument-comment-lint
cargo test
```

GitHub 发布版本还会为 macOS arm64、Linux arm64、Linux x64 和 Windows
x64 发布一个名为 `argument-comment-lint` 的 DotSlash 文件。
发布的包中包含一个小型运行器可执行文件、随包附带的
`cargo-dylint`，以及预构建的静态检查库。

该包并非完整的 Rust 工具链（toolchain）。采用预构建方式运行时，仍然
需要通过 `rustup` 安装固定版本的 nightly 工具链：

```bash
rustup toolchain install nightly-2026-08-20 \
  --component llvm-tools-preview \
  --component rustc-dev \
  --component rust-src
```

已纳入版本控制的 DotSlash 文件位于 `tools/argument-comment-lint/argument-comment-lint`。
`run-prebuilt-linter.py` 通过 `dotslash` 解析该文件，指定包的运行方式
（例如 `just argument-comment-lint -p codex-core`）使用的就是此入口。
全仓库运行现在通过原生 Bazel 切面（aspect）进行，它调用自定义的
`rustc_driver` 并复用由 Bazel 管理的 Rust 依赖元数据，而不是
为每个编译单元各启动一次 `cargo dylint`。对于迭代开发静态检查编译单元本身的人员，
`run.py` 中仍保留了从源码构建的方式。

Unix 归档文件的布局如下：

```text
argument-comment-lint/
  bin/
    argument-comment-lint
    cargo-dylint
  lib/
    libargument_comment_lint@<nightly>-<target>.dylib|so
```

在 Windows 上，同样的布局以 `.zip` 格式发布，但文件名改用 `.exe` 和 `.dll`
扩展名。

DotSlash 将包入口解析为 `argument-comment-lint/bin/argument-comment-lint`
（在 Windows 上为 `.exe`）。该运行器会找到同目录下随包附带的 `cargo-dylint`
二进制文件，以及 `lib/` 下打包的唯一 Dylint 库；在需要时，
将库文件名规范化为不带宿主三元组（host triple）的 nightly 通道名称，
然后使用仓库默认的 `DYLINT_RUSTFLAGS` 和 `CARGO_INCREMENTAL=0` 设置
调用 `cargo-dylint dylint --lib-path <that-library>`。

仓库的 `run-prebuilt-linter.py` 包装脚本（wrapper）会调用随包附带的
`cargo-dylint`，并自行规范化库文件名。它会确保
`rustup` 垫片程序（shim）在 `PATH` 中始终排在任何直接来自工具链的
`cargo` 二进制文件之前，并在环境尚未提供 `RUSTUP_HOME` 时，
根据 `rustup show home` 的结果设置它。当前 Windows Dylint 驱动程序的执行路径
需要额外导出此 `RUSTUP_HOME`。

如果你正在修改静态检查编译单元本身，请使用从源码构建的包装脚本：

```bash
./tools/argument-comment-lint/run.py -p codex-core
```

从仓库根目录对 `codex-rs` 运行静态检查：

```bash
just argument-comment-lint
bazel build --config=argument-comment-lint -- \
  $(./tools/argument-comment-lint/list-bazel-targets.sh)
./tools/argument-comment-lint/run-prebuilt-linter.py -p codex-core
just argument-comment-lint -p codex-core
```

如果未指定包，`just argument-comment-lint` 现在默认
通过 Bazel 切面对 `//codex-rs/...` 运行检查。Python 包装脚本仍作为
按包运行的备用途径，并且除非你显式缩小目标集合，否则底层 Cargo 调用
仍默认使用 `--all-targets`，因此针对特定包的包装脚本运行默认会覆盖仅用于测试的调用点。
Bazel 入口使用
`tools/argument-comment-lint/list-bazel-targets.sh` 显式添加内部
标记为手动（manual）的 `*-unit-tests-bin` Rust 目标，因此能够覆盖内联 `#[cfg(test)]`
调用点，而不会引入无关的手动发布目标。

在仓库中运行时，默认还会将 `argument_comment_mismatch` 和
`uncommented_anonymous_literal_argument` 提升为错误：

```bash
./tools/argument-comment-lint/run-prebuilt-linter.py -p codex-core
```

包装脚本通过设置 `DYLINT_RUSTFLAGS` 实现这一点，并且不会更改已有的
显式设置。除非你已经设置了 `CARGO_INCREMENTAL`，否则它还会默认设置 `CARGO_INCREMENTAL=0`，
因为当前的 nightly Dylint 流程在未禁用增量编译时，可能会在本地触发
rustc 增量编译（incremental compilation）的编译器内部错误（ICE）。要在
临时运行时覆盖此行为：

```bash
DYLINT_RUSTFLAGS="-A argument-comment-mismatch -A uncommented-anonymous-literal-argument" \
CARGO_INCREMENTAL=1 \
  ./tools/argument-comment-lint/run.py -p codex-core
```

要覆盖显式缩小的目标选择范围，或在脚本中明确指定：

```bash
./tools/argument-comment-lint/run-prebuilt-linter.py -p codex-core -- --all-targets
```