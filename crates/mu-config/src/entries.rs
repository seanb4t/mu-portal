//! The names of the entries that a key can run, and the key context of each.

/// A key context: the set of keys that applies while the client is in one state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyContext {
    /// The panes, with no modal open. The table `[keys]` binds its keys.
    Panes,
    /// An open modal. The table `[keys.modal]` binds its keys.
    Modal,
}

/// The name of the table in `[keys]` that binds the keys of [`KeyContext::Modal`].
pub const MODAL_TABLE: &str = "modal";

impl KeyContext {
    /// The path of the table of the context, such as `keys.modal`.
    #[must_use]
    pub fn table(self) -> String {
        match self {
            Self::Panes => crate::KEYS_TABLE.to_owned(),
            Self::Modal => crate::keyed_path(crate::KEYS_TABLE, MODAL_TABLE),
        }
    }

    /// The path of the binding of `key` in the table of the context, such as `keys.modal.esc`.
    #[must_use]
    pub fn path(self, key: &str) -> String {
        crate::keyed_path(&self.table(), key)
    }
}

/// The key contexts in which an entry runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contexts {
    /// Only the panes.
    Panes,
    /// Only a modal.
    Modal,
    /// The panes and a modal.
    Both,
}

impl Contexts {
    /// Whether the entry runs in `context`.
    #[must_use]
    pub const fn has(self, context: KeyContext) -> bool {
        matches!(
            (self, context),
            (Self::Both, _) | (Self::Panes, KeyContext::Panes) | (Self::Modal, KeyContext::Modal)
        )
    }
}

/// The name of one entry, whether it needs an argument, and its key contexts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryName {
    /// The name, in lowercase words joined with `-`.
    pub name: &'static str,
    /// Whether the entry refuses to run without an argument, so that no key can run it.
    pub needs_arg: bool,
    /// The key contexts in which a key can run it.
    pub contexts: Contexts,
}

const fn plain(name: &'static str) -> EntryName {
    EntryName {
        name,
        needs_arg: false,
        contexts: Contexts::Panes,
    }
}

const fn needs(name: &'static str) -> EntryName {
    EntryName {
        name,
        needs_arg: true,
        contexts: Contexts::Panes,
    }
}

const fn modal(name: &'static str) -> EntryName {
    EntryName {
        name,
        needs_arg: false,
        contexts: Contexts::Modal,
    }
}

const fn both(name: &'static str) -> EntryName {
    EntryName {
        name,
        needs_arg: false,
        contexts: Contexts::Both,
    }
}

/// Every entry of the terminal client, in the order of its registry.
pub const ENTRY_NAMES: &[EntryName] = &[
    plain("send"),
    plain("send-lines"),
    plain("newline"),
    plain("join-lines"),
    plain("delete-to-line-start"),
    plain("undo"),
    plain("redo"),
    plain("ignore"),
    plain("history-prev"),
    plain("history-next"),
    plain("scroll-page-up"),
    plain("scroll-page-down"),
    plain("scroll-up"),
    plain("scroll-down"),
    plain("scroll-top"),
    plain("scroll-bottom"),
    plain("focus-1"),
    plain("focus-2"),
    plain("focus-3"),
    plain("focus-4"),
    plain("focus-5"),
    plain("focus-6"),
    plain("focus-7"),
    plain("focus-8"),
    plain("focus-9"),
    plain("alert-dismiss"),
    plain("focus-next"),
    plain("focus-prev"),
    plain("editor-next"),
    needs("focus"),
    plain("connect"),
    plain("disconnect"),
    needs("place"),
    needs("pane-hide"),
    needs("pane-size"),
    plain("pane-next"),
    needs("layout-use"),
    needs("layout-save"),
    plain("layout-list"),
    plain("layout-next"),
    plain("layout-plan"),
    needs("layout-insert"),
    needs("layout-delete"),
    needs("layout-edit"),
    plain("layout-here"),
    plain("arrange"),
    modal("modal-close"),
    modal("modal-up"),
    modal("modal-down"),
    modal("modal-page-up"),
    modal("modal-page-down"),
    modal("modal-top"),
    modal("modal-bottom"),
    modal("modal-run"),
    modal("modal-erase"),
    both("help"),
    both("commands"),
    both("quit"),
];

impl EntryName {
    /// The entry named `name`.
    #[must_use]
    pub fn named(name: &str) -> Option<&'static Self> {
        ENTRY_NAMES.iter().find(|entry| entry.name == name)
    }
}
