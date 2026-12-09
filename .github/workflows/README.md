<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 工作流（Workflow）策略

此目录中的工作流经过拆分，让拉取请求（Pull Request，PR）能够快速获得便于审查的检查结果，同时确保 `main` 仍会执行完整的跨平台验证。

## 拉取请求

- 必需检查针对 GitHub 的合成合并提交（Synthetic Merge Commit）运行，而不只是针对拉取请求的头部提交（Head Commit）。这样可以纳入 `main` 上已有的更改，并在冲突进入分支之前将其发现。
- `bazel.yml` 是 Rust 代码在合并前的主要验证途径。
  它针对受支持的 Bazel 目标（Target）运行 Bazel `test` 和 Bazel `clippy`，
  其中包括为对内联 `#[cfg(test)]` 代码执行静态检查（Lint）而生成的 Rust 测试二进制文件。
- `rust-ci.yml` 有意将 Cargo 原生的 PR 检查控制在较小范围内：
  - `cargo fmt --check`
  - `cargo shear`
  - 在 Linux、macOS 和 Windows 上运行 `argument-comment-lint`
  - 当静态检查工具或其工作流接入配置发生更改时，运行 `tools/argument-comment-lint` 包的测试

## 合并到 `main` 后

- `bazel.yml` 也会在推送到 `main` 时运行。
  这会重新验证合并后的 Bazel 路径，并填充公共 GCS 缓存（Cache）。
- `rust-ci-full.yml` 是完整的 Cargo 原生验证工作流。
  它将较繁重的检查移出 PR 流程，同时仍在合并后执行这些验证：
  - 完整的 Cargo `clippy` 矩阵（Matrix）
  - 通过各平台基于归档的分片（Shard）运行完整的 Cargo `nextest` 矩阵
  - 在 Windows x64 上交叉编译（Cross-compile）Windows ARM64 nextest 归档，然后在原生 Windows ARM64 分片上重放
  - 使用发布配置（Release Profile）的 Cargo 构建
  - 跨平台 `argument-comment-lint`
  - Linux remote-env 测试

## 经验法则

- 如果某项构建、测试或 clippy 检查可以用 Bazel 表达，优先将其 PR 阶段的版本放入 `bazel.yml`。
- 保持 `rust-ci.yml` 足够快速，使其通常不会成为 PR 等待时间的主要来源。
- 将 `rust-ci-full.yml` 留给 Bazel 尚无法替代的重量级 Cargo 原生验证覆盖。

### 公共 Bazel 动作缓存（Action Cache）

在 `openai/codex` 中，将 `CODEX_BAZEL_GCS_BUCKET` 和 `CODEX_BAZEL_GCS_WORKLOAD_IDENTITY_PROVIDER`
设置为 GitHub Actions 密钥（Secret）。它们分别标识存储桶（Bucket）及其
GitHub OIDC 提供方（Provider）。作业（Job）使用自身身份换取临时 Google
凭据（Credential）。受保护的 main 推送会填充缓存。受保护的 main
手动触发（Dispatch）和 Rust 发布标签（Release Tag）可以读取缓存。拉取请求在不使用
GCS 凭据的情况下进行构建。

在一次 main 推送填充缓存，且另一个运行器（Runner）报告远程
缓存命中（Cache Hit）之后，将仓库变量 `CODEX_BAZEL_RELEASES` 设置为 `true`，以便
在 Rust 发布标签上构建额外的 Bazel 产物（Artifact）。发布
工作流为构建、签名和
打包作业选择一个构建系统矩阵。Cargo 产物仍为默认选项。

公共 Bazel 持续集成（CI）通过后，在 main
分支规则集（Ruleset）中将 `Bazel result` 检查设为必需检查。它会报告整个 Bazel 工作流的结果。