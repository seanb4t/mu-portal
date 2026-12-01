//! The layers of a configuration directory of TOML files.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::id::{PART_RULE, WorldId, is_part};

use super::ResolvedWorld;
use super::error::ConfigError;
use super::layer::{Layer, LayerFile, LayerKey, LayerOrigin, LayerSource, Trust};
use super::parse::{LAYER_HIDDEN, parse};
use super::resolve::resolve;
use super::snapshot::{DirSnapshot, SnapEntry};

/// The layers of a configuration directory.
///
/// The directory holds `global.toml`, `types/<name>.toml`, `games/<game>.toml` and
/// `characters/<game>/<character>.toml`, and [`SERVER_FILE`] and the directory
/// [`CLIENTS_DIR`](super::CLIENTS_DIR) at the top, which hold no layer of a world.
/// Any other file whose name ends in `.toml`, in any case, is an error. So is an entry that
/// cannot be read, such as a link to nothing.
/// A missing directory holds no layers.
#[derive(Clone, Debug)]
pub struct TomlDirSource {
    root: PathBuf,
}

impl TomlDirSource {
    /// The source of the directory `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl LayerSource for TomlDirSource {
    fn layers(&self) -> Result<Vec<Layer>, ConfigError> {
        DirSnapshot::take(&self.root)?.layers()
    }
}

impl LayerSource for DirSnapshot {
    fn layers(&self) -> Result<Vec<Layer>, ConfigError> {
        let entries: Vec<(&str, &SnapEntry)> = self.world_entries().collect();
        if let Some((path, text)) = entries.iter().find_map(|(path, entry)| match entry {
            SnapEntry::Error { text, .. } => Some((*path, text)),
            _ => None,
        }) {
            return Err(ConfigError::new(path, text.clone()));
        }
        let keys = entries
            .iter()
            .map(|(path, _)| key_of(path))
            .collect::<Result<Vec<_>, _>>()?;
        entries
            .iter()
            .zip(keys)
            .map(|((path, entry), key)| layer(path, entry, key))
            .collect()
    }
}

/// Reads the file at `path` as the layer `key`.
fn layer(path: &str, entry: &SnapEntry, key: LayerKey) -> Result<Layer, ConfigError> {
    let origin = LayerOrigin::File(path.to_owned());
    let text = entry
        .text()
        .map_err(|reason| ConfigError::new(&origin, reason))?;
    let (extends, fields) = parse::<LayerFile>(&origin, text, LAYER_HIDDEN)?.split();
    match (&key, &extends) {
        (LayerKey::Game(_), None) => {
            return Err(ConfigError::field(
                &origin,
                "extends",
                "a game must name its type",
            ));
        }
        (LayerKey::Global | LayerKey::Character(_), Some(_)) => {
            return Err(ConfigError::field(
                &origin,
                "extends",
                "only a game or a type names a parent",
            ));
        }
        _ => {}
    }
    Ok(Layer {
        key,
        origin,
        trust: Trust::Owner,
        extends,
        fields,
    })
}

/// The file of the layer that each world takes.
const GLOBAL_FILE: &str = "global.toml";

/// The directory of the character files.
const CHARACTERS_DIR: &str = "characters";

/// The file of the server at the top of the directory. It holds no layer.
pub const SERVER_FILE: &str = "server.toml";

/// A top file that is an error: the client configuration is under `clients/`.
const OLD_CLIENT_FILE: &str = "client.toml";

/// The layer that the file at `path` holds.
fn key_of(path: &str) -> Result<LayerKey, ConfigError> {
    let parts: Vec<&str> = path.split('/').collect();
    let stem = |file: &str| -> Result<String, ConfigError> {
        let stem = file.strip_suffix(".toml").unwrap_or(file);
        if is_part(stem) {
            Ok(stem.to_owned())
        } else {
            Err(ConfigError::new(path, format!("the name {PART_RULE}")))
        }
    };
    match parts.as_slice() {
        [file] if *file == GLOBAL_FILE => Ok(LayerKey::Global),
        [file] if file.eq_ignore_ascii_case(OLD_CLIENT_FILE) => Err(ConfigError::new(
            path,
            "the client configuration moved: move its content to clients/global.toml, \
             without the table [server]",
        )),
        [directory, file] if *directory == "types" => Ok(LayerKey::Type(stem(file)?)),
        [directory, file] if *directory == "games" => Ok(LayerKey::Game(stem(file)?)),
        [directory, game, file] if *directory == CHARACTERS_DIR => {
            let character = stem(file)?;
            let id: WorldId = format!("{game}/{character}")
                .parse()
                .map_err(|_| ConfigError::new(path, format!("the game {PART_RULE}")))?;
            Ok(LayerKey::Character(id))
        }
        _ => Err(ConfigError::new(
            path,
            "not a file of the configuration: global.toml, types/<name>.toml, \
             games/<game>.toml or characters/<game>/<character>.toml",
        )),
    }
}

/// Layers that a caller already read.
struct ReadLayers(Vec<Layer>);

impl LayerSource for ReadLayers {
    fn layers(&self) -> Result<Vec<Layer>, ConfigError> {
        Ok(self.0.clone())
    }
}

/// The worlds of a snapshot, each resolved on its own, so a bad file holds back only the worlds
/// that take values from it.
#[derive(Debug)]
pub struct WorldLoad<'a> {
    snapshot: &'a DirSnapshot,
    worlds: Vec<ResolvedWorld>,
    errors: Vec<ConfigError>,
    bad_global: bool,
}

impl<'a> WorldLoad<'a> {
    /// Loads the worlds of `snapshot`. It reports each entry that cannot be read, each stray file
    /// and each name outside the id rule, and parses each world file once. It resolves the shared
    /// files without a character and drops each one that fails, so a later shared file gets its
    /// own check. Then it resolves each character on its own with the good shared files. A
    /// character of a bad game gives no error of its own, so a bad game of two worlds gives one
    /// error. A bad `global.toml` gives no world, because each world takes values from it.
    #[must_use]
    pub fn of(snapshot: &'a DirSnapshot) -> Self {
        let mut errors: BTreeMap<String, ConfigError> = BTreeMap::new();
        let mut add = |error: ConfigError| {
            errors.entry(error.path().to_owned()).or_insert(error);
        };
        let mut layers = Vec::new();
        let mut bad_games = BTreeSet::new();
        for (path, entry) in snapshot.world_entries() {
            let read = match entry {
                SnapEntry::Error { text, .. } => Err(ConfigError::new(path, text.clone())),
                _ => key_of(path).and_then(|key| layer(path, entry, key)),
            };
            match read {
                Ok(layer) => layers.push(layer),
                Err(error) => {
                    if let Some(game) = path
                        .strip_prefix("games/")
                        .and_then(|file| file.strip_suffix(".toml"))
                    {
                        bad_games.insert(game.to_owned());
                    }
                    add(error);
                }
            }
        }
        let (characters, mut shared): (Vec<Layer>, Vec<Layer>) = layers
            .into_iter()
            .partition(|layer| matches!(layer.key, LayerKey::Character(_)));
        while let Err(error) = resolve(&[&ReadLayers(shared.clone())]) {
            let Some(place) = shared
                .iter()
                .position(|layer| layer.origin.to_string() == error.path())
            else {
                add(error);
                break;
            };
            if let LayerKey::Game(game) = &shared.remove(place).key {
                bad_games.insert(game.clone());
            }
            add(error);
        }
        let mut worlds = Vec::new();
        for character in characters {
            if let LayerKey::Character(id) = &character.key
                && bad_games.contains(id.game())
            {
                continue;
            }
            let mut set = shared.clone();
            set.push(character);
            match resolve(&[&ReadLayers(set)]) {
                Ok(resolved) => worlds.extend(resolved),
                Err(error) => add(error),
            }
        }
        let bad_global = errors.contains_key(GLOBAL_FILE);
        if bad_global {
            worlds.clear();
        }
        worlds.sort_by(|a, b| a.id.cmp(&b.id));
        Self {
            snapshot,
            worlds,
            errors: errors.into_values().collect(),
            bad_global,
        }
    }

    /// The good worlds, in the order of their ids.
    #[must_use]
    pub fn worlds(&self) -> &[ResolvedWorld] {
        &self.worlds
    }

    /// Every error of the world files, at most one for each path, in the order of the paths.
    #[must_use]
    pub fn errors(&self) -> &[ConfigError] {
        &self.errors
    }

    /// Whether a world with the id `id` stays as it is, because [`WorldLoad::worlds`] does not
    /// hold it and the directory does not show that it is gone: `global.toml` is bad, its
    /// character file is there, or a directory above that file cannot be read.
    #[must_use]
    pub fn keeps(&self, id: &WorldId) -> bool {
        if self
            .worlds
            .binary_search_by(|world| world.id.cmp(id))
            .is_ok()
        {
            return false;
        }
        let game = format!("{CHARACTERS_DIR}/{}", id.game());
        let file = format!("{game}/{}.toml", id.character());
        self.bad_global
            || self.snapshot.get(&file).is_some()
            || [CHARACTERS_DIR, &game]
                .iter()
                .any(|above| matches!(self.snapshot.get(above), Some(SnapEntry::Error { .. })))
    }
}
