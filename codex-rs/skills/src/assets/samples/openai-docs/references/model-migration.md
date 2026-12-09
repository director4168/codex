<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 模型迁移与提示设计

对于模型升级、迁移规划、模型专属提示设计（prompting），或最新／当前／默认提示设计指导，请使用此流程。首先在当前 OpenAI 官方文档中搜索用户请求的确切主题和模型，然后使用可用的文档访问能力或官方域名网页访问能力，打开或获取相关官方页面。在完成上述官方搜索并实际获取页面之前，不要运行解析器（resolver）、打开随附参考资料，也不要依赖指南 URL。

## 在加载更多上下文之前选择目标

- **明确指定的目标模型：** 保留用户请求的确切目标，包括明确请求迁移到 GPT-5.5 或 GPT-5.6 的情况。不要运行最新模型解析器，也不要替换为更新的模型。搜索并获取该确切模型的当前指导。迁移到 GPT-5.6 时，不得加载 GPT-6 的指导或参考资料。
- **未指定、最新、当前或默认目标：** 对于因弃用（deprecation）而进行的迁移，使用 [API 弃用页面](https://developers.openai.com/api/docs/deprecations)中为即将退役的模型记载的替代模型，而不是运行最新模型解析器。如果文档中未记载替代模型，或者迁移并非由弃用引起，请先搜索并获取 `https://developers.openai.com/api/docs/guides/latest-model`。仅在需要动态迁移解析时使用对应的 `latest-model.md` 元数据（metadata），然后运行下方适用于相应平台的解析器，并保留其返回的模型和确切指南 URL。
- **最新／当前／默认提示设计：** 遵循动态目标流程，然后使用返回的提示设计指南。对于明确指定模型的提示设计，不要运行解析器。
- **单纯的模型选择：** 改用 `references/model-selection.md`。不要运行解析器。

对于 POSIX shell，通过 `sh` 调用解析器，不要假定文件已设置可执行权限位：

```sh
sh <skill-dir>/scripts/resolve-latest-model-info
```

在 Windows 上，使用 Node.js 18 或更高版本运行 CommonJS 入口点：

```text
node <skill-dir>\scripts\resolve-latest-model-info.cjs
```

如果 Windows Node 运行时（runtime）不可用，且可以调用 `load_workspace_dependencies`，请使用其返回的运行时并重试一次。不要在 Windows 上直接执行不带扩展名的 POSIX 包装脚本（wrapper）。

不要抑制或重定向解析器的标准输出（stdout）。成功执行要求返回 JSON，其中 `model`、`migrationGuideUrl` 和 `promptingGuideUrl` 字段均非空。如果命令失败或缺少任何必需字段，请将对应平台的命令重试一次，然后回退到当前官方文档，最后再使用随附参考资料，并披露这一情况。

## 仅获取本次请求所需的指导

将返回的指南 URL 视为不透明值：获取这些确切的 URL，不要推导、替换或追加模型查询参数。使用可用的官方文档访问能力或第一方域名访问能力，打开并阅读相关官方页面。如果响应仅包含标题或没有实质性正文，请重试该确切的指南 URL。

- 对于请求的迁移或升级计划，获取 `migrationGuideUrl`。
- 仅当用户请求提示设计指导或迁移需要更改提示词（prompt）时，才获取 `promptingGuideUrl`。仅提取从 `## Prompting best practices` 到下一个二级标题之前的内容。
- 对于明确指定模型的提示设计，获取该模型的官方提示设计指导，并仅提取从 `## Prompting best practices` 到下一个二级标题之前的内容。不要加载迁移参考资料，也不要运行解析器。
- 对于明确指定的 GPT-6.2 Astra 或 Sol 目标，使用 [GPT-6.2 迁移快速入门](https://developers.openai.com/api/docs/guides/latest-model?model=gpt-6.2-astra#gpt-6.2-astra-migration-quickstart)。这两个模型都支持 Responses 和 Chat Completions。工具调用（tool calling）需要使用 Responses。
- 对于较早的 GPT-6 Astra 指南所涵盖的迁移或实施计划，获取 `https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md#migration-quickstart`。对于明确请求的 GPT-6 提示设计，获取 `https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md#prompting-best-practices`。仅当获取的官方指导无法解决所需的兼容性准入条件（compatibility gates）、限定范围内的代码更改、分层感知路由（tier-aware routing）、验证或其他迁移特定判断时，才阅读 `references/upgrading-to-gpt-6-astra.md`。对于仅涉及文档的模型层级（model tiers）、系列别名（family alias）、Pro 模式、推理强度（reasoning effort）或当前指导等问题，如果获取的官方文档已经给出答案，切勿加载该文件。
- 在推荐或选择模型之前，核实当前官方指导以及该模型对账户的可用性。保留选定的模型，并应用其自身的兼容性规则；不要照搬同系列其他模型的推理默认设置、工具支持或区域可用性。系列中新成员的出现不会改变最新模型解析器返回的模型。对于用户明确请求、但尚无公开指导的模型，应保留所请求的目标，并说明尚未明确的兼容性事实，而不是悄然替换为其他模型。
- 仅当确实需要提示设计指导或提示词更改，且当前官方指导不可用时，才阅读 `references/prompting-guide.md`。
- 仅当当前官方迁移指导不可用时，才阅读 `references/upgrade-guide.md`。使用随附备用资料时，应披露这一情况。

## 将实施更改限制在范围内

仅当用户请求开展相关工作时，才更改当前生效的默认模型设置及与之直接相关的提示词界面（prompt surfaces）。仅当注册表（registries）、模型选择器（model pickers）、能力元数据、路由（routing）、定价或测试属于请求范围，且当前官方文档已核实相关值时，才更新这些内容。

保留每项工作负载（workload）在成本、延迟、质量、推理、工具、端点（endpoint）和输出契约（output contract）方面的定位。不要将分层路由器（tiered router）合并为单一旗舰模型，不要替换有意固定的回退选项（fallbacks），也不要改写历史示例、测试夹具（fixtures）、评估基线（eval baselines）、提供商对比，或无关的 SDK 和身份验证配置。

如果安全迁移需要更改端点、请求模式（request schema）、工具处理程序（tool handler），或实施其他超出请求范围的更改，请报告确切的兼容性阻碍及最小限度的后续操作，而不是悄然改变行为。