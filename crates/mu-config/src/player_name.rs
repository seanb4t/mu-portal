//! The names of players: the form of a name, and the list of names in a typed line, such as
//! `Bob, Jo Ann` in `page Bob, Jo Ann=hi`.

use std::fmt;
use std::ops::Range;

/// The most characters of a [`PlayerName`].
pub const PLAYER_NAME_MAX: usize = 64;

/// Whether `byte` is a space between names. The module `@mu/mux` takes the same bytes, so a
/// no-break space is part of a name.
#[must_use]
pub fn is_name_space(byte: u8) -> bool {
    byte == b' ' || (9..=13).contains(&byte)
}

/// The characters that no name holds, besides the control characters. The first three split or end
/// a list of names. A game can run a text with one of the others as code.
const NO_NAME: [char; 12] = [',', '=', '"', '[', ']', '(', ')', '{', '}', '%', '\\', ';'];

/// The part of `range` in `text` without the spaces around it.
fn trim(text: &str, range: Range<usize>) -> Range<usize> {
    let bytes = &text.as_bytes()[range.clone()];
    let Some(first) = bytes.iter().position(|byte| !is_name_space(*byte)) else {
        return range.start..range.start;
    };
    let last = bytes
        .iter()
        .rposition(|byte| !is_name_space(*byte))
        .unwrap_or(first);
    range.start + first..range.start + last + 1
}

/// The name of a player: 1 to [`PLAYER_NAME_MAX`] characters with no space around them, no control
/// character, and none of `,`, `=`, `"`, `[`, `]`, `(`, `)`, `{`, `}`, `%`, `\` and `;`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlayerName(String);

impl PlayerName {
    /// The name in `text` without the spaces around it, or none if it is no name.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let name = &text[trim(text, 0..text.len())];
        let good = (1..=PLAYER_NAME_MAX).contains(&name.chars().count())
            && !name.chars().any(|c| NO_NAME.contains(&c) || c.is_control());
        good.then(|| Self(name.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The text that two names share if they differ only in case.
    #[must_use]
    pub fn key(&self) -> String {
        self.0.to_lowercase()
    }
}

impl fmt::Display for PlayerName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The list of names of a line such as `page Bob, Ann=hi`: the text after the command word and
/// one space, up to the first `=` or the end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameList<'a> {
    line: &'a str,
    range: Range<usize>,
    closed: bool,
}

impl<'a> NameList<'a> {
    /// The list of names of `line`, or none if the line does not start with one of `commands` in
    /// any case and a space.
    #[must_use]
    pub fn parse<S: AsRef<str>>(line: &'a str, commands: &[S]) -> Option<Self> {
        let word = line.bytes().position(is_name_space)?;
        let typed = line[..word].to_lowercase();
        if !commands
            .iter()
            .any(|command| command.as_ref().to_lowercase() == typed)
        {
            return None;
        }
        let start = word + 1;
        let equals = line[start..].find('=');
        Some(Self {
            line,
            range: start..equals.map_or(line.len(), |at| start + at),
            closed: equals.is_some(),
        })
    }

    /// The place of the list in the line, in bytes.
    #[must_use]
    pub fn range(&self) -> Range<usize> {
        self.range.clone()
    }

    /// Whether a `=` ends the list. Without one, the text can be a message to the last person.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Whether the list holds a comma. In a list with a comma and no double quote, a space between
    /// two words is part of a name.
    #[must_use]
    pub fn has_comma(&self) -> bool {
        self.text().contains(',')
    }

    /// Whether the list holds a double quote.
    #[must_use]
    pub fn has_quote(&self) -> bool {
        self.text().contains('"')
    }

    fn text(&self) -> &'a str {
        &self.line[self.range.clone()]
    }

    /// The places of the parts of the list in the line, in bytes, with no space around a part
    /// and with no empty part.
    ///
    /// In a list with a double quote, each quoted text is one part, and spaces and commas split
    /// the rest. Otherwise commas split the list, or spaces if it holds no comma.
    #[must_use]
    pub fn parts(&self) -> Vec<Range<usize>> {
        let mut parts = Vec::new();
        if self.has_quote() {
            let mut at = self.range.start;
            for (index, text) in self.text().split('"').enumerate() {
                let range = at..at + text.len();
                at = range.end + 1;
                if index % 2 == 1 {
                    parts.push(trim(self.line, range));
                } else {
                    self.split(
                        range,
                        |byte| byte == b',' || is_name_space(byte),
                        &mut parts,
                    );
                }
            }
        } else if self.has_comma() {
            self.split(self.range(), |byte| byte == b',', &mut parts);
        } else {
            self.split(self.range(), is_name_space, &mut parts);
        }
        parts.retain(|part| !part.is_empty());
        parts
    }

    /// Adds the trimmed pieces of `range` between the bytes that `ends` takes.
    fn split(&self, range: Range<usize>, ends: fn(u8) -> bool, parts: &mut Vec<Range<usize>>) {
        let mut start = range.start;
        for at in range.clone() {
            if ends(self.line.as_bytes()[at]) {
                parts.push(trim(self.line, start..at));
                start = at + 1;
            }
        }
        parts.push(trim(self.line, start..range.end));
    }

    /// The parts of the list that are names.
    #[must_use]
    pub fn names(&self) -> Vec<PlayerName> {
        self.parts()
            .into_iter()
            .filter_map(|part| PlayerName::new(&self.line[part]))
            .collect()
    }

    /// The words of a list that only spaces split, with one space between them, as one name. None
    /// for a list with a comma or a double quote, and for a text that is no name.
    #[must_use]
    pub fn as_one_name(&self) -> Option<PlayerName> {
        if self.has_comma() || self.has_quote() {
            return None;
        }
        let words: Vec<&str> = self
            .parts()
            .into_iter()
            .map(|part| &self.line[part])
            .collect();
        PlayerName::new(&words.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const COMMANDS: [&str; 2] = ["page", "w"];

    fn names(line: &str) -> Option<Vec<String>> {
        NameList::parse(line, &COMMANDS).map(|list| {
            list.names()
                .iter()
                .map(|name| name.as_str().to_owned())
                .collect()
        })
    }

    #[test]
    fn lists_of_names() {
        for (line, expected) in [
            ("page Bob  Ann=hi", Some(vec!["Bob", "Ann"])),
            ("PAGE Jo Ann, Bob=hi", Some(vec!["Jo Ann", "Bob"])),
            ("w \"Jo Ann\" Bob=a=b", Some(vec!["Jo Ann", "Bob"])),
            (
                "w Bob,\"Jo Ann\",Al Bo=x",
                Some(vec!["Bob", "Jo Ann", "Al", "Bo"]),
            ),
            ("w \"Jo Ann=x", Some(vec!["Jo Ann"])),
            ("page Jo Ann,=hi", Some(vec!["Jo Ann"])),
            ("page Jo\u{a0}Ann Bob=hi", Some(vec!["Jo\u{a0}Ann", "Bob"])),
            ("page  , ,=hi", Some(vec![])),
            ("page =hi", Some(vec![])),
            ("page ", Some(vec![])),
            ("page", None),
            ("pages Bob=x", None),
            ("page/noeval Bob=hi", None),
            (" page Bob=hi", None),
            ("look Bob=x", None),
        ] {
            let expected = expected.map(|names| {
                names
                    .into_iter()
                    .map(str::to_owned)
                    .collect::<Vec<String>>()
            });
            assert_eq!(names(line), expected, "{line:?}");
        }
    }

    #[test]
    fn characters_that_no_name_holds() {
        for c in [
            ',', '=', '"', '[', ']', '(', ')', '{', '}', '%', '\\', ';', '\u{1b}',
        ] {
            assert_eq!(PlayerName::new(&format!("a{c}b")), None, "{c:?}");
        }
        assert!(PlayerName::new("O'Brien-Smith #2").is_some());
    }

    #[test]
    fn a_list_as_one_name() {
        for (line, expected) in [
            ("page jo  ann = hi", Some("jo ann")),
            ("page Bob=hi", Some("Bob")),
            ("page Jo,Ann=hi", None),
            ("page \"Jo\" Ann=hi", None),
            ("page =hi", None),
        ] {
            let list = NameList::parse(line, &COMMANDS).expect("a list");
            let name = list.as_one_name();
            assert_eq!(name.as_ref().map(PlayerName::as_str), expected, "{line:?}");
        }
    }

    #[test]
    fn only_an_equals_sign_closes_a_list() {
        for (line, closed, list) in [
            ("page Bob=hi=x", true, "Bob"),
            ("page hello there", false, "hello there"),
        ] {
            let found = NameList::parse(line, &COMMANDS).expect("a list");
            assert_eq!(found.is_closed(), closed, "{line:?}");
            assert_eq!(&line[found.range()], list, "{line:?}");
        }
    }

    /// A line of a page with a list of the characters that split it, quote it or end it.
    fn line() -> impl Strategy<Value = String> {
        "page[ \t][a-cé ,\"=(;\t\u{a0}\u{1}]{0,90}"
    }

    proptest! {
        #[test]
        fn a_parsed_list_gives_only_good_names(line in line()) {
            for name in NameList::parse(&line, &COMMANDS).expect("a page").names() {
                let text = name.as_str();
                prop_assert!((1..=64).contains(&text.chars().count()));
                prop_assert!(!text.contains(NO_NAME));
                prop_assert!(!text.chars().any(char::is_control));
                prop_assert_eq!(text.trim_matches(' '), text);
            }
        }

        #[test]
        fn the_range_of_a_list_is_inside_the_line(line in line()) {
            let list = NameList::parse(&line, &COMMANDS).expect("a page");
            let range = list.range();
            prop_assert!(!line[range.clone()].contains('='));
            let mut end = range.start;
            for part in list.parts() {
                prop_assert!(part.start >= end && part.start < part.end && part.end <= range.end);
                end = part.end;
            }
        }
    }
}
