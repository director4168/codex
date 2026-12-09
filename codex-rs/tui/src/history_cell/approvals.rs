// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Approval, denial, and review-status transcript cells.

use super::*;
use crate::style::accent_color;

fn truncate_exec_snippet(full_cmd: &str) -> String {
    let mut snippet = match full_cmd.split_once('\n') {
        Some((first, _)) => format!("{first} ..."),
        None => full_cmd.to_string(),
    };
    snippet = truncate_text(&snippet, /*max_graphemes*/ 80);
    snippet
}

fn exec_snippet(command: &[String]) -> String {
    let full_cmd = strip_bash_lc_and_escape(command);
    truncate_exec_snippet(&full_cmd)
}

fn non_empty_exec_snippet(command: &[String]) -> Option<String> {
    let snippet = exec_snippet(command);
    (!snippet.is_empty()).then_some(snippet)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReviewDecision {
    Approved,
    ApprovedExecpolicyAmendment {
        proposed_execpolicy_amendment: ExecPolicyAmendment,
    },
    ApprovedForSession,
    NetworkPolicyAmendment {
        network_policy_amendment: NetworkPolicyAmendment,
    },
    Denied,
    TimedOut,
    Abort,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ApprovalDecisionSubject {
    Command(Vec<String>),
    NetworkAccess { target: String },
}

pub fn new_approval_decision_cell(
    subject: ApprovalDecisionSubject,
    decision: ReviewDecision,
    actor: ApprovalDecisionActor,
) -> Box<dyn HistoryCell> {
    use ReviewDecision::*;
    use codex_protocol::approvals::NetworkPolicyRuleAction;

    let (symbol, summary): (Span<'static>, Vec<Span<'static>>) = match decision {
        Approved => match subject {
            ApprovalDecisionSubject::Command(command) => {
                let summary = if let Some(snippet) = non_empty_exec_snippet(&command) {
                    vec![
                        actor.subject().into(),
                        "已批准".bold(),
                        " Codex 运行 ".into(),
                        Span::from(snippet).dim(),
                        "（仅限此次）".bold(),
                    ]
                } else {
                    vec![
                        actor.subject().into(),
                        "已批准".bold(),
                        " 此请求".into(),
                        "（仅限此次）".bold(),
                    ]
                };
                ("✔ ".green(), summary)
            }
            ApprovalDecisionSubject::NetworkAccess { target } => (
                "✔ ".green(),
                vec![
                    actor.subject().into(),
                    "已批准".bold(),
                    " Codex 通过网络访问 ".into(),
                    Span::from(target).dim(),
                    "（仅限此次）".bold(),
                ],
            ),
        },
        ApprovedExecpolicyAmendment {
            proposed_execpolicy_amendment,
        } => {
            let snippet = Span::from(exec_snippet(&proposed_execpolicy_amendment.command)).dim();
            (
                "✔ ".green(),
                vec![
                    actor.subject().into(),
                    "已批准".bold(),
                    " Codex 始终运行以下前缀的命令：".into(),
                    snippet,
                ],
            )
        }
        ApprovedForSession => match subject {
            ApprovalDecisionSubject::Command(command) => {
                let summary = if let Some(snippet) = non_empty_exec_snippet(&command) {
                    vec![
                        actor.subject().into(),
                        "已批准".bold(),
                        " Codex 运行 ".into(),
                        Span::from(snippet).dim(),
                        "（此会话中始终允许）".bold(),
                    ]
                } else {
                    vec![
                        actor.subject().into(),
                        "已批准".bold(),
                        " 此请求".into(),
                        "（此会话中始终允许）".bold(),
                    ]
                };
                ("✔ ".green(), summary)
            }
            ApprovalDecisionSubject::NetworkAccess { target } => (
                "✔ ".green(),
                vec![
                    actor.subject().into(),
                    "已批准".bold(),
                    " Codex 通过网络访问 ".into(),
                    Span::from(target).dim(),
                    "（此会话中始终允许）".bold(),
                ],
            ),
        },
        NetworkPolicyAmendment {
            network_policy_amendment,
        } => {
            let target = match subject {
                ApprovalDecisionSubject::NetworkAccess { target } => target,
                ApprovalDecisionSubject::Command(_) => network_policy_amendment.host,
            };
            match network_policy_amendment.action {
                NetworkPolicyRuleAction::Allow => (
                    "✔ ".green(),
                    vec![
                        actor.subject().into(),
                        "已保存授权：".bold(),
                        " Codex 通过网络访问 ".into(),
                        Span::from(target).dim(),
                    ],
                ),
                NetworkPolicyRuleAction::Deny => (
                    "✗ ".red(),
                    vec![
                        actor.subject().into(),
                        "已拒绝".bold(),
                        " Codex 通过网络访问 ".into(),
                        Span::from(target).dim(),
                        "，并保存了此规则".into(),
                    ],
                ),
            }
        }
        Denied => match subject {
            ApprovalDecisionSubject::Command(command) => {
                let summary = if let Some(snippet) = non_empty_exec_snippet(&command) {
                    let snippet = Span::from(snippet).dim();
                    match actor {
                        ApprovalDecisionActor::User => vec![
                            actor.subject().into(),
                            "未批准".bold(),
                            " Codex 运行 ".into(),
                            snippet,
                        ],
                        ApprovalDecisionActor::Guardian => vec![
                            "请求".into(),
                            "已拒绝".bold(),
                            "，Codex 无法运行 ".into(),
                            snippet,
                        ],
                    }
                } else {
                    match actor {
                        ApprovalDecisionActor::User => {
                            vec![actor.subject().into(), "未批准".bold(), " 此请求".into()]
                        }
                        ApprovalDecisionActor::Guardian => {
                            vec!["请求".into(), "已拒绝".bold()]
                        }
                    }
                };
                ("✗ ".red(), summary)
            }
            ApprovalDecisionSubject::NetworkAccess { target } => (
                "✗ ".red(),
                vec![
                    actor.subject().into(),
                    "未批准".bold(),
                    " Codex 通过网络访问 ".into(),
                    Span::from(target).dim(),
                ],
            ),
        },
        TimedOut => match subject {
            ApprovalDecisionSubject::Command(command) => {
                let summary = if let Some(snippet) = non_empty_exec_snippet(&command) {
                    vec![
                        "审批".into(),
                        "超时".bold(),
                        "，Codex 尚未运行 ".into(),
                        Span::from(snippet).dim(),
                    ]
                } else {
                    vec!["审批".into(), "超时".bold(), "，此请求尚未获批".into()]
                };
                ("✗ ".red(), summary)
            }
            ApprovalDecisionSubject::NetworkAccess { target } => (
                "✗ ".red(),
                vec![
                    "审批".into(),
                    "超时".bold(),
                    "，Codex 尚未访问 ".into(),
                    Span::from(target).dim(),
                ],
            ),
        },
        Abort => match subject {
            ApprovalDecisionSubject::Command(command) => {
                let summary = if let Some(snippet) = non_empty_exec_snippet(&command) {
                    vec![
                        actor.subject().into(),
                        "已取消".bold(),
                        " 运行请求：".into(),
                        Span::from(snippet).dim(),
                    ]
                } else {
                    vec![actor.subject().into(), "已取消".bold(), " 此请求".into()]
                };
                ("✗ ".red(), summary)
            }
            ApprovalDecisionSubject::NetworkAccess { target } => (
                "✗ ".red(),
                vec![
                    actor.subject().into(),
                    "已取消".bold(),
                    " Codex 网络访问请求：".into(),
                    Span::from(target).dim(),
                ],
            ),
        },
    };

    Box::new(PrefixedWrappedHistoryCell::new(
        Line::from(summary),
        symbol,
        "  ",
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalDecisionActor {
    User,
    Guardian,
}

impl ApprovalDecisionActor {
    fn subject(self) -> &'static str {
        match self {
            Self::User => "你",
            Self::Guardian => "自动审批器",
        }
    }
}

pub fn new_guardian_denied_patch_request(files: Vec<String>) -> Box<dyn HistoryCell> {
    let mut summary = vec!["请求".into(), "已拒绝".bold(), "，Codex 无法应用".into()];
    if files.len() == 1 {
        summary.push("补丁，涉及 ".into());
        summary.push(Span::from(files[0].clone()).dim());
    } else {
        summary.push("补丁，涉及 ".into());
        summary.push(Span::from(files.len().to_string()).dim());
        summary.push(" 个文件".into());
    }

    Box::new(PrefixedWrappedHistoryCell::new(
        Line::from(summary),
        "✗ ".red(),
        "  ",
    ))
}

pub fn new_guardian_denied_action_request(summary: String) -> Box<dyn HistoryCell> {
    let line = Line::from(vec![
        "请求".into(),
        "已拒绝".bold(),
        "：".into(),
        Span::from(summary).dim(),
    ]);
    Box::new(PrefixedWrappedHistoryCell::new(line, "✗ ".red(), "  "))
}

pub fn new_guardian_timed_out_patch_request(files: Vec<String>) -> Box<dyn HistoryCell> {
    let mut summary = vec!["审批".into(), "超时".bold(), "，Codex 尚未应用".into()];
    if files.len() == 1 {
        summary.push("补丁，涉及 ".into());
        summary.push(Span::from(files[0].clone()).dim());
    } else {
        summary.push("补丁，涉及 ".into());
        summary.push(Span::from(files.len().to_string()).dim());
        summary.push(" 个文件".into());
    }

    Box::new(PrefixedWrappedHistoryCell::new(
        Line::from(summary),
        "✗ ".red(),
        "  ",
    ))
}

pub fn new_guardian_timed_out_action_request(summary: String) -> Box<dyn HistoryCell> {
    let line = Line::from(vec![
        "审批".into(),
        "超时".bold(),
        "：".into(),
        Span::from(summary).dim(),
    ]);
    Box::new(PrefixedWrappedHistoryCell::new(line, "✗ ".red(), "  "))
}

/// Accented history cell line showing the current review status.
pub(crate) fn new_review_status_line(message: String) -> PlainHistoryCell {
    PlainHistoryCell {
        lines: vec![Line::from(message.fg(accent_color()))],
    }
}
