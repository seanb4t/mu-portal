//! The file of the pins: `certificates.toml`, with one table `pins` from `host:port` to the
//! fingerprint of the certificate, or to `roots` for a game whose certificate the roots of the
//! system accepted.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use mu_core::{CertificatePins, Pin, PinsError};
use toml_edit::{DocumentMut, Item, Table, value};

use crate::write::{DirError, ensure_dir, write_whole};

/// The pins in a TOML file. Each call reads the whole file. A change goes to a temporary file
/// and a rename puts it in place. A file that does not parse, or that has the wrong shape, is
/// an error at each call, and the store never writes over it.
#[derive(Debug)]
pub struct FilePins {
    path: PathBuf,
    /// One read and write at a time in this process, so that two worlds that pin at once
    /// both keep their pin.
    lock: Mutex<()>,
}

impl FilePins {
    /// The store of the file at `path`. The file and its directory come at the first pin.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            lock: Mutex::new(()),
        }
    }

    /// The path of the file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn error(&self, reason: impl std::fmt::Display) -> PinsError {
        PinsError(format!("the pins file {}: {reason}", self.path.display()))
    }

    /// The document of the file, with a check of each pin. A missing file is an empty one.
    fn read(&self) -> Result<DocumentMut, PinsError> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(self.error(error)),
        };
        let text = String::from_utf8(bytes).map_err(|_| self.error("it is not UTF-8 text"))?;
        let document: DocumentMut = text.parse().map_err(|error| self.error(error))?;
        if let Some(item) = document.get("pins") {
            let pins = item
                .as_table()
                .ok_or_else(|| self.error("`pins` is not a table"))?;
            for (key, item) in pins {
                item.as_str()
                    .ok_or_else(|| self.error(format!("the pin of {key:?} is not a string")))?
                    .parse::<Pin>()
                    .map_err(|error| self.error(format!("the pin of {key:?}: {error}")))?;
            }
        }
        Ok(document)
    }

    fn write(&self, document: &DocumentMut) -> Result<(), PinsError> {
        let shown = self.path.display().to_string();
        if let Some(dir) = self.path.parent() {
            ensure_dir(dir, &shown).map_err(|error| match error {
                DirError::NotADirectory(reason) | DirError::Failed(reason) => PinsError(reason),
            })?;
        }
        write_whole(&self.path, &shown, &document.to_string()).map_err(PinsError)
    }

    /// The table `pins` of `document`, made if it is missing.
    fn pins_table<'a>(&self, document: &'a mut DocumentMut) -> Result<&'a mut Table, PinsError> {
        document
            .entry("pins")
            .or_insert_with(|| Item::Table(Table::new()))
            .as_table_mut()
            .ok_or_else(|| self.error("`pins` is not a table"))
    }

    fn locked(&self) -> std::sync::MutexGuard<'_, ()> {
        // The lock guards no data, so a panic in another call leaves nothing broken.
        self.lock.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl CertificatePins for FilePins {
    fn pin_of(&self, host_port: &str) -> Result<Option<Pin>, PinsError> {
        let _lock = self.locked();
        let document = self.read()?;
        document
            .get("pins")
            .and_then(|pins| pins.get(host_port))
            .and_then(Item::as_str)
            .map(|text| text.parse().map_err(|error| self.error(error)))
            .transpose()
    }

    fn pin(&self, host_port: &str, pin: Pin) -> Result<(), PinsError> {
        let _lock = self.locked();
        let mut document = self.read()?;
        self.pins_table(&mut document)?
            .insert(host_port, value(pin.to_string()));
        self.write(&document)
    }

    fn forget(&self, host_port: &str) -> Result<bool, PinsError> {
        let _lock = self.locked();
        let mut document = self.read()?;
        let Some(pins) = document.get_mut("pins").and_then(Item::as_table_mut) else {
            return Ok(false);
        };
        if pins.remove(host_port).is_none() {
            return Ok(false);
        }
        self.write(&document)?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use tempfile::TempDir;

    use super::*;

    /// A store in a temporary directory, which lives as long as the store.
    struct InTemp {
        pins: FilePins,
        _dir: TempDir,
    }

    impl CertificatePins for InTemp {
        fn pin_of(&self, host_port: &str) -> Result<Option<Pin>, PinsError> {
            self.pins.pin_of(host_port)
        }

        fn pin(&self, host_port: &str, pin: Pin) -> Result<(), PinsError> {
            self.pins.pin(host_port, pin)
        }

        fn forget(&self, host_port: &str) -> Result<bool, PinsError> {
            self.pins.forget(host_port)
        }
    }

    fn make() -> Arc<dyn CertificatePins> {
        let dir = tempfile::tempdir().unwrap();
        let pins = FilePins::new(dir.path().join("certificates.toml"));
        Arc::new(InTemp { pins, _dir: dir })
    }

    mu_core::pins_contract!(make);

    fn print() -> Pin {
        Pin::Fingerprint(mu_core::Fingerprint::from_bytes([0xAB; 32]))
    }

    #[test]
    fn pins_creates_the_file_and_its_directory() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data/mu/certificates.toml");
        FilePins::new(&path)
            .pin("game.example.org:4201", print())
            .unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(
            text,
            format!("[pins]\n\"game.example.org:4201\" = \"{}\"\n", print())
        );
    }

    #[test]
    fn pins_never_writes_over_a_bad_file() {
        let not_a_pin = "[pins]\n\"h:1\" = 5\n".as_bytes();
        let not_a_fingerprint = "[pins]\n\"h:1\" = \"AB:CD\"\n".as_bytes();
        let cases: [&[u8]; 5] = [
            b"not toml [",
            b"pins = 1\n",
            not_a_pin,
            not_a_fingerprint,
            &[0xFF, 0xFE, b'\n'],
        ];
        for bytes in cases {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("certificates.toml");
            fs::write(&path, bytes).unwrap();
            let pins = FilePins::new(&path);
            let errors = [
                pins.pin_of("h:1").map(|_| ()).unwrap_err(),
                pins.pin("h:1", print()).unwrap_err(),
                pins.forget("h:1").map(|_| ()).unwrap_err(),
            ];
            for error in errors {
                assert!(
                    error.0.contains(&path.display().to_string()),
                    "{bytes:?}: {error}"
                );
            }
            assert_eq!(fs::read(&path).unwrap(), bytes, "{bytes:?}");
        }
    }

    #[test]
    fn pins_empty_file_holds_no_pin() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("certificates.toml");
        fs::write(&path, "").unwrap();
        assert_eq!(FilePins::new(&path).pin_of("h:1").unwrap(), None);
    }
}
