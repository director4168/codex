// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! A conversation's transcript can belong to a live widget or a captured sidebar display.

use super::SideCompanion;
use super::thread_views::ThreadView;
use crate::history_cell::HistoryCell;
use crate::transcript_view::TranscriptView;
use std::sync::Arc;

pub(super) enum PassivePane<'a> {
    Resident(&'a mut ThreadView),
    Captured(&'a mut SideCompanion),
}

impl PassivePane<'_> {
    pub(super) fn transcript(&mut self) -> (&mut TranscriptView, &mut Vec<Arc<dyn HistoryCell>>) {
        match self {
            Self::Resident(view) => (&mut view.transcript_view, &mut view.transcript_cells),
            Self::Captured(pane) => (&mut pane.view, &mut pane.cells),
        }
    }
}
