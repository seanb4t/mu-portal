//! Completion of a command: the matches of the word under the cursor, and the edit that puts a
//! match in place of the word.

use std::ops::Range;
use std::time::Duration;

use ratatui_textarea::CursorMove;

use crate::command::{self, WordKind};
use crate::entry_view::rank_words;
use crate::model::Model;
use crate::registry::{EntryId, candidates};

/// The pause after the last change of the editor before the ghost text shows.
pub const GHOST_DELAY: Duration = Duration::from_millis(250);

/// The least count of characters in the word that the ghost text needs.
const GHOST_WORD: usize = 2;

/// The completion state of the editor with the input focus.
#[derive(Clone, Debug, Default)]
pub struct Completion {
    /// The count of the changes of the editor. A ghost wait of an older change shows nothing.
    pub(crate) generation: u64,
    /// The ranked matches that the ghost text shows.
    pub(crate) matches: Option<Matches>,
    /// The index of the match that the ghost text shows.
    pub(crate) shown: usize,
    /// The count of the history steps of the last completion, which one undo takes back.
    pub(crate) steps: usize,
    /// The count of the history steps that one redo puts back.
    pub(crate) redo: usize,
}

impl Completion {
    /// The ghost text: the rest of the shown match if it starts with the word, else an arrow and
    /// the match. `None` with no match, or with an empty rest.
    #[must_use]
    pub fn ghost(&self) -> Option<String> {
        let matches = self.matches.as_ref()?;
        let text = matches.texts.get(self.shown)?;
        let ghost = text
            .strip_prefix(matches.word.as_str())
            .map_or_else(|| format!(" \u{2192} {text}"), str::to_owned);
        (!ghost.is_empty()).then_some(ghost)
    }
}

/// The ranked matches of the word under the cursor of a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matches {
    /// The name or the argument.
    pub kind: WordKind,
    /// The bytes of the word in the text.
    pub range: Range<usize>,
    /// The text of the word.
    pub word: String,
    /// The matches, best first.
    pub texts: Vec<String>,
}

impl Matches {
    /// The text that puts match `index` in place of the word in `text`. After a name whose entry
    /// takes an argument, with no text after the word, it adds one space.
    #[must_use]
    pub fn replacement(&self, index: usize) -> Option<String> {
        let text = self.texts.get(index)?;
        let space = self.kind == WordKind::Name
            && EntryId::named(text).is_some_and(|id| id.entry().arg.is_some());
        Some(if space {
            format!("{text} ")
        } else {
            text.clone()
        })
    }
}

/// The entries that run as a command, in the order of the registry: no editing entry and no
/// modal entry.
pub fn command_entries() -> impl Iterator<Item = EntryId> {
    EntryId::all().filter(|id| {
        let entry = id.entry();
        !entry.edits && entry.runs_in(mu_config::KeyContext::Panes)
    })
}

/// The matches of the word under the byte `cursor` of `text`, or `None` if `text` is no command,
/// or its name is empty. A name matches the entries that run as a command. An argument matches
/// the values of the argument of the named entry. An empty argument matches each value, in the
/// order of the values.
#[must_use]
pub fn matches(model: &Model, text: &str, cursor: usize) -> Option<Matches> {
    let word = command::word(text, cursor)?;
    if word.name.is_empty() && word.kind == WordKind::Name && word.text.is_empty() {
        return None;
    }
    let values: Vec<String> = match word.kind {
        WordKind::Name => command_entries()
            .map(|id| id.entry().name.to_owned())
            .collect(),
        WordKind::Arg => command_entries()
            .find(|id| id.entry().name == word.name)
            .and_then(|id| id.entry().arg)
            .map_or_else(Vec::new, |arg| candidates(model, arg.kind)),
    };
    let texts = if word.text.is_empty() {
        values
    } else {
        let refs: Vec<&str> = values.iter().map(String::as_str).collect();
        rank_words(word.text, &refs)
            .into_iter()
            .map(|(place, _)| values[place].clone())
            .collect()
    };
    Some(Matches {
        kind: word.kind,
        range: word.range,
        word: word.text.to_owned(),
        texts,
    })
}

/// The text of the editor with the input focus and the byte of its cursor, if the text has one
/// line.
pub(crate) fn command_text(model: &mut Model) -> Option<(String, usize)> {
    let area = model.pose().textarea();
    let [line] = area.lines() else {
        return None;
    };
    let line = line.clone();
    let column = area.cursor().1;
    let cursor = line
        .char_indices()
        .nth(column)
        .map_or(line.len(), |(at, _)| at);
    Some((line, cursor))
}

/// The matches of the editor with the input focus, with its cursor at the end of a command of one
/// line and at least `least` characters in the word.
fn matches_at_end(model: &mut Model, least: usize) -> Option<Matches> {
    let (text, cursor) = command_text(model)?;
    if cursor != text.len() {
        return None;
    }
    matches(model, &text, cursor).filter(|found| found.word.chars().count() >= least)
}

/// Whether a ghost wait can show a match: a command of one line with the cursor at its end and
/// a word of at least 2 characters.
pub(crate) fn wants_ghost(model: &mut Model) -> bool {
    matches_at_end(model, GHOST_WORD).is_some_and(|found| !found.texts.is_empty())
}

/// Shows the best match as the ghost text, if the editor did not change since the wait of
/// `generation` started.
pub(crate) fn show_ghost(model: &mut Model, generation: u64) {
    if model.completion.generation != generation {
        return;
    }
    model.completion.matches = matches_at_end(model, GHOST_WORD);
    model.completion.shown = 0;
}

/// Shows the next match as the ghost text, at once. With no match held, ranks the word first,
/// with no least length. After the last match, shows the first again.
pub(crate) fn show_next(model: &mut Model) {
    if model.completion.matches.is_none() {
        model.completion.matches = matches_at_end(model, 0);
        model.completion.shown = 0;
    }
    if let Some(matches) = &model.completion.matches
        && !matches.texts.is_empty()
    {
        model.completion.shown = (model.completion.shown + 1) % matches.texts.len();
    }
}

/// Puts the shown match, or else the best match, in place of the word under the cursor. Returns
/// `false` if the text is no command or its name is empty, so the key goes to the editor.
pub(crate) fn complete(model: &mut Model) -> bool {
    let Some((text, cursor)) = command_text(model) else {
        return false;
    };
    let held = model.completion.matches.take();
    let shown = std::mem::take(&mut model.completion.shown);
    let (found, index) = match held {
        Some(held) => (held, shown),
        None => match matches(model, &text, cursor) {
            Some(found) => (found, 0),
            None => return false,
        },
    };
    let Some(replacement) = found.replacement(index) else {
        return true;
    };
    let area = model.pose().textarea();
    let column = |byte: usize| text[..byte].chars().count();
    let steps = match replacement.strip_prefix(found.word.as_str()) {
        Some(rest) if cursor == found.range.end => {
            area.insert_str(rest);
            1
        }
        _ => {
            area.move_cursor(CursorMove::Jump(0, to_u16(column(found.range.start))));
            area.start_selection();
            area.move_cursor(CursorMove::Jump(0, to_u16(column(found.range.end))));
            area.insert_str(replacement);
            2
        }
    };
    model.completion.generation += 1;
    model.completion.steps = steps;
    model.completion.redo = 0;
    true
}

/// `value` as a `u16`, or the largest `u16`.
fn to_u16(value: usize) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

/// The argument hint of the editor with the input focus: the byte after the name, and the text
/// of the argument and the description of the named entry. `None` unless the text is one line
/// with a whole name of an entry that runs as a command, no argument, and the cursor at the end.
#[must_use]
pub fn hint(text: &str, cursor: usize) -> Option<(usize, String)> {
    if cursor != text.len() {
        return None;
    }
    let word = command::word(text, cursor)?;
    if word.kind == WordKind::Arg && !word.text.is_empty() {
        return None;
    }
    let id = command_entries().find(|id| id.entry().name == word.name)?;
    let entry = id.entry();
    Some((
        1 + word.name.len(),
        format!("{}  {}", crate::entry_view::arg_text(id), entry.description),
    ))
}
