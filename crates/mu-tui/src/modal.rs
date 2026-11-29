//! The modal: one box that the client draws over its panes. It is chrome, not a block of the
//! layout, so no pane moves for it. While it is open, the keys go to its own key context.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;

use crate::pane::page_step;
use crate::text::PLACEHOLDER;

/// The columns that a modal leaves free on the left and on the right of the screen.
const MARGIN_X: u16 = 2;
/// The rows that a modal leaves free above and below it.
const MARGIN_Y: u16 = 1;
/// The columns of a modal around its lines: the frame and one column of padding on each side.
const CHROME_X: u16 = 4;
/// The rows of a modal around its lines: the frame above and below.
const CHROME_Y: u16 = 2;

/// What a modal shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalKind {
    /// One line for each entry of the registry.
    Help,
}

/// A move of the lines of a modal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalMove {
    /// By this many lines: back for a negative count, forward for a positive one.
    Lines(i32),
    /// By this many pages. A page is the rows in view less one, and at least one line.
    Pages(i32),
    /// To the first line.
    Top,
    /// To the last line.
    Bottom,
}

/// The open modal: its kind, its title, its lines, and the line on its first row.
#[derive(Clone, Debug)]
pub struct Modal {
    pub(crate) kind: ModalKind,
    pub(crate) title: String,
    pub(crate) lines: Vec<Line<'static>>,
    pub(crate) offset: usize,
}

impl Modal {
    /// A modal of `kind` with `title` and `lines`, at its first line.
    #[must_use]
    pub const fn new(kind: ModalKind, title: String, lines: Vec<Line<'static>>) -> Self {
        Self {
            kind,
            title,
            lines,
            offset: 0,
        }
    }

    /// What the modal shows.
    #[must_use]
    pub const fn kind(&self) -> ModalKind {
        self.kind
    }

    /// The title, on the top row of the frame.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The lines, in order.
    #[must_use]
    pub fn lines(&self) -> &[Line<'static>] {
        &self.lines
    }

    /// The place of the line on the first row, from 0.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// The box of the frame on a screen of `screen`: the size of the lines, inside the margin,
    /// in the center.
    #[must_use]
    pub fn area(&self, screen: Rect) -> Rect {
        let longest = self.lines.iter().map(Line::width).max().unwrap_or(0);
        let wanted_width = u16::try_from(longest)
            .unwrap_or(u16::MAX)
            .saturating_add(CHROME_X);
        let wanted_height = u16::try_from(self.lines.len())
            .unwrap_or(u16::MAX)
            .saturating_add(CHROME_Y);
        let width = wanted_width.min(screen.width.saturating_sub(2 * MARGIN_X));
        let height = wanted_height.min(screen.height.saturating_sub(2 * MARGIN_Y));
        Rect {
            x: screen.x + (screen.width - width) / 2,
            y: screen.y + (screen.height - height) / 2,
            width,
            height,
        }
    }

    /// The rows of lines that the modal shows on a screen of `screen`, and at least 1.
    #[must_use]
    pub fn rows_in_view(&self, screen: Rect) -> usize {
        usize::from(self.area(screen).height.saturating_sub(CHROME_Y).max(1))
    }

    /// The last offset at which the last line is on the last of `rows` rows.
    const fn last_offset(&self, rows: usize) -> usize {
        self.lines.len().saturating_sub(rows)
    }

    /// Clamps the offset to the range from 0 to the last offset for `rows` rows.
    pub(crate) fn clamp(&mut self, rows: usize) {
        self.offset = self.offset.min(self.last_offset(rows));
    }

    /// Moves the lines by `step` with `rows` rows in view, inside the lines.
    pub(crate) fn scroll(&mut self, step: ModalMove, rows: usize) {
        let by = |count: i32, size: usize| {
            let size = isize::try_from(size).unwrap_or(isize::MAX);
            isize::try_from(count)
                .unwrap_or(isize::MAX)
                .saturating_mul(size)
        };
        let moved = |offset: usize, delta: isize| {
            if delta < 0 {
                offset.saturating_sub(delta.unsigned_abs())
            } else {
                offset.saturating_add(delta.unsigned_abs())
            }
        };
        self.offset = match step {
            ModalMove::Lines(count) => moved(self.offset, by(count, 1)),
            ModalMove::Pages(count) => moved(self.offset, by(count, page_step(rows))),
            ModalMove::Top => 0,
            ModalMove::Bottom => usize::MAX,
        };
        self.clamp(rows);
    }
}

/// Adds `style`, the style of `modal-backdrop`, to each cell of `buffer`. A kitty image
/// placeholder keeps its foreground color, because that color holds the id of its image.
pub fn lay_backdrop(buffer: &mut Buffer, style: Style) {
    let image = Style { fg: None, ..style };
    for cell in &mut buffer.content {
        if cell.symbol().starts_with(PLACEHOLDER) {
            cell.set_style(image);
        } else {
            cell.set_style(style);
        }
    }
}
