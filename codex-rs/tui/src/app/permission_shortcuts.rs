// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Route session-only permission shortcuts through the shared selection flow.

use super::*;

impl App {
    pub(super) async fn apply_permission_shortcut(
        &mut self,
        app_server: &mut AppServerSession,
        thread_id: ThreadId,
        selection: PermissionProfileSelection,
    ) {
        if self.current_displayed_thread_id() != Some(thread_id)
            || self.chat_widget.thread_id() != Some(thread_id)
        {
            self.chat_widget.complete_permission_shortcut(thread_id);
            return;
        }
        self.select_permission_profile(app_server, selection).await;
        self.chat_widget.complete_permission_shortcut(thread_id);
    }
}
