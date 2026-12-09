<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# Python 软件开发工具包（SDK）发行版

命令行界面（CLI）的稳定版发布会在 `rust-release` 完成后触发
`python-sdk-cli-release.yml`。发布要求 `release` 作业（job）成功完成，且已发布的稳定版中包含所有必需的运行时（runtime）
资源；无关的发布程序失败（例如 winget）不会阻止发布。下游工作流（downstream workflow）会检查发布标签（release tag）是否仍
指向该次运行的提交（commit），从该修订版本构建开发工具包和运行时，然后
发布并验证所有运行时 wheel 包（wheel），之后再发布并验证开发工具包。
对于命令行界面版本 X，开发工具包的版本及其精确指定的运行时依赖版本均为 X。
命令行界面的预发布版本不会触发 Python 发布。此下游
工作流中的失败不会阻止命令行界面发布完成，也不会阻止 `latest-alpha-cli`。

下游工作流必须存在于默认分支上，GitHub 才能触发
它。命令行界面的发布修订版本必须包含 Python 构建脚本和生成的
契约（contract）。它绝不会使用默认分支上更新的开发工具包源代码来替代。

若要独立重试，请重新运行失败的下游作业，或手动触发
`python-sdk-cli-release.yml`，并将 `cli_run_id` 设置为 Rust 发布的 GitHub
Actions 运行 ID。解析器（resolver）会检查各次运行尝试中实际生效的发布作业，
并再次验证相同的标签、提交和必需资源。已有的
PyPI 上传会被接受，但验证仍要求完整的发行版。
如果需要更改已发布的软件包内容，请使用新版本。

启用发布之前，请在 PyPI 上为 `openai-codex` 和
`openai-codex-cli-bin` 配置信任以下信息：所有者 `openai`、仓库 `codex`、工作流
`python-sdk-cli-release.yml`、环境 `pypi`。GitHub 环境必须允许
此工作流在默认分支上运行；即使构建时检出的是发布提交，`workflow_run` 和
手动触发所使用的引用（ref）仍是默认分支。这些 PyPI
和 GitHub 环境设置在仓库外部管理。

仍可通过 `python-v*` 标签和
`python-sdk-release.yml` 独立发布开发工具包。开发工具包的稳定版必须与已检入的运行时
版本锁定值（runtime pin）一致；开发工具包的测试版（beta），例如 `python-v0.1.0b1`，可以使用版本独立管理的
运行时。请保留此手动工作流
和 `python-runtime-release.yml` 现有的受信任发布者（trusted publisher）条目。

请参阅 GitHub 的 [workflow_run 文档](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_run)
和 PyPI 的[受信任发布者设置](https://docs.pypi.org/trusted-publishers/adding-a-publisher/)。