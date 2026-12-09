//! The files of a new world: their paths, and the text of a new game file and of a new
//! character file.

use toml::{Table, Value};

use super::FieldError;
use super::check::check_login;
use super::snapshot::SCRIPTS_DIR;
use crate::id::{PART_RULE, WorldId, is_part};
use crate::secret::SecretRef;

/// The path of the game file of the world `id`, relative to the configuration directory.
#[must_use]
pub fn game_path(id: &WorldId) -> String {
    format!("games/{}.toml", id.game())
}

/// The path of the character file of `id`, relative to the configuration directory.
#[must_use]
pub fn character_path(id: &WorldId) -> String {
    format!("characters/{}/{}.toml", id.game(), id.character())
}

/// The path of the directory of the scripts of the character `id`, relative to the
/// configuration directory.
#[must_use]
pub fn character_scripts_path(id: &WorldId) -> String {
    format!("{SCRIPTS_DIR}/characters/{}/{}", id.game(), id.character())
}

/// The fields of a new game file. A value is left out of the file when it is none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewGame {
    host: Option<String>,
    port: Option<u16>,
    tls: Option<bool>,
    extends: String,
}

impl NewGame {
    /// The fields of a new game that extends the type `extends`.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] when `extends` is not the name of a type, `host` is empty, or `port`
    /// is 0.
    pub fn new(
        extends: String,
        host: Option<String>,
        port: Option<u16>,
        tls: Option<bool>,
    ) -> Result<Self, FieldError> {
        if extends.is_empty() {
            return Err(FieldError::new("extends", "must name a type"));
        }
        if !is_part(&extends) {
            return Err(FieldError::new("extends", format!("the name {PART_RULE}")));
        }
        if host.as_deref() == Some("") {
            return Err(FieldError::new("host", "must not be empty"));
        }
        if port == Some(0) {
            return Err(FieldError::new("port", "must be from 1 to 65535"));
        }
        Ok(Self {
            host,
            port,
            tls,
            extends,
        })
    }

    /// The text of the game file.
    #[must_use]
    pub fn text(&self) -> String {
        let mut table = Table::new();
        table.insert("extends".to_owned(), Value::String(self.extends.clone()));
        if let Some(host) = &self.host {
            table.insert("host".to_owned(), Value::String(host.clone()));
        }
        if let Some(port) = self.port {
            table.insert("port".to_owned(), Value::Integer(i64::from(port)));
        }
        if let Some(enabled) = self.tls {
            let mut tls = Table::new();
            tls.insert("enabled".to_owned(), Value::Boolean(enabled));
            table.insert("tls".to_owned(), Value::Table(tls));
        }
        table.to_string()
    }
}

/// The login of a new character file: a name and a secret reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewLogin {
    name: String,
    secret: SecretRef,
}

impl NewLogin {
    /// The login with the name `name` and the password at `secret`.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] of `login.name` when `name` is empty or holds a CR or an LF.
    pub fn new(name: String, secret: SecretRef) -> Result<Self, FieldError> {
        if name.is_empty() {
            return Err(FieldError::new("login.name", "must not be empty"));
        }
        check_login(Some(&name), None)?;
        Ok(Self { name, secret })
    }

    /// The login name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// The text of a new character file: `[login]` with `name` and `secret`, or an empty file for a
/// world that logs in by hand.
#[must_use]
pub fn character_text(login: Option<&NewLogin>) -> String {
    let Some(login) = login else {
        return String::new();
    };
    let mut fields = Table::new();
    fields.insert("name".to_owned(), Value::String(login.name.clone()));
    fields.insert("secret".to_owned(), Value::String(login.secret.to_string()));
    let mut table = Table::new();
    table.insert("login".to_owned(), Value::Table(fields));
    table.to_string()
}
