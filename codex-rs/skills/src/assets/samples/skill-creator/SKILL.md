---
name: skill-creator
description: Create or update a Codex skill with appropriately scoped instructions and any needed supporting resources.
metadata:
  short-description: Create or update a skill
---
<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->


# 技能（Skill）创建器

创建技能，为 Codex 提供有用且不显而易见的指导，同时不限制无关工作。

## 核心原则

**假定 Codex 已经具备相应能力。** 只纳入能够改变其决策或改进其工作的信息。删除泛泛的建议、重复的指令、推测性的边缘情况，以及无法实质性澄清任务的示例。

**保留用户意图和任务范围。** 技能应支持用户请求的任务，而不是替换用户选定的产品、扩大任务范围、修改无关配置，或暗示已获准执行额外的外部操作。不要将某个具体示例、过去的失败经历或个人偏好变成普遍要求。

获准完成任务并不意味着任务范围或执行权限随之扩大。对于涉及重试或会改变外部状态的工作流（Workflow），应定义与风险相称的停止条件。

**让具体程度与风险相匹配。** 当多种方法都合理时，应给模型留出选择适当方法的空间。只有在正确性、安全性、权限或确实脆弱的工作流有此要求时，才使用详细步骤、确定性脚本或绝对化措辞。

对于开放式工作，描述预期结果和相关决策标准。对于有首选组织方式的工作流，提供有用的示例或可配置脚本。仅在偏离要求会导致具体问题的操作中，才使用固定顺序和严格限定的参数。保留不显而易见的操作不变量（Operational Invariant），区分实际要求与可选建议或局部约定，并避免重述已在其他地方强制执行的策略。

**降低发现成本，提高匹配精度。** 技能加载前，其名称和描述就已可用。描述实际能力及其适用时机，仅在有助于防止可能发生的错误路由（Routing）时，才添加排除条件。避免详尽罗列能力，也不要使用会吸引无关请求的兜底表述。

保持技能自包含（Self-contained）；只有在请求的工作流确实需要，且目标环境中可用时，才引用其他技能或工具。专门的审查、加固或审计工作流应在用户请求或确有必要时启用，而不是仅仅因为常规工作涉及同一主题就启用。

**逐步披露细节。** 将共同目标、必要约束和有用的路由信息保留在 `SKILL.md` 中。将大量特定模式下的指导、模式定义（Schema）、示例或流程放入配套参考资料，并且只阅读与当前任务相关的参考资料。简单且自包含的技能不需要路由器或额外文件。

## 技能的结构

每个技能都是一个文件夹，其中包含必需的 `SKILL.md` 文件，以及实际工作流所需的任何可选资源：

```text
skill-name/
|-- SKILL.md                 Required skill instructions
|   |-- YAML frontmatter     Required name and description
|   `-- Markdown body        Instructions loaded when the skill is used
|-- agents/                  Optional UI metadata and invocation policy
|   `-- openai.yaml
|-- scripts/                 Optional executable helpers
|-- references/              Optional documentation loaded as needed
`-- assets/                  Optional files used in generated output
```

选择适合实际任务的结构。有些技能简短且自包含；另一些则需要在不同运行模式之间路由，或将复杂的实现细节交给脚本处理。避免在用途不明确的情况下创建目录、占位符、示例或辅助文档。

### SKILL.md

YAML 前置元数据（Front Matter）用于标识技能，并决定何时应考虑使用它。包含必需的 `name` 和 `description`，并在适当时保留受支持的可选字段，例如现有的 `metadata`。

Markdown 正文仅在使用技能时加载。将目标、核心工作流、实际约束和有用链接放在其中。对于只与特定模式相关的详细流程和示例，应将其放入配套参考资料。

技能信息分三个阶段披露：

1. **名称和描述：** 在选择技能时可用，因此应保持简洁，并能清晰区分技能。
2. **SKILL.md 正文：** 在技能适用时加载，因此应确保其中的指令与该任务相关。
3. **配套资源：** 仅在当前任务确实需要时读取或执行。

入口文件（Entrypoint）应在保留重要约束的前提下，尽可能简短。较大的上限并不是目标：如果将条件性细节移入参考资料能提升清晰度或上下文利用效率，就应这样做，而不是等到文件变得难以管理时再处理。

### 脚本

如果同一逻辑原本会被反复重写，或确定性执行能显著提高可靠性，则使用 `scripts/` 存放可执行代码。

- **示例：** 使用 `scripts/rotate_pdf.py` 执行 PDF 操作，否则就需要重新编写相同代码。
- **适用于：** 重复转换、可靠的 API 操作、数据处理和其他具体的自动化任务。
- **验证：** 运行新增或修改后的脚本，验证其行为。通常无需将脚本的完整实现加载到上下文（Context）中即可执行，但智能体（Agent）在修补或适配脚本时可能需要检查其实现。

### 参考资料

使用 `references/` 存放仅在特定情境下需要的文档。

- **示例：** 使用 `references/schema.md` 描述数据库表，使用 `references/policies.md` 记录领域规则，使用 `references/api_docs.md` 提供 API 文档，或为不同交付物分别提供写作指南。
- **适用于：** 模式定义、API 文档、公司政策、特定格式的操作流程、详细工作流和篇幅较大的示例。
- **路由：** 在 `SKILL.md` 或其他相关资源中链接到每份参考资料，并说明何时应阅读。将信息保留在一个位置，而不是在入口文件和参考资料中重复存放。

参考资料应聚焦于持续维护、针对特定任务且会改变智能体决策的信息。避免复制手册、提供详尽目录，或收录权威来源已有的通用教程。删除现有资源前，应检查其调用方和用途。

对于大型参考资料，如果有助于更轻松地找到所需内容，应提供有用的搜索词或简短目录。

### 资源文件（Assets）

使用 `assets/` 存放应包含在生成结果中、而非模型指令中的文件。

- **示例：** `assets/logo.png`、`assets/slides.pptx`、`assets/font.ttf` 或 `assets/frontend-template/`。
- **适用于：** 模板、图像、字体、图标、样板项目，以及其他需要复制或改编后纳入结果的文件。
- **上下文：** 除非任务要求检查资源文件，否则不要将其作为指令加载。

### 用户界面（UI）元数据与调用策略（Invocation Policy）

`agents/openai.yaml` 可以提供面向用户界面的元数据，例如 `display_name`、`short_description` 和 `default_prompt`，以及调用策略。创建或更新这些设置时，请阅读 [references/openai_yaml.md](references/openai_yaml.md)，并确保各项值与技能保持一致。

默认允许自动选择技能。只有当用户明确要求技能只能通过显式调用使用时，才更改此默认设置：

```yaml
policy:
  allow_implicit_invocation: false
```

这样，技能在通过 `$skill-name` 显式调用时仍然可用，但不会自动添加到模型上下文中。更新 `agents/openai.yaml` 时，应保留现有的无关用户界面、策略和依赖字段。

初始化工具会自动创建此文件。对于新建的元数据或仅涉及界面的元数据，使用以下命令生成：

```bash
scripts/generate_openai_yaml.py <path/to/skill-folder> --interface key=value
```

生成工具会替换整个文件。如果现有文件包含 `policy` 或 `dependencies`，应仅就地更新目标字段，而不是重新生成文件。

仅在用户提供或要求时，才包含可选界面字段。

### 不应包含的内容

纳入直接支持技能工作的文件。除非具体任务或打包要求有明确需要，否则避免添加 `README.md`、安装指南、变更日志、重复的速查资料或其他辅助文档。

## 渐进式披露（Progressive Disclosure）的实践

对于具有多个复杂模式的技能，将共享指导和模式选择标准保留在 `SKILL.md` 中。在每份配套参考资料开始与任务相关的位置提供链接。不要默认加载所有参考资料，不要在入口文件中重复参考资料的内容，也不要在没有实际路由需求时添加路由层。

例如，部署技能可以将提供商选择保留在 `SKILL.md` 中，并将各提供商的详细信息分别存放：

```text
cloud-deploy/
|-- SKILL.md
`-- references/
    |-- aws.md
    |-- gcp.md
    `-- azure.md
```当用户选择 AWS 时，读取 `references/aws.md`；不要同时加载 GCP 和 Azure 指南。同样的模式也可用于区分业务领域、交付物类型或其他确实不同的运行模式。

简短的技能（skill）也可以仅在高级操作需要时，引导读取详细资料：

```markdown
## Documents

Handle ordinary edits directly.

- For tracked changes, read [references/redlining.md](references/redlining.md).
- For document internals, read [references/ooxml.md](references/ooxml.md).
```

这些示例展示的是可选方案，而非必须遵循的结构。应选择便于使用技能、又不会加载无关材料的组织方式。

## 创建或更新技能

根据请求调整工作内容。创建复杂的新技能可能需要了解实际用例、选择配套资源、初始化文件、编写指令并验证结果。对现有技能进行小范围更新，可能只需做针对性修改和验证。

仅在缺失信息确实重要且无法合理推断时，才提出澄清问题。遵循用户指定的位置；否则，在 `$CODEX_HOME/skills` 中创建可被发现的技能；若未设置 `CODEX_HOME`，则使用 `~/.codex/skills`。

除非用户明确要求技能只能显式调用，否则应保持自动技能选择功能启用。如果预期的调用模式确实不明确，且会影响所请求的工作流，应询问用户希望使用正常的自动发现，还是仅限显式调用；否则保留默认设置。不要因为操作敏感或需要审批，就推断技能只能显式调用：应保持技能可被发现，并在实际执行修改操作之前立即要求授权。除非用户要求更改，否则应保留现有技能的调用策略。

对于新建或大幅修订的技能，应考虑它需要处理的实际请求，以及哪些可复用资源有助于完成这些任务：

- 重复执行的 PDF 转换可能值得配备一个 `scripts/rotate_pdf.py` 辅助脚本。
- 应用构建工作流可能受益于 `assets/frontend-template/` 起始模板。
- 数据分析技能可能需要一份 `references/schema.md` 指南，以免反复摸索表之间的关系。

只有当这些资源确实能带来具体收益时，才创建它们。如果用户已经清楚地说明了任务，就直接继续，不要要求提供更多示例。

### 命名

- 使用小写字母、数字和连字符。
- 名称长度应少于 64 个字符，优先使用简短、以动作为导向的名称。
- 如果有助于发现技能，可按工具或领域设置命名空间（namespace）。
- 技能文件夹应与技能同名。

### 初始化新技能

对于新技能，如果随附的初始化工具有助于一致地创建所需文件，就使用它：

```bash
scripts/init_skill.py <skill-name> --path <output-directory> [--resources scripts,references,assets] [--examples]
```

例如：

```bash
scripts/init_skill.py my-skill --path "${CODEX_HOME:-$HOME/.codex}/skills"
scripts/init_skill.py my-skill --path "${CODEX_HOME:-$HOME/.codex}/skills" --resources references
```

仅请求技能所需的资源目录。只有在具体的占位内容确实有帮助时，才使用 `--examples`，并在完成前替换或删除这些内容。不要再次初始化现有技能。

初始化工具会创建技能目录、简洁的 `SKILL.md` 起始模板以及 `agents/openai.yaml`。只有在明确请求时，它才会创建资源目录和示例文件。需要时，通过 `--interface key=value` 传入生成的用户界面（UI）值。

### 编写指令

前置元数据（frontmatter）中的 `description` 应简要说明技能的用途及适用时机。如果某些相似请求不应激活该技能，应加入有实际意义的适用边界。

例如：

```yaml
description: Create or edit Word documents when formatting, tracked changes, or comments require document-specific handling.
```

将详细工作流、工具选择、示例和运行模式放在正文或相关参考资料中，而不是全部列在描述里。在适当情况下，保留受支持的可选前置元数据，例如现有的 `metadata`。

只编写另一个 Codex 实例顺利完成任务所需的指令。说明期望结果、不易察觉的上下文、实际约束，以及相关参考资料或工具。保留用户的明确选择和现有授权边界。如果任务并无此要求，就不要规定固定的结构、流程或步骤数量。

### 验证与迭代

使用以下命令验证已完成的技能：

```bash
scripts/quick_validate.py <path/to/skill-folder>
```

验证工具会检查前置元数据、命名以及尚未处理的脚手架（scaffold）占位内容；它并不能证明技能能够作出正确决策。还应检查描述是否仍有足够的区分度、指令是否保留用户意图、参考资料是否易于发现，以及新增脚本是否确实可用。

在有必要测试时，应验证可观察的行为或有实际意义的不变量（invariant）。避免仅仅匹配生成的措辞、标题或正则表达式（regex）模式的测试。

根据实际使用情况或已证实的失败来改进技能。优先进行小范围修正，而不是针对每个观察到的示例不断累积通用规则。

## 独立前向测试（Independent Forward-Testing）

当技能足够复杂或风险足够高，以至于贴近实际的行为验证能够显著增强信心，并且任务委派可用且已获授权时，使用独立子智能体（subagent）进行一轮评估。普通的创建或小幅编辑并不意味着必须使用子智能体。

向负责评估的智能体提供一个贴近实际的用户请求、该技能，以及执行任务所需的最少原始材料。除非评估确实需要，否则不要提供预期答案、疑似缺陷、拟议修复方案或先前结论。

例如：

```text
Use $skill-name at /path/to/skill-name to complete this realistic request.
```

将评估限制在允许的资源和副作用（side effect）范围内。使用隔离的临时工作区存放生成的产物，避免它们进入工作树（working tree）或污染后续评估。如果拟开展的评估需要额外授权、会影响正在运行的生产系统，或会耗费大量时间或成本，应先请求批准。审查实际结果和产物，然后仅根据观察到的行为进行有依据的修改。