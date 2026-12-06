//! The server host uses the parts that its caller gives: the journal, the handlers, the secret
//! store and one recipe for the start, a reload and an add.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use connectrpc::client::{ClientConfig, Http2Connection, SharedHttp2Connection};
use mu_core::world::DirSnapshot;
use mu_core::{Command, EnvSecretStore, Event, EventKind, Handler, Journal, MemoryJournal, Seq};
use mu_proto as proto;
use mu_server::{Control, HostBuilder, Identity};
use tempfile::TempDir;
use tokio::io::AsyncReadExt as _;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// How long a test waits for a step of the server.
const BOUND: Duration = Duration::from_secs(15);

/// A game that the test listens for, on a port of 127.0.0.1.
async fn game() -> (TcpListener, u16) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    (listener, port)
}

/// The next connect of the server to `listener`.
async fn accepted(listener: &TcpListener) -> TcpStream {
    tokio::time::timeout(BOUND, listener.accept())
        .await
        .expect("the server connects to the game")
        .unwrap()
        .0
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A configuration directory with the game `alpha` on `port` and the character file of
/// `alpha/aria` with `character`.
fn config(port: u16, character: &str) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "games/alpha.toml",
        &format!("extends = \"tinymux\"\nhost = \"127.0.0.1\"\nport = {port}\n"),
    );
    write(dir.path(), "characters/alpha/aria.toml", character);
    dir
}

/// A builder over `dir`.
fn builder(dir: &Path) -> HostBuilder {
    HostBuilder::new(Some(dir), DirSnapshot::take(dir).unwrap())
}

/// A host that serves, until the test drops it.
struct Serving {
    _dir: TempDir,
    socket: PathBuf,
    stop: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<()>>,
}

impl Serving {
    /// Opens the host of `builder` and serves it on a socket in a private directory.
    async fn start(builder: HostBuilder) -> Self {
        let host = builder.open().unwrap();
        let dir = tempfile::Builder::new()
            .permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .tempdir()
            .unwrap();
        let socket = dir.path().join("s.sock");
        let identity = Identity {
            version: "test".to_owned(),
            binary_size: 0,
            binary_modified_ns: 0,
        };
        let control = Control::new(identity, Box::new(|| Box::pin(async { Ok(()) })));
        let (stop, stopped) = oneshot::channel::<()>();
        let served = socket.clone();
        let task = tokio::spawn(async move {
            host.serve(&served, control, async move {
                let _ = stopped.await;
            })
            .await
            .unwrap();
        });
        // The socket file comes at the bind, before the listen, so only a connect shows that
        // the host takes calls.
        tokio::time::timeout(BOUND, async {
            while tokio::net::UnixStream::connect(&socket).await.is_err() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the host listens on its socket");
        Self {
            _dir: dir,
            socket,
            stop: Some(stop),
            task: Some(task),
        }
    }

    /// A client of the API of the host.
    fn client(&self) -> proto::PortalServiceClient<SharedHttp2Connection> {
        let authority = axum::http::Uri::from_static("http://localhost");
        let connection = Http2Connection::lazy_unix(&self.socket, authority.clone()).shared(16);
        proto::PortalServiceClient::new(connection, ClientConfig::new(authority))
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

/// A handler that keeps the sequence number of each `Connected` event that it gets, and writes
/// its name to a shared log for each one.
struct Counter {
    seen: Mutex<Vec<Seq>>,
    name: &'static str,
    log: Arc<Mutex<Vec<&'static str>>>,
}

impl Counter {
    fn new(name: &'static str, log: &Arc<Mutex<Vec<&'static str>>>) -> Self {
        Self {
            seen: Mutex::new(Vec::new()),
            name,
            log: Arc::clone(log),
        }
    }

    fn seen(&self) -> Vec<Seq> {
        self.seen.lock().unwrap().clone()
    }
}

impl Handler for Counter {
    fn on_event(&self, event: &Event) -> Vec<Command> {
        if event.kind == EventKind::Connected {
            self.seen.lock().unwrap().push(event.seq);
            self.log.lock().unwrap().push(self.name);
        }
        Vec::new()
    }
}

/// Waits until `done` is true.
async fn eventually(what: &str, mut done: impl FnMut() -> bool) {
    tokio::time::timeout(BOUND, async {
        while !done() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("{what}"));
}

/// The sequence numbers of the `Connected` events in `journal`.
fn connects_in(journal: &MemoryJournal) -> Vec<Seq> {
    journal
        .read(Seq(0), 64)
        .unwrap()
        .events
        .into_iter()
        .filter(|event| event.kind == EventKind::Connected)
        .map(|event| event.seq)
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_host_records_in_the_given_journal() {
    let (listener, port) = game().await;
    let dir = config(port, "autoconnect = true\n");
    let journal = Arc::new(MemoryJournal::new(64).unwrap());
    let _serving = Serving::start(builder(dir.path()).journal(journal.clone())).await;
    let _game = accepted(&listener).await;
    eventually("the given journal holds the connect", || {
        connects_in(&journal).len() == 1
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_host_runs_each_given_handler() {
    let (listener, port) = game().await;
    let dir = config(port, "autoconnect = true\n");
    let journal = Arc::new(MemoryJournal::new(64).unwrap());
    let log = Arc::new(Mutex::new(Vec::new()));
    let first = Arc::new(Counter::new("first", &log));
    let second = Arc::new(Counter::new("second", &log));
    let _serving = Serving::start(
        builder(dir.path())
            .journal(journal.clone())
            .handler(first.clone())
            .handler(second.clone()),
    )
    .await;
    let _game = accepted(&listener).await;
    eventually("each handler counts the connect", || {
        !first.seen().is_empty() && !second.seen().is_empty()
    })
    .await;
    let connects = connects_in(&journal);
    let order = log.lock().unwrap().clone();
    assert_eq!(
        (first.seen(), second.seen(), order),
        (connects.clone(), connects, vec!["first", "second"])
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_host_reads_the_given_secret_store() {
    let (listener, port) = game().await;
    let dir = config(
        port,
        "autoconnect = true\n[login]\nname = \"Aria\"\nsecret = \"env:MU_HOST_TEST_PW\"\n",
    );
    let secrets = EnvSecretStore::with_lookup(|name: &str| {
        (name == "MU_HOST_TEST_PW").then(|| "given-store-pw".into())
    });
    let _serving = Serving::start(builder(dir.path()).secrets(Arc::new(secrets))).await;
    let mut game = accepted(&listener).await;
    // The login comes after a quiet second, so the game reads until it sees the password.
    let mut read = Vec::new();
    tokio::time::timeout(BOUND, async {
        let mut chunk = [0_u8; 256];
        while !String::from_utf8_lossy(&read).contains("given-store-pw") {
            let count = game.read(&mut chunk).await.unwrap();
            assert_ne!(count, 0, "the server closed before the login");
            read.extend_from_slice(&chunk[..count]);
        }
    })
    .await
    .expect("the login line holds the password of the given store");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_recipe_of_the_start_is_the_recipe_of_a_reload() {
    let (listener, port) = game().await;
    let dir = config(port, "");
    let serving = Serving::start(builder(dir.path())).await;
    write(
        dir.path(),
        "characters/alpha/bryn.toml",
        "autoconnect = true\n",
    );
    serving
        .client()
        .reload_config(proto::ReloadConfigRequest::default())
        .await
        .unwrap();
    let _game = accepted(&listener).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_recipe_of_the_start_is_the_recipe_of_an_add() {
    let (listener, port) = game().await;
    let dir = config(port, "");
    let serving = Serving::start(builder(dir.path())).await;
    let client = serving.client();
    client
        .add_world(proto::AddWorldRequest {
            world: "alpha/bryn".to_owned(),
            ..Default::default()
        })
        .await
        .unwrap();
    client
        .connect(proto::ConnectRequest {
            world: "alpha/bryn".to_owned(),
            ..Default::default()
        })
        .await
        .unwrap();
    let _game = accepted(&listener).await;
}

#[test]
fn a_fake_id_that_is_configured_stops_the_open() {
    let dir = config(1, "");
    let error = builder(dir.path())
        .fake_ids(["alpha/aria".parse().unwrap()])
        .open()
        .err()
        .expect("the clash stops the open");
    assert_eq!(
        error.to_string(),
        "alpha/aria: the id is both a fake world and a configured world"
    );
}

#[test]
fn a_fake_world_needs_its_declared_id() {
    let dir = config(1, "");
    let mut host = builder(dir.path())
        .fake_ids(["beta/bryn".parse().unwrap()])
        .open()
        .unwrap();
    let fake = |id: &str| {
        mu_core::ResolvedWorld::with_default_login(id.parse().unwrap(), "env:PW".parse().unwrap())
    };
    let transport = || -> Arc<dyn mu_core::Transport> {
        Arc::new(mu_core::TcpTransport::new("127.0.0.1".to_owned(), 1))
    };
    let results = [
        host.add_world(fake("beta/cato"), None, transport()),
        host.add_world(fake("beta/bryn"), None, transport()),
        host.add_world(fake("beta/bryn"), None, transport()),
    ]
    .map(|result| result.err().map(|error| error.to_string()));
    assert_eq!(
        results,
        [
            Some("beta/cato: the fake world was not given to the builder as a fake id".to_owned()),
            None,
            Some("beta/bryn: the host already has a fake world with this id".to_owned()),
        ]
    );
}

/// The `Hello` of a raw stream from `from_seq`, and, for a `from_seq` past the end, the error
/// that ends the stream.
async fn hello_from(
    serving: &Serving,
    from_seq: u64,
) -> (proto::Hello, Option<connectrpc::ConnectError>) {
    let mut stream = serving
        .client()
        .subscribe(proto::SubscribeRequest {
            from_seq,
            ..Default::default()
        })
        .await
        .unwrap();
    let first = stream.message().await.unwrap().unwrap().to_owned_message();
    let Some(proto::__buffa::oneof::subscribe_response::Message::Hello(hello)) = first.message
    else {
        panic!("not a Hello: {first:?}");
    };
    let next = if hello.last_seq < from_seq.saturating_sub(1) {
        stream.message().await.err()
    } else {
        None
    };
    (*hello, next)
}

#[tokio::test(flavor = "multi_thread")]
async fn hello_carries_the_journal_id() {
    let (_listener, port) = game().await;
    let dir = config(port, "");
    let journal = Arc::new(MemoryJournal::new(64).unwrap());
    let id = journal.journal_id().to_string();
    let serving = Serving::start(builder(dir.path()).journal(journal.clone())).await;
    let (from_one, error) = hello_from(&serving, 1).await;
    assert_eq!(
        (from_one.journal_id.as_str(), error.is_none()),
        (id.as_str(), true)
    );
    let (past_end, error) = hello_from(&serving, 5).await;
    assert_eq!(past_end.journal_id, id);
    assert_eq!(
        error.expect("the stream fails past the end").code,
        connectrpc::ErrorCode::OutOfRange
    );
}

/// A pins file in `dir` that holds a pin for `127.0.0.1:<port>`, and its text.
fn pins_with_one(dir: &Path, port: u16) -> (PathBuf, String) {
    let path = dir.join("certificates.toml");
    let text = format!(
        "[pins]\n\"127.0.0.1:{port}\" = \"{}\"\n",
        vec!["AB"; 32].join(":")
    );
    fs::write(&path, &text).unwrap();
    (path, text)
}

/// Calls `ForgetCertificate` for `world` on a host over `dir`, whose pins are in `pins`.
async fn forget(
    dir: &Path,
    pins: &Path,
    world: &str,
) -> Result<proto::ForgetCertificateResponse, connectrpc::ConnectError> {
    let serving = Serving::start(builder(dir).certificates(pins)).await;
    serving
        .client()
        .forget_certificate(proto::ForgetCertificateRequest {
            world: world.to_owned(),
            ..Default::default()
        })
        .await
        .map(connectrpc::UnaryResponse::into_owned)
}

#[tokio::test(flavor = "multi_thread")]
async fn forget_certificate_removes_the_pin() {
    let (_listener, port) = game().await;
    let dir = config(port, "tls = true\n");
    let data = tempfile::tempdir().unwrap();
    let (pins, _) = pins_with_one(data.path(), port);
    let first = forget(dir.path(), &pins, "alpha/aria").await.unwrap();
    let second = forget(dir.path(), &pins, "alpha/aria").await.unwrap();
    assert_eq!(
        [
            (first.host.as_str(), first.port, first.forgot),
            (second.host.as_str(), second.port, second.forgot),
        ],
        [
            ("127.0.0.1", u32::from(port), true),
            ("127.0.0.1", u32::from(port), false)
        ]
    );
    assert_eq!(fs::read_to_string(&pins).unwrap(), "[pins]\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn forget_certificate_refuses_an_unknown_world() {
    let (_listener, port) = game().await;
    let dir = config(port, "tls = true\n");
    let data = tempfile::tempdir().unwrap();
    let (pins, text) = pins_with_one(data.path(), port);
    let error = forget(dir.path(), &pins, "nowhere/nobody")
        .await
        .unwrap_err();
    assert_eq!(error.code, connectrpc::ErrorCode::NotFound);
    assert!(
        error
            .message
            .as_deref()
            .unwrap_or_default()
            .contains("nowhere/nobody"),
        "{error:?}"
    );
    assert_eq!(fs::read_to_string(&pins).unwrap(), text);
}

#[tokio::test(flavor = "multi_thread")]
async fn forget_certificate_refuses_a_world_with_tls_off() {
    let (_listener, port) = game().await;
    let dir = config(port, "");
    let data = tempfile::tempdir().unwrap();
    let (pins, text) = pins_with_one(data.path(), port);
    let error = forget(dir.path(), &pins, "alpha/aria").await.unwrap_err();
    let message = error.message.clone().unwrap_or_default();
    assert_eq!(error.code, connectrpc::ErrorCode::FailedPrecondition);
    assert!(
        message.contains("alpha/aria") && message.contains("does not use TLS"),
        "{message}"
    );
    assert_eq!(fs::read_to_string(&pins).unwrap(), text);
}
