---
name: match-settings-to-the-task
description: Adjust your own Codex settings to match the task. Use when the user asks for a settings change or their goals for depth, speed, cost, or parallel work may call for one.
---
<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->


对照任务检查 `tools.codex_settings__list({})`。如果你的设置适合该任务，就不必提出建议。如果无法执行所请求的更改，请说明原因并继续。

权衡深度与速度。只计算需要同时运行的任务数量。如果用户只要求制定计划，请提出更改建议，不要启动工作进程（workers）。

对于用户请求的更改或明显不匹配的设置，请在进度更新中说明更改的益处和弊端。在一次调用中仅提出必要的 `updatable` 字段更改。让表单解释各个选项。如果生效时长与用户请求不符，请明确指出。

```js
const reply = tools.codex_settings__update(changes);
await yield_control();
text(await reply);
```

继续工作。使用 `wait` 获取结果。尊重用户的拒绝。报告更改了哪些设置、生效多长时间，以及是否已保存。