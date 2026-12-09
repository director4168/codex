// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Shows saved Cloud environments before starting a conversation on the Cloud backend.

use crate::app_event::AppEvent;
use crate::backend_id::ThreadKey;
use crate::bottom_pane::SelectionItem;
use crate::bottom_pane::SelectionViewParams;
use codex_app_server_client::SavedEnvironment;

pub(super) const LOADING_VIEW_ID: &str = "cloud_environment_loading";

pub(super) fn loading_view() -> SelectionViewParams {
    SelectionViewParams {
        view_id: Some(LOADING_VIEW_ID),
        title: Some("云端环境".into()),
        subtitle: Some("正在加载已保存的环境…".into()),
        ..SelectionViewParams::picker()
    }
}

pub(super) fn cloud_environment_picker(
    result: Result<Vec<SavedEnvironment>, String>,
    source: ThreadKey,
) -> SelectionViewParams {
    let (environments, subtitle) = match result {
        Ok(environments) => (environments, None),
        Err(error) => (Vec::new(), Some(format!("{error}。你仍可使用默认环境。"))),
    };
    let choices = std::iter::once((
        "默认".to_string(),
        "使用默认环境，并在可用时使用当前 GitHub 项目",
        None,
    ))
    .chain(environments.into_iter().map(|environment| {
        (
            environment.name.clone(),
            if environment.workspace_shared {
                "工作区环境"
            } else {
                "个人环境"
            },
            Some(environment),
        )
    }));
    let items = choices
        .map(|(name, description, saved_environment)| SelectionItem {
            search_value: Some(name.clone()),
            name,
            description: Some(description.to_string()),
            actions: vec![Box::new(move |tx| {
                tx.send(AppEvent::StartCloudConversation {
                    source,
                    saved_environment: saved_environment.clone(),
                });
            })],
            dismiss_on_select: true,
            ..Default::default()
        })
        .collect();
    SelectionViewParams {
        title: Some("云端环境".into()),
        subtitle,
        items,
        is_searchable: true,
        search_placeholder: Some("搜索环境".to_string()),
        ..SelectionViewParams::picker()
    }
}

#[cfg(test)]
#[path = "cloud_environments_tests.rs"]
mod tests;
