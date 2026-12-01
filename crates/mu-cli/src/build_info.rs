//! What the build script recorded about this build.

use std::fmt::Write as _;
use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::sync::LazyLock;

/// The values that `vergen` gives for a fact that it cannot record.
const PLACEHOLDERS: [&str; 2] = ["VERGEN_UNAVAILABLE", "VERGEN_IDEMPOTENT_OUTPUT"];

/// The facts of one build, as the build script gave them.
#[derive(Clone, Copy, Debug)]
struct Build<'a> {
    commit: Option<&'a str>,
    dirty: Option<&'a str>,
    commit_date: Option<&'a str>,
    built: Option<&'a str>,
    by: Option<&'a str>,
    profile: Option<&'a str>,
    target: Option<&'a str>,
    rustc: Option<&'a str>,
}

const THIS: Build<'static> = Build {
    commit: option_env!("VERGEN_GIT_SHA"),
    dirty: option_env!("VERGEN_GIT_DIRTY"),
    commit_date: option_env!("VERGEN_GIT_COMMIT_DATE"),
    built: option_env!("VERGEN_BUILD_TIMESTAMP"),
    by: option_env!("MU_BUILT_BY"),
    profile: option_env!("MU_PROFILE"),
    target: option_env!("VERGEN_CARGO_TARGET_TRIPLE"),
    rustc: option_env!("VERGEN_RUSTC_SEMVER"),
};

/// The value, if the build recorded one.
fn recorded(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty() && !PLACEHOLDERS.contains(value))
}

impl Build<'_> {
    fn dirty_mark(&self) -> bool {
        recorded(self.dirty) == Some("true")
    }

    /// `<version> (<commit>[-dirty] <date>)`, without the date if none is recorded, or
    /// `<version> (unknown)` with no commit.
    fn line(&self, version: &str) -> String {
        let Some(commit) = recorded(self.commit) else {
            return format!("{version} (unknown)");
        };
        let dirty = if self.dirty_mark() { "-dirty" } else { "" };
        match recorded(self.commit_date) {
            Some(date) => format!("{version} ({commit}{dirty} {date})"),
            None => format!("{version} ({commit}{dirty})"),
        }
    }

    /// One labelled line for each fact.
    fn details(&self) -> String {
        let commit = recorded(self.commit).map(|commit| {
            if self.dirty_mark() {
                format!("{commit} (dirty)")
            } else {
                commit.to_owned()
            }
        });
        let facts = [
            ("commit", commit.as_deref()),
            ("commit date", recorded(self.commit_date)),
            ("built", recorded(self.built)),
            ("by", recorded(self.by)),
            ("profile", recorded(self.profile)),
            ("target", recorded(self.target)),
            ("rustc", recorded(self.rustc)),
        ];
        facts
            .into_iter()
            .fold(String::new(), |mut text, (label, value)| {
                let label = format!("{label}:");
                // A write to a String does not fail.
                let _ = writeln!(text, "{label:<13}{}", value.unwrap_or("unknown"));
                text
            })
    }
}

/// The version of this build as `mu version` shows it after the name.
#[must_use]
pub fn version_line() -> &'static str {
    static LINE: LazyLock<String> = LazyLock::new(|| THIS.line(env!("CARGO_PKG_VERSION")));
    &LINE
}

/// The text of `mu version --verbose`.
#[must_use]
pub fn verbose() -> String {
    format!("mu {}\n{}", env!("CARGO_PKG_VERSION"), THIS.details())
}

/// The size of the binary file of this process in bytes, and its modification time in
/// nanoseconds since the Unix epoch. Both are 0 if the file cannot be read.
#[must_use]
pub fn binary_mark() -> (u64, i64) {
    std::env::current_exe()
        .and_then(fs::metadata)
        .map_or((0, 0), |file| {
            let modified = file
                .mtime()
                .saturating_mul(1_000_000_000)
                .saturating_add(file.mtime_nsec());
            (file.size(), modified)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: Build<'static> = Build {
        commit: None,
        dirty: None,
        commit_date: None,
        built: None,
        by: None,
        profile: None,
        target: None,
        rustc: None,
    };

    #[test]
    fn dirty_build_line() {
        let build = Build {
            commit: Some("abc1234"),
            dirty: Some("true"),
            commit_date: Some("2026-12-01"),
            ..EMPTY
        };
        assert_eq!(build.line("1.2.3"), "1.2.3 (abc1234-dirty 2026-12-01)");
    }

    #[test]
    fn build_without_git() {
        for value in [None, Some(""), Some(PLACEHOLDERS[0]), Some(PLACEHOLDERS[1])] {
            let build = Build {
                commit: value,
                dirty: value,
                commit_date: value,
                built: value,
                by: value,
                profile: value,
                target: value,
                rustc: value,
            };
            assert_eq!(build.line("1.2.3"), "1.2.3 (unknown)", "{value:?}");
            let details = build.details();
            assert_eq!(details.lines().count(), 7);
            assert!(
                details.lines().all(|line| line.ends_with(" unknown")),
                "{details}"
            );
        }
    }
}
