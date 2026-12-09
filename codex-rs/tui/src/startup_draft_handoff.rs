// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Preserve draft edits when a startup picker takes over the terminal.

use std::future::Future;
use std::io;
use std::time::Duration;

use super::StartupDraft;
use super::StartupDraftPump;
use crate::tui::TerminalHandoff;
use crate::tui::Tui;

impl StartupDraft {
    pub(crate) async fn with_picker<R, Fut>(
        &mut self,
        picker: impl FnOnce() -> Fut,
    ) -> io::Result<R>
    where
        Fut: Future<Output = io::Result<R>>,
    {
        self.pump.with_picker(&mut self.tui, picker).await
    }
}

impl StartupDraftPump {
    /// Keep the draft's event stream active until the picker can discard its own typeahead.
    pub(crate) async fn with_picker<R, Fut>(
        &mut self,
        tui: &mut Tui,
        picker: impl FnOnce() -> Fut,
    ) -> io::Result<R>
    where
        Fut: Future<Output = io::Result<R>>,
    {
        // An unterminated frame can swallow even Ctrl+C. Bound the wait for the
        // frame, but never time out or retry a picker that has already opened.
        let deadline = tokio::time::Instant::now() + Duration::from_secs(/*secs*/ 30);
        loop {
            self.flush_pending_events(tui).await?;
            match tui.pause_for_handoff(TerminalHandoff::Picker) {
                Ok(()) => break,
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => {}
                Err(err) => return Err(err),
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "等待终端输入完成超时。请重启 Codex，启动完成后再粘贴。",
                ));
            }
            self.run_until(
                tui,
                tokio::time::sleep(Duration::from_millis(/*millis*/ 50)),
            )
            .await?;
        }
        self.key_chord_matcher.cancel();
        tui.run_with_paused_input(TerminalHandoff::Picker, picker)
            .await
    }
}
