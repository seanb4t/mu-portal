//! The watcher of the scripts: a change under `scripts/` of the configuration directory starts a
//! pass that swaps the changed scripts of each applied world.

use std::path::{Component, Path};

/// The directory of the scripts, under the configuration directory.
const SCRIPTS: &str = "scripts";

/// True if a change of `path` starts a pass: `path` is `scripts/` of `root`, or under it. `root`
/// is the canonical path of the configuration directory, which the watch got. The name of the
/// file does not count, so the temporary file of an editor starts a pass too.
fn starts_pass(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root)
        .ok()
        .and_then(|rest| rest.components().next())
        .is_some_and(|first| first == Component::Normal(SCRIPTS.as_ref()))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use proptest::prelude::*;

    use super::*;

    fn root() -> PathBuf {
        PathBuf::from("/home/ana/.config/mu")
    }

    #[test]
    fn the_paths_that_start_a_pass() {
        let paths = [
            "characters/alpha/aria.toml",
            "global.toml",
            "server.toml",
            "clients/default.toml",
            "scripts/global/a.lua",
            "scripts/characters/alpha/aria/b.lua",
            "scripts/global/.a.lua.swp",
        ];
        let starting: Vec<&str> = paths
            .into_iter()
            .filter(|path| starts_pass(&root(), &root().join(path)))
            .collect();
        assert_eq!(
            starting,
            [
                "scripts/global/a.lua",
                "scripts/characters/alpha/aria/b.lua",
                "scripts/global/.a.lua.swp",
            ]
        );
    }

    /// One part of a path: a name of the configuration directory, or another name.
    fn part() -> impl Strategy<Value = String> {
        prop_oneof![
            Just(SCRIPTS.to_owned()),
            Just("characters".to_owned()),
            Just("clients".to_owned()),
            Just("mu".to_owned()),
            "[a-z.~_-]{1,8}",
        ]
    }

    fn parts() -> impl Strategy<Value = Vec<String>> {
        proptest::collection::vec(part(), 0..5)
    }

    fn joined(base: PathBuf, parts: &[String]) -> PathBuf {
        parts.iter().fold(base, |path, part| path.join(part))
    }

    proptest! {
        #[test]
        fn a_path_under_the_scripts_starts_a_pass(rest in parts()) {
            let path = joined(root().join(SCRIPTS), &rest);
            prop_assert!(starts_pass(&root(), &path));
        }

        #[test]
        fn another_path_of_the_directory_starts_no_pass(first in part(), rest in parts()) {
            prop_assume!(first != SCRIPTS);
            let path = joined(root().join(first), &rest);
            prop_assert!(!starts_pass(&root(), &path));
        }

        #[test]
        fn a_path_outside_the_directory_starts_no_pass(outside in parts(), rest in parts()) {
            let base = joined(PathBuf::from("/home/ana"), &outside);
            prop_assume!(!base.starts_with(root()));
            let path = joined(base.join(SCRIPTS), &rest);
            prop_assert!(!starts_pass(&root(), &path));
        }
    }
}
