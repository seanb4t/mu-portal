//! The stores of the secrets of the server: one router, with a backend for each form of a
//! reference.

pub mod keychain;
pub mod onepassword;

use std::ffi::OsString;
use std::sync::Arc;

use futures::future::BoxFuture;
use mu_core::{EnvSecretStore, Secret, SecretError, SecretRef, SecretStore};
use thiserror::Error;

use self::keychain::{Keychain, KeychainError};
use self::onepassword::OnePassword;

/// The Keychain service of the item of each world.
pub const WORLD_SERVICE: &str = "mu";

/// The Keychain service of each secret of the server itself.
pub const SERVER_SERVICE: &str = "mu-server";

/// The default reference of the token of the 1Password service account.
pub const DEFAULT_TOKEN: &str = "keychain:mu-server/op-service-account";

/// The settings of the table `[secrets.onepassword]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnePasswordSettings {
    /// The vault of each item that the server writes.
    pub vault: Option<String>,
    /// The reference of the token of the service account: `env:` or `keychain:`.
    pub token: SecretRef,
    /// The program `op`.
    pub program: OsString,
}

impl Default for OnePasswordSettings {
    fn default() -> Self {
        Self {
            vault: None,
            token: DEFAULT_TOKEN.parse().unwrap_or(SecretRef::Keychain {
                service: SERVER_SERVICE.to_owned(),
                account: "op-service-account".to_owned(),
            }),
            program: OsString::from("op"),
        }
    }
}

/// The store of each password that the server gets through the API.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreKind {
    /// The Keychain, under the service [`WORLD_SERVICE`].
    Keychain,
    /// 1Password, in the vault of [`OnePasswordSettings`].
    OnePassword,
}

impl StoreKind {
    /// The name of the store in `server.toml`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Keychain => "keychain",
            Self::OnePassword => "onepassword",
        }
    }
}

/// Settings that the router refuses.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum RouterError {
    /// The token of the service account is in 1Password, which needs the token to read it.
    #[error(
        "[secrets.onepassword] service_account_token cannot be an op:// reference, because \
         1Password needs the token to read it"
    )]
    TokenInOnePassword,
}

/// The store of the server: it sends each reference to the backend of its form.
pub struct SecretRouter {
    env: Box<dyn SecretStore>,
    keychain: Option<Arc<dyn Keychain>>,
    onepassword: OnePassword,
    settings: OnePasswordSettings,
    store: Option<StoreKind>,
}

impl SecretRouter {
    /// A router with `keychain`, if the server has one, and the settings of 1Password.
    ///
    /// # Errors
    ///
    /// [`RouterError::TokenInOnePassword`] for an `op://` token.
    pub fn new(
        keychain: Option<Arc<dyn Keychain>>,
        settings: OnePasswordSettings,
    ) -> Result<Self, RouterError> {
        if matches!(settings.token, SecretRef::OnePassword(_)) {
            return Err(RouterError::TokenInOnePassword);
        }
        Ok(Self {
            env: Box::new(EnvSecretStore::new()),
            keychain,
            onepassword: OnePassword::new(settings.program.clone()),
            settings,
            store: None,
        })
    }

    /// A router that reads the environment of the process and nothing else, with no store.
    #[must_use]
    pub fn env_only() -> Self {
        Self {
            env: Box::new(EnvSecretStore::new()),
            keychain: None,
            onepassword: OnePassword::new(OnePasswordSettings::default().program),
            settings: OnePasswordSettings::default(),
            store: None,
        }
    }

    /// The same router, with `store` for each password that the server gets.
    #[must_use]
    pub fn with_store(mut self, store: Option<StoreKind>) -> Self {
        self.store = store;
        self
    }

    /// The store of each password that the server gets, if it has one.
    #[must_use]
    pub fn store(&self) -> Option<StoreKind> {
        self.store
    }

    /// The same router, with `env` in place of the environment of the process.
    #[must_use]
    pub fn with_env(mut self, env: impl SecretStore + 'static) -> Self {
        self.env = Box::new(env);
        self
    }

    /// The Keychain of the server, if it has one.
    #[must_use]
    pub fn keychain(&self) -> Option<&Arc<dyn Keychain>> {
        self.keychain.as_ref()
    }

    /// The settings of 1Password.
    #[must_use]
    pub fn onepassword(&self) -> &OnePasswordSettings {
        &self.settings
    }

    async fn keychain_get(&self, reference: &SecretRef) -> Result<Secret, SecretError> {
        let SecretRef::Keychain { service, account } = reference else {
            return Err(store_error(reference, "not a Keychain reference"));
        };
        let Some(keychain) = self.keychain.clone() else {
            return Err(store_error(reference, "the server has no Keychain"));
        };
        let (service, account) = (service.clone(), account.clone());
        let read = tokio::task::spawn_blocking(move || keychain.get(&service, &account))
            .await
            .map_err(|error| store_error(reference, &error.to_string()))?;
        read.map_err(|error| match error {
            KeychainError::Missing => SecretError::Missing(reference.clone()),
            KeychainError::NotUnicode => SecretError::NotUnicode(reference.clone()),
            other => store_error(reference, &other.to_string()),
        })
    }

    /// The token of the service account, read with no run of `op`.
    async fn token(&self, reference: &SecretRef) -> Result<Secret, SecretError> {
        let token = &self.settings.token;
        let read = match token {
            SecretRef::Keychain { .. } => self.keychain_get(token).await,
            _ => self.env.get(token).await,
        };
        read.map_err(|error| {
            store_error(
                reference,
                &format!(
                    "[secrets.onepassword] cannot read the token of the service account: {error}"
                ),
            )
        })
    }

    async fn read(&self, reference: &SecretRef) -> Result<Secret, SecretError> {
        match reference {
            SecretRef::Env(_) => self.env.get(reference).await,
            SecretRef::Keychain { .. } => self.keychain_get(reference).await,
            SecretRef::OnePassword(_) => {
                let token = self.token(reference).await?;
                self.onepassword.read(reference, &token).await
            }
        }
    }
}

impl SecretStore for SecretRouter {
    fn get<'a>(&'a self, reference: &'a SecretRef) -> BoxFuture<'a, Result<Secret, SecretError>> {
        Box::pin(self.read(reference))
    }
}

fn store_error(reference: &SecretRef, cause: &str) -> SecretError {
    SecretError::Store {
        reference: reference.clone(),
        cause: cause.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::ffi::OsString;
    use std::fs;
    use std::process::Command;

    use mu_core::load_password;
    use mu_core::secret::contract::secret_store_contract;
    use serde_json::json;

    use super::keychain::{MemoryKeychain, NewItem};
    use super::onepassword::tests::FakeOp;
    use super::*;

    fn token_env() -> EnvSecretStore<impl Fn(&str) -> Option<OsString> + Send + Sync> {
        EnvSecretStore::with_lookup(|name: &str| {
            (name == "OP_TOKEN").then(|| OsString::from("tok"))
        })
    }

    fn router(fake: &FakeOp) -> SecretRouter {
        let settings = OnePasswordSettings {
            vault: Some("MUSH".to_owned()),
            token: "env:OP_TOKEN".parse().unwrap(),
            program: fake.program().into(),
        };
        SecretRouter::new(Some(Arc::new(MemoryKeychain::new())), settings)
            .unwrap()
            .with_env(token_env())
    }

    fn reference(text: &str) -> SecretRef {
        text.parse().unwrap()
    }

    #[tokio::test]
    async fn the_router_keeps_the_contract_with_the_memory_keychain() {
        let keychain = Arc::new(MemoryKeychain::new());
        let item = NewItem {
            password: "s3cret-pw",
            label: "mu alpha/aria",
            comment: "",
        };
        keychain.set(WORLD_SERVICE, "alpha/aria", &item).unwrap();
        let router = SecretRouter::new(Some(keychain), OnePasswordSettings::default()).unwrap();
        secret_store_contract(
            &router,
            &reference("keychain:mu/alpha/aria"),
            "s3cret-pw",
            &reference("keychain:mu/alpha/bea"),
        )
        .await;
    }

    #[tokio::test]
    async fn a_keychain_read_with_no_keychain_names_the_reference() {
        let router = SecretRouter::new(None, OnePasswordSettings::default()).unwrap();
        let error = load_password(&router, &reference("keychain:mu/alpha/aria"))
            .await
            .unwrap_err();
        assert!(
            error.to_string().contains("keychain:mu/alpha/aria"),
            "{error}"
        );
        assert!(error.to_string().contains("no Keychain"), "{error}");
    }

    #[tokio::test]
    async fn the_1password_store_keeps_the_contract() {
        let fake = FakeOp::new(&json!({"values": {"op://MUSH/aria/password": "s3cret-pw"}}));
        secret_store_contract(
            &router(&fake),
            &reference("op://MUSH/aria/password"),
            "s3cret-pw",
            &reference("op://MUSH/bea/password"),
        )
        .await;
        let runs = fake.runs();
        assert_eq!(runs[0]["args"], json!(["read", "op://MUSH/aria/password"]));
        for run in &runs {
            let names: BTreeSet<&str> = run["env"]
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            assert_eq!(
                names,
                BTreeSet::from([
                    "HOME",
                    "OP_BIOMETRIC_UNLOCK_ENABLED",
                    "OP_SERVICE_ACCOUNT_TOKEN",
                    "PATH"
                ])
            );
            assert_eq!(run["env"]["OP_SERVICE_ACCOUNT_TOKEN"], "tok");
            assert_eq!(run["env"]["OP_BIOMETRIC_UNLOCK_ENABLED"], "false");
            assert_eq!(run["stdin"], "");
        }
    }

    #[tokio::test]
    async fn an_error_of_op_names_the_reference_and_the_cause() {
        let fake = FakeOp::new(&json!({"mode": "fail", "stderr": "item not found\nmore\n"}));
        let error = load_password(&router(&fake), &reference("op://MUSH/aria/password"))
            .await
            .unwrap_err();
        let text = error.to_string();
        assert!(text.contains("op://MUSH/aria/password"), "{text}");
        assert!(text.contains("item not found"), "{text}");
        assert!(!text.contains("more"), "{text}");
    }

    #[tokio::test]
    async fn op_has_no_terminal() {
        let fake = FakeOp::new(&json!({"values": {"op://MUSH/aria/password": "s3cret-pw"}}));
        load_password(&router(&fake), &reference("op://MUSH/aria/password"))
            .await
            .unwrap();
        let run = &fake.runs()[0];
        assert_eq!(run["session_leader"], true, "{run}");
        assert_eq!(run["tty"], false, "{run}");
    }

    #[tokio::test]
    async fn with_no_token_op_never_runs() {
        let fake = FakeOp::new(&json!({"values": {"op://MUSH/aria/password": "s3cret-pw"}}));
        let settings = OnePasswordSettings {
            program: fake.program().into(),
            ..OnePasswordSettings::default()
        };
        let router = SecretRouter::new(Some(Arc::new(MemoryKeychain::new())), settings).unwrap();
        let error = load_password(&router, &reference("op://MUSH/aria/password"))
            .await
            .unwrap_err();
        let text = error.to_string();
        assert!(text.contains("[secrets.onepassword]"), "{text}");
        assert!(text.contains(DEFAULT_TOKEN), "{text}");
        assert_eq!(fake.runs(), Vec::<serde_json::Value>::new());
    }

    #[test]
    fn a_token_in_1password_is_refused() {
        let settings = OnePasswordSettings {
            token: reference("op://MUSH/token/credential"),
            ..OnePasswordSettings::default()
        };
        assert_eq!(
            SecretRouter::new(None, settings).err(),
            Some(RouterError::TokenInOnePassword)
        );
    }

    #[tokio::test]
    async fn a_1password_read_that_does_not_end() {
        let fake = FakeOp::new(&json!({"mode": "hang"}));
        let status = Command::new("mkfifo")
            .arg(fake.path().join("op.ready"))
            .status()
            .unwrap();
        assert!(status.success());
        let router = Arc::new(router(&fake));
        let read = tokio::spawn({
            let router = Arc::clone(&router);
            async move { load_password(router.as_ref(), &reference("op://MUSH/aria/password")).await }
        });
        // The FIFO opens when `op` runs and holds its lock, so the clock stops only then.
        let ready = fake.path().join("op.ready");
        let pid = tokio::task::spawn_blocking(move || fs::read_to_string(ready).unwrap())
            .await
            .unwrap();
        assert_ne!(pid, "");
        tokio::time::pause();
        let error = read.await.unwrap().unwrap_err();
        assert_eq!(
            error,
            SecretError::TimedOut(reference("op://MUSH/aria/password"))
        );
        // The lock of `op` is free only when its process has ended. A process that runs on
        // keeps it, and the test runner ends the test.
        let lock = fs::File::open(fake.path().join("op.lock")).unwrap();
        rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockExclusive).unwrap();
    }
}
