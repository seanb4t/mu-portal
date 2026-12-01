//! The files of a new world: their paths, and the text of a new game file and of a new
//! character file.

use toml::{Table, Value};

use crate::id::WorldId;
use crate::secret::SecretRef;

/// The path of the game file of `game`, relative to the configuration directory.
#[must_use]
pub fn game_path(game: &str) -> String {
    format!("games/{game}.toml")
}

/// The path of the character file of `id`, relative to the configuration directory.
#[must_use]
pub fn character_path(id: &WorldId) -> String {
    format!("characters/{}/{}.toml", id.game(), id.character())
}

/// The fields of a new game file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewGame {
    /// The value of `host`, or none to leave it out.
    pub host: Option<String>,
    /// The value of `port`, or none to leave it out.
    pub port: Option<u16>,
    /// The value of `tls`, or none to leave it out.
    pub tls: Option<bool>,
    /// The type that the game extends.
    pub extends: String,
}

impl NewGame {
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
        if let Some(tls) = self.tls {
            table.insert("tls".to_owned(), Value::Boolean(tls));
        }
        table.to_string()
    }
}

/// The text of a new character file: `[login]` with `name` and `secret`, or an empty file for a
/// world that logs in by hand.
#[must_use]
pub fn character_text(login: Option<(&str, &SecretRef)>) -> String {
    let Some((name, secret)) = login else {
        return String::new();
    };
    let mut fields = Table::new();
    fields.insert("name".to_owned(), Value::String(name.to_owned()));
    fields.insert("secret".to_owned(), Value::String(secret.to_string()));
    let mut table = Table::new();
    table.insert("login".to_owned(), Value::Table(fields));
    table.to_string()
}
