<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 升级到 GPT-6 模型系列

当用户要求将现有的 OpenAI API 集成、代码仓库（repository）、提示词栈（prompt stack）、智能体（agent）、模型路由器（model router）或模型选择器（model picker）迁移到 GPT-6 Astra、GPT-6.1 Sol、GPT-6 Sol 或 GPT-6 Luna 时，请在验证目标模型的可用性后使用本指南。

保留用户明确要求的目标模型。如果未指定目标模型，请使用实时的模型选择或迁移指南，而不是假定所有工作负载都应使用 Astra。

在更改代码之前，使用已可调用的官方文档搜索和抓取功能获取当前的实时 GPT-6 模型指南，或立即使用限定官方域名的网页搜索和抓取功能：

https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md

如需更改提示词，还应仅阅读以下链接中的 `## Prompting best practices` 部分：

https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md#prompting-best-practices

对于当前的模型 ID、参数、限制、定价和功能可用性，以实时文档为权威依据。下面针对本技能（skill）的工作流涵盖代码仓库检查、范围保持和验证。其后的备用参考内容包含所有非提示词指导，包括访问权限说明、示例、注意事项和 `## Migration quickstart`；完整的提示词章节位于 `references/prompting-guide.md`。刷新内容时，应保留指南的所有内容，除非某些内容仅适用于网站而对本技能无用，并记录所有省略项。移除网站元数据和组件标记，但保留其中的可读内容。以 `https://developers.openai.com` 为基准解析站点相对链接。如果仅指向章节的链接所指的目标存在于同一参考文件中，则将其保留为本地片段链接；对于跨文档或目标不存在的链接，以及明确的抓取或来源指示，使用规范的绝对 URL。

核实具体模型、端点（endpoint）、服务层级（service tier）和区域；如果尚未验证支持情况，应报告未解决的要求，而不是推断其受支持。

## 核心原则

不要盲目替换模型字符串。

首先保留每个使用位置的行为、延迟级别、成本级别、推理级别、端点契约（endpoint contract）、工具语义、缓存行为和输出契约（output contract）。然后执行最小限度的安全迁移。只有当 GPT-6 的新功能能够解决经测量确认的问题，或用户明确要求时，才采用这些功能。

显式设置受支持的推理强度（reasoning effort），以保留源模型的实际生效行为；对于省略设置时采用的默认值，应进行核实，而不是猜测。

## 迁移策略

编辑之前，对每个使用位置进行分类：

1. `simple Astra migration`
   - 仅使用一个旗舰模型。
   - 可以保留相同的端点和请求结构。
   - 推理强度已显式设置，或其原有的实际生效值已知。
   - 缓存、视觉、文件、工具或解析器行为均不需要更改实现。
2. `tier-aware family migration`
   - 代码仓库提供多个模型角色、模型选项、回退模型（fallback）、路由器、定价数据或能力元数据。
   - 将每个角色映射到经过验证的合适目标模型，而不是将所有模型都替换为 Astra。
3. `compatibility migration`
   - 安全迁移需要更改参数、端点、缓存、状态、工具循环（tool loop）或多模态细节。
   - 仅当实现工作属于用户要求的范围时，才进行这些更改。否则，应报告具体阻碍以及最小限度的后续工作。
4. `prompt migration`
   - API 结构可以保持不变，但代表性的执行轨迹（trace）显示存在提示词特有的回归问题。
   - 针对该故障对提示词做精准修改；不要全面重写正常工作的提示词栈。
   - 当任务是更新提示词指导时，仅编辑直接相关的提示词部分。除非提示词更改需要，否则不要修改运行时请求代码、模型模式（schema）或测试。
5. `optional feature adoption`
   - 有意添加 Pro 模式、持久化推理（persisted reasoning）、显式缓存（explicit caching）、程序化工具调用（Programmatic Tool Calling）或多智能体行为。
   - 将其与基线迁移分开，以便测量其影响。
6. `leave unchanged`
   - 历史示例、旧模型文档、快照、测试夹具（fixture）、评估基线、比较代码、有意固定的回退模型、不受支持的提供商或用途不明确的使用位置。

当意图不明确时，优先保持该使用位置不变，并将其列为待确认项，而不是悄然更改其角色。

## 编辑前盘点

搜索范围不要局限于模型 ID 字面值。盘点以下内容：

- 模型字符串、别名、环境变量、命令行界面（CLI）标志、配置默认值和部署设置；
- 对 Responses、Chat Completions、Batch 或提供商适配器的 SDK 调用；
- 推理设置、词元（token）预算、采样设置和延迟超时设置；
- 函数工具（function tool）、托管工具（hosted tool）、结构化输出（structured output）、响应解析器和重放逻辑；
- 与每个使用位置关联的系统、开发者、用户和工具描述提示词；
- 路由器、回退模型、模型允许列表、枚举、正则表达式、验证模式和能力映射；
- 模型选择器用户界面（UI）、显示标签、描述、上下文限制、定价元数据和提供商目录；
- 提示词缓存键、保留选项、稳定前缀构造方式和缓存指标；
- 图像、PDF、文件、光学字符识别（OCR）和计算机操作（computer use）输入；
- 测试、测试夹具、快照、评估、分析标签、计费表和文档。

更改默认模型时，搜索所有仍在使用的默认值设置位置：运行时配置、环境/配置文件、设置文档、测试、CLI 默认值和部署示例。将它们一并更新。

对于每个使用位置，记录：

- 源模型及其可能被使用的原因；
- 端点及所用的 SDK/客户端接口；
- 提示词所在位置；
- 实际生效的推理强度，包括默认值；
- 延迟、成本、上下文和质量方面的定位；
- 工具、结构化输出、缓存、状态重放和多模态输入；
- 下游解析器或用户可见契约；
- 迁移类别和验证计划。

## 结构化输出、解析器和工具契约

保持输出契约明确：

- 保留 JSON 模式、必填字段、枚举、拒绝处理和解析器预期；
- 保留工具名称、参数模式、调用 ID 和重试行为；
- 当下游使用方需要时，保留引用、证据字段或原生产物（native artifact）；
- 验证最终答案仍满足契约，而不只是确认工具调用成功。

不要通过弱化模式、删除必需行为、移除路由、弃用工具或更改业务逻辑来修复失败的迁移，除非用户明确要求进行该产品更改。

## 提示词迁移判断

在模型和 API 基线正常工作后，先运行代表性的执行轨迹，再编辑提示词。仅针对经测量确认的故障、文档明确规定的迁移要求或用户的明确请求更改提示词。需要更改提示词时，请阅读 `references/prompting-guide.md`，获取准确的权威提示词章节内容。

## 升级工作流

1. 获取当前的实时 GPT-6 文档。仅在需要更改提示词时获取“提示词最佳实践（Prompting Best Practices）”部分。
2. 盘点每个使用位置及其关联的提示词、配置、注册表、解析器和测试部分。
3. 按角色和迁移类别对每个使用位置进行分类。
4. 根据现有工作负载的角色，选择已验证可用的目标模型。不要仅因某模型出现在本备用参考内容中，就推断它可用。
5. 在受支持的情况下，显式保留原有的实际生效推理强度；对于不受支持的设置，遵循权威迁移指南。
6. 执行兼容性关卡检查：
   - 端点和 SDK 支持；
   - Chat Completions 与函数工具的组合使用；
   - 缓存拓扑和缓存字段；
   - 上下文长度和长上下文成本；
   - 图像、PDF 和文件的细节设置；
   - 结构化输出和解析器；
   - Responses 状态重放和工具续接；
   - 混合模型路由和不受支持的新字段。
7. 对模型、配置、注册表和提示词进行最小限度的安全更改。
8. 除非确有必要且效果可测量，否则不要添加可选的 Pro、持久化推理、PTC、显式缓存、异步工具或多智能体行为。
9. 运行现有测试和代表性评估。
10. 分别报告已更改、未更改、受阻和需要确认的使用位置。

## 验证矩阵

优先采用受控比较：

1. 旧模型 + 旧提示词 + 旧设置；
2. GPT-6 目标模型 + 相同提示词 + 保留的实际生效推理强度；
3. GPT-6 目标模型 + 经测量确认的故障所需的最小提示词或 API 修复；
4. 可选功能实验组，与基线隔离。

测量对工作流重要的指标：

- 任务成功率和用户可见质量；
- 结构化输出有效性和解析器成功率；
- 工具选择、工具参数、重试、循环次数和完成率；
- 首词元时间（TTFT）、端到端延迟、超时率和并发行为；
- 输入、输出、推理、缓存命中和缓存写入词元数；
- 每个成功任务的总成本；
- 长上下文、压缩（compaction）和重放行为；
- 图像/PDF 词元用量及视觉/OCR 准确率；
- 完整性、保留的行为、引用和验证证据。对于模型路由器（model router）和选择器（picker），针对每个预期角色，至少测试一项有代表性的工作负载（workload），检查其是否满足质量、延迟和成本要求。

## 必需的最终报告

返回：

- `当前使用清单`：每个模型使用位置、端点（endpoint）、角色、提示词界面（prompt surface），以及原先实际生效的推理（reasoning）设置。
- `目标映射`：明确指定或已确定的模型、保持不变或需要确认，并说明原因以及任何可用性或兼容性阻碍。
- `已做更改`：模型字符串、推理设置、提示词（prompt）、注册表（registry）、元数据（metadata）、测试和 API 结构更改。
- `兼容性检查`：Chat Completions/工具、缓存（caching）、状态重放（state replay）、多模态细节级别（multimodal detail）、上下文/成本、模式（schema）和混合模型路由（mixed-model routing）。
- `提示词更改`：每项精准修改及其所解决的失效模式（failure mode）。
- `验证`：命令、评估（eval）、追踪记录（trace）、更改前后的测量结果，以及尚存的缺口。
- `未更改的位置`：历史用法、固定用法、存在歧义的用法，或有意为特定角色保留的用法。
- `阻碍与待解决问题`：具体问题、为什么不能贸然猜测，以及最小的下一步行动。

绝不能仅因模型字符串已更改，就声称迁移已完成。只有在受影响的行为和契约（contract）已得到验证，或尚存的缺口已被明确说明时，迁移才算完成。

根据任务所需的推理能力、速度和成本，选择 GPT-6 模型。

- [GPT-6 Astra](https://developers.openai.com/api/docs/models/gpt-6-astra)

  **最高智能水平**

  适用于要求最严苛的推理、编程和专业工作。

- [GPT-6.1 Sol](https://developers.openai.com/api/docs/models/gpt-6.1-sol)

  **兼顾速度、成本与智能水平**

  以更低成本，在复杂工作中提供接近 Astra 的性能。

- [GPT-6 Luna](https://developers.openai.com/api/docs/models/gpt-6-luna)

  **速度最快，成本效益最高**

  在目标明确、高处理量的任务中表现出色。

要开始使用，请在 [Responses API](https://developers.openai.com/api/docs/guides/migrate-to-responses) 请求中设置 `model`。如果你已经在使用 [`gpt-6-sol`](https://developers.openai.com/api/docs/models/gpt-6-sol)，请先查阅[迁移指南](#migration-quickstart)，再切换到 GPT-6.1 Sol。

### GPT-6 Astra

GPT-6 Astra 是我们迄今为止最智能的模型，在计算机使用（computer use）、浏览、软件工程、科学和专业工作方面均达到最先进水平。它可以跨代码、浏览器和专业软件执行多步骤工作流（workflow）。在[多项评估](https://openai.com/index/gpt-6-astra/)中，Astra 使用显著更少的输出词元（token），取得了更好的结果。尽管其每词元定价更高，但估算的每项任务 API 成本仍低于早期模型。

GPT-6 Astra 也是我们迄今为止对齐程度最高的模型。它善于谨慎行事、尊重任务边界并进行透明沟通。当指令存在解释空间时，它会利用已有上下文填补常规信息缺口；如果某个问题的答案可能改变结果，它则会提出有针对性的问题。它能够纳入新要求、按要求调整方向，并回答附带问题，同时不偏离整体任务。

所有 GPT-6 Astra 用户还可以使用[快速模式（Fast mode）](https://developers.openai.com/api/docs/guides/fast-mode)和全新的[超快速模式（Ultrafast mode）](https://developers.openai.com/api/docs/guides/ultrafast-mode)，获得我们最快的 API 速度。

### GPT-6.1 Sol

如果你希望以更低成本获得接近 Astra 的性能，请使用 GPT-6.1 Sol 处理复杂编程、计算机使用和专业工作。
在你的任务上将其与 Astra 进行比较，
以评估质量与成本之间的权衡。

将 `reasoning.effort` 设置为 `low`、`medium`（默认值）、`high`、`xhigh` 或 `max`。
使用 Responses API 进行工具调用（tool calling）。Chat Completions 支持
不带工具的请求。不支持 `none` 和 `minimal` 推理强度（reasoning effort）。

有关规格、
定价和可用性，请参阅[模型页面](https://developers.openai.com/api/docs/models/gpt-6.1-sol)；有关选择模型的指导，
请参阅[模型选择](https://developers.openai.com/api/docs/guides/model-selection#when-to-consider-gpt-61-sol)。

## 新增功能

- **异步工具调用（Async tool calling）：** 在应用运行工具时，GPT-6 可以继续推理、调用其他工具，或回答请求中相互独立的部分。在函数或自定义工具上设置 `async: true`，并在结果就绪时使用原始 `call_id` 返回结果。工具仍由你的应用执行，待处理工作也仍由你的应用管理。有关基本用法和由开发者定义的等待工具模式，请参阅[异步工具调用](https://developers.openai.com/api/docs/guides/async-tool-calling)。
- **轮次中途引导（Mid-turn steering）：** 在 GPT-6 工作期间发送额外的用户指令，例如纠正内容或更改要求。通过 WebSocket 连接，Responses API 会保留已完成的工作，并在后续执行中纳入更新。有关事件流程和工具结果处理，请参阅[轮次中途引导](https://developers.openai.com/api/docs/guides/steering)。
- **在对话中途更改推理设置并保留缓存：** 添加一个 `configuration_update` 输入项，即可针对困难工作提高推理强度，或针对常规后续请求降低推理强度，而无需重写原始提示词前缀。更新后的推理强度将持续生效，直到被另一个 `configuration_update` 输入项覆盖。有关示例和兼容性，请参阅[在对话中途更改推理设置](https://developers.openai.com/api/docs/guides/reasoning#change-reasoning-mid-conversation)。
- **失对齐监控（Misalignment monitoring）：** 作为 GPT-6 Astra [强化安全防护措施](https://openai.com/index/path-to-astra/)的一部分，我们的系统会异步监控失对齐情况，并在必要时触发警报。有关更多信息，请参阅[失对齐监控](https://developers.openai.com/api/docs/guides/safety-checks/misalignment-monitoring)。

GPT-6 还支持 GPT-5.6 已有的 API 功能，包括[计算机使用](https://developers.openai.com/api/docs/guides/tools-computer-use)、[结构化输出（Structured Outputs）](https://developers.openai.com/api/docs/guides/structured-outputs)、[流式传输（streaming）](https://developers.openai.com/api/docs/guides/streaming-responses)、[程序化工具调用（Programmatic Tool Calling）](https://developers.openai.com/api/docs/guides/tools-programmatic-tool-calling)、[多智能体编排（multi-agent orchestration）](https://developers.openai.com/api/docs/guides/responses-multi-agent)、[提示词缓存（prompt caching）](https://developers.openai.com/api/docs/guides/prompt-caching)、[持久化推理（persisted reasoning）](https://developers.openai.com/api/docs/guides/reasoning#preserve-reasoning-across-calls)、[压缩（compaction）](https://developers.openai.com/api/docs/guides/compaction)和[专业模式（pro mode）](https://developers.openai.com/api/docs/guides/reasoning#reasoning-mode)。

## 限制

- GPT-6 Astra 和 GPT-6.1 Sol 不支持 `none` 推理强度；GPT-6 Sol 和 GPT-6 Luna 支持。
- 对于 GPT-6 Astra、GPT-6 Sol 或 GPT-6 Luna，快速模式不适用于欧盟数据驻留（data residency）。[超快速模式](https://developers.openai.com/api/docs/guides/ultrafast-mode)仅支持美国数据驻留和全球处理，不支持欧盟或其他非美国区域处理端点。请参阅[数据驻留适用资格](https://developers.openai.com/api/docs/guides/your-data#which-models-and-features-are-eligible-for-data-residency)。

## 迁移快速入门

### 使用 Codex 迁移

Codex 可以通过 [OpenAI Docs 技能（skill）](https://github.com/openai/codex/tree/main/codex-rs/skills/src/assets/samples/openai-docs)应用本指南中的建议更改。

```text
$openai-docs migrate this project to the GPT-6 model family
```

要在其他编程智能体（coding agent）中使用此技能，请从 [Codex 仓库](https://github.com/openai/codex/tree/main/codex-rs/skills/src/assets/samples/openai-docs)下载。

### 更新 API 和模型参数

将 `model` 设置为 `gpt-6-astra`、`gpt-6.1-sol` 或 `gpt-6-luna`，然后检查以下内容：- **推理强度（Reasoning effort）：** 在支持的情况下，保留当前实际使用的[推理强度](https://developers.openai.com/api/docs/guides/reasoning#reasoning-effort)。GPT-6 Astra 和 GPT-6.1 Sol 不支持 `none`；请改用 `low`。GPT-6 Sol 和 GPT-6 Luna 支持 `none`。如果现有请求使用 `minimal`，请先改用 `low`，并在有代表性的任务上比较结果。在 Responses 中使用 `reasoning.effort`，在 Chat Completions 中使用 `reasoning_effort`。
- **工具调用（Tool calling）：** 使用 [Responses API](https://developers.openai.com/api/docs/guides/migrate-to-responses#migrating-from-chat-completions)。GPT-6 Astra 和 GPT-6.1 Sol 支持 Chat Completions，但工具调用需要使用 Responses。GPT-6 Sol 和 GPT-6 Luna 仅在设置 `reasoning_effort: "none"` 时才支持在 Chat Completions 中进行函数调用（function calling）。需要结合工具进行推理时，请使用 Responses。
- **不支持的参数：** 当推理强度不为 `none` 时，移除 `temperature`、`top_p` 和 `top_logprobs`。对于 Chat Completions，还需移除 `logprobs`。对于 Responses，请从 `include` 中移除 `message.output_text.logprobs`。
- **数据驻留（Data residency）：** 对于 GPT-6 Astra、GPT-6 Sol 和 GPT-6 Luna，快速模式（Fast mode）无法与欧盟数据驻留同时使用。[超快速模式（Ultrafast mode）](https://developers.openai.com/api/docs/guides/ultrafast-mode)仅支持美国数据驻留和全球处理，不支持欧盟或其他非美国区域的处理端点（endpoint）。GPT-6 Astra 的快速模式不包含延迟服务等级协议（latency SLA）。请参阅[快速模式兼容性](https://developers.openai.com/api/docs/guides/fast-mode#is-fast-mode-compatible-with-data-residency-zero-data-retention-and-a-baa)。
- **更改推理强度：** 如果应用需要在不同响应之间更改推理强度，请在标准的单智能体（single-agent）请求中使用 `configuration_update` 项。保持请求级别的 `reasoning.effort` 不变，以保留用于缓存的提示词前缀（prompt prefix）。采用此功能前，请检查[兼容性限制](https://developers.openai.com/api/docs/guides/reasoning#change-reasoning-mid-conversation)。
- **提示词缓存（Prompt caching）：** 从 GPT-5.5 或更早版本迁移时，请将 `prompt_cache_retention` 替换为 `prompt_cache_options.ttl`，并将其值设为 `"30m"`。请查阅[提示词缓存变更](https://developers.openai.com/api/docs/guides/prompt-caching#summary-of-model-differences)，包括缓存边界和缓存写入计费。
- **不必要的审批停顿：** 如果遇到模型在继续执行前反复请求批准的问题，请使用[主动性与贯彻执行指南](https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md#initiative-and-follow-through)，通过提示词引导模型更自主地执行。有关指令遵循、写作风格、子智能体（subagent）委派和测试的指导，请参阅[提示词最佳实践](https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md#prompting-best-practices)的其余内容。