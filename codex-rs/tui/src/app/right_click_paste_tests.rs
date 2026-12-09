// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
use super::*;
use crate::transcript_mode::TranscriptMode;
use pretty_assertions::assert_eq;

#[test]
fn policy_preserves_explicit_modes_and_terminal_ownership() {
    use PasteOwner::Application;
    use PasteOwner::Unknown;

    const SSH_UNAVAILABLE: &str = "SSH 连接不支持；请使用终端的粘贴命令";
    const VSCODE_UNAVAILABLE: &str = "VS Code handles pasting; use its terminal paste command";
    const WSL_AUTO_UNAVAILABLE: &str =
        "自动模式无法识别此 WSL 终端；请设置为开启，或使用终端的粘贴命令";
    const INLINE_UNAVAILABLE: &str = "内联模式不支持；请使用终端的粘贴命令";
    let on = if cfg!(target_os = "android") {
        Err("Android 不支持")
    } else {
        Ok(true)
    };
    for (platform_default, ssh, wsl, owner, on_status, auto_status) in [
        (true, false, false, Application, on, Ok(true)),
        (false, false, false, Application, on, Ok(false)),
        (
            true,
            true,
            false,
            Application,
            Err(SSH_UNAVAILABLE),
            Err(SSH_UNAVAILABLE),
        ),
        (
            true,
            false,
            false,
            PasteOwner::Terminal(VSCODE_UNAVAILABLE),
            Err(VSCODE_UNAVAILABLE),
            Err(VSCODE_UNAVAILABLE),
        ),
        (true, false, true, Unknown, on, Err(WSL_AUTO_UNAVAILABLE)),
        (true, false, true, Application, on, Ok(true)),
    ] {
        let env = PasteEnvironment {
            platform_default,
            ssh,
            wsl,
            owner,
        };
        assert_eq!(
            [
                RightClickPaste::Off,
                RightClickPaste::On,
                RightClickPaste::Auto
            ]
            .map(|mode| env.status(mode, TranscriptMode::Owned)),
            [Ok(false), on_status, auto_status]
        );
    }

    let env = PasteEnvironment {
        platform_default: true,
        ssh: false,
        wsl: false,
        owner: Application,
    };
    assert_eq!(
        [RightClickPaste::Off, RightClickPaste::On]
            .map(|mode| env.status(mode, TranscriptMode::Terminal)),
        [Ok(false), Err(INLINE_UNAVAILABLE)]
    );
}

#[tokio::test]
async fn pending_primary_paste_survives_release_but_not_other_input() {
    let mut app = crate::app::test_support::make_test_app().await;
    for (kind, keep) in [
        (MouseEventKind::Up(MouseButton::Middle), true),
        (MouseEventKind::Moved, true),
        (MouseEventKind::Down(MouseButton::Middle), true),
        (MouseEventKind::Down(MouseButton::Left), false),
        (MouseEventKind::Up(MouseButton::Right), false),
        (MouseEventKind::ScrollDown, false),
    ] {
        app.pending_right_click_paste = Some(PendingPaste {
            target: (
                None,
                crate::bottom_pane::ClipboardPasteTarget::Draft(
                    String::new(),
                    crate::bottom_pane::TextArea::new().edit_target(),
                ),
            ),
            source: PasteSource::Primary,
            shortcut: None,
            image_error: None,
            request: Arc::new(()),
        });
        app.invalidate_right_click_paste(&TuiEvent::Mouse(MouseEvent {
            kind,
            column: 0,
            row: 0,
            modifiers: crossterm::event::KeyModifiers::NONE,
        }));
        assert_eq!(app.pending_right_click_paste.is_some(), keep);
    }
}
