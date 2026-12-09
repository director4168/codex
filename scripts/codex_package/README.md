<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# Codex 包构建器（package builder）

此包包含 `scripts/build_codex_package.py` 背后的实现。
顶层脚本是稳定的可执行入口点（entry point）；这些模块按职责拆分
包构建逻辑。

通过 `just` 运行构建器：

```bash
just assemble-codex-package --help
just assemble-codex-package --variant codex-app-server
just assemble-codex-package --target x86_64-unknown-linux-gnu
```

构建器会创建一个规范的 Codex 包目录：

```text
.
├── codex-package.json
├── bin
│   ├── <entrypoint>[.exe]
│   ├── codex-code-mode-host[.exe]
│   └── codex-exec-server[.exe]
├── codex-resources
│   ├── bwrap                             # Linux only
│   ├── codex-command-runner.exe          # Windows only
│   └── codex-windows-sandbox-setup.exe   # Windows only
└── codex-path
    └── rg[.exe]
```

包目录是主要的构建产物（artifact）。`.tar.gz`、`.tar.zst` 和 `.zip` 等
归档格式是该目录的序列化（serialization）形式。
`codex-package.json` 中的 `execServer` 字段声明包内附带的执行器（executor）。
安装程序根据该字段是否存在来修复缺失的执行器，同时兼容
早于独立二进制文件引入时间的旧包。

如果省略 `--target`，构建器将使用当前
宿主平台（host platform）的发布目标（release target）。在 Linux 上，默认使用 musl 目标，以匹配 Codex 发布
产物；对于使用原生 glibc 的本地构建，请显式传入 GNU Linux 目标。如果
省略 `--package-dir`，构建器会创建一个新的临时目录，
并在包构建完成后打印其路径。

`--variant` 标志用于选择包的入口点。支持的变体（variant）为
`codex` 和 `codex-app-server`。`--package-version` 标志用于设置
`codex-package.json` 中的版本；默认值为
`codex-rs/Cargo.toml` 中的 `[workspace.package].version`。

## 从源码构建的产物

对于需要从此仓库构建、且未提供预构建替代项（prebuilt override）的产物，
包构建器会将每个包所需的构建合并到一条
`cargo build` 命令中：

- 所有目标：选定的入口点，除非提供了 `--entrypoint-bin`
- 所有目标：`codex-code-mode-host`，除非提供了 `--code-mode-host-bin`
- 所有目标：`codex-exec-server`，除非提供了 `--exec-server-bin`
- Linux 目标：`bwrap`，除非提供了 `--bwrap-bin`
- Windows 目标：`codex-command-runner` 和 `codex-windows-sandbox-setup`，
  除非提供了相应的预构建辅助程序标志

默认的 Cargo 构建配置（profile）为 `dev-small`，因为本地迭代应优先考虑
构建速度和产物体积。发布任务应传入 `--cargo-profile release` 并
显式指定目标。如果发布任务已经构建入口点并完成签名/公证（signing/notarization），
则应传入 `--entrypoint-bin`，确保包中包含的正是该
二进制文件，而不是重新构建的文件。

发布任务同样应传入 `--code-mode-host-bin` 和 `--exec-server-bin`，
以便包在入口点旁保留已签名的宿主程序（host）和执行器。

在 Linux 和 macOS 上，构建器会对使用发布配置从源码构建的入口点、代码模式宿主程序（code-mode host）和执行器二进制文件的
**包内副本**执行符号剥离（symbol stripping）。Cargo 输出
会保留符号以供调试。默认的 `--strip auto` 也会逐字节保留
开发/性能分析（profiling）构建和预构建输入，
包括其中的签名。使用 `--strip all` 还可剥离预构建的
第一方可执行文件副本中的符号，或使用 `--strip none` 保留每个包内副本中的符号。
应在生产签名之前剥离符号；`--strip all` 不适用于
必须保留发布签名的输入。Windows MSVC 符号存放在独立的
PDB 文件中，不包含在包内。

macOS 使用 `xcrun strip -S -x`，与发布流水线（release pipeline）保持一致，并保留
可执行文件的临时签名（ad-hoc signature）。Linux 使用 `llvm-strip`、带目标前缀的 GNU
strip，或在宿主架构匹配时使用原生 GNU strip。对于交叉构建（cross build），
请安装 `llvm-strip` 或传入 `--strip-tool /path/to/target-strip`。工具缺失
或符号剥离失败都会导致构建失败；可使用 `--strip none` 明确禁用符号剥离。
第三方资源会原样复制。尤其要注意，一旦 `bwrap` 的完整性摘要（integrity digest）
已嵌入 Codex，就绝不要再剥离其符号。

如果发布任务已经构建了包资源二进制文件，也应传入
相应的资源标志：Linux 包使用 `--bwrap-bin`，
Windows 包使用 `--codex-command-runner-bin` 和 `--codex-windows-sandbox-setup-bin`。
这样，包归档创建过程就只是签名后的纯暂存步骤（staging step），
而不会重新构建资源。

当构建器为 Darwin 或 Linux 目标从源码构建入口点时，会在调用
Cargo 之前下载并验证匹配的、由 Codex 构建的 V8 发布文件对，
并为该次构建设置 `RUSTY_V8_ARCHIVE` 和 `RUSTY_V8_SRC_BINDING_PATH`。
Windows 目标继续使用 Cargo 的发布构建 MSVC 产物路径。当这两个变量均已设置时，
仍以显式覆盖值为准。设置
`V8_FROM_SOURCE=1` 可使构建继续采用 `v8` crate 的源码构建路径。

`rg` 不从此仓库构建，因此构建器会通过
`scripts/codex_package/rg` 中的 DotSlash 清单（manifest）获取它。下载的归档缓存在
`$TMPDIR/codex-package/<target>-rg` 下，且仅在验证记录的
大小和 SHA-256 摘要后才会复用。传入 `--rg-bin` 可改用本地
ripgrep 可执行文件。