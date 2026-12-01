//! The worlds that the engine holds now.

use std::collections::BTreeMap;
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use tokio::sync::{mpsc, watch};

use crate::id::WorldId;
use crate::session::{Request, Settings, WorldStatus};
use crate::world::LineBreak;

/// What the engine holds of one listed world.
pub(crate) struct Entry {
    pub(crate) requests: mpsc::UnboundedSender<Request>,
    pub(crate) status: watch::Receiver<WorldStatus>,
    /// The line break that the session uses. Only the session writes it.
    pub(crate) line_break: watch::Receiver<Option<LineBreak>>,
    /// Whether the world leaves when it has no connection and no wait.
    pub(crate) retired: bool,
}

impl Entry {
    /// Gives the session `settings` for its next connect, and ends a retire.
    pub(crate) fn take(&mut self, settings: Settings) {
        self.retired = false;
        // A closed channel means the server stops.
        let _ = self.requests.send(Request::Replace(Box::new(settings)));
    }
}

/// The entry of each listed world. Only the session of a world removes its entry, and it does so
/// only while the entry is retired, so one id never has two sessions. No lock is held across an
/// await.
#[derive(Default)]
pub(crate) struct Registry(RwLock<BTreeMap<WorldId, Entry>>);

/// The registry that the engine and each session share.
pub(crate) type Router = Arc<Registry>;

impl Registry {
    pub(crate) fn read(&self) -> RwLockReadGuard<'_, BTreeMap<WorldId, Entry>> {
        self.0.read().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn write(&self) -> RwLockWriteGuard<'_, BTreeMap<WorldId, Entry>> {
        self.0.write().unwrap_or_else(PoisonError::into_inner)
    }

    /// The command channel of `world`, or none for a world that is not listed.
    pub(crate) fn sender(&self, world: &WorldId) -> Option<mpsc::UnboundedSender<Request>> {
        self.read().get(world).map(|entry| entry.requests.clone())
    }

    /// Whether `world` is listed and retired.
    pub(crate) fn is_retired(&self, world: &WorldId) -> bool {
        self.read().get(world).is_some_and(|entry| entry.retired)
    }

    /// Removes the entry of `world` if it is retired, and tells whether it did.
    pub(crate) fn leave(&self, world: &WorldId) -> bool {
        let mut worlds = self.write();
        let retired = worlds.get(world).is_some_and(|entry| entry.retired);
        if retired {
            worlds.remove(world);
        }
        retired
    }
}
