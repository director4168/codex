<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 官方文档、应用程序编程接口（API）参考和 ChatGPT Work

将此路由用于 OpenAI 产品或 API 文档、示例、引用、ChatGPT Work、学习内容、Chat/Work/Codex 混合比较，以及范围明确的 Codex 产品文档。遵循根技能（root skill）规定的官方来源顺序和凭据边界（credential boundary）。

明确的 OpenAI 文档问题应始终优先查阅文档，即使它嵌入在更广泛的代码仓库（repository）、Promptfoo、智能体评估（agent evaluation）、`PLANS.md`、前端（frontend）、工具使用（tool use）、图像、Realtime API、软件开发工具包（SDK）安装或流式传输调试（streaming debugging）任务中。先精确搜索所请求的官方文档，并打开或获取相关页面，再检查本地文件、拟定计划、运行评估、阅读随附参考资料或调用 Codex 手册。然后使用获取的官方来源完成所请求的工作。

## 找到最小且有用的来源

1. 使用包含 2–6 个关键术语、具体且类似标题的查询，精确搜索主题。优先使用已经可用的官方文档直接搜索和页面检索能力；先搜索，再获取或打开最合适的页面或章节。否则，立即使用限定官方域名的网页搜索，并实际打开或获取结果。
2. 如果结果中的无关信息较多，缩小查询范围。如果已有看起来合适的官方文档 URL，应打开或获取该页面，而不是依赖搜索摘要。仅在没有明确搜索查询时，才使用已经可用的文档索引。
3. 对于 API 模式（schema）、必填字段、参数或端点结构（endpoint shape），如果已经可用的 OpenAPI 或规范查询能力可以直接解决问题，就使用它。否则，应对照获取的官方 API 指南或参考文档核实其结构。
4. 为每项重要断言引用能够支持它的确切官方页面。保持示例精简，使用转述而非长篇引用；如果官方来源无法证实某项能力、参数、价格或可用性，应明确说明。

在搜索和回答中保留用户明确请求的模型。对于特定模型的前端和工具使用提示词编写（prompting）、图像输入或生成、Realtime 语音或翻译、官方 Agents SDK 安装、Responses 流式传输错误以及 Codex Goals，应直接搜索所请求的主题。特定的 Codex 功能、错误、设置或所请求的引用属于范围明确的文档查询，不属于需要优先查阅手册的广泛问题例外。当前或最新模型的推荐应遵循模型选择路由，并遵循相同的官方搜索与获取顺序。

## ChatGPT Work 和跨产品场景

将 Chat、Work 和 Codex 之间的比较视为 ChatGPT Work 文档问题，而不是关于 Codex 自身的一般性知识问题。搜索 `learn.chatgpt.com`，并打开或获取相关官方页面。可作为起点的实用页面包括：

- `https://learn.chatgpt.com/docs/use-chatgpt`
- `https://learn.chatgpt.com/docs/get-started-with-work`

如果有人只是在 ChatGPT Work 中提出 API 问题，应根据相关 API 指南回答该问题。身处 Work 并不意味着问题就是关于 Work 产品的。

区分文档中面向用户的用途说明与缺乏依据的断言，后者包括关于底层模型、严格的能力边界、文件或上下文继承（context inheritance）、确切的用户界面（UI）标签、账户权益以及逐步推出时的可用性的断言。如果无法核实这些细节，应引用允许使用的、最接近问题的官方来源，并说明其中的不确定性。