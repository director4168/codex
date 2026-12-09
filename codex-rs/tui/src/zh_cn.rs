// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Presentation-only translations for built-in catalog text supplied by the server.
//! Unknown provider text is preserved; protocol identifiers never pass through this helper.

use std::borrow::Cow;

mod warnings;
pub(crate) use warnings::warning_text;

pub(crate) fn catalog_text(text: &str) -> &str {
    match text.trim().trim_end_matches(['.', '。']) {
        "Analytics plan history" => "用量限额历史",
        "Preview five-hour and weekly allowance history for consumer accounts in /analytics" => {
            "在 /analytics 中预览个人账户的 5 小时和每周额度历史。"
        }
        "Local and Cloud tasks" => "本地与云端任务",
        "Restart a local macOS or Linux TUI for /agents" => {
            "重启本地 macOS 或 Linux TUI 后使用 /agents。"
        }
        "Custom status line" => "自定义状态栏",
        "Restart the TUI, then use /statusline" => "重启 TUI 后使用 /statusline。",
        "Bundled tools in login shells" => "登录 shell 中的内置工具",
        "Keep bundled tools such as ripgrep available when login shell startup resets PATH" => {
            "登录 shell 启动时重置 PATH 后，仍可使用 ripgrep 等内置工具。"
        }
        "NEW: Network proxy can now be enabled from /experimental. Restart Codex after enabling it" => {
            "新功能：现在可通过 /experimental 启用网络代理。启用后请重启 Codex。"
        }
        "NEW: Prevent sleep while running is now available in /experimental" => {
            "新功能：现在可通过 /experimental 启用运行时防止休眠。"
        }
        "Network proxy" => "网络代理",
        "Apply network proxy restrictions to sandboxed sessions that already have network access" => {
            "对已允许网络访问的沙箱会话应用网络代理限制。"
        }
        "System proxy" => "系统代理",
        "Use macOS or Windows system proxy settings for Codex requests" => {
            "Codex 请求使用 macOS 或 Windows 的系统代理设置。"
        }
        "Prevent sleep while running" => "运行时防止休眠",
        "Keep your computer awake while Codex is running a thread" => {
            "Codex 运行会话时保持计算机唤醒。"
        }
        "OpenAI Curated" => "OpenAI 精选",
        "Workspace" => "工作区",
        "Shared with me" => "与我共享",
        "Fast" => "快速",
        "Ultrafast" | "Ultra Fast" | "ultrafast" => "极速",
        "Flex" | "flex" => "弹性",
        "JavaScript REPL" => "JavaScript 交互环境",
        "Shell tool" => "Shell 工具",
        "Voice conversations" => "语音对话",
        "Standard" => "标准",
        "fast" | "priority" => "快速",
        "standard" | "normal" => "标准",
        "1.5x speed" => "1.5 倍速度",
        "1.5x speed, increased usage" => "1.5 倍速度，用量更高",
        "2x speed, increased usage" => "2 倍速度，用量更高",
        "Fastest inference with increased plan usage" => "最快推理，套餐用量更高",
        "Priority processing for lower latency" => "优先处理，降低响应延迟。",
        "The fastest available responses for latency-sensitive work" => {
            "以最快速度响应，适合对延迟敏感的任务。"
        }
        "Toggle Fast mode" | "Toggle fast mode" | "Turn Fast mode on or off" => {
            "开启或关闭快速模式"
        }
        "Faster responses, increased usage" => "响应更快，用量更高",
        "Faster responses with increased usage" => "响应更快，用量更高",
        "Faster responses with increased plan usage" => "响应更快，套餐用量更高",
        "Fast tier" => "快速档位",
        "Standard tier" => "标准档位",
        "A faster coding model with better reasoning" => "响应更快、推理能力更强的编程模型。",
        "`--dangerously-bypass-hook-trust` is enabled. Enabled hooks may run without review for this invocation" => {
            "已启用 `--dangerously-bypass-hook-trust`。本次运行中，已启用的钩子可能未经审查便执行。"
        }
        "Minimal reasoning for fastest responses"
        | "Minimal reasoning for the fastest responses" => "尽量减少推理，以最快速度响应",
        "Faster responses with some reasoning" | "Faster responses with less reasoning" => {
            "适度推理，更快响应"
        }
        "Balanced reasoning and speed" | "Balanced speed and reasoning" => "平衡推理深度与响应速度",
        "Greater reasoning depth for complex or ambiguous problems" => {
            "深入推理，适合复杂或含义不明确的问题"
        }
        "Maximum reasoning depth for complex problems" => "以最高推理深度处理复杂问题",
        "Extra high reasoning for complex problems" => "以极高推理强度处理复杂问题",
        "Low reasoning effort" => "低推理强度",
        "Medium reasoning effort" => "中等推理强度",
        "High reasoning effort" => "高推理强度",
        "Enable a persistent Node-backed JavaScript REPL for interactive website debugging and other inline JavaScript execution capabilities" => {
            "启用基于 Node 的持久 JavaScript REPL，用于交互式网站调试及其他内联 JavaScript 执行功能。"
        }
        "Allow the model to run shell commands" => "允许模型执行 shell 命令。",
        "Talk with Codex using /voice" => "通过 /voice 与 Codex 语音交流。",
        "Latest workhorse model for coding and everyday work" => {
            "适合编程和日常工作的最新主力模型。"
        }
        "Frontier intelligence for the most demanding tasks" => "面向高难度任务的前沿智能模型。",
        "Previous generation workhorse model" => "上一代主力模型。",
        "Older generation workhorse model" => "较早一代的主力模型。",
        "Fast responses with lighter reasoning" => "使用较少推理，快速响应",
        "Balances speed and reasoning depth for everyday tasks" => {
            "平衡速度与推理深度，适合日常任务"
        }
        "Greater reasoning depth for complex problems" => "深入推理，适合复杂问题",
        "Extra high reasoning depth for complex problems" => "更深入地推理，处理复杂问题",
        "Maximum reasoning depth for the hardest problems" => "使用最高推理深度，处理最棘手的问题",
        "Maximum reasoning with automatic task delegation" => "最高推理强度，自动委派任务",
        "Automatic approval review model for Codex" => "用于 Codex 自动审批的模型。",
        "Efficient model that excels at visual understanding and computer use" => {
            "擅长视觉理解和计算机操作的高效模型。"
        }
        "Fast and affordable model for easier tasks" => "快速且经济，适合较简单的任务。",
        "Fast, go-to model for coding and everyday work" => "适合编程和日常工作的快速常用模型。",
        "Our most capable model for complex coding and professional work" => {
            "能力最强的模型，适合复杂编程和专业工作。"
        }
        "Previous generation model for coding and everyday work" => {
            "适合编程和日常工作的上一代模型。"
        }
        "Previous generation model for complex coding and professional work" => {
            "适合复杂编程和专业工作的上一代模型。"
        }
        "Legacy balanced model for agentic coding" => "用于智能体编程的旧版均衡模型。",
        "Legacy coding model" => "旧版编程模型。",
        "Legacy fast model for simpler tasks" => "适合简单任务的旧版快速模型。",
        "Legacy model for coding and everyday work" => "适合编程和日常工作的旧版模型。",
        "Latest frontier agentic coding model for broad defensive cybersecurity work" => {
            "用于广泛防御性网络安全工作的最新前沿智能体编程模型。"
        }
        "Cyber-permissive variant of our latest frontier agentic coding model for advanced, authorized cybersecurity research" => {
            "最新前沿智能体编程模型的网络安全变体，为高级、经授权的网络安全研究提供更广泛的支持。"
        }
        _ => text,
    }
}

/// Translate catalog speed templates without discarding changing multipliers or usage costs.
/// Unrecognized descriptions remain verbatim, including custom provider warnings.
pub(crate) fn service_tier_description(text: &str) -> Cow<'_, str> {
    let translated = catalog_text(text);
    if translated != text {
        return Cow::Borrowed(translated);
    }
    let normalized = text
        .trim()
        .trim_end_matches(['.', '。'])
        .to_ascii_lowercase();
    let (speed, usage) = normalized.split_once(", ").unwrap_or((&normalized, ""));
    let multiplier = |value: &str| {
        let value = value
            .strip_suffix('x')
            .or_else(|| value.strip_suffix('×'))?;
        let mut parts = value.split('.');
        let integer = parts.next()?;
        if integer.is_empty() || !integer.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        if let Some(fraction) = parts.next()
            && (fraction.is_empty() || !fraction.bytes().all(|c| c.is_ascii_digit()))
        {
            return None;
        }
        if parts.next().is_some() {
            return None;
        }
        Some(value.to_string())
    };
    if let Some(speed) = speed.strip_suffix(" speed").and_then(multiplier) {
        let suffix = match usage {
            "" => String::new(),
            "increased usage" => "，用量更高".to_string(),
            "increased plan usage" => "，套餐用量更高".to_string(),
            value => {
                let Some(usage) = value.strip_suffix(" usage").and_then(multiplier) else {
                    return Cow::Borrowed(text);
                };
                format!("，{usage} 倍用量")
            }
        };
        return Cow::Owned(format!("{speed} 倍速度{suffix}"));
    }
    Cow::Borrowed(text)
}

/// Render known reasoning values while leaving custom values intact.
pub(crate) fn reasoning_value(value: &str) -> &str {
    match value {
        "default" => "默认",
        "none" => "无",
        "minimal" => "极低",
        "low" => "低",
        "medium" => "中",
        "high" => "高",
        "xhigh" => "极高",
        "max" => "最高",
        "ultra" => "超强",
        "persistent" => "持续",
        "auto" => "自动",
        "concise" => "简明",
        "detailed" => "详细",
        _ => value,
    }
}

#[cfg(test)]
mod tests {
    use super::catalog_text;
    use super::service_tier_description;

    #[test]
    fn speed_templates_preserve_multipliers_costs_and_unknown_warnings() {
        for (source, expected) in [
            ("2x speed, increased usage", "2 倍速度，用量更高"),
            (" 2.5× speed, 3x usage. ", "2.5 倍速度，3 倍用量"),
            ("3X SPEED, INCREASED PLAN USAGE", "3 倍速度，套餐用量更高"),
            (
                "Fastest inference with increased plan usage",
                "最快推理，套餐用量更高",
            ),
            (
                "The fastest available responses for latency-sensitive work.",
                "以最快速度响应，适合对延迟敏感的任务。",
            ),
            (
                "3x speed, limited availability",
                "3x speed, limited availability",
            ),
            (" My custom tier. ", " My custom tier. "),
            (".x speed", ".x speed"),
        ] {
            assert_eq!(service_tier_description(source), expected);
        }
    }

    #[test]
    fn catalog_translation_handles_live_catalog_variants() {
        assert_eq!(
            catalog_text("Balanced reasoning and speed"),
            "平衡推理深度与响应速度"
        );
        assert_eq!(
            catalog_text(" Faster responses with some reasoning. "),
            "适度推理，更快响应"
        );
        assert_eq!(
            catalog_text("Greater reasoning depth for complex or ambiguous problems"),
            "深入推理，适合复杂或含义不明确的问题"
        );
        assert_eq!(
            catalog_text("Fast, go-to model for coding and everyday work."),
            "适合编程和日常工作的快速常用模型。"
        );
        assert_eq!(
            catalog_text(" Custom provider note. "),
            " Custom provider note. "
        );
    }

    #[test]
    fn catalog_translation_preserves_unknown_provider_content() {
        assert_eq!(catalog_text("Fast"), "快速");
        assert_eq!(
            catalog_text("My custom model description"),
            "My custom model description"
        );
        assert_eq!(catalog_text("gpt-6.1-sol"), "gpt-6.1-sol");
    }
}
