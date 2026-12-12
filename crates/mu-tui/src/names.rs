//! The names of the players that a world showed.

use std::collections::VecDeque;

use mu_config::PlayerName;

/// The most names that the client keeps for one world.
const MOST_NAMES: usize = 1000;

/// One name of a list of names.
#[derive(Clone, Debug)]
struct Known {
    name: PlayerName,
    /// The text that two names share if they differ only in case.
    key: String,
    /// Whether a line of the game gave the spelling of the name.
    of_game: bool,
}

/// The names of the players of one world, the newest first. No two differ only in case.
#[derive(Clone, Debug, Default)]
pub(crate) struct KnownNames(VecDeque<Known>);

impl KnownNames {
    /// Takes the `names` of one event, in their order, so the last one is the first of the list.
    /// The event is a line of the game if `of_game`, else a line that the user typed. If the words
    /// of a typed line together are a name of the list, they are that one name. A text that is no
    /// name is left out.
    pub(crate) fn take(&mut self, names: &[String], of_game: bool) {
        if !of_game && names.len() > 1 {
            let joined = names.join(" ");
            if let Some(name) = PlayerName::new(&joined)
                && self.place(&name.key()).is_some()
            {
                self.add(name, of_game);
                return;
            }
        }
        for name in names.iter().filter_map(|name| PlayerName::new(name)) {
            self.add(name, of_game);
        }
    }

    /// Puts `name` at the front. A name that a line of the game gave keeps its spelling until
    /// another line of the game gives it.
    fn add(&mut self, name: PlayerName, of_game: bool) {
        let key = name.key();
        let held = self.place(&key).and_then(|place| self.0.remove(place));
        let known = match held {
            Some(held) if held.of_game && !of_game => held,
            _ => Known { name, key, of_game },
        };
        self.0.push_front(known);
        self.0.truncate(MOST_NAMES);
    }

    fn place(&self, key: &str) -> Option<usize> {
        self.0.iter().position(|known| known.key == key)
    }

    /// Forgets each name.
    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    /// The names that start with `word` in any case, the newest first, each with its key.
    pub(crate) fn starting_with(&self, word: &str) -> impl Iterator<Item = (&str, &str)> {
        let word = word.to_lowercase();
        self.0
            .iter()
            .filter(move |known| known.key.starts_with(&word))
            .map(|known| (known.name.as_str(), known.key.as_str()))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use proptest::prelude::*;

    use super::*;

    /// The names of one event, and whether a line of the game gave them.
    type Given<'a> = (&'a [&'a str], bool);

    /// The names of a list after `events`.
    fn after(events: &[Given<'_>]) -> Vec<String> {
        let mut known = KnownNames::default();
        for (names, of_game) in events {
            let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
            known.take(&names, *of_game);
        }
        list(&known)
    }

    fn list(known: &KnownNames) -> Vec<String> {
        known
            .starting_with("")
            .map(|(name, _)| name.to_owned())
            .collect()
    }

    #[test]
    fn the_newest_name_is_first() {
        assert_eq!(
            after(&[(&["Bob"], true), (&["Ann"], true), (&["Bob"], true)]),
            ["Bob", "Ann"]
        );
    }

    #[test]
    fn the_last_name_of_a_line_is_first() {
        assert_eq!(after(&[(&["Bob", "Ann"], false)]), ["Ann", "Bob"]);
    }

    #[test]
    fn the_oldest_name_goes_at_1001() {
        let mut known = KnownNames::default();
        let mut take = |name: &str| {
            known.take(&[name.to_owned()], true);
            let held = list(&known);
            (held.len(), held.last().cloned().unwrap_or_default())
        };
        for n in 1..1000 {
            take(&format!("n{n}"));
        }
        assert_eq!(
            [take("n1000"), take("n1000"), take("n1001")],
            [(1000, "n1"), (1000, "n1"), (1000, "n2")]
                .map(|(count, last)| (count, last.to_owned()))
        );
    }

    #[test]
    fn the_spelling_of_the_game_stays() {
        let cases: [(&[Given<'_>], &str); 4] = [
            (&[(&["Bob"], true), (&["bob"], false)], "Bob"),
            (&[(&["bob"], false), (&["Bob"], true)], "Bob"),
            (&[(&["Bob"], true), (&["BOB"], true)], "BOB"),
            (&[(&["bob"], false), (&["BOB"], false)], "BOB"),
        ];
        for (events, spelling) in cases {
            assert_eq!(after(events), [spelling], "{events:?}");
        }
    }

    #[test]
    fn the_words_of_a_known_name() {
        assert_eq!(
            after(&[(&["Jo Ann"], true), (&["jo", "ann"], false)]),
            ["Jo Ann"]
        );
        assert_eq!(after(&[(&["jo", "ann"], false)]), ["ann", "jo"]);
    }

    proptest! {
        #[test]
        fn known_names_are_unique_and_bounded(
            events in prop::collection::vec(
                (prop::collection::vec("[aAbBéÉ ,=\"]{0,3}|[a-c][a-z]{2}", 1..4), any::<bool>()),
                0..20,
            )
        ) {
            let mut known = KnownNames::default();
            for n in 10..MOST_NAMES {
                known.take(&[format!("n{n}")], true);
            }
            for (names, of_game) in &events {
                known.take(names, *of_game);
            }
            let names = list(&known);
            let keys: HashSet<String> = names.iter().map(|name| name.to_lowercase()).collect();
            prop_assert!(names.len() <= MOST_NAMES);
            prop_assert_eq!(keys.len(), names.len());
            prop_assert!(names.iter().all(|name| PlayerName::new(name).is_some()));
        }
    }
}
