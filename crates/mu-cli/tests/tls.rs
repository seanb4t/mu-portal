//! The scenarios of the world-tls capability that run on the built binary, with a scripted fake
//! game over TLS. The server trusts the roots of the system, so each test certificate signs
//! itself and falls back to a pin.

use std::path::{Path, PathBuf};
use std::time::Duration;

use mu_core::Fingerprint;
use mu_fake_server::certificates::{GameTls, Signed, params, self_signed, valid_between};
use mu_fake_server::{Listening, Script, ScriptedGame};
use mu_proto::{EventKind, Source, WorldState};
use rustls::crypto::aws_lc_rs::kx_group;
use rustls::{NamedGroup, version};
use tempfile::TempDir;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpListener;

use support::ConfigDir;
use support::process::{BOUND, ServerBuilder, Session, private_tempdir, server_url};
use support::{mu_async, stderr, stdout};

mod support;

/// Serves `script` over TLS with `tls`.
async fn serve(tls: GameTls, script: Script) -> (ScriptedGame, Listening) {
    let game = ScriptedGame::new(script);
    let listening = game.listen_tls(tls.config()).await.unwrap();
    (game, listening)
}

/// A self-signed certificate for `127.0.0.1`.
fn for_localhost() -> Signed {
    self_signed(params(&["127.0.0.1"], None))
}

/// A configuration directory with the world `alpha/aria` on `host` and `port` with
/// `tls = true`, and `character` as its character file.
fn tls_world(host: &str, port: u16, character: &str) -> ConfigDir {
    let game = format!("extends = \"tinymux\"\nhost = \"{host}\"\nport = {port}\ntls = true\n");
    ConfigDir::empty()
        .file("games/alpha.toml", &game)
        .file("characters/alpha/aria.toml", character)
}

/// A server on `conf` whose data directory is `data`.
fn server(conf: &ConfigDir, data: &Path) -> ServerBuilder {
    ServerBuilder::new()
        .arg("--config")
        .arg(conf.path())
        .env("XDG_DATA_HOME", Some(data))
}

/// The `XDG_DATA_HOME` of a test, in a temporary directory that the test keeps.
struct Data {
    dir: TempDir,
}

impl Data {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
        }
    }

    fn path(&self) -> PathBuf {
        self.dir.path().join("data")
    }

    fn pins(&self) -> PathBuf {
        self.path().join("mu/certificates.toml")
    }

    /// The text of the file of the pins, or empty when there is no file.
    fn pins_text(&self) -> String {
        std::fs::read_to_string(self.pins()).unwrap_or_default()
    }
}

/// Connects `world` and reads to its connect event.
async fn connected(session: &mut Session, world: &str) -> mu_proto::Event {
    session.client.connect(world).await.unwrap();
    session
        .kind(world, EventKind::EVENT_KIND_CONNECTED, 0)
        .await
}

/// Connects `alpha/aria` and reads to its disconnect event.
async fn refused(session: &mut Session) -> String {
    session.client.connect("alpha/aria").await.unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await
        .text
}

/// The `Echo` lines of the system that contain `pinned`.
fn pin_lines(session: &Session) -> Vec<mu_proto::Event> {
    session
        .seen()
        .iter()
        .filter(|event| {
            event.kind == EventKind::EVENT_KIND_ECHO
                && event.source == Source::SOURCE_SYSTEM
                && event.text.contains("pinned")
        })
        .cloned()
        .collect()
}

/// The line of a new pin of `signed` on `port` of `127.0.0.1`.
fn pin_line(port: u16, signed: &Signed) -> String {
    format!(
        "pinned the certificate of 127.0.0.1:{port}: SHA-256 {}",
        Fingerprint::of(&signed.der)
    )
}

/// Checks that `ListWorlds` gives `alpha/aria` in `state`.
async fn assert_state(session: &Session, state: WorldState) {
    let worlds = session.client.list_worlds().await.unwrap();
    let aria = worlds
        .into_iter()
        .find(|entry| entry.id == "alpha/aria")
        .unwrap();
    assert!(aria.state == state, "{:?}", aria.state);
}

#[tokio::test]
async fn no_pins_under_home() {
    let signed = for_localhost();
    let (_game, listening) = serve(GameTls::new(&signed), Script::new()).await;
    let conf = tls_world("127.0.0.1", listening.addr().port(), "");
    let home = tempfile::tempdir().unwrap();
    // The test keeps the `XDG_DATA_HOME` of the test environment.
    let builder = ServerBuilder::new()
        .arg("--config")
        .arg(conf.path())
        .env("HOME", Some(home.path()));
    let mut session = Session::start(builder).await;
    connected(&mut session, "alpha/aria").await;
    assert_eq!(pin_lines(&session).len(), 1);
    assert!(
        !home
            .path()
            .join(".local/share/mu/certificates.toml")
            .exists()
    );
}

#[tokio::test]
async fn tls_world_connects() {
    let script = Script::new()
        .wait_for("hello\r\n")
        .send("You say, \"hello\"\r\n");
    let (_game, listening) = serve(GameTls::new(&for_localhost()), script).await;
    let conf = tls_world("127.0.0.1", listening.addr().port(), "");
    let data = Data::new();
    let mut session = Session::start(server(&conf, &data.path())).await;
    connected(&mut session, "alpha/aria").await;
    session.client.send("alpha/aria", "hello").await.unwrap();
    session.line("alpha/aria", "You say, \"hello\"").await;
}

/// Listens on `127.0.0.1` and gives each connection to `serve`.
async fn raw_game<F, R>(serve: F) -> u16
where
    F: Fn(tokio::net::TcpStream) -> R + Send + 'static,
    R: Future<Output = ()> + Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(serve(stream));
        }
    });
    port
}

/// A world on `port` with a reconnect that waits 30 seconds, and the disconnect text of its
/// first connect.
async fn failed_connect(port: u16) -> (Session, String, Data) {
    let conf = tls_world(
        "127.0.0.1",
        port,
        "[reconnect]\nmode = \"backoff\"\ninitial = 30\n",
    );
    let data = Data::new();
    let mut session = Session::start(server(&conf, &data.path())).await;
    let text = refused(&mut session).await;
    (session, text, data)
}

#[tokio::test]
async fn handshake_that_does_not_end() {
    let port = raw_game(|stream| async move {
        let _held = stream;
        std::future::pending::<()>().await;
    })
    .await;
    let start = tokio::time::Instant::now();
    let (session, text, _data) = failed_connect(port).await;
    assert!(
        start.elapsed() < Duration::from_secs(11),
        "{:?}",
        start.elapsed()
    );
    assert!(text.starts_with("the connect failed:"), "{text}");
    assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;
}

/// A fatal TLS alert `protocol_version` in a record of TLS 1.1.
const PROTOCOL_VERSION_ALERT: [u8; 7] = [0x15, 0x03, 0x02, 0x00, 0x02, 0x02, 0x46];

#[tokio::test]
async fn game_with_only_tls_1_1() {
    let port = raw_game(|mut stream| async move {
        let mut hello = [0; 5];
        if stream.read_exact(&mut hello).await.is_ok() {
            let _ = stream.write_all(&PROTOCOL_VERSION_ALERT).await;
        }
    })
    .await;
    let (session, text, _data) = failed_connect(port).await;
    assert!(text.starts_with("the connect failed:"), "{text}");
    assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;
}

/// Connects `alpha/aria` on `host` to a game that shows `signed` with `tls`, and gives what the
/// game read in its handshakes.
async fn handshakes(host: &str, tls: GameTls) -> Vec<mu_fake_server::Handshake> {
    let (game, listening) = serve(tls, Script::new()).await;
    let conf = tls_world(host, listening.addr().port(), "");
    let data = Data::new();
    let mut session = Session::start(server(&conf, &data.path())).await;
    connected(&mut session, "alpha/aria").await;
    game.handshakes()
}

#[tokio::test]
async fn dns_name_is_sent() {
    let signed = self_signed(params(&["localhost"], None));
    let names: Vec<_> = handshakes("localhost", GameTls::new(&signed))
        .await
        .into_iter()
        .map(|handshake| handshake.server_name)
        .collect();
    assert_eq!(names, [Some("localhost".to_owned())]);
}

#[tokio::test]
async fn ip_address_sends_no_name() {
    let names: Vec<_> = handshakes("127.0.0.1", GameTls::new(&for_localhost()))
        .await
        .into_iter()
        .map(|handshake| handshake.server_name)
        .collect();
    assert_eq!(names, [None]);
}

#[tokio::test]
async fn prefers_x25519mlkem768() {
    let tls = GameTls::new(&for_localhost())
        .versions(&[&version::TLS13])
        .groups(vec![kx_group::X25519MLKEM768, kx_group::X25519]);
    let groups: Vec<_> = handshakes("127.0.0.1", tls)
        .await
        .into_iter()
        .map(|handshake| handshake.group)
        .collect();
    assert_eq!(groups, [Some(NamedGroup::X25519MLKEM768)]);
}

#[tokio::test]
async fn falls_back_to_x25519() {
    let tls = GameTls::new(&for_localhost())
        .versions(&[&version::TLS13])
        .groups(vec![kx_group::X25519]);
    let groups: Vec<_> = handshakes("127.0.0.1", tls)
        .await
        .into_iter()
        .map(|handshake| handshake.group)
        .collect();
    assert_eq!(groups, [Some(NamedGroup::X25519)]);
}

/// Connects `alpha/aria` on `host` to a game that shows `signed`, and gives the disconnect
/// text and the file of the pins.
async fn refused_on(host: &str, signed: &Signed) -> (String, String) {
    let (_game, listening) = serve(GameTls::new(signed), Script::new()).await;
    let conf = tls_world(host, listening.addr().port(), "");
    let data = Data::new();
    let mut session = Session::start(server(&conf, &data.path())).await;
    let text = refused(&mut session).await;
    assert!(text.starts_with("the connect failed:"), "{text}");
    (text, data.pins_text())
}

#[tokio::test]
async fn certificate_for_another_name() {
    let signed = self_signed(params(&["other.example.org"], None));
    let (text, pins) = refused_on("127.0.0.1", &signed).await;
    assert!(text.contains("other.example.org"), "{text}");
    assert_eq!(pins, "");
}

#[tokio::test]
async fn common_name_hidden_by_san() {
    let signed = self_signed(params(&["other.example.org"], Some("localhost")));
    let (_, pins) = refused_on("localhost", &signed).await;
    assert_eq!(pins, "");
}

#[tokio::test]
async fn common_name_for_another_host() {
    let signed = self_signed(params(&[], Some("other.example.org")));
    let (_, pins) = refused_on("localhost", &signed).await;
    assert_eq!(pins, "");
}

#[tokio::test]
async fn common_name_only() {
    for common_name in ["localhost", "LOCALHOST"] {
        let signed = self_signed(params(&[], Some(common_name)));
        let (_game, listening) = serve(GameTls::new(&signed), Script::new()).await;
        let conf = tls_world("localhost", listening.addr().port(), "");
        let data = Data::new();
        let mut session = Session::start(server(&conf, &data.path())).await;
        connected(&mut session, "alpha/aria").await;
    }
}

#[tokio::test]
async fn first_connect_pins() {
    let signed = for_localhost();
    let (_game, listening) = serve(GameTls::new(&signed), Script::new()).await;
    let port = listening.addr().port();
    let conf = tls_world("127.0.0.1", port, "");
    let data = Data::new();
    let mut session = Session::start(server(&conf, &data.path())).await;
    let connect = connected(&mut session, "alpha/aria").await;
    let lines = pin_lines(&session);
    assert_eq!(
        lines
            .iter()
            .map(|event| (event.world.as_str(), event.text.clone()))
            .collect::<Vec<_>>(),
        [("alpha/aria", pin_line(port, &signed))]
    );
    assert!(lines[0].seq < connect.seq);
    assert!(
        data.pins_text().contains(&format!(
            "\"127.0.0.1:{port}\" = \"{}\"",
            Fingerprint::of(&signed.der)
        )),
        "{}",
        data.pins_text()
    );
}

#[tokio::test]
async fn expired_self_signed_is_pinned() {
    let mut params = params(&["127.0.0.1"], None);
    valid_between(&mut params, -30, -1);
    let signed = self_signed(params);
    let (_game, listening) = serve(GameTls::new(&signed), Script::new()).await;
    let port = listening.addr().port();
    let conf = tls_world("127.0.0.1", port, "");
    let data = Data::new();
    let mut session = Session::start(server(&conf, &data.path())).await;
    let connect = connected(&mut session, "alpha/aria").await;
    let lines = pin_lines(&session);
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0]
            .text
            .starts_with(&format!("pinned the certificate of 127.0.0.1:{port}")),
        "{}",
        lines[0].text
    );
    assert!(lines[0].seq < connect.seq);
}

#[tokio::test]
async fn two_characters_share_a_pin() {
    let (_game, listening) = serve(GameTls::new(&for_localhost()), Script::new()).await;
    let conf =
        tls_world("127.0.0.1", listening.addr().port(), "").file("characters/alpha/ash.toml", "");
    let data = Data::new();
    let mut session = Session::start(server(&conf, &data.path())).await;
    connected(&mut session, "alpha/aria").await;
    connected(&mut session, "alpha/ash").await;
    let worlds: Vec<_> = pin_lines(&session)
        .into_iter()
        .map(|event| event.world)
        .collect();
    assert_eq!(worlds, ["alpha/aria"]);
}

#[tokio::test]
async fn same_certificate_after_restart() {
    let signed = for_localhost();
    let (_game, listening) = serve(GameTls::new(&signed), Script::new()).await;
    let conf = tls_world("127.0.0.1", listening.addr().port(), "");
    let data = Data::new();
    let mut first = Session::start(server(&conf, &data.path())).await;
    connected(&mut first, "alpha/aria").await;
    assert_eq!(pin_lines(&first).len(), 1);
    drop(first);
    let mut second = Session::start(server(&conf, &data.path())).await;
    connected(&mut second, "alpha/aria").await;
    assert_eq!(pin_lines(&second), []);
}

#[tokio::test]
async fn changed_certificate_is_refused() {
    let old = for_localhost();
    let new = for_localhost();
    let (_game, listening) = serve(GameTls::new(&old), Script::new()).await;
    let port = listening.addr().port();
    let conf = tls_world("127.0.0.1", port, "");
    let data = Data::new();
    let mut first = Session::start(server(&conf, &data.path())).await;
    connected(&mut first, "alpha/aria").await;
    drop(first);
    drop(listening);
    let (_game, listening) = serve(GameTls::new(&new), Script::new()).await;
    // The pin is for the old port, so the test moves it to the port of the new game.
    let moved = data.pins_text().replace(
        &format!("127.0.0.1:{port}"),
        &format!("127.0.0.1:{}", listening.addr().port()),
    );
    std::fs::write(data.pins(), &moved).unwrap();
    let conf = tls_world("127.0.0.1", listening.addr().port(), "");
    let mut second = Session::start(server(&conf, &data.path())).await;
    let text = refused(&mut second).await;
    let (old, new) = (Fingerprint::of(&old.der), Fingerprint::of(&new.der));
    assert!(
        text.starts_with("the connect failed:")
            && text.contains(&old.to_string())
            && text.contains(&new.to_string())
            && text.contains("mu world forget-certificate alpha/aria"),
        "{text}"
    );
    assert_eq!(data.pins_text(), moved);
}

#[tokio::test]
async fn no_reconnect_after_refusal() {
    let signed = self_signed(params(&["other.example.org"], None));
    let (game, listening) = serve(GameTls::new(&signed), Script::new()).await;
    let conf = tls_world(
        "127.0.0.1",
        listening.addr().port(),
        "[reconnect]\nmode = \"backoff\"\ninitial = 1\n",
    );
    let data = Data::new();
    let mut session = Session::start(server(&conf, &data.path())).await;
    refused(&mut session).await;
    let first = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;
    // `reconnect.initial` plus one second.
    let again = session.kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, first.seq);
    let found = tokio::time::timeout(Duration::from_secs(2), again).await;
    assert!(found.is_err(), "{:?}", found.ok());
    assert_eq!(game.accepted(), 1);
}

/// Connects `alpha/aria` to a self-signed game, with the server of `builder`, and gives the
/// pin line.
async fn pin_with(builder: ServerBuilder) -> String {
    let session = &mut Session::start(builder).await;
    connected(session, "alpha/aria").await;
    pin_lines(session).remove(0).text
}

async fn self_signed_game() -> (ScriptedGame, Listening, ConfigDir) {
    let (game, listening) = serve(GameTls::new(&for_localhost()), Script::new()).await;
    let conf = tls_world("127.0.0.1", listening.addr().port(), "");
    (game, listening, conf)
}

#[tokio::test]
async fn pins_in_xdg_data_home() {
    let (_game, listening, conf) = self_signed_game().await;
    let data = Data::new();
    pin_with(server(&conf, &data.path())).await;
    let port = listening.addr().port();
    assert!(data.pins_text().contains(&format!("127.0.0.1:{port}")));
}

#[tokio::test]
async fn pins_with_no_data_directory() {
    for data_home in ["", "data"] {
        let (_game, listening, conf) = self_signed_game().await;
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        let builder = ServerBuilder::new()
            .arg("--config")
            .arg(conf.path())
            .env("XDG_DATA_HOME", Some(data_home))
            .env("HOME", Some(&home));
        pin_with(builder).await;
        let text = std::fs::read_to_string(home.join(".local/share/mu/certificates.toml"))
            .unwrap_or_default();
        let port = listening.addr().port();
        assert!(
            text.contains(&format!("127.0.0.1:{port}")),
            "{data_home:?}: {text}"
        );
    }
}

#[tokio::test]
async fn pins_with_a_memory_journal() {
    let (_game, listening, conf) = self_signed_game().await;
    let data = Data::new();
    pin_with(
        server(&conf, &data.path())
            .arg("--journal-kind")
            .arg("memory"),
    )
    .await;
    let port = listening.addr().port();
    assert!(data.pins_text().contains(&format!("127.0.0.1:{port}")));
}

#[tokio::test]
async fn pins_with_a_journal_file() {
    let (_game, listening, conf) = self_signed_game().await;
    let data = Data::new();
    let journal = private_tempdir();
    pin_with(server(&conf, &data.path()).journal_in(journal.path())).await;
    let port = listening.addr().port();
    assert!(data.pins_text().contains(&format!("127.0.0.1:{port}")));
}

#[tokio::test]
async fn unparsable_pins_file() {
    let (_game, _listening, conf) = self_signed_game().await;
    let data = Data::new();
    std::fs::create_dir_all(data.pins().parent().unwrap()).unwrap();
    std::fs::write(data.pins(), "not toml [").unwrap();
    let mut session = Session::start(server(&conf, &data.path())).await;
    let text = tokio::time::timeout(BOUND, refused(&mut session))
        .await
        .unwrap();
    assert!(
        text.starts_with("the connect failed:") && text.contains("certificates.toml"),
        "{text}"
    );
    assert_eq!(data.pins_text(), "not toml [");
}

/// Runs `mu world forget-certificate <world>` on the server of `session`.
async fn forget(session: &Session, world: &str) -> std::process::Output {
    let url = server_url(session.server.socket());
    mu_async(
        &["world", "forget-certificate", world, "--server", &url],
        &[],
    )
    .await
}

#[tokio::test]
async fn forget_a_pin() {
    let (_game, listening, conf) = self_signed_game().await;
    let port = listening.addr().port();
    let data = Data::new();
    let mut session = Session::start(server(&conf, &data.path())).await;
    connected(&mut session, "alpha/aria").await;
    let output = forget(&session, "alpha/aria").await;
    assert_eq!(
        (stdout(&output), output.status.code()),
        (
            format!("alpha/aria: forgot the certificate of 127.0.0.1:{port}\n"),
            Some(0)
        ),
        "{}",
        stderr(&output)
    );
    assert!(!data.pins_text().contains(&format!("127.0.0.1:{port}")));
}

#[tokio::test]
async fn new_certificate_after_forget() {
    let old = for_localhost();
    let (_game, listening) = serve(GameTls::new(&old), Script::new()).await;
    let port = listening.addr().port();
    let conf = tls_world("127.0.0.1", port, "[reconnect]\nmode = \"off\"\n");
    let data = Data::new();
    let mut session = Session::start(server(&conf, &data.path())).await;
    let first = connected(&mut session, "alpha/aria").await;
    session.client.disconnect("alpha/aria").await.unwrap();
    let down = session
        .kind("alpha/aria", EventKind::EVENT_KIND_DISCONNECTED, first.seq)
        .await;
    // The same port now shows another certificate.
    listening.stop().await;
    let new = for_localhost();
    let game = ScriptedGame::new(Script::new());
    let _listening = game
        .listen_tls_on(GameTls::new(&new).config(), port)
        .await
        .unwrap();
    assert!(forget(&session, "alpha/aria").await.status.success());
    session.client.connect("alpha/aria").await.unwrap();
    let connect = session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, down.seq)
        .await;
    let line = pin_line(port, &new);
    let pinned = session
        .seen()
        .iter()
        .find(|event| event.text == line)
        .unwrap_or_else(|| panic!("no line {line:?}"));
    assert!(pinned.seq < connect.seq);
}

#[tokio::test]
async fn no_pin_to_forget() {
    let conf = tls_world("mux.example.org", 4201, "");
    let data = Data::new();
    let session = Session::start(server(&conf, &data.path())).await;
    let output = forget(&session, "alpha/aria").await;
    assert_eq!(
        (stdout(&output), output.status.code()),
        (
            "alpha/aria: no certificate is pinned for mux.example.org:4201\n".to_owned(),
            Some(0)
        ),
        "{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn forget_unknown_world() {
    let conf = tls_world("mux.example.org", 4201, "");
    let data = Data::new();
    let session = Session::start(server(&conf, &data.path())).await;
    let output = forget(&session, "nowhere/nobody").await;
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("nowhere/nobody"),
        "{}",
        stderr(&output)
    );
}

#[tokio::test]
async fn forget_world_with_tls_off() {
    let conf = ConfigDir::tcp_world(4201, "");
    let data = Data::new();
    let session = Session::start(server(&conf, &data.path())).await;
    let output = forget(&session, "alpha/aria").await;
    let text = stderr(&output);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        text.contains("alpha/aria") && text.contains("does not use TLS"),
        "{text}"
    );
}
