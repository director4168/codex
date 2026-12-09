// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Classify provider failures without carrying raw RPC errors or resource content.

use super::UiTree;
use codex_app_server_client::TypedRequestError;
use codex_app_server_protocol::McpResourceContent;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(super) enum ReadIssue {
    #[error("timed out after 5 seconds")]
    TimedOut,
    #[error("failed in transport")]
    Transport,
    #[error("was rejected with code {0}")]
    Rejected(i64),
    #[error("returned an invalid app-server response")]
    Response,
    #[error("expected exactly one text resource")]
    Envelope,
    #[error("resource URI differs from the advertised URI")]
    Uri,
    #[error("expected application/json on the resource")]
    Mime,
    #[error("resource text is not a valid, bounded UI tree")]
    Tree,
}

impl From<TypedRequestError> for ReadIssue {
    fn from(error: TypedRequestError) -> Self {
        match error {
            TypedRequestError::Transport { .. } => Self::Transport,
            TypedRequestError::Server { source, .. } => Self::Rejected(source.code),
            TypedRequestError::Deserialize { .. } => Self::Response,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub(super) enum Failure {
    #[error("所选提供程序不可用。")]
    LookupUnavailable,
    #[error("查找所选提供程序超时。")]
    LookupTimedOut,
    #[error("当前显示的会话无法提供其状态栏信息。")]
    Snapshot,
    #[error("资源读取：{0}。")]
    Read(#[from] ReadIssue),
}

impl Failure {
    pub(super) fn metric_kind(&self) -> &'static str {
        match self {
            Self::LookupTimedOut | Self::Read(ReadIssue::TimedOut) => "timeout",
            Self::LookupUnavailable | Self::Snapshot | Self::Read(_) => "error",
        }
    }
}

pub(super) fn decode_tree(uri: &str, contents: &[McpResourceContent]) -> Result<UiTree, ReadIssue> {
    let [
        McpResourceContent::Text {
            uri: returned_uri,
            mime_type,
            text,
            ..
        },
    ] = contents
    else {
        return Err(ReadIssue::Envelope);
    };
    if uri != returned_uri {
        return Err(ReadIssue::Uri);
    }
    let media_type = mime_type
        .as_deref()
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default();
    if !media_type.trim().eq_ignore_ascii_case("application/json") {
        return Err(ReadIssue::Mime);
    }
    text.parse().map_err(|_| ReadIssue::Tree)
}
