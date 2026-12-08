<p align="center"><strong>Codex CLI</strong> 是 OpenAI 推出的编程智能体（coding agent），可在你的计算机上本地运行。
<p align="center">
  <img src="https://github.com/openai/codex/blob/main/.github/codex-cli-splash.png" alt="Codex CLI splash" width="80%" />
</p>
</br>
如果你想在代码编辑器（VS Code、Cursor、Windsurf）中使用 Codex，请<a href="https://developers.openai.com/codex/ide">在集成开发环境（IDE）中安装。</a>
</br>如果你想体验桌面应用，请运行 <code>codex app</code> 或访问 <a href="https://chatgpt.com/codex?app-landing-page=true">Codex App 页面</a>。
</br>如果你正在寻找 OpenAI 的<em>云端智能体（cloud-based agent）</em> <strong>Codex Web</strong>，请前往 <a href="https://chatgpt.com/codex">chatgpt.com/codex</a>。</p>

---

## 快速入门

### 安装和运行 Codex CLI

在 Mac 或 Linux 上运行以下命令以安装 Codex CLI：

```shell
curl -fsSL https://chatgpt.com/codex/install.sh | sh
```

在 Windows 上运行以下命令以安装 Codex CLI：

```shell
powershell -ExecutionPolicy ByPass -c "irm https://chatgpt.com/codex/install.ps1 | iex"
```

独立安装程序默认从 `https://releases.openai.com/codex` 下载；如果元数据（metadata）或资源（asset）无法下载，则会回退到 GitHub Releases。要强制使用 GitHub Releases，请将 `CODEX_INSTALLER_USE_RELEASES_OPENAI_COM` 设置为 `false`（也接受 `0` 和 `no`）：

```shell
curl -fsSL https://chatgpt.com/codex/install.sh | CODEX_INSTALLER_USE_RELEASES_OPENAI_COM=false sh
```

```powershell
$env:CODEX_INSTALLER_USE_RELEASES_OPENAI_COM='false'; irm https://chatgpt.com/codex/install.ps1 | iex
```

也可以通过以下软件包管理器（package manager）安装 Codex CLI：

```shell
# Install using npm
npm install -g @openai/codex
```

```shell
# Install using Homebrew
brew install --cask codex
```

然后只需运行 `codex` 即可开始使用。

<details>
<summary>你也可以前往 <a href="https://github.com/openai/codex/releases/latest">GitHub 上的最新发布版本</a>，下载适用于你所用平台的二进制文件（binary）。</summary>

每个 GitHub 发布版本都包含许多可执行文件（executable），但实际上，你可能只需要以下文件之一：

- macOS
  - Apple Silicon/arm64：`codex-aarch64-apple-darwin.tar.gz`
  - x86_64（较旧的 Mac 硬件）：`codex-x86_64-apple-darwin.tar.gz`
- Linux
  - x86_64：`codex-x86_64-unknown-linux-musl.tar.gz`
  - arm64：`codex-aarch64-unknown-linux-musl.tar.gz`

每个归档文件（archive）仅包含一个文件，其名称中包含平台信息（例如 `codex-x86_64-unknown-linux-musl`），因此你可能需要在解压后将其重命名为 `codex`。

</details>

### 通过你的 ChatGPT 套餐使用 Codex

运行 `codex` 并选择 **使用 ChatGPT 登录（Sign in with ChatGPT）**。我们建议你登录 ChatGPT 账户，通过 Plus、Pro、Business、Edu 或 Enterprise 套餐使用 Codex。[详细了解你的 ChatGPT 套餐包含哪些内容](https://help.openai.com/en/articles/11369540-codex-in-chatgpt)。

你也可以通过 API 密钥（API key）使用 Codex，但这需要[额外设置](https://developers.openai.com/codex/auth#sign-in-with-an-api-key)。

## 文档

- [**Codex 文档**](https://developers.openai.com/codex)
- [**贡献指南**](./docs/contributing.md)
- [**安装与构建**](./docs/install.md)
- [**开源基金**](./docs/open-source-fund.md)

本仓库采用 [Apache-2.0 许可证](LICENSE)。