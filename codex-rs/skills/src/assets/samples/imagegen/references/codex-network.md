<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# Codex 网络审批（network approvals）/ 沙盒（sandbox）说明

本文件仅适用于回退命令行界面（fallback CLI）模式。请在用户明确要求使用 `scripts/image_gen.py` / CLI / 应用程序编程接口（API）/ 模型控制选项时阅读，或在用户明确确认透明输出请求应使用 `gpt-image-1.5` 真透明回退路径后阅读。

本指南有意与 `SKILL.md` 分开，因为它可能因环境而异，也可能过时。如有疑问，请优先使用你所在环境的默认设置。

## 为什么图像生成调用需要我审批？
回退 CLI 使用 OpenAI 图像 API（OpenAI Image API），因此需要出站网络访问。在许多 Codex 配置中，网络访问默认处于禁用状态，和/或审批策略（approval policy）要求在运行联网命令前进行确认。

## 关于审批与网络的重要说明
- `--ask-for-approval never` 会禁止显示审批提示。
- 它本身**不会**启用网络访问。
- 在 `workspace-write` 中，网络访问仍取决于你的 Codex 配置（例如 `[sandbox_workspace_write] network_access = true`）。

## 如何减少重复的审批提示？
如果你信任该仓库（repository）并希望减少提示，请使用同时满足以下条件的配置或配置方案（profile）：
- 为你计划使用的沙盒模式启用网络
- 设置符合你风险承受能力的审批策略

`~/.codex/config.toml` 配置示例：

```toml
approval_policy = "on-request"
sandbox_mode = "workspace-write"

[sandbox_workspace_write]
network_access = true
```

启用网络后，如果你希望自动化过程更少受到提示打扰，可以选择更严格的审批策略，但务必有意识地谨慎操作。

## 安全提示
启用网络并减少审批可以降低操作阻力，但如果你运行不受信任的代码或在不受信任的仓库中工作，也会增加风险。