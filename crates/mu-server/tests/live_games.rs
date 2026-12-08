//! Live tests of the telnet engine against real games in containers. Each test builds the image
//! of its family, starts it, and plays a short script through the world recipe of the server.
//! The tests need a Docker engine, so they are ignored by default. `mise run test:games` runs
//! them.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use mu_config::ansi::{SCREEN, Sink, walk};
use mu_core::journal::DEFAULT_CAPACITY;
use mu_core::secret::EnvSecretStore;
use mu_core::world::{
    ConfigError, Layer, LayerFields, LayerKey, LayerOrigin, LayerSource, LoginFields, Trust,
    resolve,
};
use mu_core::{
    Event, EventKind, Framer as _, Inbound, MemoryJournal, Portal, Seq, Subscription, TelnetFramer,
    TelnetSettings, WorldId,
};
use mu_server::{Secrets, WorldRecipe};
use testcontainers::bollard::models::PortBinding;
use testcontainers::core::{CmdWaitFor, ExecCommand, IntoContainerPort as _};
use testcontainers::runners::{AsyncBuilder as _, AsyncRunner as _};
use testcontainers::{ContainerAsync, GenericBuildableImage, GenericImage, ImageExt as _};
use tokio::io::AsyncReadExt as _;
use tokio::net::TcpStream;

/// The telnet port of each game image.
const PORT: u16 = 4201;
/// The bound of each wait for an event of the world.
const BOUND: Duration = Duration::from_secs(60);
/// The bound of the wait for the first banner of a game that starts.
const START_BOUND: Duration = Duration::from_secs(300);
/// The count of events that a failed wait prints.
const TAIL: usize = 50;
/// The variable that the secret reference of each world names.
const PASSWORD_VAR: &str = "MU_LIVE_PASSWORD";
/// The text that each script sends back to itself.
const TEXT: &str = "Plain text, then UTF-8: café ✓ 日本 😀";
/// The reason of a disconnect after the game closed the connection.
const CLOSED: &str = "the game closed the connection";

/// The script of one family: the log line that says that the game is ready, if the banner does
/// not, its account, the commands between the login and `look`, the start room, the command
/// that sends [`TEXT`] back, the part of the line that comes back, and the quit command.
struct Game {
    family: &'static str,
    ready_log: Option<ReadyLog>,
    login: &'static str,
    password: &'static str,
    before_look: &'static [&'static str],
    room: &'static str,
    echo: &'static str,
    echoed: &'static str,
    quit: &'static str,
}

/// A file in the container and a line that the game writes to it when it is ready.
struct ReadyLog {
    path: &'static str,
    line: &'static str,
}

const TINYMUX: Game = Game {
    family: "tinymux",
    ready_log: None,
    login: "wizard",
    password: "potrzebie",
    before_look: &[],
    room: "Auxiliary Room(#11RF)",
    echo: "think",
    echoed: "café ? ?? ?",
    quit: "QUIT",
};

const ARESMUSH: Game = Game {
    family: "aresmush",
    ready_log: None,
    login: "Headwiz",
    password: "change_me!",
    before_look: &["tos/agree"],
    room: "Welcome Room",
    echo: "emit",
    echoed: "café ✓ 日本 😀",
    quit: "quit",
};

const EVENNIA: Game = Game {
    family: "evennia",
    // At its first start Evennia restarts its server after the initial setup, and a session
    // that connects before the restart loses its login.
    ready_log: Some(ReadyLog {
        path: "/evennia/game/server/logs/server.log",
        line: "Evennia Server successfully restarted",
    }),
    login: "admin",
    password: "mu-live-admin",
    before_look: &[],
    room: "Limbo(#2)",
    echo: "say",
    echoed: "café ✓ 日本 😀",
    quit: "quit",
};

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs Docker: run mise run test:games"]
async fn tinymux() {
    play(&TINYMUX).await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs Docker: run mise run test:games"]
async fn aresmush() {
    play(&ARESMUSH).await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs Docker: run mise run test:games"]
async fn evennia() {
    play(&EVENNIA).await;
}

/// Starts the game of `game`, connects a world of its family, runs its script and checks the
/// login, the start room, the text, the close after the quit and the absence of a telnet
/// message.
async fn play(game: &Game) {
    let (container, port) = start(game.family).await;
    if let Some(log) = &game.ready_log {
        wait_until(game.family, "the ready line in its log", || {
            logged(&container, log)
        })
        .await;
    }
    wait_until(game.family, "a line of its banner", || banner(port)).await;

    let mut worlds = resolve(&[&Layers(layers(game, port))])
        .unwrap_or_else(|error| panic!("{}: the world does not resolve: {error}", game.family));
    assert_eq!(worlds.len(), 1, "{}: one world", game.family);
    let world = worlds.remove(0);
    let id = world.id.clone();
    let password = game.password;
    let secrets: Secrets = Arc::new(EnvSecretStore::with_lookup(move |name: &str| {
        (name == PASSWORD_VAR).then(|| OsString::from(password))
    }));
    let journal = Arc::new(MemoryJournal::new(DEFAULT_CAPACITY).expect("the capacity is valid"));
    let portal = Portal::start(
        journal,
        vec![WorldRecipe::new(secrets).setup(world)],
        Vec::new(),
    );
    let mut watch = Watch::new(&portal, game.family, id.clone());
    portal
        .connect(&id)
        .await
        .unwrap_or_else(|error| panic!("{}: the world does not connect: {error}", game.family));

    watch
        .wait("the login", Seq(0), |event| event.kind == EventKind::Login)
        .await;
    for command in game.before_look {
        send(&portal, game.family, &id, command).await;
    }
    let look = send(&portal, game.family, &id, "look").await;
    watch
        .wait("the start room after look", look, |event| {
            event.kind == EventKind::Line && visible(&event.text).contains(game.room)
        })
        .await;
    let echo = send(&portal, game.family, &id, &format!("{} {TEXT}", game.echo)).await;
    watch
        .wait("the text", echo, |event| {
            event.kind == EventKind::Line && visible(&event.text).contains(game.echoed)
        })
        .await;
    let quit = send(&portal, game.family, &id, game.quit).await;
    watch
        .wait("the close after the quit", quit, |event| {
            event.kind == EventKind::Disconnected && event.text.starts_with(CLOSED)
        })
        .await;

    watch.read_rest();
    let telnet: Vec<&Event> = watch
        .seen
        .iter()
        .filter(|event| event.kind == EventKind::Message && event.text.starts_with("telnet "))
        .collect();
    assert!(
        telnet.is_empty(),
        "{}: the session has telnet messages: {telnet:#?}",
        game.family
    );
    portal.stop().await;
}

/// Sends `text` to the world and gives the number of its input event.
async fn send(portal: &Portal, family: &str, id: &WorldId, text: &str) -> Seq {
    portal
        .send(id, text)
        .await
        .unwrap_or_else(|error| panic!("{family}: {text:?} is not sent: {error}"))
        .unwrap_or_else(|| panic!("{family}: {text:?} has no input event"))
}

/// A source with the fixed layers of a test.
struct Layers(Vec<Layer>);

impl LayerSource for Layers {
    fn layers(&self) -> Result<Vec<Layer>, ConfigError> {
        Ok(self.0.clone())
    }
}

/// A game layer that extends the type of the family, on the port of its container, and a
/// character layer with the account of the family.
fn layers(game: &Game, port: u16) -> Vec<Layer> {
    let owner = |key, path: &str, extends: Option<&str>, fields| Layer {
        key,
        origin: LayerOrigin::File(path.to_owned()),
        trust: Trust::Owner,
        extends: extends.map(str::to_owned),
        fields,
    };
    vec![
        owner(
            LayerKey::Game("live".to_owned()),
            "games/live.toml",
            Some(game.family),
            LayerFields {
                host: Some("127.0.0.1".to_owned()),
                port: Some(port),
                ..LayerFields::default()
            },
        ),
        owner(
            LayerKey::Character("live/player".parse().expect("the id is valid")),
            "characters/live/player.toml",
            None,
            LayerFields {
                login: Some(LoginFields {
                    name: Some(game.login.to_owned()),
                    secret: Some(format!("env:{PASSWORD_VAR}")),
                    ..LoginFields::default()
                }),
                ..LayerFields::default()
            },
        ),
    ]
}

/// Builds the image of `family` from its directory and starts it, with its telnet port on a
/// free port of `127.0.0.1` only, because the game has a known wizard password.
async fn start(family: &str) -> (ContainerAsync<GenericImage>, u16) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/games")
        .join(family);
    let mut image = GenericBuildableImage::new(format!("mu-live/{family}"), "test")
        .with_dockerfile(dir.join("Dockerfile"));
    let entries = fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("{family}: {} is not readable: {error}", dir.display()));
    for entry in entries {
        let name = entry
            .unwrap_or_else(|error| panic!("{family}: an entry is not readable: {error}"))
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name != "Dockerfile" {
            image = image.with_file(dir.join(&name), name);
        }
    }
    let image = image
        .build_image()
        .await
        .unwrap_or_else(|error| panic!("{family}: the image does not build: {error}"));
    let container = image
        .with_exposed_port(PORT.tcp())
        .with_host_config_modifier(|config| {
            config.publish_all_ports = Some(false);
            config.port_bindings = Some(HashMap::from([(
                format!("{PORT}/tcp"),
                Some(vec![PortBinding {
                    host_ip: Some("127.0.0.1".to_owned()),
                    host_port: Some(String::new()),
                }]),
            )]));
        })
        .start()
        .await
        .unwrap_or_else(|error| panic!("{family}: the container does not start: {error}"));
    let port = container
        .get_host_port_ipv4(PORT)
        .await
        .unwrap_or_else(|error| panic!("{family}: the port is not mapped: {error}"));
    (container, port)
}

/// Asks `check` once a second until it gives true, for at most [`START_BOUND`].
async fn wait_until<F: Future<Output = bool>>(family: &str, what: &str, check: impl Fn() -> F) {
    let ready = tokio::time::timeout(START_BOUND, async {
        // The game is a separate process with no ready event, so the test polls it.
        let mut retry = tokio::time::interval(Duration::from_secs(1));
        loop {
            retry.tick().await;
            if check().await {
                return;
            }
        }
    })
    .await;
    assert!(
        ready.is_ok(),
        "{family}: the game gave no {what} within {START_BOUND:?}"
    );
}

/// True if the file of `log` in the container holds its line.
async fn logged(container: &ContainerAsync<GenericImage>, log: &ReadyLog) -> bool {
    let command = ExecCommand::new(["grep", "-qF", log.line, log.path])
        .with_cmd_ready_condition(CmdWaitFor::exit());
    match container.exec(command).await {
        Ok(result) => matches!(result.exit_code().await, Ok(Some(0))),
        Err(_) => false,
    }
}

/// True if a connect to `port` reads a line of the banner. The port proxy of Docker can take a
/// connect before the game listens and then close it, and the portal of Evennia sends its
/// telnet offers before its server answers. So a connect with no line of text gives false. The line
/// must come within 5 seconds, as the telnet framer of the engine reads it.
async fn banner(port: u16) -> bool {
    let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)).await else {
        return false;
    };
    let mut framer = TelnetFramer::new(TelnetSettings::default());
    let mut buffer = [0; 4096];
    let read = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            match stream.read(&mut buffer).await {
                Ok(0) | Err(_) => return false,
                Ok(count) => {
                    let text = framer.feed(&buffer[..count]).into_iter().any(|inbound| {
                        matches!(inbound, Inbound::Line(line) if !visible(&line).trim().is_empty())
                    });
                    if text {
                        return true;
                    }
                }
            }
        }
    })
    .await;
    read.unwrap_or(false)
}

/// The text of a line as the screen shows it, with no escape sequence.
fn visible(text: &str) -> String {
    struct Chars(String);
    impl Sink for Chars {
        fn char(&mut self, c: char) {
            self.0.push(c);
        }
        fn sgr(&mut self, _groups: &[&[u16]]) {}
    }
    let mut chars = Chars(String::new());
    walk(text, &SCREEN, &mut chars);
    chars.0
}

/// The events of one world, read in order, with each event that a wait read.
struct Watch {
    family: &'static str,
    world: WorldId,
    subscription: Subscription,
    seen: Vec<Event>,
}

impl Watch {
    fn new(portal: &Portal, family: &'static str, world: WorldId) -> Self {
        let subscription = portal
            .subscribe(Seq(1))
            .unwrap_or_else(|error| panic!("{family}: no subscription: {error}"));
        Self {
            family,
            world,
            subscription,
            seen: Vec::new(),
        }
    }

    /// Waits for an event of the world after `after` that passes `check`, for at most
    /// [`BOUND`]. On a failure it prints the last [`TAIL`] events of the world.
    async fn wait(&mut self, what: &str, after: Seq, check: impl Fn(&Event) -> bool) -> Event {
        let found = tokio::time::timeout(BOUND, async {
            while let Some(item) = self.subscription.next().await {
                let event = item.expect("the subscription keeps up");
                if event.world != self.world {
                    continue;
                }
                self.seen.push(event.clone());
                if event.seq > after && check(&event) {
                    return Some(event);
                }
            }
            None
        })
        .await;
        match found {
            Ok(Some(event)) => event,
            _ => panic!(
                "{}: no event for {what} within {BOUND:?}. The last events:\n{}",
                self.family,
                self.tail()
            ),
        }
    }

    /// Reads each event that the journal already holds.
    fn read_rest(&mut self) {
        while let Some(item) = self.subscription.try_next() {
            let event = item.expect("the subscription keeps up");
            if event.world == self.world {
                self.seen.push(event);
            }
        }
    }

    fn tail(&self) -> String {
        let start = self.seen.len().saturating_sub(TAIL);
        self.seen[start..]
            .iter()
            .map(|event| format!("{} {:?} {:?}", event.seq.0, event.kind, event.text))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
