// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
use std::fmt::{self};
use std::io::Write;
use std::io::{self};

use ratatui::prelude::CrosstermBackend;

use ratatui::backend::Backend;
use ratatui::backend::ClearType;
use ratatui::backend::WindowSize;
use ratatui::buffer::Cell;
use ratatui::layout::Position;
use ratatui::layout::Size;

/// Read visible text without inserting the trailing buffer cells of wide glyphs.
pub(crate) fn visible_row(buffer: &ratatui::buffer::Buffer, y: u16) -> String {
    let start = usize::from(y - buffer.area.top()) * usize::from(buffer.area.width);
    visible_cells(&buffer.content[start..start + usize::from(buffer.area.width)])
}

/// Read a contiguous range of terminal cells using the same width rules as rendering.
pub(crate) fn visible_cells(cells: &[Cell]) -> String {
    let mut text = String::new();
    for x in visible_cell_indices(cells) {
        let symbol = crate::terminal_hyperlinks::strip_osc8(cells[x].symbol());
        if symbol.is_empty() {
            text.push(' ');
        } else {
            text.push_str(&symbol);
        }
    }
    text
}

/// Columns containing rendered glyphs, excluding continuation cells of wide glyphs.
pub(crate) fn visible_cell_indices(cells: &[Cell]) -> impl Iterator<Item = usize> + '_ {
    let mut x = 0;
    std::iter::from_fn(move || {
        if x >= cells.len() {
            return None;
        }
        let column = x;
        let symbol = crate::terminal_hyperlinks::strip_osc8(cells[x].symbol());
        x += crate::width::display_width(&symbol).max(1);
        Some(column)
    })
}

#[test]
fn visible_row_preserves_cjk_combining_marks_and_padding() {
    let area = ratatui::layout::Rect::new(3, 5, 10, 1);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    buffer.set_string(3, 5, "中A e\u{301}", ratatui::style::Style::default());
    pretty_assertions::assert_eq!(visible_row(&buffer, 5), "中A e\u{301}     ");
}

/// This wraps a CrosstermBackend and a vt100::Parser to mock
/// a "real" terminal.
///
/// Importantly, this wrapper avoids calling any crossterm methods
/// which write to stdout regardless of the writer. This includes:
/// - getting the terminal size
/// - getting the cursor position
pub struct VT100Backend {
    crossterm_backend: CrosstermBackend<vt100::Parser>,
    pub(crate) newline_writes: usize,
}

impl VT100Backend {
    /// Creates a new `TestBackend` with the specified width and height.
    pub fn new(width: u16, height: u16) -> Self {
        Self::with_scrollback(width, height, /*scrollback_len*/ 0)
    }

    pub fn with_scrollback(width: u16, height: u16, scrollback_len: usize) -> Self {
        crossterm::style::force_color_output(true);
        Self {
            newline_writes: 0,
            crossterm_backend: CrosstermBackend::new(vt100::Parser::new(
                height,
                width,
                scrollback_len,
            )),
        }
    }

    pub fn vt100(&self) -> &vt100::Parser {
        self.crossterm_backend.writer()
    }
}

impl Write for VT100Backend {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.contains(&b'\n') {
            self.newline_writes += 1;
        }
        self.crossterm_backend.writer_mut().write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.crossterm_backend.writer_mut().flush()
    }
}

impl fmt::Display for VT100Backend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.crossterm_backend.writer().screen().contents())
    }
}

impl Backend for VT100Backend {
    type Error = io::Error;

    fn draw<'a, I>(&mut self, content: I) -> io::Result<()>
    where
        I: Iterator<Item = (u16, u16, &'a Cell)>,
    {
        self.crossterm_backend.draw(content)?;
        Ok(())
    }

    fn hide_cursor(&mut self) -> io::Result<()> {
        self.crossterm_backend.hide_cursor()?;
        Ok(())
    }

    fn show_cursor(&mut self) -> io::Result<()> {
        self.crossterm_backend.show_cursor()?;
        Ok(())
    }

    fn get_cursor_position(&mut self) -> io::Result<Position> {
        Ok(self.vt100().screen().cursor_position().into())
    }

    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> io::Result<()> {
        self.crossterm_backend.set_cursor_position(position)
    }

    fn clear(&mut self) -> io::Result<()> {
        self.crossterm_backend.clear()
    }

    fn clear_region(&mut self, clear_type: ClearType) -> io::Result<()> {
        self.crossterm_backend.clear_region(clear_type)
    }

    fn append_lines(&mut self, line_count: u16) -> io::Result<()> {
        self.crossterm_backend.append_lines(line_count)
    }

    fn size(&self) -> io::Result<Size> {
        let (rows, cols) = self.vt100().screen().size();
        Ok(Size::new(cols, rows))
    }

    fn window_size(&mut self) -> io::Result<WindowSize> {
        Ok(WindowSize {
            columns_rows: self.vt100().screen().size().into(),
            // Arbitrary size, we don't rely on this in testing.
            pixels: Size {
                width: 640,
                height: 480,
            },
        })
    }

    fn flush(&mut self) -> io::Result<()> {
        self.crossterm_backend.writer_mut().flush()
    }

    fn scroll_region_up(&mut self, region: std::ops::Range<u16>, scroll_by: u16) -> io::Result<()> {
        self.crossterm_backend.scroll_region_up(region, scroll_by)
    }

    fn scroll_region_down(
        &mut self,
        region: std::ops::Range<u16>,
        scroll_by: u16,
    ) -> io::Result<()> {
        self.crossterm_backend.scroll_region_down(region, scroll_by)
    }
}
