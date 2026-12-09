<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

## 安装与构建

### 系统要求

| 要求                        | 详细信息                                                        |
| --------------------------- | --------------------------------------------------------------- |
| 操作系统                    | macOS 12+、Ubuntu 20.04+/Debian 10+，或 Windows 11（**通过 WSL2**） |
| Git（可选，推荐）           | 2.23+，用于内置的拉取请求（PR）辅助工具                          |
| 内存（RAM）                 | 最低 4 GB（推荐 8 GB）                                           |

### DotSlash

GitHub 发布版本（Release）还包含一个用于 Codex 命令行界面（CLI）的 [DotSlash](https://dotslash-cli.com/) 文件，名为 `codex`。使用 DotSlash 文件，只需向源代码版本控制系统进行一次轻量级提交，就能确保所有贡献者使用同一版本的可执行文件，无论他们使用什么平台进行开发。

### 从源码构建

```bash
# Clone the repository and navigate to the root of the Cargo workspace.
git clone https://github.com/openai/codex.git
cd codex/codex-rs

# Install the Rust toolchain, if necessary.
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustup component add rustfmt
rustup component add clippy
# Install helper tools used by the workspace justfile:
cargo install --locked just
# DotSlash fetches pinned development tools such as buildifier on first use.
cargo install --locked dotslash
# Install nextest for the `just test` helper.
cargo install --locked cargo-nextest

# Build Codex.
cargo build

# Launch the TUI with a sample prompt.
cargo run --bin codex -- "explain this codebase to me"

# After making changes, use the root justfile helpers (they default to codex-rs):
just fmt
just fix -p <crate-you-touched>

# Run the relevant tests (project-specific is fastest), for example:
just test -p codex-tui
# `just test` runs the test suite via nextest:
just test
# Avoid `--all-features` for routine local runs because it increases build
# time and `target/` disk usage by compiling additional feature combinations.
```

## 跟踪（Tracing）/ 详细日志记录（verbose logging）

Codex 使用 Rust 编写，因此会遵循 `RUST_LOG` 环境变量来配置其日志记录行为。

终端用户界面（TUI）默认将诊断信息记录在容量有限的本地存储中。显式设置 `log_dir`，即可为本次运行启用纯文本终端用户界面日志：

```bash
codex -c log_dir=./.codex-log
tail -F ./.codex-log/codex-tui.log
```

非交互模式（`codex exec`）默认使用 `RUST_LOG=error`，但消息会直接打印在输出中，因此无需监视单独的文件。

有关配置选项的更多信息，请参阅 Rust 文档中关于 [`RUST_LOG`](https://docs.rs/env_logger/latest/env_logger/#enabling-logging) 的说明。