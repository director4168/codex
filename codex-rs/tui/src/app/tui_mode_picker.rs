// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Persist the next launch's renderer preference without touching terminal ownership.

use super::App;
use crate::config_update::format_config_error;
use crate::legacy_core::config::edit::ConfigEdit;
use crate::legacy_core::config::edit::ConfigEditsBuilder;

impl App {
    pub(super) async fn save_fullscreen_transcript(&mut self, enabled: bool) {
        let result =
            ConfigEditsBuilder::for_config_path(self.local_settings.user_config_path.as_path())
                .with_edits([ConfigEdit::SetPath {
                    segments: vec!["tui".into(), "fullscreen_transcript".into()],
                    value: toml_edit::value(enabled),
                }])
                .apply()
                .await;
        match result {
            Ok(()) => {
                self.local_settings.tui.fullscreen_transcript = enabled;
                self.chat_widget.local_settings.tui.fullscreen_transcript = enabled;
                let mode = if enabled { "全屏" } else { "终端回滚" };
                self.chat_widget.add_info_message(
                    format!("已保存 TUI 模式：{mode}。重启 Codex 后生效；启动参数仍具有优先权。"),
                    /*hint*/ None,
                );
            }
            Err(error) => self.chat_widget.add_error_message(format!(
                "保存 TUI 模式失败：{}",
                format_config_error(&error),
            )),
        }
    }
}

#[cfg(test)]
#[path = "tui_mode_picker_tests.rs"]
mod tests;
