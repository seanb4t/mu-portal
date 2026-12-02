//! The writes of a world: an add writes its files, a remove deletes its character file, and each
//! one then applies that world alone.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mu_core::secret::SecretRef;
use mu_core::world::{
    BUILT_IN_TYPES, DirSnapshot, NewGame, WorldLoad, character_path, character_text, game_path,
};
use mu_core::{Portal, ResolvedWorld, WorldId};

use super::{NewWorld, Notice, Store, WorldChange, WorldEdit, WriteError};
use crate::write;

/// A request to add a world.
#[derive(Clone, Debug)]
pub struct AddWorld {
    /// The id of the world.
    pub id: WorldId,
    /// The host of a new game, or the value that the world of a game that exists must have.
    pub host: Option<String>,
    /// The port, as `host` is.
    pub port: Option<u16>,
    /// Whether the connection uses TLS, as `host` is.
    pub tls: Option<bool>,
    /// The type that a new game extends, or the `extends` that a game that exists must have.
    pub extends: Option<String>,
    /// The login name and the secret reference of the character.
    pub login: Option<(String, SecretRef)>,
}

/// What a write of a world did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorldWritten {
    /// Each file that the write wrote, relative to the configuration directory.
    pub written: Vec<String>,
    /// The change of the world in the engine, if the engine made one.
    pub change: Option<(WorldId, WorldChange)>,
    /// A notice for a change that the engine could not make.
    pub failure: Option<Notice>,
}

/// The files that an add writes, after its checks.
struct Plan {
    /// The path and the text of a new game file.
    game: Option<(String, String)>,
    /// The path and the text of the character file.
    character: (String, String),
}

impl Store {
    /// Adds the world of `request`: checks it, writes its files, and applies it in `portal`
    /// with `new_world`. Other changed files wait for a reload.
    ///
    /// The lock, the writes and the apply run in a task of their own, as [`Store::apply`] does.
    ///
    /// # Errors
    ///
    /// A [`WriteError::Refused`] for a world that a check refuses, with no file written, and a
    /// [`WriteError::Failed`] for a failed write.
    pub async fn add_world(
        self: &Arc<Self>,
        portal: Portal,
        new_world: Arc<NewWorld>,
        request: AddWorld,
    ) -> Result<WorldWritten, WriteError> {
        let store = Arc::clone(self);
        tokio::spawn(async move {
            let mut applied = store.reload.lock().await;
            let root = store.world_root(&request.id)?;
            let id = request.id.clone();
            let written = blocking(move || {
                let snapshot = DirSnapshot::take(&root)
                    .map_err(|error| WriteError::Failed(error.to_string()))?;
                let plan = plan_add(&root, &snapshot, &request)?;
                write_plan(&root, plan)
            })
            .await?;
            let mut done = store
                .apply_one(&mut applied, &portal, &new_world, &id)
                .await?;
            done.written = written;
            Ok(done)
        })
        .await
        .map_err(|error| WriteError::Failed(error.to_string()))?
    }

    /// Deletes the character file of `id`, and applies the removal in `portal`. A link is
    /// deleted, and the file that it names stays.
    ///
    /// # Errors
    ///
    /// A [`WriteError::Refused`] for a fake world or a world with no character file, and a
    /// [`WriteError::Failed`] for a failed delete.
    pub async fn remove_world(
        self: &Arc<Self>,
        portal: Portal,
        new_world: Arc<NewWorld>,
        id: WorldId,
    ) -> Result<WorldWritten, WriteError> {
        let store = Arc::clone(self);
        tokio::spawn(async move {
            let mut applied = store.reload.lock().await;
            let root = store.world_root(&id)?;
            let path = character_path(&id);
            let shown = id.clone();
            blocking(move || {
                let target = root.join(&path);
                match fs::symlink_metadata(&target) {
                    Ok(found) if !found.is_dir() => fs::remove_file(&target)
                        .map_err(|error| WriteError::Failed(format!("{path}: {error}"))),
                    Err(error) if error.kind() != io::ErrorKind::NotFound => {
                        Err(WriteError::Failed(format!("{path}: {error}")))
                    }
                    _ => Err(WriteError::Refused(format!(
                        "{shown}: no configured world has this id: {path} is not a file"
                    ))),
                }
            })
            .await?;
            // The client part reads the directory again, as after any write. The world leaves
            // the engine under the same lock as the delete, whatever the other files hold.
            store.reload_locked(false).await;
            let mut done = WorldWritten::default();
            if applied.remove(&id).is_some() {
                let (id, change, failure) = WorldEdit::Remove(id).apply(&portal, &new_world).await;
                done.change = change.map(|change| (id, change));
                done.failure = failure;
            } else {
                // The engine never had the world, such as a hand-written file before a reload.
                done.change = Some((id, WorldChange::Removed));
            }
            Ok(done)
        })
        .await
        .map_err(|error| WriteError::Failed(error.to_string()))?
    }

    /// The root of the configuration directory for a write of the world `id`.
    fn world_root(&self, id: &WorldId) -> Result<PathBuf, WriteError> {
        if self.fake_worlds.contains(id) {
            return Err(WriteError::Refused(format!(
                "{id}: a fake world has this id, so the server does not write it"
            )));
        }
        self.root.clone().ok_or_else(|| {
            WriteError::Refused("the server has no configuration directory".to_owned())
        })
    }

    /// Reads the directory again, as a write does, and applies the change of the world `id`
    /// alone. The applied set changes only for `id`.
    async fn apply_one(
        &self,
        applied: &mut BTreeMap<WorldId, ResolvedWorld>,
        portal: &Portal,
        new_world: &NewWorld,
        id: &WorldId,
    ) -> Result<WorldWritten, WriteError> {
        let (reloaded, snapshot) = self.reload_locked(false).await;
        let Some(snapshot) = snapshot else {
            let reasons: Vec<&str> = reloaded
                .notices
                .iter()
                .map(|notice| notice.text.as_str())
                .collect();
            return Err(WriteError::Failed(format!(
                "the files hold the change, but the server could not read the configuration directory again: {}",
                reasons.join("; ")
            )));
        };
        let load = WorldLoad::of(&snapshot);
        let edit = match load.worlds().iter().find(|world| world.id == *id) {
            Some(world) => {
                let old = applied.insert(id.clone(), world.clone());
                WorldEdit::of(old.as_ref(), world)
            }
            None if !load.keeps(id) && applied.remove(id).is_some() => {
                Some(WorldEdit::Remove(id.clone()))
            }
            None => None,
        };
        let mut done = WorldWritten::default();
        if let Some(edit) = edit {
            let (id, change, failure) = edit.apply(portal, new_world).await;
            done.change = change.map(|change| (id, change));
            done.failure = failure;
        }
        Ok(done)
    }
}

/// Runs `work` on a thread that may block.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, WriteError> + Send + 'static,
) -> Result<T, WriteError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| WriteError::Failed(error.to_string()))?
}

/// The checks of an add, and the files that it writes. It reads the directory only to ask
/// whether the character path exists, so a name in another case on a file system that ignores
/// case counts.
fn plan_add(root: &Path, snapshot: &DirSnapshot, request: &AddWorld) -> Result<Plan, WriteError> {
    let id = &request.id;
    let character = character_path(id);
    if snapshot.get(&character).is_some() || fs::symlink_metadata(root.join(&character)).is_ok() {
        return Err(WriteError::Refused(format!(
            "{id}: the world exists: {character} is there"
        )));
    }
    let login = request
        .login
        .as_ref()
        .map(|(name, secret)| (name.as_str(), secret));
    let character_text = character_text(login);
    let game = game_path(id.game());
    let with_character = |snapshot: &DirSnapshot| {
        snapshot.with_file(&character, character_text.clone().into_bytes())
    };
    let plan = if snapshot.get(&game).is_some() {
        check_game_flags(snapshot, &with_character(snapshot), request, &game)?;
        Plan {
            game: None,
            character: (character.clone(), character_text.clone()),
        }
    } else {
        let Some(extends) = request.extends.clone() else {
            let types: Vec<&str> = BUILT_IN_TYPES.iter().map(|(name, _)| *name).collect();
            return Err(WriteError::Refused(format!(
                "{game}: a new game needs --type: a built-in type ({}) or a user type",
                types.join(", ")
            )));
        };
        let text = NewGame {
            host: request.host.clone(),
            port: request.port,
            tls: request.tls,
            extends,
        }
        .text();
        Plan {
            game: Some((game.clone(), text)),
            character: (character.clone(), character_text.clone()),
        }
    };
    let mut full = with_character(snapshot);
    if let Some((path, text)) = &plan.game {
        full = full.with_file(path, text.clone().into_bytes());
    }
    resolved(&full, id, &[&game, &character])?;
    Ok(plan)
}

/// The world `id` of `snapshot`, or the errors that hold it back: each error of a file in
/// `paths`, of `global.toml`, or that names the world, and else each error.
fn resolved(
    snapshot: &DirSnapshot,
    id: &WorldId,
    paths: &[&str],
) -> Result<ResolvedWorld, WriteError> {
    let load = WorldLoad::of(snapshot);
    if let Some(world) = load.worlds().iter().find(|world| world.id == *id) {
        return Ok(world.clone());
    }
    let shown = id.to_string();
    let errors: Vec<String> = load.errors().iter().map(ToString::to_string).collect();
    let near: Vec<&String> = load
        .errors()
        .iter()
        .zip(&errors)
        .filter(|(error, text)| {
            paths.contains(&error.path()) || error.path() == "global.toml" || text.contains(&shown)
        })
        .map(|(_, text)| text)
        .collect();
    let reasons: Vec<&String> = if near.is_empty() {
        errors.iter().collect()
    } else {
        near
    };
    let reasons: Vec<&str> = reasons.iter().map(|text| text.as_str()).collect();
    Err(WriteError::Refused(if reasons.is_empty() {
        format!("{id}: the world does not resolve")
    } else {
        reasons.join("; ")
    }))
}

/// Refuses a game flag that differs from the value that the world gets from its layers without
/// the flag. `--type` compares with the `extends` of the game file.
fn check_game_flags(
    snapshot: &DirSnapshot,
    with_character: &DirSnapshot,
    request: &AddWorld,
    game: &str,
) -> Result<(), WriteError> {
    let world = resolved(with_character, &request.id, &[game])?;
    let differs = |field: &str, old: &dyn std::fmt::Display, new: &dyn std::fmt::Display| {
        WriteError::Refused(format!(
            "{game}: {field} is {old}, not {new}: edit the game file to change it"
        ))
    };
    if let Some(host) = &request.host
        && *host != world.host
    {
        return Err(differs(
            "host",
            &format!("{:?}", world.host),
            &format!("{host:?}"),
        ));
    }
    if let Some(port) = request.port
        && port != world.port
    {
        return Err(differs("port", &world.port, &port));
    }
    if let Some(tls) = request.tls
        && tls != world.tls
    {
        return Err(differs("tls", &world.tls, &tls));
    }
    if let Some(extends) = &request.extends {
        let current = snapshot
            .get(game)
            .and_then(|entry| entry.text().ok())
            .and_then(|text| text.parse::<toml_edit::DocumentMut>().ok())
            .and_then(|doc| {
                doc.get("extends")
                    .and_then(|item| item.as_str().map(str::to_owned))
            });
        if current.as_deref() != Some(extends.as_str()) {
            let old = current.map_or_else(|| "not set".to_owned(), |name| format!("{name:?}"));
            return Err(differs("extends", &old, &format!("{extends:?}")));
        }
    }
    Ok(())
}

/// Makes the directories of `plan` and writes its files. If the write of the character file
/// fails, it deletes the game file that it wrote.
fn write_plan(root: &Path, plan: Plan) -> Result<Vec<String>, WriteError> {
    let failed = |error: write::DirError| match error {
        write::DirError::NotADirectory(text) => WriteError::Refused(text),
        write::DirError::Failed(text) => WriteError::Failed(text),
    };
    let (character, character_text) = plan.character;
    let mut written = Vec::new();
    write::ensure_dir(root, &root.display().to_string()).map_err(failed)?;
    if let Some((game, text)) = &plan.game {
        write::ensure_dir(&root.join("games"), "games").map_err(failed)?;
        write::write_whole(&root.join(game), game, text).map_err(WriteError::Failed)?;
        written.push(game.clone());
    }
    let dir = character.rsplit_once('/').map_or("", |(dir, _)| dir);
    let done = write::ensure_dir(&root.join(dir), dir)
        .map_err(failed)
        .and_then(|()| {
            write::write_whole(&root.join(&character), &character, &character_text)
                .map_err(WriteError::Failed)
        });
    if let Err(error) = done {
        if let Some((game, _)) = &plan.game {
            let _ = fs::remove_file(root.join(game));
        }
        return Err(error);
    }
    written.push(character);
    Ok(written)
}
