<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

生成一个名为 AGENTS.md 的文件，作为此仓库（repository）的贡献者指南（contributor guide）。
编写前，请检查当前工作目录中是否已存在 AGENTS.md。如果存在，请勿覆盖或修改该文件。
你的目标是编写一份清晰、简洁、结构合理的文档，为各节提供描述性标题和可操作的说明。
请遵循以下大纲，但可根据需要调整——添加相关章节，并省略不适用于此项目的章节。

文档要求

- 将文档标题设为“仓库指南”。
- 使用 Markdown 标题（#、## 等）组织结构。
- 保持文档简洁，以 200–400 个单词为宜。
- 说明应简短、直接，并针对本仓库的具体情况。
- 在有帮助的地方提供示例（命令、目录路径、命名模式）。
- 保持专业、指导性的语气。

建议章节

项目结构与模块组织

- 概述项目结构，包括源代码（source code）、测试和资源文件（assets）的位置。

构建、测试与开发命令

- 列出用于构建（build）、测试和本地运行的关键命令（例如 npm test、make build）。
- 简要说明每条命令的作用。

代码风格与命名约定

- 明确缩进规则、特定编程语言的风格偏好和命名模式。
- 列出使用的格式化或代码检查（linting）工具。

测试指南

- 明确测试框架（testing frameworks）和覆盖率（coverage）要求。
- 说明测试命名约定以及如何运行测试。

提交与拉取请求指南

- 总结项目 Git 历史记录中的提交信息（commit message）约定。
- 概述拉取请求（pull request）的要求（描述、关联的议题（issues）、截图等）。

（可选）根据相关性添加其他章节，例如安全与配置提示、架构概览或智能体专用说明（Agent-Specific Instructions）。