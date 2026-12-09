// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Translate known server diagnostics only at the TUI presentation boundary.
//! Callers retain original messages as warning identities. Variable values and unknown
//! diagnostics remain intact, including provider errors appended to known summaries.

use std::borrow::Cow;

pub(crate) fn warning_text(text: &str) -> Cow<'_, str> {
    let fixed = match text {
        "Stop hook requested continuation without a prompt; ignoring the block." => {
            "停止钩子请求继续执行，但未提供提示词；已忽略此次阻止。"
        }
        "Credential masking is unavailable because a protected shell snapshot could not be created. This command will run with unmasked credentials." => {
            "无法创建受保护的 shell 快照，因此凭据遮蔽不可用。此命令将在凭据未遮蔽的情况下运行。"
        }
        "Thread-owned Guardian context is always enabled. Remove `thread_context` from [features.guardianv2] in config.toml, including profile overrides." => {
            "会话专属的 Guardian 上下文始终启用。请从 config.toml 的 [features.guardianv2] 中移除 `thread_context`，包括配置方案中的覆盖项。"
        }
        "The local code-mode host always uses gRPC over stdio. Remove this setting from your configuration." => {
            "本地代码模式宿主始终使用基于标准输入输出的 gRPC。请从配置中移除此设置。"
        }
        "Use `[tui].fullscreen_transcript` in config.toml instead." => {
            "请改用 config.toml 中的 `[tui].fullscreen_transcript`。"
        }
        "Remove this setting to stop opting into the legacy Linux sandbox behavior." => {
            "请移除此设置，以停止使用旧版 Linux 沙箱行为。"
        }
        "Set `web_search` to `\"live\"`, `\"indexed\"`, `\"cached\"`, or `\"disabled\"` at the top level (or under a profile) in config.toml if you want to override it." => {
            "如需覆盖默认行为，请在 config.toml 顶层（或配置方案中）将 `web_search` 设为 `\"live\"`、`\"indexed\"`、`\"cached\"` 或 `\"disabled\"`。"
        }
        "`[features.guardianv2].async_classifier_mode` is deprecated and ignored. Async classification always uses conversations; remove this setting from config.toml or profile configuration files." => {
            "`[features.guardianv2].async_classifier_mode` 已弃用并被忽略。异步分类始终使用对话；请从 config.toml 或配置方案文件中移除此设置。"
        }
        _ => super::catalog_text(text),
    };
    if fixed != text {
        return Cow::Borrowed(fixed);
    }

    // Match complete templates so a new server suffix cannot silently lose information.
    if let Some(body) = text.strip_prefix("Under-development features enabled: ")
        && let Some((features, path)) = body.split_once(". Under-development features are incomplete and may behave unpredictably. To suppress this warning, set `suppress_unstable_features_warning = true` in ")
        && let Some(path) = path.strip_suffix('.')
    {
        return Cow::Owned(format!("已启用开发中的功能：{features}。这些功能尚未完善，行为可能不稳定。若要隐藏此警告，请在 {path} 中设置 `suppress_unstable_features_warning = true`。"));
    }
    if let Some(model) = text.strip_prefix("Model metadata for `")
        .and_then(|s| s.strip_suffix("` not found. Defaulting to fallback metadata; this can degrade performance and cause issues."))
    {
        return Cow::Owned(format!("未找到模型 `{model}` 的元数据。正在使用备用元数据；这可能降低性能并引发问题。"));
    }
    if let Some(body) = text
        .strip_prefix("Configured service tier `")
        .and_then(|s| s.strip_suffix("` and will be omitted from requests."))
        && let Some((tier, model)) = body.split_once("` is not advertised as supported for model `")
    {
        return Cow::Owned(format!(
            "模型 `{model}` 未声明支持配置的服务档位 `{tier}`，请求中将省略此档位。"
        ));
    }
    if let Some(model) = text.strip_prefix("Code Mode is enabled in configuration, but model `")
        .and_then(|s| s.strip_suffix("` does not advertise Code Mode support. This may degrade model performance. Disable `features.code_mode` and `features.code_mode_only`, or select a model whose metadata enables Code Mode."))
    {
        return Cow::Owned(format!("配置中已启用代码模式，但模型 `{model}` 未声明支持代码模式。这可能降低模型性能。请关闭 `features.code_mode` 和 `features.code_mode_only`，或选择元数据中启用了代码模式的模型。"));
    }
    if let Some(body) = text.strip_prefix("This session was recorded with model `")
        && let Some((previous, body)) = body.split_once("` but is resuming with `")
        && let Some((current, body)) = body.split_once("`. Consider switching back to `")
        && let Some(recommended) = body.strip_suffix("` as it may affect Codex performance.")
    {
        return Cow::Owned(format!(
            "此会话原先使用模型 `{previous}`，现在正使用 `{current}` 恢复。模型变化可能影响 Codex 性能，建议切回 `{recommended}`。"
        ));
    }

    for (suffix, translated) in [
        ("` is deprecated and ignored.", "已弃用并被忽略。"),
        (
            "` is deprecated and will be removed soon.",
            "已弃用，即将移除。",
        ),
        (
            "` is deprecated because web search is enabled by default.",
            "已弃用，因为默认已启用网页搜索。",
        ),
    ] {
        if let Some(key) = text.strip_prefix('`').and_then(|s| s.strip_suffix(suffix)) {
            return Cow::Owned(format!("`{key}` {translated}"));
        }
    }
    if let Some(body) = text
        .strip_prefix('`')
        .and_then(|s| s.strip_suffix("` instead."))
        && let Some((old, new)) = body.split_once("` is deprecated. Use `")
    {
        return Cow::Owned(format!("`{old}` 已弃用。请改用 `{new}`。"));
    }
    if let Some(key) = text.strip_prefix("The patched zsh backend has been removed. Shell commands now use the standard shell executor. Remove `")
        .and_then(|s| s.strip_suffix("` from [features] in config.toml or profile configuration files."))
    {
        return Cow::Owned(format!("修改版 zsh 后端已移除。Shell 命令现在使用标准 shell 执行器。请从 config.toml 或配置方案文件的 [features] 中移除 `{key}`。"));
    }
    if let Some(body) = text.strip_prefix("Enable it with `--enable ")
        .and_then(|s| s.strip_suffix("` in config.toml. See https://developers.openai.com/codex/config-basic#feature-flags for details."))
        && let Some((flag, key)) = body.split_once("` or `")
    {
        return Cow::Owned(format!("通过 `--enable {flag}` 或 config.toml 中的 `{key}` 启用。详情参见 https://developers.openai.com/codex/config-basic#feature-flags 。"));
    }

    // Config warnings combine a fixed summary with an arbitrary error. Translate only
    // the summary and preserve the entire error, including paths and troubleshooting data.
    for (summary, translated) in [
        (
            "Invalid configuration; using defaults.",
            "配置无效；正在使用默认值。",
        ),
        (
            "Error parsing rules; custom rules not applied.",
            "解析规则失败；未应用自定义规则。",
        ),
    ] {
        if text == summary {
            return Cow::Borrowed(translated);
        }
        if let Some(details) = text
            .strip_prefix(summary)
            .and_then(|s| s.strip_prefix(": "))
        {
            return Cow::Owned(format!("{translated}\n{details}"));
        }
    }
    for (prefix, translated) in [
        (
            "Falling back from WebSockets to HTTPS transport. ",
            "正在从 WebSockets 回退到 HTTPS 传输。",
        ),
        (
            "Failed to apply execpolicy amendment: ",
            "应用执行策略修订失败：",
        ),
        (
            "Failed to apply network policy amendment: ",
            "应用网络策略修订失败：",
        ),
        (
            "Failed to save the conversation transcript; Codex will continue retrying. Error: ",
            "保存对话记录失败；Codex 将继续重试。错误：",
        ),
        (
            "Project-local config, hooks, and exec policies are disabled in the following folders until the project is trusted, but skills still load.\n",
            "以下文件夹中的项目配置、钩子和执行策略已禁用，信任项目后才会启用；技能仍会加载。\n",
        ),
    ] {
        if let Some(details) = text.strip_prefix(prefix) {
            return Cow::Owned(format!("{translated}{details}"));
        }
    }
    Cow::Borrowed(text)
}
