//! The entry view: the content of the modal that shows the help and the palette. It holds one
//! list of the entries of the registry in two layouts, a filter, a selection and the argument
//! step of the palette.

use mu_config::KeyContext;
use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use crate::keymap::{Chord, Keymap};
use crate::modal::ModalMove;
use crate::pane::page_step;
use crate::registry::{EntryId, Group};

/// The spaces after the name column and after the keys column.
const GAP: usize = 2;

/// The rows of the detail area: a rule, then two rows of the keys and the description.
pub const DETAIL_ROWS: usize = 3;

/// The layout of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// Each entry under the heading of its group. Enter runs nothing.
    Help,
    /// One flat list of the entries that run outside a modal. Enter runs the selected entry.
    Palette,
}

/// One row of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    /// The heading of a group.
    Heading(Group),
    /// An entry, with the places of the characters of `<name> <description>` that match the
    /// filter.
    Entry {
        /// The entry.
        id: EntryId,
        /// The matched places, in order, by character.
        matched: Vec<u32>,
    },
    /// A value of the argument step, with the places of its characters that match the input.
    Value {
        /// The value.
        text: String,
        /// The matched places, in order, by character.
        matched: Vec<u32>,
    },
    /// The row of an empty result.
    NoMatch,
}

impl Row {
    /// Whether the selection can be on the row.
    const fn selectable(&self) -> bool {
        matches!(self, Self::Entry { .. } | Self::Value { .. })
    }
}

/// The argument step of an entry of the palette.
#[derive(Clone, Debug)]
pub struct ArgStep {
    entry: EntryId,
    input: String,
    values: Vec<String>,
    rows: Vec<Row>,
    selected: Option<usize>,
}

/// What Enter asks the client to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Run {
    /// Nothing.
    Nothing,
    /// Open the argument step of the entry, with the values of its argument.
    Step(EntryId),
    /// Close the view, then run the entry with the argument.
    Entry(EntryId, Option<String>),
}

/// The text of the keys of each entry, and the widths of the columns of the help layout.
#[derive(Clone, Debug)]
struct Columns {
    keys: Vec<String>,
    name: usize,
    key: usize,
}

/// The styles of the parts of the view.
#[derive(Clone, Copy, Debug, Default)]
pub struct Styles {
    /// A heading.
    pub heading: Style,
    /// The keys of an entry.
    pub key: Style,
    /// A matched character, added to the style of its cell.
    pub matched: Style,
    /// The hint of an empty filter.
    pub filter: Style,
}

/// The state of the entry view.
#[derive(Clone, Debug)]
pub struct EntryView {
    layout: Layout,
    filter: String,
    rows: Vec<Row>,
    selected: Option<usize>,
    step: Option<ArgStep>,
    columns: Columns,
}

impl EntryView {
    /// The view in `layout` with an empty filter. The keys of a modal entry come from `modal`,
    /// and the keys of each other entry from `panes`.
    #[must_use]
    pub fn new(layout: Layout, panes: &Keymap, modal: &Keymap) -> Self {
        let keys: Vec<String> = EntryId::all()
            .map(|id| {
                let keymap = if is_modal(id) { modal } else { panes };
                keymap
                    .keys_of(id)
                    .into_iter()
                    .filter_map(Chord::name)
                    .map(|name| name.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .collect();
        let name = EntryId::all()
            .map(|id| name_text(id).width())
            .max()
            .unwrap_or(0);
        let key = keys.iter().map(|text| text.width()).max().unwrap_or(0);
        let mut view = Self {
            layout,
            filter: String::new(),
            rows: Vec::new(),
            selected: None,
            step: None,
            columns: Columns { keys, name, key },
        };
        view.build();
        view
    }

    /// The layout.
    #[must_use]
    pub const fn layout(&self) -> Layout {
        self.layout
    }

    /// The title: `Help`, `Commands`, or the name of the entry of the argument step.
    #[must_use]
    pub fn title(&self) -> &'static str {
        match (&self.step, self.layout) {
            (Some(step), _) => step.entry.entry().name,
            (None, Layout::Help) => "Help",
            (None, Layout::Palette) => "Commands",
        }
    }

    /// The text of the filter row: the input of the argument step, or the filter of the list.
    #[must_use]
    pub fn filter(&self) -> &str {
        self.step.as_ref().map_or(&self.filter, |step| &step.input)
    }

    /// The rows of the list, or of the argument step.
    #[must_use]
    pub fn rows(&self) -> &[Row] {
        self.step.as_ref().map_or(&self.rows, |step| &step.rows)
    }

    /// The place of the selected row.
    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        self.step
            .as_ref()
            .map_or(self.selected, |step| step.selected)
    }

    /// Whether the argument step is open.
    #[must_use]
    pub const fn in_step(&self) -> bool {
        self.step.is_some()
    }

    /// The text of each row, as the view draws it.
    #[must_use]
    pub fn texts(&self) -> Vec<String> {
        self.rows()
            .iter()
            .map(|row| self.line(row, &Styles::default()).to_string())
            .collect()
    }

    /// The text of the selected row.
    #[must_use]
    pub fn selected_text(&self) -> Option<String> {
        let row = self.rows().get(self.selected()?)?;
        Some(self.line(row, &Styles::default()).to_string())
    }

    /// The columns and the rows of the full help layout, its filter row and its detail area:
    /// the size of the content of the view.
    #[must_use]
    pub fn full_size(&self) -> (usize, usize) {
        let rows = help_rows();
        let width = rows
            .iter()
            .map(|row| self.row_line(row, &Styles::default(), true).width())
            .max()
            .unwrap_or(0);
        (width, rows.len() + 1 + DETAIL_ROWS)
    }

    /// Switches to `layout`, and keeps the filter. In the argument step, leaves the step first.
    pub fn set_layout(&mut self, layout: Layout) {
        self.step = None;
        self.layout = layout;
        self.build();
    }

    /// Leaves the argument step. The list keeps its filter and its selection. With no step, it
    /// does nothing and gives `false`.
    pub fn leave_step(&mut self) -> bool {
        self.step.take().is_some()
    }

    /// Opens the argument step of `entry`, with `values` as its list.
    pub fn open_step(&mut self, entry: EntryId, values: Vec<String>) {
        let mut step = ArgStep {
            entry,
            input: String::new(),
            values,
            rows: Vec::new(),
            selected: None,
        };
        step.build();
        self.step = Some(step);
    }

    /// Adds `text` to the end of the filter, or of the input of the argument step.
    pub fn type_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if let Some(step) = self.step.as_mut() {
            step.input.push_str(text);
            step.build();
        } else {
            self.filter.push_str(text);
            self.build();
        }
    }

    /// Removes the last character of the filter, or of the input of the argument step. An
    /// empty text stays as it is.
    pub fn erase(&mut self) {
        let text = match self.step.as_mut() {
            Some(step) => &mut step.input,
            None => &mut self.filter,
        };
        let Some((at, _)) = text.grapheme_indices(true).next_back() else {
            return;
        };
        text.truncate(at);
        match self.step.as_mut() {
            Some(step) => step.build(),
            None => self.build(),
        }
    }

    /// Moves the selection by `step`, over the rows that it can be on. `rows` is the count of
    /// rows in view, for a page.
    pub fn move_selection(&mut self, step: ModalMove, rows: usize) {
        let (list, selected) = match self.step.as_mut() {
            Some(arg) => (&arg.rows, &mut arg.selected),
            None => (&self.rows, &mut self.selected),
        };
        let places: Vec<usize> = list
            .iter()
            .enumerate()
            .filter(|(_, row)| row.selectable())
            .map(|(place, _)| place)
            .collect();
        let Some(end) = places.len().checked_sub(1) else {
            return;
        };
        let Some(now) = selected.and_then(|at| places.iter().position(|&place| place == at)) else {
            // Only the argument step has no selection: a move forward selects the first value,
            // and a move back the last.
            let forward = match step {
                ModalMove::Lines(count) | ModalMove::Pages(count) => count > 0,
                ModalMove::Top => true,
                ModalMove::Bottom => false,
            };
            *selected = Some(places[if forward { 0 } else { end }]);
            return;
        };
        let by = |count: i32, size: usize| {
            let size = isize::try_from(size).unwrap_or(isize::MAX);
            isize::try_from(count)
                .unwrap_or(isize::MAX)
                .saturating_mul(size)
        };
        let delta = match step {
            ModalMove::Lines(count) => by(count, 1),
            ModalMove::Pages(count) => by(count, page_step(rows)),
            ModalMove::Top => isize::MIN,
            ModalMove::Bottom => isize::MAX,
        };
        let next = if delta < 0 {
            now.saturating_sub(delta.unsigned_abs())
        } else {
            now.saturating_add(delta.unsigned_abs()).min(end)
        };
        *selected = Some(places[next]);
    }

    /// What Enter asks for. The help asks for nothing. In the palette, an entry with an argument
    /// asks for its step, and each other entry asks to run. In the step, the selected value or
    /// the text runs the entry. An empty input runs an entry with an optional argument with no
    /// argument, and asks for nothing for a required argument.
    #[must_use]
    pub fn run(&self) -> Run {
        if let Some(step) = &self.step {
            let value = step
                .selected
                .and_then(|at| step.rows.get(at))
                .and_then(|row| match row {
                    Row::Value { text, .. } => Some(text.clone()),
                    _ => None,
                });
            let arg = value.or_else(|| (!step.input.is_empty()).then(|| step.input.clone()));
            let required = step.entry.entry().arg.is_some_and(|arg| arg.required);
            return match arg {
                None if required => Run::Nothing,
                arg => Run::Entry(step.entry, arg),
            };
        }
        if self.layout == Layout::Help {
            return Run::Nothing;
        }
        match self.selected.and_then(|at| self.rows.get(at)) {
            Some(Row::Entry { id, .. }) if id.entry().arg.is_some() => Run::Step(*id),
            Some(Row::Entry { id, .. }) => Run::Entry(*id, None),
            _ => Run::Nothing,
        }
    }

    /// The line of the filter row: `> ` and the filter, or `> ` and the hint of an empty
    /// filter in `filter`.
    #[must_use]
    pub fn filter_line(&self, styles: &Styles) -> Line<'static> {
        let text = self.filter();
        if text.is_empty() {
            Line::from(vec![
                Span::raw("> "),
                Span::styled("type to filter", styles.filter),
            ])
        } else {
            Line::from(format!("> {text}"))
        }
    }

    /// The line of `row`. A row of an entry in the help has three columns: the name and the
    /// argument, the keys, and the description. In the palette it has no keys column.
    #[must_use]
    pub fn line(&self, row: &Row, styles: &Styles) -> Line<'static> {
        self.row_line(row, styles, self.layout == Layout::Help)
    }

    /// The line of the detail area: the keys of the selected entry, or `no key`, then ` · ` and
    /// its full description. In the argument step it is the entry of the step. With no entry
    /// selected, it is empty.
    #[must_use]
    pub fn detail(&self, styles: &Styles) -> Line<'static> {
        let id = match &self.step {
            Some(step) => Some(step.entry),
            None => match self.selected.and_then(|at| self.rows.get(at)) {
                Some(Row::Entry { id, .. }) => Some(*id),
                _ => None,
            },
        };
        let Some(id) = id else {
            return Line::default();
        };
        let keys = &self.columns.keys[id.index()];
        let keys = if keys.is_empty() { "no key" } else { keys };
        Line::from(vec![
            Span::styled(keys.to_owned(), styles.key),
            Span::raw(" · "),
            Span::raw(id.entry().description),
        ])
    }

    /// The line of `row`, with the keys column if `with_keys`.
    fn row_line(&self, row: &Row, styles: &Styles, with_keys: bool) -> Line<'static> {
        match row {
            Row::Heading(group) => Line::styled(group.heading(), styles.heading),
            Row::NoMatch => Line::from("no match"),
            Row::Value { text, matched } => Line::from(marked(text, 0, matched, styles.matched)),
            Row::Entry { id, matched } => {
                let entry = id.entry();
                let name_chars = entry.name.chars().count();
                let mut spans = marked(entry.name, 0, matched, styles.matched);
                let name = name_text(*id);
                spans.push(Span::raw(arg_text(*id)));
                spans.push(Span::raw(pad(&name, self.columns.name + GAP)));
                if with_keys {
                    let keys = &self.columns.keys[id.index()];
                    spans.push(Span::styled(keys.clone(), styles.key));
                    spans.push(Span::raw(pad(keys, self.columns.key + GAP)));
                }
                let start = u32::try_from(name_chars + 1).unwrap_or(u32::MAX);
                spans.extend(marked(entry.description, start, matched, styles.matched));
                Line::from(spans)
            }
        }
    }

    /// Builds the rows of the list again, and selects the first row of an entry.
    fn build(&mut self) {
        let palette = self.layout == Layout::Palette;
        let ids: Vec<EntryId> = EntryId::all()
            .filter(|id| !(palette && is_modal(*id)))
            .collect();
        self.rows = if self.filter.is_empty() {
            if palette {
                ids.into_iter()
                    .map(|id| Row::Entry {
                        id,
                        matched: Vec::new(),
                    })
                    .collect()
            } else {
                help_rows()
            }
        } else {
            let ranked = rank_entries(&self.filter, &ids);
            if ranked.is_empty() {
                vec![Row::NoMatch]
            } else {
                ranked
                    .into_iter()
                    .map(|(place, matched)| Row::Entry {
                        id: ids[place],
                        matched,
                    })
                    .collect()
            }
        };
        self.selected = self.rows.iter().position(Row::selectable);
    }
}

impl ArgStep {
    /// Builds the rows again. With an empty input the list holds every value and nothing is
    /// selected. With text, it holds the values that match, and the first one is selected.
    fn build(&mut self) {
        if self.input.is_empty() {
            self.rows = self
                .values
                .iter()
                .map(|text| Row::Value {
                    text: text.clone(),
                    matched: Vec::new(),
                })
                .collect();
            self.selected = None;
            return;
        }
        let ranked = rank(&self.input, self.values.iter().map(String::as_str));
        self.rows = if ranked.is_empty() && !self.values.is_empty() {
            vec![Row::NoMatch]
        } else {
            ranked
                .into_iter()
                .map(|(place, matched)| Row::Value {
                    text: self.values[place].clone(),
                    matched,
                })
                .collect()
        };
        self.selected = self.rows.iter().position(Row::selectable);
    }
}

/// The places of `texts` that match `filter`, best first, each with the places of its matched
/// characters. Places with the same score keep their order. The match ignores case, unless the
/// filter holds an uppercase letter.
#[must_use]
pub fn rank<'a>(filter: &str, texts: impl IntoIterator<Item = &'a str>) -> Vec<(usize, Vec<u32>)> {
    ranked_by(
        &Pattern::parse(filter, CaseMatching::Smart, Normalization::Smart),
        texts,
    )
}

/// The places of `texts` that `pattern` matches, best first, each with its matched places in
/// order. Places with the same score keep their order.
fn ranked_by<'a>(
    pattern: &Pattern,
    texts: impl IntoIterator<Item = &'a str>,
) -> Vec<(usize, Vec<u32>)> {
    let mut matcher = Matcher::new(Config::DEFAULT);
    let mut buf = Vec::new();
    let mut found: Vec<(usize, u32, Vec<u32>)> = Vec::new();
    for (place, text) in texts.into_iter().enumerate() {
        let mut indices = Vec::new();
        if let Some(score) =
            pattern.indices(Utf32Str::new(text, &mut buf), &mut matcher, &mut indices)
        {
            indices.sort_unstable();
            indices.dedup();
            found.push((place, score, indices));
        }
    }
    found.sort_by_key(|(_, score, _)| std::cmp::Reverse(*score));
    found
        .into_iter()
        .map(|(place, _, indices)| (place, indices))
        .collect()
}

/// The places of `ids` that match `filter`, with their matched places in `<name>
/// <description>`, in four tiers: the name holds the filter as a substring, with the prefixes
/// first; the name is a fuzzy match; the description holds the filter as a substring; the
/// description is a fuzzy match. An entry is in its first tier only. Inside a tier the score of
/// the match orders the entries, and the order of `ids` breaks a tie.
fn rank_entries(filter: &str, ids: &[EntryId]) -> Vec<(usize, Vec<u32>)> {
    let exact = Pattern::new(
        filter,
        CaseMatching::Smart,
        Normalization::Smart,
        AtomKind::Substring,
    );
    let fuzzy = Pattern::parse(filter, CaseMatching::Smart, Normalization::Smart);
    let names: Vec<&str> = ids.iter().map(|id| id.entry().name).collect();
    let texts: Vec<String> = ids.iter().map(|id| search_text(*id)).collect();
    let mut by_name = ranked_by(&exact, names.iter().copied());
    // A substring match from place 0 is a prefix. The sort is stable, so each part keeps the
    // order of the score.
    by_name.sort_by_key(|(_, matched)| matched.first() != Some(&0));
    let mut ranked = by_name;
    for (pattern, on_names) in [(&fuzzy, true), (&exact, false), (&fuzzy, false)] {
        let found = if on_names {
            ranked_by(pattern, names.iter().copied())
        } else {
            ranked_by(pattern, texts.iter().map(String::as_str))
        };
        let taken: Vec<usize> = ranked.iter().map(|(place, _)| *place).collect();
        ranked.extend(
            found
                .into_iter()
                .filter(|(place, _)| !taken.contains(place)),
        );
    }
    ranked
}

/// Whether `id` is a modal entry: one that runs only in a modal.
fn is_modal(id: EntryId) -> bool {
    !id.entry().runs_in(KeyContext::Panes)
}

/// The rows of the help layout with an empty filter: each group under its heading.
fn help_rows() -> Vec<Row> {
    let mut rows = Vec::new();
    for group in Group::ALL {
        rows.push(Row::Heading(group));
        rows.extend(
            EntryId::all()
                .filter(|id| id.entry().group == group)
                .map(|id| Row::Entry {
                    id,
                    matched: Vec::new(),
                }),
        );
    }
    rows
}

/// The text that the filter matches for `id`: its name, a space and its description.
fn search_text(id: EntryId) -> String {
    let entry = id.entry();
    format!("{} {}", entry.name, entry.description)
}

/// The text of the argument of `id`: ` <word>` for a required argument, ` [word]` for an
/// optional one, and nothing for none.
fn arg_text(id: EntryId) -> String {
    match id.entry().arg {
        None => String::new(),
        Some(arg) if arg.required => format!(" <{}>", arg.kind.word()),
        Some(arg) => format!(" [{}]", arg.kind.word()),
    }
}

/// The name of `id` and the text of its argument.
fn name_text(id: EntryId) -> String {
    format!("{}{}", id.entry().name, arg_text(id))
}

/// The spaces that bring `text` to the width `width`, and at least one.
fn pad(text: &str, width: usize) -> String {
    " ".repeat(width.saturating_sub(text.width()).max(1))
}

/// The spans of `text`, whose first character is at the place `start` of the matched text. The
/// characters at the places of `matched` take `style` on top of their own.
fn marked(text: &str, start: u32, matched: &[u32], style: Style) -> Vec<Span<'static>> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut run = String::new();
    let mut run_on = false;
    for (place, c) in (start..).zip(text.chars()) {
        let on = matched.binary_search(&place).is_ok();
        if on != run_on && !run.is_empty() {
            spans.push(span(std::mem::take(&mut run), run_on, style));
        }
        run_on = on;
        run.push(c);
    }
    if !run.is_empty() {
        spans.push(span(run, run_on, style));
    }
    spans
}

fn span(text: String, on: bool, style: Style) -> Span<'static> {
    if on {
        Span::styled(text, style)
    } else {
        Span::raw(text)
    }
}
