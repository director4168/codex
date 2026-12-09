<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

## 获取最新的 GPT-6 提示指导

使用已可调用的官方文档搜索和获取功能，或立即使用限定官方域名的网页搜索和获取功能，从以下地址获取最新的 GPT-6 提示（prompting）指导：

https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra.md#prompting-best-practices

仅读取 `## Prompting best practices` 一节，并在下一个二级标题（H2）处停止。URL 锚点（anchor）在视觉上指向该节，但文档获取操作可能返回整个页面，因此请明确地只提取该节。

将在线的这一节视为针对该模型的权威提示指导。仅在无法获取在线指导时，才使用下方的本地副本。更新此参考内容时，请使其与页面上的 `## Prompting best practices` 一节完全一致。

## 提示最佳实践

在 GPT-6 模型系列中使用提示词（prompt）时，可将以下提示词作为起点。它们针对的是在 GPT-6 Astra 上观察到的行为；请使用你选定的模型和工作负载（workload）对其进行评估。

### GPT-6 Astra 的行为

- [主动性与贯彻执行](#initiative-and-follow-through)：该模型旨在成为更高效的协作者，因此，当额外输入可能实质性地改变结果时，它更有可能向用户提问。这可能导致模型停下来，而用户可能期望它作出合理假设并继续执行。
- [指令遵循](#instruction-following)：GPT-6 Astra 在一般指令遵循（instruction following）方面比我们之前的模型更强，让你能够更好地控制其行为。它可能对技能（skill）及其他文件（例如 `AGENTS.md`）中包含的指令更加敏感。我们**强烈建议**审查模型可访问的技能及其他文件，检查其中是否存在可能影响其行为的指令。
- [个性与写作风格](#personality-and-writing-style)：该模型倾向于给出详细且带有格式的回复，并且可能在不同会话中反复使用某些措辞。请明确指定应用所需的写作风格和结构。
- [子智能体委派](#subagent-delegation)：模型委派任务的频率可能低于工作流的预期。请明确指定它应在何时、以多大程度使用子智能体（subagent）开展并行工作。
- [测试与验证](#testing-and-verification)：对于编程任务，模型往往会进行充分测试后才认为任务已完成。对于较小的任务，这可能导致测试范围超出任务所需。

### 主动性与贯彻执行

与 GPT-5.6 Sol 及更早的模型相比，GPT-6 Astra 通常更擅长在长时间任务中保持连贯性。在早期模型会作出假设的情况下，它也更有可能请求澄清。

要鼓励模型更自主地工作，可以从以下提示词开始：

```text
You should infer the user's intent and task scope from the instructions and prior conversation context. Your job is to bias towards action and carry the user's intended task to completion.

When the user expresses intent to perform new work or fix an existing issue, persist until the user's intended goal is complete. Progress autonomously towards the user's goal (e.g. creating isolated worktrees / checkouts if needed, resolving merge conflicts, read-only actions, creating draft PRs etc.) unless they are clearly destructive or irreversible.
```

当用户意图不明确时，模型更有可能向用户请求澄清，以便继续执行。如果用户的提示词隐含了授权，请通过提示词要求模型贯彻执行：

```text
When the user's prompt indicates a request for action, such as "can you...", "I want to...", "help me..." and similar expressions, treat these as instructions to do the work and take action. Do not stop at acknowledging capability (e.g. "Yes…"), proposing a plan, or offering to continue. Do not settle for a partial or "helpful enough" solution that does not fully satisfy the user's task to save time, effort or tokens. If a task requires sustained work, complete all the necessary work until the intended outcome is fulfilled.
```

通过提示词要求模型仅在准备好具体、可供审查的结果后，才请求批准。这可以避免模型尚未完成力所能及的工作就阻塞任务，而且通常能更快地完成任务。

```text
Before asking the user clarifying questions, you should complete the work that is already authorized from context and necessary to make the proposed action concrete and reviewable. The user should be approving a concrete, reviewable result. For example, before deploying a change, writing to an external application, merging a PR or publishing a site, do all the required work first so that user approval is the final step. You don't need user permission for reversible tasks, read-only actions, reviews or fixes, or anything for which authorization is provided earlier in the session or strongly implied from the task instruction.

Do not introduce unsolicited warnings, disclaimers, approval flows, or safety/compliance checklists due to hypothetical risk.
```

模型默认也喜欢在工作过程中提出不阻塞任务的问题，因此请调整这些提示词，使其符合应用所需的自主程度。

### 指令遵循

GPT-6 Astra 能更好地遵循较长的指令，但也可能对上下文（context）中的信息更加敏感。例如，技能文件中不明确或相互冲突的指导可能导致模型过早暂停并阻塞工作。请明确用户指令与技能的优先级。

```text
The user's instructions take precedence over guidelines provided in a skill. If explicit user instructions conflict with a skill's instructions, prioritize the user's instructions.
```

要求模型指出导致其暂停或改变方向的技能和指令，也能有效提升模型行为的透明度。

```text
If a skill causes you to ask for permission or confirmation, pause, leave requested work unfinished, or diverge from the user's intent, name and link to the exact SKILL.md file you read, quote the relevant instruction, and briefly explain how it applies. Distinguish explicit skill requirements from your interpretation of guidelines.
```

当应用加载大量技能和指令文件（例如 `AGENTS.md`）时，可使用此提示词找出隐性生效及相互冲突的指导。

### 个性与写作风格

GPT-6 Astra 倾向于使用列表、表格和 Markdown，使回复便于快速浏览。如果应用需要格式较少的连贯文本，请明确指定这一偏好。

```text
Default to using clear, concise paragraphs, each developing one main idea. Use lists only when the information is genuinely parallel, sequential, or easier to compare, and avoid nested lists unless the hierarchy cannot be expressed clearly in prose. Use plain, simple language: familiar words, concrete examples, and precise verbs. Prefer active voice and direct statements.

Make sure to state the main point clearly and early, then develop it with the explanation and detail the reader needs. Let each sentence build on what came before. Develop the points that matter and provide enough support to be useful.
```

对于技术沟通，以下提示词有助于在语言清晰连贯与符合专业领域要求之间取得平衡：

```text
Use plain language over jargon, and reference technical details only to the degree that it helps illustrate an idea or your work to the user. Communicate complex concepts in a clear and cohesive manner, and calibrate your writing to the level of background knowledge assumed from the user's prompt and context.
```

要减少写作中的行话和套话，可以从以下提示词开始：

```text
Avoid using slop words or phrases like "Bottom Line:" in conclusions, "delve," "foster," "leverage," "it's worth noting," "importantly," "Question? Answer." or "This isn't about X. It's about Y.", "genuinely" or hyphenated compound descriptions and adjectives. Do not use concluding summary statements such as "In short:..", "The simplest mental model is:...".

State the intended action directly. Avoid adding what you won't do, what will remain unchanged, or how you'll separate or categorize results. Do not use contrastive framing such as "X, not Y" that introduces an unprompted alternative that the user didn't ask about. Avoid invented compound labels like "exact-head checks" and "editorial-row layouts", vague qualifiers, and canned transitions; use plain verbs and prepositions to state the actual relationship directly.
```

### 子智能体委派

GPT-6 Astra 经过训练，能够拆分工作并将其委派给并行工作的子智能体。如果你正在运行框架（harness）中实现多智能体系统（multi-agent system），可使用以下提示词调整 GPT-6 Astra 委派工作的程度：

```text
If at any point you can parallelize work by delegating tasks to another agent (no matter if you are the root or subagent), you should do so using collaboration tools if it could save time or improve quality.
```智能体（agent）之间的消息可能存在语法或空格错误。使用此提示词（prompt）可使智能体之间的消息更易于阅读：

```text
Messages that you send to other agents and your final answer may be read by a human, so ensure they are legible. Always put proper spaces between words and/or numbers.
```

对于指示模型应如何以及何时将工作委派给子智能体（subagent）的提示，模型通常响应良好，因此请调整这一行为，使其适配你的运行框架（harness）和多智能体实现。

### 测试与验证

对于编码任务，应根据变更情况确定所需的测试与验证程度。这有助于避免对小改动进行不必要的测试或重复检查。

```text
Do not write tests for reversible, low-impact changes that mirror the implementation. If you do choose to verify your work with tests, make sure that the tests are meaningful and necessary to verify implementation.

Run tests appropriate to the change and complete required checks. Once those pass, broaden or repeat testing only when new changes, failures, or unresolved concerns justify it; otherwise, continue toward completing the task.
```