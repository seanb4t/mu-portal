//! Completion of a command: the matches of the word under the cursor, and the edit that puts a
//! match in place of the word.

use std::ops::Range;

use crate::command::{self, WordKind};
use crate::entry_view::rank_words;
use crate::model::Model;
use crate::registry::{EntryId, candidates};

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
