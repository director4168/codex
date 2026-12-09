// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Inspect or capture completed terminal frames in tests.

use std::io;
use std::io::Write;

use ratatui::backend::Backend;
use ratatui::buffer::Buffer;

use super::Terminal;

tokio::task_local! {
    /// Capture completed frames while the running app borrows the terminal.
    pub(crate) static RENDERED_FRAMES: tokio::sync::mpsc::UnboundedSender<Buffer>;
}

pub(crate) fn last_rendered_buffer<B>(terminal: &Terminal<B>) -> &Buffer
where
    B: Backend<Error = io::Error> + Write,
{
    terminal.previous_buffer()
}
