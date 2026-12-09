<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 最新模型备用参考（fallback）

这是一份精简的、非权威性的备用参考，不可作为当前可用性、价格、别名或默认值的依据。请先搜索并获取 `https://developers.openai.com/api/docs/guides/latest-model` 上的最新官方模型指南，以及相关的官方模型页面。如果此快照与获取的官方文档存在出入，以官方文档为准。如使用此备用参考，须予以披露。

## 来源中的模型描述

| 模型 ID | 官方来源描述 |
| --- | --- |
| `gpt-6.2-astra` | 高要求的推理（reasoning）和编程任务。 |
| `gpt-6.2-sol` | 日常编程和智能体（agent）工作流。 |
| `gpt-6.1-terra` | 用于延迟敏感型 API 示例的迷你模型（Mini model）。 |
| `gpt-6-luna` | 用于专门的大批量任务的纳米模型（Nano model）。 |

旧版 Chat Completions 函数工具（function-tool）示例使用 `gpt-5.6-terra`。如果明确以 GPT-6.2 Astra 或 Sol 为目标，请使用 [GPT-6.2 迁移快速入门](https://developers.openai.com/api/docs/guides/latest-model?model=gpt-6.2-astra#gpt-6.2-astra-migration-quickstart)。这两个模型都支持 Responses 和 Chat Completions。工具调用（tool calling）必须使用 Responses。

当账户具有访问权限时，Codex CLI 示例使用 `gpt-6.2-sol`。与 IDE 扩展共用的配置示例使用 `gpt-6.1-sol`。请查阅 [Codex 各套餐的可用性](https://developers.openai.com/codex/pricing#feature-availability)，确认用户所用界面的可用性。

在描述 GPT-6 Pro 的模型 ID、推理模式、请求参数或账户可用性之前，请依据最新的官方 Responses 文档和模型文档进行核实；不要杜撰一个单独的 `gpt-6-pro` 模型标识（slug）。