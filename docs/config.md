<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# 配置（Configuration）

有关基本配置说明，请参阅[此文档](https://developers.openai.com/codex/config-basic)。

有关高级配置说明，请参阅[此文档](https://developers.openai.com/codex/config-advanced)。

有关完整的配置参考，请参阅[此文档](https://developers.openai.com/codex/config-reference)。

## 生命周期钩子（Lifecycle hooks）

管理员可以在 `requirements.toml` 中设置顶层 `allow_managed_hooks_only = true`，
以忽略用户、项目和会话的钩子配置，同时仍允许来自要求层（requirements）和托管配置层（managed config layers）的
托管钩子（managed hooks）。此设置仅在 `requirements.toml` 中受支持；
将其放入 `config.toml` 不会启用仅限托管钩子模式。