//! The journal of `mu server`: a file by default, or memory on request.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use clap::Args;
use mu_core::{FileJournal, Journal};

use crate::env_path::{PathValue, parse_path, xdg_base};
use crate::socket::{checked_dir, current_uid, private_dir};

/// The variable that names the journal file.
pub const JOURNAL_ENV: &str = "MU_JOURNAL";

/// The variable that asks for a journal in memory, with the value `true`.
pub const MEMORY_JOURNAL_ENV: &str = "MU_MEMORY_JOURNAL";

/// The journal flags. The variables are read after the parse, so that a flag wins over the
/// variable of the other kind.
#[derive(Clone, Debug, Default, Args)]
pub struct JournalArgs {
    #[arg(
        long,
        value_name = "PATH",
        value_parser = parse_path,
        help = "The journal file, which the server creates if it does not exist [env: MU_JOURNAL]"
    )]
    journal: Option<PathValue>,

    #[arg(
        long,
        help = "Keep the journal in memory, with no file [env: MU_MEMORY_JOURNAL=true]"
    )]
    memory_journal: bool,
}

/// The journal that the flags and the variables choose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// A journal in memory.
    Memory,
    /// A journal file, at a path that can be relative.
    File(PathBuf),
    /// The default journal file.
    Default,
}

/// A usage error of the journal flags and variables.
pub const BOTH: &str = "the journal is either a file or memory: \
    give --journal or --memory-journal, not both, or MU_JOURNAL or MU_MEMORY_JOURNAL=true, not both";

impl JournalArgs {
    /// The choice of the flags and of the variables `journal` and `memory`, the values of
    /// [`JOURNAL_ENV`] and [`MEMORY_JOURNAL_ENV`]. A flag wins over a variable. The memory
    /// variable counts only with the value `true`. An empty path counts as none.
    ///
    /// # Errors
    ///
    /// [`BOTH`] for both flags, or for both variables with no flag.
    pub fn choice(
        &self,
        journal: Option<OsString>,
        memory: Option<OsString>,
    ) -> Result<Choice, &'static str> {
        let flag_path = self.journal.as_ref().and_then(PathValue::path);
        match (flag_path, self.memory_journal) {
            (Some(_), true) => return Err(BOTH),
            (None, true) => return Ok(Choice::Memory),
            (Some(path), false) => return Ok(Choice::File(path.to_path_buf())),
            (None, false) => {}
        }
        let env_path = journal.filter(|value| !value.is_empty()).map(PathBuf::from);
        let env_memory = memory.is_some_and(|value| value == "true");
        match (env_path, env_memory) {
            (Some(_), true) => Err(BOTH),
            (None, true) => Ok(Choice::Memory),
            (Some(path), false) => Ok(Choice::File(path)),
            (None, false) => Ok(Choice::Default),
        }
    }

    /// The choice, with the variables of the process.
    ///
    /// # Errors
    ///
    /// [`BOTH`], as [`JournalArgs::choice`] gives it.
    pub fn choice_from_env(&self) -> Result<Choice, &'static str> {
        self.choice(
            std::env::var_os(JOURNAL_ENV),
            std::env::var_os(MEMORY_JOURNAL_ENV),
        )
    }
}

/// `mu/journal.db` under the value `state_home` of `XDG_STATE_HOME`, else
/// `.local/state/mu/journal.db` under the value `home` of `HOME`. An empty or relative value
/// counts as unset.
#[must_use]
pub fn default_journal(state_home: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    xdg_base(state_home)
        .map(|base| base.join("mu"))
        .or_else(|| xdg_base(home).map(|home| home.join(".local").join("state").join("mu")))
        .map(|dir| dir.join("journal.db"))
}

/// The absolute path of the journal file of `choice`, or none for a journal in memory.
///
/// # Errors
///
/// A text for a default file with no state directory and no home directory.
pub fn journal_path(choice: &Choice) -> Result<Option<PathBuf>, String> {
    let path = match choice {
        Choice::Memory => return Ok(None),
        Choice::File(path) => path.clone(),
        Choice::Default => default_journal(
            std::env::var_os("XDG_STATE_HOME"),
            std::env::var_os("HOME"),
        )
        .ok_or_else(|| {
            "the journal file has no directory: set XDG_STATE_HOME or HOME, or give --journal"
                .to_owned()
        })?,
    };
    std::path::absolute(&path)
        .map(Some)
        .map_err(|error| format!("{}: {error}", path.display()))
}

/// The directory of an absolute journal path.
fn journal_dir(path: &Path) -> &Path {
    path.parent().unwrap_or_else(|| Path::new("/"))
}

/// Checks the private directory of the journal file at `path` for the check of a restart. It
/// creates nothing and does not open the file, because the running server holds its lock.
///
/// # Errors
///
/// A text that names the directory.
pub fn check_journal(path: &Path) -> Result<(), String> {
    checked_dir(journal_dir(path), current_uid()).map_err(|error| error.to_string())
}

/// Makes the private directory of the journal file at `path` and opens the file. It returns
/// the journal and its absolute path as text.
///
/// # Errors
///
/// A text that names the directory or the file, and the cause.
pub fn open_journal(path: &Path) -> Result<(Arc<dyn Journal>, String), String> {
    private_dir(journal_dir(path), current_uid()).map_err(|error| error.to_string())?;
    let journal = FileJournal::open(path).map_err(|error| error.to_string())?;
    Ok((Arc::new(journal), path.to_string_lossy().into_owned()))
}

#[cfg(test)]
mod tests {
    use clap::Parser as _;

    use super::*;

    #[derive(clap::Parser)]
    struct Cli {
        #[command(flatten)]
        journal: JournalArgs,
    }

    fn args(flags: &[&str]) -> JournalArgs {
        Cli::try_parse_from(std::iter::once("mu").chain(flags.iter().copied()))
            .unwrap()
            .journal
    }

    /// The flags, the two variables and the choice of one case.
    type Case = (
        &'static [&'static str],
        Option<&'static str>,
        Option<&'static str>,
        Result<Choice, &'static str>,
    );

    #[test]
    fn the_choice_of_flags_and_variables() {
        let file = |path: &str| Ok(Choice::File(path.into()));
        let cases: [Case; 11] = [
            (&[], None, None, Ok(Choice::Default)),
            (&["--journal", "f.db"], None, None, file("f.db")),
            (&["--memory-journal"], None, None, Ok(Choice::Memory)),
            (
                &["--journal", "f.db", "--memory-journal"],
                None,
                None,
                Err(BOTH),
            ),
            (&[], Some("e.db"), None, file("e.db")),
            (&[], None, Some("true"), Ok(Choice::Memory)),
            (&[], None, Some("false"), Ok(Choice::Default)),
            (&[], Some("e.db"), Some("true"), Err(BOTH)),
            (
                &["--memory-journal"],
                Some("e.db"),
                None,
                Ok(Choice::Memory),
            ),
            (&["--journal", "f.db"], None, Some("true"), file("f.db")),
            (&["--journal", ""], Some(""), None, Ok(Choice::Default)),
        ];
        for (flags, journal, memory, expected) in cases {
            assert_eq!(
                args(flags).choice(journal.map(OsString::from), memory.map(OsString::from)),
                expected,
                "{flags:?} {journal:?} {memory:?}"
            );
        }
    }

    #[test]
    fn the_default_file() {
        assert_eq!(
            default_journal(Some("/state".into()), Some("/home/a".into())),
            Some(PathBuf::from("/state/mu/journal.db"))
        );
        for state in [None, Some("".into()), Some("state".into())] {
            assert_eq!(
                default_journal(state, Some("/home/a".into())),
                Some(PathBuf::from("/home/a/.local/state/mu/journal.db"))
            );
        }
        assert_eq!(default_journal(None, None), None);
    }
}
