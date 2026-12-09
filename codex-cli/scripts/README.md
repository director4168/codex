<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# npm 发布

使用仓库（repository）根目录中的暂存辅助工具（staging helper）为发布版本生成 npm 压缩包（tarball）。例如，为版本 `0.6.0` 暂存命令行界面（CLI）、响应代理（responses proxy）和软件开发工具包（SDK）包：

```bash
./scripts/stage_npm_packages.py \
  --release-version 0.6.0 \
  --package codex \
  --package codex-responses-api-proxy \
  --package codex-sdk
```

这会下载所需的原生包归档产物（native package archive artifacts），为每个包填充 `vendor/`，并将压缩包写入 `dist/npm/`。

提供 `--package codex` 时，暂存辅助工具会构建轻量级的 `@openai/codex` 元包（meta package）以及所有平台原生的 `@openai/codex` 变体（variant），这些变体随后会使用平台专属的分发标签（dist-tags）发布。

npm 变体会省略独立的 `codex-exec-server` 可执行文件及其 `execServer` 清单（manifest）条目，以确保上传内容不超过 npm 的包大小限制。它们保留了通过命令行界面提供的 `codex exec-server`、代码模式宿主（code-mode host）以及平台沙箱辅助工具（platform sandbox helpers）。正式发布归档仍保留独立执行器（executor）；npm 暂存仅修改包的副本。

直接调用 `build_npm_package.py` 仍有助于针对特定包进行调试，但原生包要求 `--vendor-src` 指向预先填充好的 `vendor/` 目录树。发布打包应使用 `scripts/stage_npm_packages.py`