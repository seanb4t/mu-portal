//! The pins of the certificates of TLS games, kept for each `host:port`: the fingerprint that a
//! game showed at its first connect, or the mark that the roots of the system trust it.

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use std::sync::{Mutex, PoisonError};

use sha2::{Digest as _, Sha256};

#[cfg(any(test, feature = "contract"))]
pub mod contract;

/// The SHA-256 fingerprint of a whole certificate. Its text is the form of
/// `openssl x509 -fingerprint -sha256`: upper-case hex pairs joined by `:`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fingerprint([u8; 32]);

impl Fingerprint {
    /// The fingerprint of the certificate `der`, in its DER form.
    #[must_use]
    pub fn of(der: &[u8]) -> Self {
        Self(Sha256::digest(der).into())
    }

    /// The fingerprint whose hash is `bytes`.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, byte) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(":")?;
            }
            write!(f, "{byte:02X}")?;
        }
        Ok(())
    }
}

/// Text that is not 32 hex pairs joined by `:`.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a SHA-256 fingerprint: 32 hex pairs joined by `:`")]
pub struct FingerprintError(String);

impl FromStr for Fingerprint {
    type Err = FingerprintError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || FingerprintError(text.to_owned());
        let mut bytes = [0; 32];
        let mut pairs = text.split(':');
        for byte in &mut bytes {
            let pair = pairs.next().ok_or_else(error)?;
            if pair.len() != 2 {
                return Err(error());
            }
            *byte = u8::from_str_radix(pair, 16).map_err(|_| error())?;
        }
        if pairs.next().is_some() {
            return Err(error());
        }
        Ok(Self(bytes))
    }
}

/// What the store keeps for a `host:port`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pin {
    /// The fingerprint of a certificate that the roots refused, pinned on first use.
    Fingerprint(Fingerprint),
    /// The roots of the system accepted a certificate of the game. A later certificate that the
    /// roots refuse does not fall back to a pin.
    Roots,
}

/// The text of [`Pin::Roots`] in a store.
pub const ROOTS: &str = "roots";

impl fmt::Display for Pin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fingerprint(fingerprint) => fingerprint.fmt(f),
            Self::Roots => f.write_str(ROOTS),
        }
    }
}

impl FromStr for Pin {
    type Err = FingerprintError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text == ROOTS {
            Ok(Self::Roots)
        } else {
            text.parse().map(Self::Fingerprint)
        }
    }
}

/// The key of the pin of the game at `host` and `port`. An IPv6 address goes in brackets, so
/// that the port stays apart from the address.
#[must_use]
pub fn host_port(host: &str, port: u16) -> String {
    if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// A failed call of a store of pins. Its text names the store.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct PinsError(pub String);

/// The pins of the certificates of games, one for each `host:port` key of [`host_port`].
pub trait CertificatePins: Send + Sync + 'static {
    /// The pin of `host_port`, if it has one.
    ///
    /// # Errors
    ///
    /// A [`PinsError`] when the store cannot be read.
    fn pin_of(&self, host_port: &str) -> Result<Option<Pin>, PinsError>;

    /// Keeps `pin` for `host_port`, in place of its old pin.
    ///
    /// # Errors
    ///
    /// A [`PinsError`] when the store cannot be read or written.
    fn pin(&self, host_port: &str, pin: Pin) -> Result<(), PinsError>;

    /// Removes the pin of `host_port`. True when it had one.
    ///
    /// # Errors
    ///
    /// A [`PinsError`] when the store cannot be read or written.
    fn forget(&self, host_port: &str) -> Result<bool, PinsError>;
}

/// The pins in memory, for the tests and for an engine with no file.
#[derive(Debug, Default)]
pub struct MemoryPins {
    pins: Mutex<HashMap<String, Pin>>,
}

impl MemoryPins {
    /// A store with no pin.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn pins(&self) -> std::sync::MutexGuard<'_, HashMap<String, Pin>> {
        // The map holds no invariant that a panic in another call can break.
        self.pins.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl CertificatePins for MemoryPins {
    fn pin_of(&self, host_port: &str) -> Result<Option<Pin>, PinsError> {
        Ok(self.pins().get(host_port).copied())
    }

    fn pin(&self, host_port: &str, pin: Pin) -> Result<(), PinsError> {
        self.pins().insert(host_port.to_owned(), pin);
        Ok(())
    }

    fn forget(&self, host_port: &str) -> Result<bool, PinsError> {
        Ok(self.pins().remove(host_port).is_some())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use proptest::prelude::*;

    use super::*;

    fn make() -> Arc<dyn CertificatePins> {
        Arc::new(MemoryPins::new())
    }

    crate::pins_contract!(make);

    #[test]
    fn fingerprint_form() {
        let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/tls");
        let der = std::fs::read(format!("{fixtures}/game.der")).unwrap();
        let openssl = std::fs::read_to_string(format!("{fixtures}/game.fingerprint")).unwrap();
        let (_, expected) = openssl.trim_end().split_once('=').unwrap();
        assert_eq!(Fingerprint::of(&der).to_string(), expected);
    }

    #[test]
    fn host_port_keeps_an_ipv6_address_apart() {
        assert_eq!(
            [host_port("game.example.org", 4201), host_port("::1", 4201)],
            ["game.example.org:4201", "[::1]:4201"]
        );
    }

    #[test]
    fn fingerprint_refuses_other_text() {
        let pairs = |n: usize| vec!["AB"; n].join(":");
        for text in [
            String::new(),
            pairs(31),
            pairs(33),
            pairs(32).replace(':', "-"),
            pairs(32).replacen("AB", "ABC", 1),
            pairs(32).replacen("AB", "ZZ", 1),
        ] {
            assert!(text.parse::<Fingerprint>().is_err(), "{text:?}");
        }
    }

    proptest! {
        #[test]
        fn pins_fingerprint_text_parses_back(bytes in any::<[u8; 32]>()) {
            let fingerprint = Fingerprint::from_bytes(bytes);
            prop_assert_eq!(fingerprint.to_string().parse::<Fingerprint>(), Ok(fingerprint));
        }
    }

    #[test]
    fn pin_text_parses_back() {
        for pin in [
            Pin::Roots,
            Pin::Fingerprint(Fingerprint::from_bytes([0xAB; 32])),
        ] {
            assert_eq!(pin.to_string().parse::<Pin>(), Ok(pin));
        }
    }
}
