//! Server engine for `mu`.
//!
//! The engine knows no wire format. `mu-server` adapts it to the API schema.

pub mod command;
pub mod connection;
pub mod error;
pub mod event;
pub mod framer;
pub mod id;
pub mod journal;
pub mod lock;
pub mod pins;
pub mod portal;
mod registry;
pub mod rules;
pub mod script;
pub mod secret;
mod session;
pub mod telnet;
pub mod tls;
pub mod transport;
pub mod world;

/// The target of the metric events of the engine and the API, which the layer of the metrics
/// reads.
pub const METRICS_TARGET: &str = "mu::metrics";

pub use command::{Command, Envelope, Origin};
pub use error::{LineBreakError, PortalError};
pub use event::{Event, EventKind, NewEvent, Seq, Source};
pub use framer::{Charset, Framer, Inbound, LineFramer, NewFramer, TelnetFramer, TelnetSettings};
pub use id::{BadWorldId, WorldId};
pub use journal::{
    BadJournal, FileJournal, Journal, JournalError, MemoryJournal, Opened, Page, StreamError,
    Subscription,
};
pub use pins::{CertificatePins, Fingerprint, MemoryPins, Pin, PinsError};
pub use portal::{Portal, Retired, WorldSetup};
pub use script::{DEPTH_LIMIT, Handler, Hook, HookAction, RATE_PER_SECOND};
pub use secret::{
    EnvSecretStore, Secret, SecretError, SecretRef, SecretSource, SecretStore, load_password,
};
pub use session::{WorldState, WorldStatus};
pub use transport::{ByteStream, Connected, TcpTransport, Transport};
pub use ulid::Ulid;
pub use world::{
    Backoff, Keepalive, KeepaliveMode, LineBreak, Login, Reconnect, ReconnectMode, ResolvedWorld,
};
