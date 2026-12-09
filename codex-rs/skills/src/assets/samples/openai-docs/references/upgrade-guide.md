<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 模型升级指南

仅在无法获取在线迁移指南（migration guide）时，将此文件用作内置的路由回退（routing fallback）方案。

对于升级到最新、当前、默认模型或未指定模型的情况：

1. 遵循 `references/model-migration.md` 中针对特定平台的解析器（resolver）说明。
2. 严格按返回的 `migrationGuideUrl` 获取内容；仅在需要提示指导（prompting guidance）或修改提示词（prompt）时，才获取 `promptingGuideUrl` 的内容。
3. 以在线指南为权威依据。
4. 如果远程获取失败，明确告知正在使用内置的回退指南。

如果明确指定 GPT-6.2 Astra 或 Sol 为目标模型，请使用 [GPT-6.2 迁移快速入门](https://developers.openai.com/api/docs/guides/latest-model?model=gpt-6.2-astra#gpt-6.2-astra-migration-quickstart)。这两个模型都支持 Responses 和 Chat Completions。工具调用（Tool calling）必须使用 Responses。

如果明确请求的目标是其他 GPT-6 模型，且 GPT-6 Astra 指南中包含其指导：

1. 保留用户明确指定的目标模型；不要运行 latest-model 解析器。
2. 获取在线 GPT-6 模型指南：

   https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md

3. 核实该确切目标模型当前的官方模型页面和兼容性规则；同系列示例并不能证明该系列的所有其他模型都受支持。如果无法验证可用性或兼容性，请保留请求的目标模型并报告阻碍因素，而不是替换模型或实施未经验证的迁移。
4. 仅在仍有未解决的、特定于技能（skill）的迁移判断问题时，才阅读 `references/upgrading-to-gpt-6-astra.md`。
5. 仅在需要修改提示词时，才阅读 `references/prompting-guide.md`。

对于其他明确指定的目标模型，请保留该目标模型并获取其当前的官方指南。不要复用其他模型的默认设置、API 结构或兼容性规则，包括将仅适用于 Astra 的限制套用到 Sol 或 Luna。