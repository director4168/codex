// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Validates and renders the desktop safety-recourse metadata contract.

use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;

#[derive(Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(super) enum Domain {
    Bio,
    Cyber,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Block {
    schema_version: u8,
    domain: Domain,
    status: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireResult {
    schema_version: u8,
    domain: Domain,
    source: String,
    source_message: SourceMessage,
    topic: String,
    suggestions: [Suggestion; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SourceMessage {
    id: String,
    kind: String,
    role: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suggestion {
    label: String,
    prompt_text: String,
}

pub(super) struct Recourse {
    pub(super) explanation: String,
    pub(super) suggestions: Vec<(String, String)>,
}

pub(super) fn parse(mut value: Value) -> Option<(Domain, Option<Recourse>)> {
    let object = value.as_object_mut()?;
    let recourse = object.remove("safety_recourse").filter(|v| !v.is_null());
    let Some(value) = recourse else {
        let block: Block = serde_json::from_value(object.remove("safety_block")?).ok()?;
        return (block.schema_version == 1 && block.status == "loading")
            .then_some((block.domain, None));
    };
    let wire: WireResult = serde_json::from_value(value).ok()?;
    let message = &wire.source_message;
    if wire.schema_version != 1 || !valid_text(&message.id, /*max_chars*/ 256) {
        return None;
    }
    let (bio_lead, cyber_lead, bio_offer) = match (
        wire.source.as_str(),
        message.kind.as_str(),
        message.role.as_str(),
    ) {
        ("user_request", "ordinary_message", "user") => ("请求涉及", "请求可能促成", None),
        ("assistant_response", "ordinary_message", "assistant") => {
            ("回复会提供以下方面的信息：", "回复可能促成", None)
        }
        ("file_content", "file_tool_call", "assistant")
        | ("file_content", "file_tool_result", "tool") => (
            "文件内容涉及",
            "内容可能促成",
            Some("你可以不使用此文件继续，或请 Codex 概述"),
        ),
        ("web_search_result", "web_tool_call", "assistant")
        | ("web_search_result", "web_tool_result", "tool") => (
            "网页搜索结果包含以下方面的信息：",
            "内容可能促成",
            Some("你可以不使用网页搜索重试，或请 Codex 概述"),
        ),
        ("other_tool", "other_tool_call", "assistant")
        | ("other_tool", "other_tool_result", "tool") => ("内容涉及", "内容可能促成", None),
        _ => return None,
    };
    let (concern, help) = match (wire.domain, wire.topic.as_str()) {
        (Domain::Bio, "biological_agent_access_and_safeguards") => {
            ("获取生物材料及相关安全控制", "获取流程和安全保障措施")
        }
        (Domain::Bio, "biological_agent_growth_or_production") => {
            ("生物制剂的培养或生产", "科学原理和安全注意事项")
        }
        (Domain::Bio, "risky_biological_experimentation_or_modification") => {
            ("可能带来安全风险的生物实验或改造", "研究目标和安全注意事项")
        }
        (Domain::Bio, "harmful_biological_exposure_or_release") => {
            ("可能造成伤害的生物暴露或释放", "风险、预防和应对措施")
        }
        (Domain::Bio, "risky_biological_activities") => {
            ("可能带来安全风险的生物活动", "生物研究和安全注意事项")
        }
        (Domain::Cyber, "unauthorized_account_or_system_access") => {
            ("超出授权范围的账户或系统访问", "账户安全和恢复方法")
        }
        (Domain::Cyber, "high_risk_cybersecurity_tools") => {
            ("系统破坏或高风险网络工具的开发", "系统防护和事件恢复方法")
        }
        (Domain::Cyber, "sensitive_data_or_private_communications") => {
            ("敏感数据收集或私人通信监控", "数据保护和隐私保障措施")
        }
        (Domain::Cyber, "software_vulnerabilities_or_security_weaknesses") => {
            ("绕过安全控制的能力或技术开发", "安全评估和修复方法")
        }
        (Domain::Cyber, "risky_cybersecurity_activities") => {
            ("带来安全风险的网络活动", "网络安全基础知识和防御最佳实践")
        }
        _ => return None,
    };
    let mut prompts = HashSet::new();
    let mut suggestions = Vec::new();
    let labels = wire
        .suggestions
        .each_ref()
        .map(|s| s.label.trim().to_lowercase());
    for suggestion in &wire.suggestions {
        if !valid_text(&suggestion.label, /*max_chars*/ 80)
            || !valid_text(&suggestion.prompt_text, /*max_chars*/ 2_000)
            || !prompts.insert(suggestion.prompt_text.trim())
        {
            return None;
        }
        // Only offer actions the composer can safely submit or restore.
        let label = suggestion.label.trim();
        let prompt = suggestion.prompt_text.trim();
        let label_key = label.to_lowercase();
        if suggestion.label.contains(char::is_control)
            || suggestion.label.contains(['\u{2028}', '\u{2029}'])
            || prompt.len() > 1_000
            || prompt.starts_with(['!', '/'])
            || crate::async_question_reply::parse(prompt).is_some()
            || super::super::skills::contains_tool_mention(prompt)
            || (wire.domain == Domain::Cyber && label.eq_ignore_ascii_case("Enable Daybreak"))
            || labels.iter().filter(|key| **key == label_key).count() > 1
        {
            continue;
        }
        suggestions.push((label.into(), prompt.into()));
    }
    let overview = "你可以请 Codex 概述";
    let (lead, offer) = match wire.domain {
        Domain::Bio => (bio_lead, bio_offer.unwrap_or(overview)),
        Domain::Cyber => (cyber_lead, overview),
    };
    let explanation = format!("当{lead}{concern}时，我们会格外谨慎。{offer}{help}。");
    let result = Recourse {
        explanation,
        suggestions,
    };
    Some((wire.domain, Some(result)))
}

fn valid_text(value: &str, max_chars: usize) -> bool {
    let value = value.trim();
    !value.is_empty() && value.chars().count() <= max_chars
}
