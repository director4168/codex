// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Resolve per-turn Daybreak access and persist the user's selection.

use super::*;
use codex_protocol::turn_input::CyberAccessProgram;

impl App {
    pub(super) fn daybreak_program_for_turn(
        &self,
        thread_id: ThreadId,
        model: &str,
    ) -> Result<Option<CyberAccessProgram>, String> {
        let side_chat = self.chat_widget.side_conversation_active()
            || self.threads.side_threads.contains_key(&thread_id);
        // Omission allows the server to pick Daybreak, even when the side chat shows Off.
        if side_chat && self.chat_widget.catalog_requires_daybreak(model) {
            return Err(format!(
                "{model} 需要 Daybreak。旁支对话需要支持标准访问权限的模型。"
            ));
        }
        crate::daybreak::program_for_turn(
            self.chat_widget.model_catalog().models(),
            model,
            self.chat_widget.daybreak_account_eligible(),
            !side_chat && self.chat_widget.daybreak_enabled_for_model(model),
        )
    }

    pub(super) async fn persist_daybreak_selection(
        &mut self,
        app_server: &mut AppServerSession,
        thread_id: ThreadId,
        enabled: bool,
    ) -> bool {
        if !self
            .chat_widget
            .config_ref()
            .features
            .enabled(Feature::CliDaybreak)
            || self.active_thread_id() != Some(thread_id)
        {
            return false;
        }
        if enabled
            && (!self.chat_widget.daybreak_account_eligible()
                || !crate::daybreak::available(self.chat_widget.model_catalog().models()))
        {
            self.chat_widget
                .add_error_message("无法确认此账户是否可用 Daybreak。".into());
            return false;
        }
        match app_server
            .thread_read(thread_id, /*include_turns*/ false)
            .await
        {
            Ok(thread) if !thread.ephemeral => {
                let request_id = app_server.next_request_id();
                let response: Result<codex_app_server_protocol::ThreadMetadataUpdateResponse, _> =
                    app_server
                        .request_handle()
                        .request_typed(ClientRequest::ThreadMetadataUpdate {
                            request_id,
                            params: codex_app_server_protocol::ThreadMetadataUpdateParams {
                                thread_id: thread_id.to_string(),
                                daybreak_enabled: Some(enabled),
                                project_id: None,
                                git_info: None,
                            },
                        })
                        .await;
                if let Err(error) = response {
                    self.chat_widget
                        .add_error_message(format!("为此会话保存 Daybreak 设置失败：{error}"));
                    return false;
                }
            }
            Ok(_) => {}
            Err(error) => {
                self.chat_widget
                    .add_error_message(format!("读取会话以保存 Daybreak 设置失败：{error}"));
                return false;
            }
        }
        self.chat_widget.set_daybreak_enabled(enabled);
        if self.primary_thread_id == Some(thread_id)
            && let Some(session) = self.primary_session_configured.as_mut()
        {
            session.daybreak_enabled = enabled;
        }
        if let Some(channel) = self.threads.thread_event_channels.get(&thread_id) {
            let mut store = channel.store.lock().await;
            if let Some(session) = store.session.as_mut() {
                session.daybreak_enabled = enabled;
            }
        }
        self.refresh_status_line();
        let edits = vec![crate::config_update::replace_config_value(
            "daybreak",
            serde_json::json!(enabled),
        )];
        match self
            .persist_model_defaults(app_server.request_handle(), edits, "默认 Daybreak 偏好设置")
            .await
        {
            Ok(()) => match crate::config_update::read_effective_config(
                app_server.request_handle(),
                self.chat_widget
                    .config_ref()
                    .cwd
                    .to_string_lossy()
                    .into_owned(),
            )
            .await
            {
                Ok(response) => {
                    self.config.daybreak_enabled = response
                        .config
                        .additional
                        .get("daybreak")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false)
                }
                Err(error) => self
                    .chat_widget
                    .add_error_message(format!("读取默认 Daybreak 偏好设置失败：{error}")),
            },
            Err(error) => self
                .chat_widget
                .add_error_message(format!("保存默认 Daybreak 偏好设置失败：{error}")),
        }
        self.chat_widget.add_info_message(
            format!(
                "Daybreak {}。对新轮次生效。",
                if enabled { "开启" } else { "关闭" }
            ),
            /*hint*/ None,
        );
        true
    }
}
