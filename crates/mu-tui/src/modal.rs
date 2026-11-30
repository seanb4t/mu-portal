//! The modal: one box that the client draws over its panes. It is chrome, not a block of the
//! layout, so no pane moves for it. While it is open, the keys go to its own key context.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use crate::entry_view::{DETAIL_ROWS, EntryView, Row};
use crate::text::PLACEHOLDER;

/// The columns that a modal leaves free on the left and on the right of the screen.
const MARGIN_X: u16 = 2;
/// The rows that a modal leaves free above and below it.
const MARGIN_Y: u16 = 1;
/// The columns of a modal around its content: the frame and one column of padding on each side.
const CHROME_X: u16 = 4;
/// The rows of a modal around its content: the frame above and below.
const CHROME_Y: u16 = 2;

/// What a modal shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalKind {
    /// The entry view: the help or the list of commands.
    Entries,
}

/// A move of the selection of a modal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalMove {
    /// By this many rows: back for a negative count, forward for a positive one.
    Lines(i32),
    /// By this many pages. A page is the rows in view less one, and at least one row.
    Pages(i32),
    /// To the first row.
    Top,
    /// To the last row.
    Bottom,
}

/// The open modal: the entry view, the row of the list on its first row, and the size of its
/// content.
#[derive(Clone, Debug)]
pub struct Modal {
    pub(crate) view: EntryView,
    pub(crate) offset: usize,
    width: usize,
    height: usize,
}

impl Modal {
    /// The modal of `view`, at its first row. Its size is the size of the full help layout, the
    /// filter row and the detail area, so a later filter does not change it.
    #[must_use]
    pub fn new(view: EntryView) -> Self {
        let (width, height) = view.full_size();
        Self {
            view,
            offset: 0,
            width,
            height,
        }
    }

    /// What the modal shows.
    #[must_use]
    pub const fn kind(&self) -> ModalKind {
        ModalKind::Entries
    }

    /// The title, on the top row of the frame.
    #[must_use]
    pub fn title(&self) -> &str {
        self.view.title()
    }

    /// The entry view.
    #[must_use]
    pub const fn view(&self) -> &EntryView {
        &self.view
    }

    /// The place of the row of the list on the first row under the filter row, from 0.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// The box of the frame on a screen of `screen`: the size of the content, inside the
    /// margin, in the center.
    #[must_use]
    pub fn area(&self, screen: Rect) -> Rect {
        let wanted_width = u16::try_from(self.width)
            .unwrap_or(u16::MAX)
            .saturating_add(CHROME_X);
        let wanted_height = u16::try_from(self.height)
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

    /// The rows of the detail area on a screen of `screen`. A box with fewer than 2 rows of the
    /// list beside it has none.
    #[must_use]
    pub fn detail_rows(&self, screen: Rect) -> usize {
        let inner = usize::from(self.area(screen).height.saturating_sub(CHROME_Y));
        if inner >= 1 + DETAIL_ROWS + 2 {
            DETAIL_ROWS
        } else {
            0
        }
    }

    /// The rows of the list that the modal shows on a screen of `screen`: the rows inside the
    /// frame less the filter row and the detail area, and at least 1.
    #[must_use]
    pub fn rows_in_view(&self, screen: Rect) -> usize {
        let inner = usize::from(self.area(screen).height.saturating_sub(CHROME_Y));
        inner.saturating_sub(1 + self.detail_rows(screen)).max(1)
    }

    /// Moves the offset by the fewest rows that bring the selected row into `rows` rows, then
    /// keeps it in the range from 0 to the last offset.
    pub(crate) fn fit(&mut self, rows: usize) {
        if let Some(selected) = self.view.selected() {
            if selected < self.offset {
                // The heading of a group shows with its first entry, if two rows fit.
                let heading = selected.checked_sub(1).filter(|&above| {
                    rows > 1 && matches!(self.view.rows()[above], Row::Heading(_))
                });
                self.offset = heading.unwrap_or(selected);
            } else if selected >= self.offset + rows {
                self.offset = selected + 1 - rows;
            }
        }
        self.offset = self.offset.min(self.view.rows().len().saturating_sub(rows));
    }

    /// Moves the selection by `step` with `rows` rows in view, and the offset with it.
    pub(crate) fn move_selection(&mut self, step: ModalMove, rows: usize) {
        self.view.move_selection(step, rows);
        self.fit(rows);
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
