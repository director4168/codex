<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 模型选择（Model selection）

当用户需要模型推荐、比较，以及最新、当前或默认模型的选择，而非请求迁移（migration）或提示词编写（prompting）指导时，使用此路由（route）。

1. 针对用户请求的具体工作负载（workload）及任何明确指定的模型，搜索当前的 OpenAI 官方文档，然后打开或获取相关官方页面。如需当前或最新模型系列的指导，请使用 `https://developers.openai.com/api/docs/guides/latest-model`。
2. 使用任何可用的官方文档或第一方域名搜索。阅读实际来源；不要根据搜索摘要、猜测的默认选项或随附快照提出推荐。
3. 将文档中描述的模型与用户要求的模态（modality）、质量、延迟（latency）、成本、上下文（context）和工作负载相匹配。只有在获取到的当前文档支持相应区分时，才区分旗舰型、均衡型、高吞吐量（high-throughput）型、编程、音频、图像或其他专门用途。
4. 保留用户明确请求的模型或现有目标模型。引用当前官方页面，并说明可用性、定价、限制或账户访问权限方面的不确定性。

单纯的模型选择不需要迁移元数据（migration metadata）。**不要运行解析器（resolver）。**

仅当获取到的当前官方来源无法回答问题时，才阅读 `references/latest-model.md`。需披露使用了随附的备用指导，并说明其可能已过时。