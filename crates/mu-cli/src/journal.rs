//! The journal of `mu server`: a file by default, or memory on request.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use clap::{Args, ValueEnum};
use mu_core::{FileJournal, Journal};

use crate::env_path::{PathValue, parse_path, xdg_base};
use crate::socket::{checked_dir, current_uid, private_dir};

/// The variable that chooses the kind of journal.
pub const JOURNAL_KIND_ENV: &str = "MU_JOURNAL_KIND";

/// The variable that names the journal file of the kind `db`.
pub const JOURNAL_FILE_ENV: &str = "MU_JOURNAL_FILE";

/// The kind of journal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum JournalKind {
    /// A SQLite file that keeps every event across a restart.
    #[default]
    Db,
    /// Memory, with no file. A restart loses the events.
    Memory,
}

/// The journal flags.
#[derive(Clone, Debug, Default, Args)]
pub struct JournalArgs {
    /// The kind of journal.
    #[arg(long, env = JOURNAL_KIND_ENV, value_enum, default_value = "db")]
    journal_kind: JournalKind,

    /// The journal file of the kind `db`, which the server creates if it does not exist.
    #[arg(long, env = JOURNAL_FILE_ENV, value_name = "PATH", value_parser = parse_path)]
    journal_file: Option<PathValue>,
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

/// The usage error of a journal file with a memory journal.
pub const FILE_WITH_MEMORY: &str = "a journal file needs the journal kind db: \
    give no --journal-file or MU_JOURNAL_FILE with --journal-kind memory";

impl JournalArgs {
    /// The choice of the flags and their variables. An empty path counts as none.
    ///
    /// # Errors
    ///
    /// [`FILE_WITH_MEMORY`] for a journal file with the kind `memory`.
    pub fn choice(&self) -> Result<Choice, &'static str> {
        let file = self.journal_file.as_ref().and_then(PathValue::path);
        match (self.journal_kind, file) {
            (JournalKind::Memory, Some(_)) => Err(FILE_WITH_MEMORY),
            (JournalKind::Memory, None) => Ok(Choice::Memory),
            (JournalKind::Db, Some(path)) => Ok(Choice::File(path.to_path_buf())),
            (JournalKind::Db, None) => Ok(Choice::Default),
        }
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
            "the journal file has no directory: set XDG_STATE_HOME or HOME, or give --journal-file"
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

    #[test]
    fn the_choice_of_the_flags() {
        let cases: [(&[&str], Result<Choice, &str>); 5] = [
            (&["--journal-kind", "db"], Ok(Choice::Default)),
            (&["--journal-file", "f.db"], Ok(Choice::File("f.db".into()))),
            (&["--journal-kind", "memory"], Ok(Choice::Memory)),
            (
                &["--journal-kind", "memory", "--journal-file", "f.db"],
                Err(FILE_WITH_MEMORY),
            ),
            (
                &["--journal-kind", "memory", "--journal-file", ""],
                Ok(Choice::Memory),
            ),
        ];
        for (flags, expected) in cases {
            assert_eq!(args(flags).choice(), expected, "{flags:?}");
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
