//! The modal: one box that the client draws over its panes. It is chrome, not a block of the
//! layout, so no pane moves for it. While it is open, the keys go to its own key context.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use crate::completion::Menu;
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
    /// The completion menu above or below the editor.
    Completion,
}

/// The content of a modal.
#[derive(Clone, Debug)]
enum Content {
    /// The entry view.
    Entries(EntryView),
    /// The completion menu.
    Completion(Menu),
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

/// The open modal: its content, the row of the list on its first row, and the size of the
/// entry view.
#[derive(Clone, Debug)]
pub struct Modal {
    content: Content,
    offset: usize,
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
            content: Content::Entries(view),
            offset: 0,
            width,
            height,
        }
    }

    /// The modal of the completion menu `menu`, at its first row.
    #[must_use]
    pub const fn completion(menu: Menu) -> Self {
        Self {
            content: Content::Completion(menu),
            offset: 0,
            width: 0,
            height: 0,
        }
    }

    /// What the modal shows.
    #[must_use]
    pub const fn kind(&self) -> ModalKind {
        match self.content {
            Content::Entries(_) => ModalKind::Entries,
            Content::Completion(_) => ModalKind::Completion,
        }
    }

    /// The title, on the top row of the frame.
    #[must_use]
    pub fn title(&self) -> &str {
        match &self.content {
            Content::Entries(view) => view.title(),
            Content::Completion(menu) => menu.title(),
        }
    }

    /// The entry view, if the modal shows one.
    #[must_use]
    pub const fn view(&self) -> Option<&EntryView> {
        match &self.content {
            Content::Entries(view) => Some(view),
            Content::Completion(_) => None,
        }
    }

    /// The entry view, to change.
    pub(crate) const fn view_mut(&mut self) -> Option<&mut EntryView> {
        match &mut self.content {
            Content::Entries(view) => Some(view),
            Content::Completion(_) => None,
        }
    }

    /// The completion menu, if the modal shows one.
    #[must_use]
    pub const fn menu(&self) -> Option<&Menu> {
        match &self.content {
            Content::Completion(menu) => Some(menu),
            Content::Entries(_) => None,
        }
    }

    /// The completion menu, to change.
    pub(crate) const fn menu_mut(&mut self) -> Option<&mut Menu> {
        match &mut self.content {
            Content::Completion(menu) => Some(menu),
            Content::Entries(_) => None,
        }
    }

    /// Shows the first row of the list on the first row of the box.
    pub(crate) const fn scroll_to_top(&mut self) {
        self.offset = 0;
    }

    /// The count of the rows of the list.
    fn row_count(&self) -> usize {
        match &self.content {
            Content::Entries(view) => view.rows().len(),
            Content::Completion(menu) => menu.rows().len(),
        }
    }

    /// The place of the selected row of the list.
    fn selected(&self) -> Option<usize> {
        match &self.content {
            Content::Entries(view) => view.selected(),
            Content::Completion(menu) => menu.selected(),
        }
    }

    /// The place of the row of the list on the first row under the filter row, from 0.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// The box of the frame on a screen of `screen`. The entry view takes the size of its
    /// content, inside the margin, in the center. The completion menu sits above or below its
    /// editor. An open menu always has room, because `view` closes a menu with none. In a
    /// release build, a menu with no room has an empty box.
    #[must_use]
    pub fn area(&self, screen: Rect) -> Rect {
        if let Content::Completion(menu) = &self.content {
            let area = menu_area(menu, screen);
            debug_assert!(area.is_some(), "an open completion menu has room");
            return area.unwrap_or_default();
        }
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

    /// Whether the modal has room on a screen of `screen`. Only a completion menu can have none:
    /// the screen has under 3 columns, or its frame and one row fit neither above nor below its
    /// editor.
    #[must_use]
    pub fn has_room(&self, screen: Rect) -> bool {
        match &self.content {
            Content::Completion(menu) => menu_area(menu, screen).is_some(),
            Content::Entries(_) => true,
        }
    }

    /// The rows of the detail area on a screen of `screen`. A box with fewer than 2 rows of the
    /// list beside it has none.
    #[must_use]
    pub fn detail_rows(&self, screen: Rect) -> usize {
        if self.kind() == ModalKind::Completion {
            return 0;
        }
        let inner = usize::from(self.area(screen).height.saturating_sub(CHROME_Y));
        if inner >= 1 + DETAIL_ROWS + 2 {
            DETAIL_ROWS
        } else {
            0
        }
    }

    /// The rows of the list that the modal shows on a screen of `screen`: the rows inside the
    /// frame less the filter row and the detail area, and at least 1. The completion menu has no
    /// filter row and no detail area.
    #[must_use]
    pub fn rows_in_view(&self, screen: Rect) -> usize {
        let inner = usize::from(self.area(screen).height.saturating_sub(CHROME_Y));
        if self.kind() == ModalKind::Completion {
            return inner.max(1);
        }
        inner.saturating_sub(1 + self.detail_rows(screen)).max(1)
    }

    /// Moves the offset by the fewest rows that bring the selected row into `rows` rows, then
    /// keeps it in the range from 0 to the last offset.
    pub(crate) fn fit(&mut self, rows: usize) {
        if let Some(selected) = self.selected() {
            if selected < self.offset {
                // The heading of a group shows with its first entry, if two rows fit.
                let heading = selected.checked_sub(1).filter(|&above| {
                    rows > 1
                        && self
                            .view()
                            .is_some_and(|view| matches!(view.rows()[above], Row::Heading(_)))
                });
                self.offset = heading.unwrap_or(selected);
            } else if selected >= self.offset + rows {
                self.offset = selected + 1 - rows;
            }
        }
        self.offset = self.offset.min(self.row_count().saturating_sub(rows));
    }

    /// Moves the selection by `step` with `rows` rows in view, and the offset with it.
    pub(crate) fn move_selection(&mut self, step: ModalMove, rows: usize) {
        match &mut self.content {
            Content::Entries(view) => view.move_selection(step, rows),
            Content::Completion(menu) => menu.move_selection(step, rows),
        }
        self.fit(rows);
    }
}

/// The box of the completion menu on a screen of `screen`, or none with no room. The menu needs
/// 3 columns and the rows of its frame and one row. Above the editor, the bottom row of the frame
/// is the row above `anchor.above`, and the box stops at the first row of the screen. With no
/// room there, the top row of the frame is `anchor.below`, and the box stops at the last row of
/// the screen. The box is at most the width of the screen and moves left to stay on it.
fn menu_area(menu: &Menu, screen: Rect) -> Option<Rect> {
    const LEAST_WIDTH: u16 = 3;
    const LEAST_HEIGHT: u16 = CHROME_Y + 1;
    if screen.width < LEAST_WIDTH {
        return None;
    }
    let (columns, rows) = menu.size();
    let anchor = menu.anchor();
    let width = u16::try_from(columns)
        .unwrap_or(u16::MAX)
        .saturating_add(CHROME_X)
        .min(screen.width);
    let wanted = u16::try_from(rows)
        .unwrap_or(u16::MAX)
        .saturating_add(CHROME_Y);
    let x = anchor.x.min(screen.right() - width).max(screen.x);
    let above = anchor.above.clamp(screen.y, screen.bottom());
    if above - screen.y >= LEAST_HEIGHT {
        let height = wanted.min(above - screen.y);
        return Some(Rect::new(x, above - height, width, height));
    }
    let below = anchor.below.clamp(screen.y, screen.bottom());
    (screen.bottom() - below >= LEAST_HEIGHT).then(|| {
        let height = wanted.min(screen.bottom() - below);
        Rect::new(x, below, width, height)
    })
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
