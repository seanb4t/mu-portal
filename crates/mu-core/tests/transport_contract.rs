//! The contract of `Transport` for the TCP and the TLS transports, against fake games on
//! `127.0.0.1`.

use std::net::Ipv4Addr;
use std::sync::Arc;

use futures::FutureExt as _;
use futures::future::BoxFuture;
use mu_core::tls::{TlsTransport, provider};
use mu_core::{TcpTransport, Transport};
use mu_fake_server::certificates::{Authority, GameTls, params};
use mu_fake_server::contract::{Guard, Setup};
use mu_fake_server::{Script, ScriptedGame};
use rustls::RootCertStore;
use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::ServerCertVerifier;
use tokio::net::TcpSocket;

/// A port of `127.0.0.1` where nothing listens. The socket holds the port, so that no other test
/// can take it, but does not listen, so a connect to it fails.
fn closed_port() -> (u16, Guard) {
    let socket = TcpSocket::new_v4().unwrap();
    socket.bind((Ipv4Addr::LOCALHOST, 0).into()).unwrap();
    (socket.local_addr().unwrap().port(), Box::new(socket))
}

struct Tcp;

impl Setup for Tcp {
    fn start(&self, script: Script) -> BoxFuture<'static, (Box<dyn Transport>, Guard)> {
        async move {
            let game = ScriptedGame::new(script);
            let listening = game.listen().await.unwrap();
            let transport = TcpTransport::new("127.0.0.1", listening.addr().port());
            (
                Box::new(transport) as Box<dyn Transport>,
                Box::new(listening) as Guard,
            )
        }
        .boxed()
    }

    fn unreachable(&self) -> BoxFuture<'static, (Box<dyn Transport>, Guard)> {
        let (port, guard) = closed_port();
        let transport = TcpTransport::new("127.0.0.1", port);
        async move { (Box::new(transport) as Box<dyn Transport>, guard) }.boxed()
    }
}

/// TLS games with a certificate for `127.0.0.1`. A test authority signs it, and the authority is
/// the only root of the transport.
struct Tls;

impl Tls {
    fn transport(authority: &Authority, port: u16) -> TlsTransport {
        let mut store = RootCertStore::empty();
        store.add(authority.der.clone()).unwrap();
        let roots = WebPkiServerVerifier::builder_with_provider(Arc::new(store), provider())
            .build()
            .unwrap();
        TlsTransport::new(
            "127.0.0.1",
            port,
            Ok(roots as Arc<dyn ServerCertVerifier>),
            None,
        )
    }
}

impl Setup for Tls {
    fn start(&self, script: Script) -> BoxFuture<'static, (Box<dyn Transport>, Guard)> {
        async move {
            let authority = Authority::new();
            let signed = authority.sign(params(&["127.0.0.1"], None));
            let game = ScriptedGame::new(script);
            let listening = game
                .listen_tls(GameTls::new(&signed).config())
                .await
                .unwrap();
            let transport = Self::transport(&authority, listening.addr().port());
            (
                Box::new(transport) as Box<dyn Transport>,
                Box::new(listening) as Guard,
            )
        }
        .boxed()
    }

    fn unreachable(&self) -> BoxFuture<'static, (Box<dyn Transport>, Guard)> {
        let (port, guard) = closed_port();
        let transport = Self::transport(&Authority::new(), port);
        async move { (Box::new(transport) as Box<dyn Transport>, guard) }.boxed()
    }
}

mod tcp {
    mu_fake_server::transport_contract!(super::Tcp);
}

mod tls {
    mu_fake_server::transport_contract!(super::Tls);
}
