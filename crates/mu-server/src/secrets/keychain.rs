//! The Keychain backend: a generic password for each service and account.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use mu_core::Secret;
use thiserror::Error;

/// An item to write: its password, and the label and the comment that the Keychain shows.
pub struct NewItem<'a> {
    /// The password.
    pub password: &'a str,
    /// The name of the item in Keychain Access.
    pub label: &'a str,
    /// The note of the item in Keychain Access.
    pub comment: &'a str,
}

/// A failed call of a Keychain. No error holds a password.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum KeychainError {
    /// No item has this service and account.
    #[error("the Keychain has no such item")]
    Missing,
    /// The item is not Unicode.
    #[error("the item is not Unicode")]
    NotUnicode,
    /// The call needs a person, for a dialog or an unlock, and the server never asks one.
    #[error("the Keychain asks for a person to allow the access, and the server never asks")]
    NeedsPerson,
    /// Another error of the Keychain.
    #[error("{0}")]
    Other(String),
}

/// A Keychain. Each call blocks, so an async caller runs it in `spawn_blocking`.
pub trait Keychain: Send + Sync + 'static {
    /// The password of the item.
    ///
    /// # Errors
    ///
    /// [`KeychainError::Missing`] when no item has this service and account.
    fn get(&self, service: &str, account: &str) -> Result<Secret, KeychainError>;

    /// Writes the item, in place of an item with the same service and account.
    ///
    /// # Errors
    ///
    /// A [`KeychainError`] of the write.
    fn set(&self, service: &str, account: &str, item: &NewItem<'_>) -> Result<(), KeychainError>;

    /// Deletes the item.
    ///
    /// # Errors
    ///
    /// [`KeychainError::Missing`] when no item has this service and account.
    fn delete(&self, service: &str, account: &str) -> Result<(), KeychainError>;

    /// The accounts of the items of `service`, sorted.
    ///
    /// # Errors
    ///
    /// A [`KeychainError`] of the search.
    fn names(&self, service: &str) -> Result<Vec<String>, KeychainError>;
}

/// A stored item of [`MemoryKeychain`].
struct Stored {
    password: Secret,
    label: String,
    comment: String,
}

/// A Keychain in the memory of the process, for tests: `MU_KEYCHAIN=memory`.
#[derive(Default)]
pub struct MemoryKeychain {
    items: Mutex<BTreeMap<(String, String), Stored>>,
}

impl MemoryKeychain {
    /// An empty Keychain.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The label and the comment of the item, if it exists.
    #[must_use]
    pub fn shown(&self, service: &str, account: &str) -> Option<(String, String)> {
        self.items()
            .get(&(service.to_owned(), account.to_owned()))
            .map(|stored| (stored.label.clone(), stored.comment.clone()))
    }

    fn items(&self) -> std::sync::MutexGuard<'_, BTreeMap<(String, String), Stored>> {
        self.items.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Keychain for MemoryKeychain {
    fn get(&self, service: &str, account: &str) -> Result<Secret, KeychainError> {
        self.items()
            .get(&(service.to_owned(), account.to_owned()))
            .map(|stored| stored.password.clone())
            .ok_or(KeychainError::Missing)
    }

    fn set(&self, service: &str, account: &str, item: &NewItem<'_>) -> Result<(), KeychainError> {
        self.items().insert(
            (service.to_owned(), account.to_owned()),
            Stored {
                password: Secret::new(item.password.to_owned()),
                label: item.label.to_owned(),
                comment: item.comment.to_owned(),
            },
        );
        Ok(())
    }

    fn delete(&self, service: &str, account: &str) -> Result<(), KeychainError> {
        self.items()
            .remove(&(service.to_owned(), account.to_owned()))
            .map(drop)
            .ok_or(KeychainError::Missing)
    }

    fn names(&self, service: &str) -> Result<Vec<String>, KeychainError> {
        Ok(self
            .items()
            .keys()
            .filter(|(item_service, _)| item_service == service)
            .map(|(_, account)| account.clone())
            .collect())
    }
}

/// Writes `new` with `add`, after the old item is deleted. If that write fails, it writes `old`
/// back, so a failed replace keeps the old password.
#[cfg(any(target_os = "macos", test))]
fn add_or_restore(
    old: Option<&[u8]>,
    new: &[u8],
    add: impl Fn(&[u8]) -> Result<(), KeychainError>,
) -> Result<(), KeychainError> {
    let Err(failed) = add(new) else {
        return Ok(());
    };
    match old.map(&add) {
        Some(Err(lost)) => Err(KeychainError::Other(format!(
            "{failed}; the old item is deleted, and its write back failed: {lost}"
        ))),
        _ => Err(failed),
    }
}

#[cfg(target_os = "macos")]
pub use apple::AppleKeychain;

#[cfg(target_os = "macos")]
mod apple {
    use std::sync::OnceLock;

    use mu_core::Secret;
    use security_framework::base::Error;
    use security_framework::item::{ItemClass, ItemSearchOptions, Limit, SearchResult};
    use security_framework::os::macos::keychain::{KeychainUserInteractionLock, SecKeychain};
    use security_framework::passwords::{
        PasswordOptions, delete_generic_password, generic_password, set_generic_password_options,
    };

    use super::{Keychain, KeychainError, NewItem};

    const ITEM_NOT_FOUND: i32 = -25300;
    const INTERACTION_NOT_ALLOWED: i32 = -25308;
    const AUTH_FAILED: i32 = -25293;

    /// The lock that keeps the interaction of the Security framework off. The setting holds for
    /// the whole process, and the lock turns it on again when it drops, so it never drops.
    static NO_INTERACTION: OnceLock<Result<KeychainUserInteractionLock, i32>> = OnceLock::new();

    fn no_interaction() -> Result<(), KeychainError> {
        match NO_INTERACTION
            .get_or_init(|| SecKeychain::disable_user_interaction().map_err(Error::code))
        {
            Ok(_) => Ok(()),
            Err(code) => Err(KeychainError::Other(format!(
                "the server cannot turn off the dialogs of the Keychain: error {code}"
            ))),
        }
    }

    fn error(error: Error) -> KeychainError {
        match error.code() {
            ITEM_NOT_FOUND => KeychainError::Missing,
            INTERACTION_NOT_ALLOWED | AUTH_FAILED => KeychainError::NeedsPerson,
            _ => KeychainError::Other(error.to_string()),
        }
    }

    /// The login Keychain of the user that runs the server, with no dialog.
    pub struct AppleKeychain(());

    impl AppleKeychain {
        /// Turns off the dialogs of the Keychain for the process.
        ///
        /// # Errors
        ///
        /// A [`KeychainError`] when the setting fails.
        pub fn new() -> Result<Self, KeychainError> {
            no_interaction()?;
            Ok(Self(()))
        }
    }

    impl Keychain for AppleKeychain {
        fn get(&self, service: &str, account: &str) -> Result<Secret, KeychainError> {
            no_interaction()?;
            let bytes = generic_password(PasswordOptions::new_generic_password(service, account))
                .map_err(error)?;
            String::from_utf8(bytes)
                .map(Secret::new)
                .map_err(|_| KeychainError::NotUnicode)
        }

        fn set(
            &self,
            service: &str,
            account: &str,
            item: &NewItem<'_>,
        ) -> Result<(), KeychainError> {
            no_interaction()?;
            let old =
                match generic_password(PasswordOptions::new_generic_password(service, account)) {
                    Ok(bytes) => Some(bytes),
                    Err(found) if found.code() == ITEM_NOT_FOUND => None,
                    Err(other) => return Err(error(other)),
                };
            // The update path of the crate matches the label and the comment too, so an item
            // with another label is not found. The old item goes first.
            match delete_generic_password(service, account).map_err(error) {
                Ok(()) | Err(KeychainError::Missing) => {}
                Err(other) => return Err(other),
            }
            super::add_or_restore(old.as_deref(), item.password.as_bytes(), |password| {
                let mut options = PasswordOptions::new_generic_password(service, account);
                options.set_label(item.label);
                options.set_comment(item.comment);
                set_generic_password_options(password, options).map_err(error)
            })
        }

        fn delete(&self, service: &str, account: &str) -> Result<(), KeychainError> {
            no_interaction()?;
            delete_generic_password(service, account).map_err(error)
        }

        fn names(&self, service: &str) -> Result<Vec<String>, KeychainError> {
            no_interaction()?;
            let found = ItemSearchOptions::new()
                .class(ItemClass::generic_password())
                .service(service)
                .load_attributes(true)
                .limit(Limit::All)
                .search();
            let results = match found.map_err(error) {
                Ok(results) => results,
                Err(KeychainError::Missing) => return Ok(Vec::new()),
                Err(other) => return Err(other),
            };
            let mut names: Vec<String> = results
                .iter()
                .filter_map(SearchResult::simplify_dict)
                .filter_map(|mut attributes| attributes.remove("acct"))
                .collect();
            names.sort();
            Ok(names)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// The writes of [`add_or_restore`], where a write of `refused` fails.
    fn writes(old: Option<&[u8]>, refused: &[&[u8]]) -> (Result<(), KeychainError>, Vec<Vec<u8>>) {
        let written = RefCell::new(Vec::new());
        let result = add_or_restore(old, b"new", |password| {
            written.borrow_mut().push(password.to_vec());
            if refused.contains(&password) {
                Err(KeychainError::Other("refused".to_owned()))
            } else {
                Ok(())
            }
        });
        (result, written.into_inner())
    }

    #[test]
    fn a_failed_replace_writes_the_old_item_back() {
        let (result, written) = writes(Some(b"old"), &[b"new"]);
        assert_eq!(result, Err(KeychainError::Other("refused".to_owned())));
        assert_eq!(written, [b"new".to_vec(), b"old".to_vec()]);
    }

    #[test]
    fn a_failed_write_back_says_that_the_old_item_is_gone() {
        let (result, _) = writes(Some(b"old"), &[b"new", b"old"]);
        let Err(KeychainError::Other(text)) = result else {
            panic!("{result:?}");
        };
        assert!(text.contains("the old item is deleted"), "{text}");
    }

    #[test]
    fn a_replace_that_works_writes_once() {
        let (result, written) = writes(Some(b"old"), &[]);
        assert_eq!(result, Ok(()));
        assert_eq!(written, [b"new".to_vec()]);
    }

    /// The contract of [`Keychain`]: set, get, replace, delete, names. `service` is a service
    /// that holds no item.
    fn keychain_contract(keychain: &dyn Keychain, service: &str) {
        let item = |password| NewItem {
            password,
            label: "mu test",
            comment: "telnet://mux.example.org:4201",
        };
        assert_eq!(
            keychain.get(service, "alpha/aria").unwrap_err(),
            KeychainError::Missing
        );
        keychain
            .set(service, "alpha/aria", &item("s3cret-pw"))
            .unwrap();
        keychain
            .set(service, "alpha/bea", &item("other-pw"))
            .unwrap();
        assert_eq!(
            keychain.get(service, "alpha/aria").unwrap().expose(),
            "s3cret-pw"
        );
        keychain
            .set(service, "alpha/aria", &item("new-pw"))
            .unwrap();
        assert_eq!(
            keychain.get(service, "alpha/aria").unwrap().expose(),
            "new-pw"
        );
        assert_eq!(
            keychain.names(service).unwrap(),
            ["alpha/aria", "alpha/bea"]
        );
        keychain.delete(service, "alpha/aria").unwrap();
        keychain.delete(service, "alpha/bea").unwrap();
        assert_eq!(
            keychain.delete(service, "alpha/aria"),
            Err(KeychainError::Missing)
        );
        assert_eq!(keychain.names(service).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn the_memory_keychain_keeps_the_contract() {
        keychain_contract(&MemoryKeychain::new(), "mu");
    }

    #[test]
    fn the_memory_keychain_keeps_the_label_and_the_comment() {
        let keychain = MemoryKeychain::new();
        let item = NewItem {
            password: "s3cret-pw",
            label: "mu alpha/aria",
            comment: "telnets://mux.example.org:4201",
        };
        keychain.set("mu", "alpha/aria", &item).unwrap();
        assert_eq!(
            keychain.shown("mu", "alpha/aria"),
            Some((
                "mu alpha/aria".to_owned(),
                "telnets://mux.example.org:4201".to_owned()
            ))
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_apple_keychain_keeps_the_contract() {
        let service = format!("mu-test-{}", mu_core::Ulid::generate());
        let keychain = AppleKeychain::new().unwrap();
        let run = std::panic::catch_unwind(|| keychain_contract(&keychain, &service));
        for account in keychain.names(&service).unwrap_or_default() {
            let _ = keychain.delete(&service, &account);
        }
        run.unwrap();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_read_of_an_item_that_mu_wrote() {
        let service = format!("mu-test-{}", mu_core::Ulid::generate());
        let item = NewItem {
            password: "s3cret-pw",
            label: "mu test",
            comment: "telnet://mux.example.org:4201",
        };
        AppleKeychain::new()
            .unwrap()
            .set(&service, "alpha/aria", &item)
            .unwrap();
        let keychain = AppleKeychain::new().unwrap();
        let read = keychain.get(&service, "alpha/aria");
        let _ = keychain.delete(&service, "alpha/aria");
        assert_eq!(read.unwrap().expose(), "s3cret-pw");
    }
}
