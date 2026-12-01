//! A reload that changes the worlds of a running server, on the binary.

use std::fs;

use mu_fake_server::{Listening, Script, ScriptedGame};
use mu_proto::{EventKind, WorldState};
use support::process::{BOUND, PW, ServerBuilder, ServerProcess, Session, server_url, wait_until};
use support::{ConfigDir, mu_async, reload, stderr};

mod support;

/// A fake game on TCP that reads and says nothing.
async fn game() -> (ScriptedGame, Listening) {
    let game = ScriptedGame::new(Script::new());
    let listening = game.listen().await.unwrap();
    (game, listening)
}

/// The game file of a game on `127.0.0.1:port`.
fn game_file(port: u16) -> String {
    format!("extends = \"tinymux\"\nhost = \"127.0.0.1\"\nport = {port}\n")
}

fn serving(dir: &ConfigDir) -> ServerBuilder {
    ServerBuilder::new().arg("--config").arg(dir.path())
}

async fn connected(game: &ScriptedGame, count: usize) {
    wait_until(BOUND, "connect of the game", game.wait_for_connects(count)).await;
}

/// Each world of the server with its state, in the order of the ids.
async fn states(server: &ServerProcess) -> Vec<(String, WorldState)> {
    server
        .client()
        .list_worlds()
        .await
        .unwrap()
        .into_iter()
        .map(|world| {
            let state = world.state.as_known().expect("a state");
            (world.id, state)
        })
        .collect()
}

fn down(world: &str) -> (String, WorldState) {
    (world.to_owned(), WorldState::WORLD_STATE_DISCONNECTED)
}

fn remove(dir: &ConfigDir, path: &str) {
    fs::remove_file(dir.path().join(path)).unwrap();
}

#[tokio::test]
async fn a_new_world_connects_or_waits() {
    let (game, listening) = game().await;
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let dir = dir
        .file("games/beta.toml", &game_file(listening.addr().port()))
        .file("characters/beta/ben.toml", "")
        .file("characters/beta/bryn.toml", "autoconnect = true\n");
    reload(server.socket()).await;
    connected(&game, 1).await;
    let waits = states(&server)
        .await
        .into_iter()
        .find(|(id, _)| id == "beta/ben");
    assert_eq!((waits, game.connects()), (Some(down("beta/ben")), 1));
    drop(dir);
}

#[tokio::test]
async fn autoconnect_turned_on_connects() {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let server = serving(&dir).start().await;
    let dir = dir.file("characters/alpha/aria.toml", "autoconnect = true\n");
    reload(server.socket()).await;
    connected(&game, 1).await;
    drop(dir);
}

#[tokio::test]
async fn a_hand_disconnect_stays_down() {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let server = serving(&dir).start().await;
    connected(&game, 1).await;
    server.client().disconnect("alpha/aria").await.unwrap();
    let dir = dir.file(
        "characters/alpha/aria.toml",
        "autoconnect = true\ncolumns = 72\n",
    );
    reload(server.socket()).await;
    // A reload asks for each of its connects before it answers.
    assert_eq!(
        (states(&server).await, game.connects()),
        (vec![down("alpha/aria")], 1)
    );
    drop(dir);
}

#[tokio::test]
async fn a_restart_record_gives_no_change() {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let server = serving(&dir)
        .env(mu_cli::restart::RESTART_ENV, Some("alpha/aria=down\n"))
        .start()
        .await;
    reload(server.socket()).await;
    assert_eq!(
        (states(&server).await, game.connects()),
        (vec![down("alpha/aria")], 0)
    );
}

#[tokio::test]
async fn a_write_applies_no_world() {
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let dir = dir.file("characters/alpha/ann.toml", "");
    let url = server_url(server.socket());
    let used = mu_async(
        &[
            "layout", "use", "default", "--device", "laptop", "--server", &url,
        ],
        &[],
    )
    .await;
    assert_eq!(
        (used.status.code(), states(&server).await),
        (Some(0), vec![down("alpha/aria")]),
        "{}",
        stderr(&used)
    );
    drop(dir);
}

#[tokio::test]
async fn a_fake_world_stays() {
    let dir = ConfigDir::empty().file("games/alpha.toml", support::BASE_GAME);
    let server = serving(&dir)
        .fake_world("alpha/aria", "ARIA_PW", PW)
        .start()
        .await;
    let dir = dir.file("characters/alpha/aria.toml", "");
    let first = reload(server.socket()).await;
    let second = reload(server.socket()).await;
    let names = |output: &std::process::Output| {
        (output.status.code(), stderr(output).contains("alpha/aria"))
    };
    let worlds: Vec<String> = states(&server)
        .await
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(
        (names(&first), names(&second), worlds),
        (
            (Some(1), true),
            (Some(1), true),
            vec!["alpha/aria".to_owned()]
        )
    );
    drop(dir);
}

#[tokio::test]
async fn a_bad_character_file_keeps_its_connection() {
    let (game, listening) = game().await;
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let server = serving(&dir).start().await;
    let dir = dir.file("characters/alpha/aria.toml", "port = 0\n");
    let reloaded = reload(server.socket()).await;
    assert_eq!(reloaded.status.code(), Some(1), "{}", stderr(&reloaded));
    server.client().connect("alpha/aria").await.unwrap();
    connected(&game, 1).await;
    drop(dir);
}

#[tokio::test]
async fn the_watch_tells_each_change_of_the_list() {
    let (_game, listening) = game().await;
    let port = listening.addr().port();
    let dir = ConfigDir::tcp_world(port, "autoconnect = true\n");
    let mut session = Session::start(serving(&dir)).await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    let socket = session.server.socket().to_path_buf();
    let mut watch = session.client.watch_config().await.unwrap();
    let mut changes = async || {
        wait_until(BOUND, "message of the watch", watch.next())
            .await
            .unwrap()
            .expect("an open watch")
            .list_changes
    };
    let start = changes().await;

    let dir = dir
        .file("games/beta.toml", &game_file(port))
        .file("characters/beta/bryn.toml", "");
    reload(&socket).await;
    let added = changes().await;

    // A connected world leaves only when it disconnects.
    remove(&dir, "characters/alpha/aria.toml");
    reload(&socket).await;
    session.client.disconnect("alpha/aria").await.unwrap();
    let left = changes().await;

    let dir = dir.file("characters/beta/bryn.toml", "line_break = \"%n\"\n");
    reload(&socket).await;
    let line_break = changes().await;

    assert!(
        start < added && added < left && left < line_break,
        "{start} {added} {left} {line_break}"
    );
    drop(dir);
}
