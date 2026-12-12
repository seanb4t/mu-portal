//! The table `names` of a resolved world: the commands that take the names of players, and the
//! patterns that find the sender of a line from the game.

use std::sync::Arc;

use fancy_regex::Regex;

use super::check::{check_name_commands, name_patterns};
use super::error::FieldError;

/// The name commands and the name patterns of a world. A clone is cheap.
#[derive(Clone, Debug, Default)]
pub struct Names {
    commands: Arc<[String]>,
    patterns: Arc<[Regex]>,
}

impl Names {
    /// The names of the list `commands` and the list `patterns`.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] for a list that is too long, for a bad command, and for a pattern that
    /// does not compile or has no group 1.
    pub fn new(commands: Vec<String>, patterns: &[String]) -> Result<Self, FieldError> {
        check_name_commands(&commands)?;
        Ok(Self {
            commands: commands.into(),
            patterns: name_patterns(patterns)?.into(),
        })
    }

    /// The commands whose text up to the first `=` is a list of names.
    #[must_use]
    pub fn commands(&self) -> &[String] {
        &self.commands
    }

    /// The patterns, in the order that the server tries them. Group 1 of each one is the name.
    #[must_use]
    pub fn patterns(&self) -> &[Regex] {
        &self.patterns
    }

    /// Whether `other` has the texts of these patterns in the same order.
    pub(crate) fn same_patterns(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.patterns, &other.patterns)
            || self
                .patterns
                .iter()
                .map(Regex::as_str)
                .eq(other.patterns.iter().map(Regex::as_str))
    }
}

impl PartialEq for Names {
    fn eq(&self, other: &Self) -> bool {
        self.commands == other.commands && self.same_patterns(other)
    }
}
