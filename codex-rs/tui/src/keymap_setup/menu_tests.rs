// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Configured child-menu navigation and disabled-description alignment.

use super::*;
use crate::bottom_pane::BottomPaneView;
use crate::bottom_pane::ListSelectionView;
use crate::key_hint;
use crate::render::renderable::Renderable;
use pretty_assertions::assert_eq;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use tokio::sync::mpsc::unbounded_channel;

fn child_menus(runtime: &RuntimeKeymap) -> [(&'static str, SelectionViewParams); 3] {
    let config = TuiKeymap::default();
    let conflicting = keymap_with_replacement(&config, "composer", "submit", "tab")
        .expect("valid key specification");
    let error = RuntimeKeymap::from_config(&conflicting).expect_err("tab already queues a message");
    [
        (
            "action",
            build_keymap_action_menu_params(
                "global".to_string(),
                "open_transcript".to_string(),
                runtime,
                &config,
            ),
        ),
        (
            "replace",
            build_keymap_replace_binding_menu_params(
                "global".to_string(),
                "open_transcript".to_string(),
                runtime,
            ),
        ),
        (
            "conflict",
            build_keymap_conflict_params(
                "composer".to_string(),
                "submit".to_string(),
                "tab".to_string(),
                KeymapEditIntent::ReplaceAll,
                error,
                runtime,
            ),
        ),
    ]
}

fn render_menu(view: &ListSelectionView) -> Vec<String> {
    let area = Rect::new(
        /*x*/ 0, /*y*/ 0, /*width*/ 40, /*height*/ 16,
    );
    let mut buf = Buffer::empty(area);
    view.render(area, &mut buf);
    (0..area.height)
        .map(|y| {
            crate::test_backend::visible_row(&buf, y)
                .trim_end()
                .to_owned()
        })
        .collect()
}

#[test]
fn child_menu_hints_and_actions_follow_configured_list_bindings() {
    let mut runtime = RuntimeKeymap::defaults();
    runtime.list.accept = vec![key_hint::plain(KeyCode::F(/*n*/ 3))];
    runtime.list.cancel = vec![key_hint::plain(KeyCode::F(/*n*/ 2))];
    for (_, params) in child_menus(&runtime) {
        let (tx, mut rx) = unbounded_channel();
        let mut view =
            ListSelectionView::new(params, AppEventSender::new(tx), runtime.list.clone());
        let rows = render_menu(&view);
        assert_eq!(rows.last().unwrap().trim(), "f3 选择 · f2 返回");
        view.handle_key_event(KeyEvent::from(KeyCode::Enter));
        assert!(rx.try_recv().is_err());
        view.handle_key_event(KeyEvent::from(KeyCode::F(/*n*/ 3)));
        assert!(matches!(
            rx.try_recv(),
            Ok(AppEvent::OpenKeymapCapture {
                capture_mode: KeymapCaptureMode::SingleKey,
                ..
            })
        ));
    }

    for (_, params) in child_menus(&runtime) {
        let (tx, mut rx) = unbounded_channel();
        let mut view =
            ListSelectionView::new(params, AppEventSender::new(tx), runtime.list.clone());
        view.handle_key_event(KeyEvent::from(KeyCode::F(/*n*/ 2)));
        assert!(view.is_complete());
        assert!(rx.try_recv().is_err());
    }
}

#[test]
fn disabled_reason_wraps_in_the_description_column() {
    let runtime = RuntimeKeymap::defaults();
    let params = build_keymap_action_menu_params(
        "global".to_string(),
        "open_transcript".to_string(),
        &runtime,
        &TuiKeymap::default(),
    );
    let (tx, _rx) = unbounded_channel();
    let view = ListSelectionView::new(params, AppEventSender::new(tx), runtime.list);
    // Rows use the full surface width. At 56 columns, the description has
    // 24 cells: enough to stay visible, but too few for the 26-cell reason.
    let width = 56;
    let area = Rect::new(
        /*x*/ 0,
        /*y*/ 0,
        width,
        view.desired_height(width),
    );
    let mut buf = Buffer::empty(area);
    view.render(area, &mut buf);
    let rows = (buf.area.top()..buf.area.bottom())
        .map(|y| crate::test_backend::visible_row(&buf, y))
        .collect::<Vec<_>>();
    let y = rows
        .iter()
        .position(|row| row.contains("移除自定义绑定 （已禁用）"))
        .expect("disabled action stays visible");
    let reason_start = rows[y]
        .find("没有可移除")
        .unwrap_or_else(|| panic!("disabled reason is visible: {}", rows.join("\n")));
    let continuation = rows[y + 1].trim();
    assert!(
        !continuation.is_empty(),
        "the disabled reason wraps: {}",
        rows.join("\n")
    );
    assert_eq!(
        format!("{}{}", rows[y][reason_start..].trim_end(), continuation),
        "没有可移除的自定义顶层覆盖",
        "{}",
        rows.join("\n")
    );
    let continuation_start = rows[y + 1].find(continuation).unwrap();
    assert_eq!(
        crate::width::display_width(&rows[y + 1][..continuation_start]),
        crate::width::display_width(&rows[y][..reason_start])
    );
}
