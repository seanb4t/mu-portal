//! Transports: the byte stream of a world.

use std::io;

use futures::future::BoxFuture;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;

use crate::id::WorldId;

/// The byte stream of one connection to a game.
pub trait ByteStream: AsyncRead + AsyncWrite + Send + Unpin + 'static {}

impl<T: AsyncRead + AsyncWrite + Send + Unpin + 'static> ByteStream for T {}

/// An open connection to a game.
pub struct Connected {
    /// The byte stream of the connection.
    pub stream: Box<dyn ByteStream>,
    /// Lines for the world, which it records as `Echo` events from the system before its
    /// connect event. The TLS transport puts here the line of a new fingerprint pin, or the
    /// reason why it could not record that the roots trust the game.
    pub notes: Vec<String>,
}

impl Connected {
    /// A connection with no note.
    #[must_use]
    pub fn new(stream: Box<dyn ByteStream>) -> Self {
        Self {
            stream,
            notes: Vec::new(),
        }
    }
}

/// Opens a byte stream for a world.
pub trait Transport: Send + Sync + 'static {
    /// Connects to the game of `world`.
    fn connect(&self, world: &WorldId) -> BoxFuture<'static, io::Result<Connected>>;
}

/// The TCP connection to the game at `host` and `port`. Each connect resolves the host again.
#[derive(Clone, Debug)]
pub struct TcpTransport {
    host: String,
    port: u16,
}

impl TcpTransport {
    /// A transport to `host` and `port`.
    #[must_use]
    pub fn new(host: impl Into<String>, port: u16) -> Self {
        Self {
            host: host.into(),
            port,
        }
    }
}

impl Transport for TcpTransport {
    fn connect(&self, _world: &WorldId) -> BoxFuture<'static, io::Result<Connected>> {
        let host = self.host.clone();
        let port = self.port;
        Box::pin(async move { Ok(Connected::new(Box::new(open_tcp(&host, port).await?))) })
    }
}

/// The TCP connection to `host` and `port`. One future resolves the name and connects, so the
/// timeout of a connect covers both.
pub(crate) async fn open_tcp(host: &str, port: u16) -> io::Result<TcpStream> {
    let stream = TcpStream::connect((host, port))
        .await
        .map_err(|error| io::Error::new(error.kind(), format!("{host}:{port}: {error}")))?;
    // A MU sends short lines. Without the option the connection still works, only slower.
    if let Err(error) = stream.set_nodelay(true) {
        tracing::warn!(%error, "{host}:{port}: TCP_NODELAY is not set");
    }
    Ok(stream)
}
