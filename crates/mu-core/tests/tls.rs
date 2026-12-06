//! The TLS transport against fake games with test certificates. The roots of these tests are a
//! test authority, through the webpki verifier of rustls, in place of the roots of the system.

use std::io;
use std::sync::Arc;

use mu_core::pins::host_port;
use mu_core::tls::{CertificateRefused, TlsTransport, provider};
use mu_core::{
    CertificatePins, EventKind, Fingerprint, MemoryPins, Pin, PinsError, Transport, WorldState,
};
use mu_fake_server::certificates::{
    Authority, GameTls, Signed, params, self_signed, valid_between,
};
use mu_fake_server::{Listening, Script, ScriptedGame};
use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::ServerCertVerifier;
use rustls::pki_types::CertificateRevocationListDer;
use rustls::{RootCertStore, version};
use tokio::io::AsyncReadExt as _;

mod support;

use support::*;

/// The webpki verifier with the root `authority` and the revocation lists `crls`.
fn roots(
    authority: &Authority,
    crls: Vec<CertificateRevocationListDer<'static>>,
) -> Arc<dyn ServerCertVerifier> {
    let mut store = RootCertStore::empty();
    store.add(authority.der.clone()).unwrap();
    WebPkiServerVerifier::builder_with_provider(Arc::new(store), provider())
        .with_crls(crls)
        .build()
        .unwrap()
}

/// A store of pins whose every call fails.
struct BrokenPins;

impl CertificatePins for BrokenPins {
    fn pin_of(&self, _: &str) -> Result<Option<Pin>, PinsError> {
        Err(PinsError("the pins file is broken".to_owned()))
    }

    fn pin(&self, _: &str, _: Pin) -> Result<(), PinsError> {
        Err(PinsError("the pins file is broken".to_owned()))
    }

    fn forget(&self, _: &str) -> Result<bool, PinsError> {
        Err(PinsError("the pins file is broken".to_owned()))
    }
}

/// A store of pins that reads as empty and fails each write.
struct ReadOnlyPins;

impl CertificatePins for ReadOnlyPins {
    fn pin_of(&self, _: &str) -> Result<Option<Pin>, PinsError> {
        Ok(None)
    }

    fn pin(&self, _: &str, _: Pin) -> Result<(), PinsError> {
        Err(PinsError("the pins file is read-only".to_owned()))
    }

    fn forget(&self, _: &str) -> Result<bool, PinsError> {
        Ok(false)
    }
}

/// A game on `127.0.0.1` that sends `hello` over TLS with `tls`.
async fn game(tls: GameTls) -> (ScriptedGame, Listening) {
    let game = ScriptedGame::new(Script::new().send(b"hello"));
    let listening = game.listen_tls(tls.config()).await.unwrap();
    (game, listening)
}

fn transport(
    listening: &Listening,
    base: Arc<dyn ServerCertVerifier>,
    pins: Arc<dyn CertificatePins>,
) -> TlsTransport {
    TlsTransport::new("127.0.0.1", listening.addr().port(), Ok(base), pins)
}

fn key(listening: &Listening) -> String {
    host_port("127.0.0.1", listening.addr().port())
}

/// A certificate for `127.0.0.1` that `authority` signs.
fn signed_for_localhost(authority: &Authority) -> Signed {
    authority.sign(params(&["127.0.0.1"], None))
}

/// Connects and reads the `hello` of the game. Gives the notes of the connect.
async fn connect_and_read(transport: &TlsTransport) -> Vec<String> {
    let mut connected = transport.connect(&id("alpha/aria")).await.unwrap();
    let mut hello = [0; 5];
    connected.stream.read_exact(&mut hello).await.unwrap();
    assert_eq!(&hello, b"hello");
    connected.notes
}

#[tokio::test]
async fn trusted_authority_marks_the_roots() {
    let authority = Authority::new();
    let (_game, listening) = game(GameTls::new(&signed_for_localhost(&authority))).await;
    let pins = Arc::new(MemoryPins::new());
    let transport = transport(&listening, roots(&authority, Vec::new()), pins.clone());
    let notes = connect_and_read(&transport).await;
    assert_eq!(
        (notes, pins.pin_of(&key(&listening)).unwrap()),
        (Vec::new(), Some(Pin::Roots))
    );
}

#[tokio::test]
async fn trusted_authority_replaces_a_fingerprint() {
    let authority = Authority::new();
    let (_game, listening) = game(GameTls::new(&signed_for_localhost(&authority))).await;
    let pins = Arc::new(MemoryPins::new());
    let old = Pin::Fingerprint(Fingerprint::from_bytes([0xAB; 32]));
    pins.pin(&key(&listening), old).unwrap();
    let transport = transport(&listening, roots(&authority, Vec::new()), pins.clone());
    connect_and_read(&transport).await;
    assert_eq!(pins.pin_of(&key(&listening)).unwrap(), Some(Pin::Roots));
}

#[tokio::test]
async fn trusted_certificate_with_read_only_store() {
    let authority = Authority::new();
    let (_game, listening) = game(GameTls::new(&signed_for_localhost(&authority))).await;
    let transport = transport(
        &listening,
        roots(&authority, Vec::new()),
        Arc::new(ReadOnlyPins),
    );
    assert_eq!(
        connect_and_read(&transport).await,
        [format!(
            "could not record that the roots of the system trust {}: the pins file is read-only",
            key(&listening)
        )]
    );
}

#[tokio::test]
async fn trusted_game_never_falls_back() {
    let authority = Authority::new();
    let pins = Arc::new(MemoryPins::new());
    let base = roots(&authority, Vec::new());
    let (_game, listening) = game(GameTls::new(&signed_for_localhost(&authority))).await;
    connect_and_read(&transport(&listening, Arc::clone(&base), pins.clone())).await;
    let port = listening.addr().port();
    listening.stop().await;
    // The same port now shows a certificate that signs itself.
    let other = ScriptedGame::new(Script::new().send(b"hello"));
    let tls = GameTls::new(&self_signed(params(&["127.0.0.1"], None)));
    let listening = other.listen_tls_on(tls.config(), port).await.unwrap();
    let text = refusal_text(transport(&listening, base, pins.clone())).await;
    let key = key(&listening);
    assert_eq!(
        (text, pins.pin_of(&key).unwrap()),
        (
            format!(
                "the connect failed: {key}: the roots of the system trusted the game before, \
                 and they refuse this certificate: invalid peer certificate: UnknownIssuer. If \
                 you expect the change, run `mu world forget-certificate alpha/aria`"
            ),
            Some(Pin::Roots)
        )
    );
}

#[tokio::test]
async fn trusted_certificate_with_broken_store() {
    let authority = Authority::new();
    let (_game, listening) = game(GameTls::new(&signed_for_localhost(&authority))).await;
    let transport = transport(
        &listening,
        roots(&authority, Vec::new()),
        Arc::new(BrokenPins),
    );
    assert_eq!(
        connect_and_read(&transport).await,
        [format!(
            "could not record that the roots of the system trust {}: the pins file is broken",
            key(&listening)
        )]
    );
}

/// The text of the disconnect event of a world on `transport`, after its connect at the start.
async fn refusal_text(transport: TlsTransport) -> String {
    let portal = portal(vec![bare_world(transport)], Vec::new());
    portal.connect_at_start().await;
    wait_state(&portal, &id("alpha/aria"), WorldState::Disconnected).await;
    let mut texts: Vec<_> = of_kind(&portal, EventKind::Disconnected)
        .into_iter()
        .map(|event| event.text)
        .collect();
    assert_eq!(texts.len(), 1, "{texts:?}");
    texts.remove(0)
}

/// Connects to a game that shows `signed`, a certificate that `authority` revoked.
async fn revoked(authority: &Authority, signed: &Signed) {
    let (_game, listening) = game(GameTls::new(signed)).await;
    let pins = Arc::new(MemoryPins::new());
    let base = roots(authority, vec![authority.revocations(&[signed])]);
    let text = refusal_text(transport(&listening, base, pins.clone())).await;
    assert_eq!(
        (text, pins.pin_of(&key(&listening)).unwrap()),
        (
            format!(
                "the connect failed: {}: the certificate is revoked",
                key(&listening)
            ),
            None
        )
    );
}

#[tokio::test]
async fn revoked_certificate_is_refused() {
    let authority = Authority::new();
    let signed = signed_for_localhost(&authority);
    revoked(&authority, &signed).await;
}

#[tokio::test]
async fn revoked_and_expired_is_refused() {
    let authority = Authority::new();
    let mut params = params(&["127.0.0.1"], None);
    valid_between(&mut params, -30, -1);
    let signed = authority.sign(params);
    revoked(&authority, &signed).await;
}

#[tokio::test]
async fn self_signed_authority_falls_back_to_a_pin() {
    let mut params = params(&["127.0.0.1"], None);
    params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    let signed = self_signed(params);
    let (_game, listening) = game(GameTls::new(&signed)).await;
    let pins = Arc::new(MemoryPins::new());
    let transport = transport(
        &listening,
        roots(&Authority::new(), Vec::new()),
        pins.clone(),
    );
    connect_and_read(&transport).await;
    assert_eq!(
        pins.pin_of(&key(&listening)).unwrap(),
        Some(Pin::Fingerprint(Fingerprint::of(&signed.der)))
    );
}

#[tokio::test]
async fn broken_name_constraint_is_refused() {
    let authority = Authority::excluding_localhost();
    let (_game, listening) = game(GameTls::new(&signed_for_localhost(&authority))).await;
    let pins = Arc::new(MemoryPins::new());
    let text = refusal_text(transport(
        &listening,
        roots(&authority, Vec::new()),
        pins.clone(),
    ))
    .await;
    assert_eq!(
        (
            text.starts_with(&format!(
                "the connect failed: {}: the certificate is refused:",
                key(&listening)
            )),
            pins.pin_of(&key(&listening)).unwrap()
        ),
        (true, None),
        "{text}"
    );
}

/// Pins the certificate of a game, then connects to a game that shows the same certificate but
/// signs the handshake of `version` with another key. Gives the error of the second connect.
async fn pinned_then_signed_by_another_key(
    version: &'static rustls::SupportedProtocolVersion,
) -> io::Error {
    let authority = Authority::new();
    let signed = self_signed(params(&["127.0.0.1"], None));
    let other = self_signed(params(&["127.0.0.1"], None));
    let pins = Arc::new(MemoryPins::new());
    let (_game, listening) = game(GameTls::new(&signed).versions(&[version])).await;
    let base = roots(&authority, Vec::new());
    // With the right key, the certificate falls back to a pin and the connect works.
    let first = transport(&listening, Arc::clone(&base), pins.clone());
    assert_eq!(connect_and_read(&first).await.len(), 1);
    drop(listening);
    let (_game, listening) =
        game(GameTls::new(&signed).signed_by(&other).versions(&[version])).await;
    pins.pin(
        &key(&listening),
        Pin::Fingerprint(Fingerprint::of(&signed.der)),
    )
    .unwrap();
    transport(&listening, base, pins)
        .connect(&id("alpha/aria"))
        .await
        .map(|_| ())
        .unwrap_err()
}

fn refusal(error: &io::Error) -> Option<&CertificateRefused> {
    error.get_ref()?.downcast_ref()
}

#[tokio::test]
async fn pin_never_skips_the_tls12_signature() {
    let error = pinned_then_signed_by_another_key(&version::TLS12).await;
    let refused = refusal(&error).unwrap_or_else(|| panic!("{error}"));
    assert!(refused.0.contains("did not sign"), "{refused}");
}

#[tokio::test]
async fn pin_never_skips_the_tls13_signature() {
    let error = pinned_then_signed_by_another_key(&version::TLS13).await;
    let refused = refusal(&error).unwrap_or_else(|| panic!("{error}"));
    assert!(refused.0.contains("did not sign"), "{refused}");
}
