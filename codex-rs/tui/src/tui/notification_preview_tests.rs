// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Focus policy and backend state survive a notification preview.

use super::*;
use pretty_assertions::assert_eq;

#[tokio::test]
async fn notification_preview_preserves_disabled_backend_and_focus_policy() {
    let mut tui = crate::tui::test_support::make_test_tui().expect("test tui");
    tui.notification_backend = None;
    tui.set_notification_condition(NotificationCondition::Unfocused);

    assert!(!tui.notify_test("preview"));
    assert_eq!(tui.notification_condition, NotificationCondition::Unfocused);
    assert!(tui.notification_backend.is_none());
}
