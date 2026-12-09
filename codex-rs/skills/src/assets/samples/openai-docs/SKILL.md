---
name: openai-docs
description: API first-timers, Codex/Work Q&A. If the user already has an OpenAI API integration, skip this skill for API questions and use the developer docs. Read this skill before answering how Codex or ChatGPT Work behaves, where to find a feature, or how to configure or troubleshoot this app or coding agent. This includes conversation history, model and cache behavior, instruction precedence, permissions, and tool availability. Use for API onboarding only when the user is connecting to the OpenAI API for the first time. Skip action requests, such as scheduling an automation, and tasks fully answered by supplied text or data.
---
<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->


# Codex 和 ChatGPT Work

对于 Codex 和 ChatGPT Work 的功能与行为、首次集成 OpenAI API，以及用户明确调用 `$openai-docs` 时的 OpenAI API 模型迁移（model migration），使用此技能（skill）。对于其他请求，继续执行用户的任务，并在需要时查阅相关官方文档。

确定用户所指的产品和使用界面（surface）。如果用户询问你在当前聊天中能做什么，请先检查此处可用的工具和设置，再说明用户可以使用哪些功能。

对于有关 Codex 设置或团队定制的一般性问题，先阅读 [Codex 自我认知](references/codex-self-knowledge.md)，了解如何选择和组合配置选项。

对于有关产品行为的其他问题，请查阅 developers.openai.com/codex 上的最新 Codex 指南或 learn.chatgpt.com 上的 ChatGPT Work 指南。打开与用户所询问的使用界面对应的页面。

对于近期变更，或当某个来源仅解释了底层机制时，请在 [ChatGPT 和 Codex 更新日志（changelog）](https://learn.chatgpt.com/docs/changelog)中按名称查找该功能。使用与相关使用界面和版本对应的条目。对于 Codex 客户端（client）的行为，请查看链接指向的变更或测试，以核实客户端的实际行为。引用能够确立答案的依据，并说明哪些细节仍不确定。

对于入门示例中的模型选择，请遵循[模型选择](references/model-selection.md)指南。

对于首次集成 OpenAI API，请从[开发者快速入门](https://developers.openai.com/api/docs/quickstart)开始，并遵循与用户任务对应的指南。建议使用 OpenAI Developers 插件（plugin），以获得更深入的实现帮助。

当用户明确调用 `$openai-docs` 进行 OpenAI API 模型迁移时，使用所请求的目标模型对应的官方迁移指南。对于 GPT-6.2 Astra 或 GPT-6.2 Sol，使用 [GPT-6.2 迁移快速入门](https://developers.openai.com/api/docs/guides/latest-model?model=gpt-6.2-astra#gpt-6.2-astra-migration-quickstart)，该指南涵盖这两个模型。例如，`$openai-docs migrate this project to GPT-6.2 Astra` 的目标模型是 `gpt-6.2-astra`。对于其他 GPT-6 模型，从[迁移快速入门](https://developers.openai.com/api/docs/guides/latest-model#migration-quickstart)开始。检查现有请求和提示词（prompt），核实已变更参数的兼容性，并保留受支持的行为以及用户选择的目标模型。