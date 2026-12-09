// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Human-readable plugin and skill labels.

pub(super) fn tool_name(label: &str) -> String {
    let label = match label.split_once(':') {
        Some((namespace, name)) if namespace.trim().eq_ignore_ascii_case(name.trim()) => {
            name.trim()
        }
        _ => label,
    };
    label
        .split_whitespace()
        .map(|word| match word.to_ascii_lowercase().as_str() {
            "pr" => "PR",
            "cli" => "CLI",
            "api" => "API",
            "ide" => "IDE",
            "mcp" => "MCP",
            "sdk" => "SDK",
            "ui" => "UI",
            "tui" => "TUI",
            "openai" => "OpenAI",
            _ => word,
        })
        .collect::<Vec<_>>()
        .join(" ")
}
