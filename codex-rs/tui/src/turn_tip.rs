// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! One expendable tip row shared by working status and completed-response presentation.
//! Drawing records exposure; measuring or clipping the row does not.

use std::cell::Cell;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::Widget;

use crate::render::renderable::Renderable;
use crate::terminal_hyperlinks::HyperlinkLine;
use crate::terminal_hyperlinks::HyperlinkParagraph;

pub(crate) struct TurnTip {
    pub(crate) line: HyperlinkLine,
    pub(crate) rendered: Cell<Option<Rect>>,
}

impl Renderable for TurnTip {
    fn render(&self, area: Rect, buf: &mut Buffer) {
        if !area.is_empty() && self.line.width() <= usize::from(area.width) {
            let area = Rect { height: 1, ..area }.intersection(buf.area);
            HyperlinkParagraph::new(std::slice::from_ref(&self.line), Style::default())
                .render(area, buf);
            self.rendered.set(Some(area));
        }
    }

    fn desired_height(&self, width: u16) -> u16 {
        u16::from(self.line.width() <= usize::from(width))
    }
}
