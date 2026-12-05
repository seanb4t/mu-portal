//! A reload that changes the worlds of a running server, on the binary.

use std::fs;

use mu_fake_server::{Listening, Script, ScriptedGame};
use mu_proto::{EventKind, WorldState};
use support::process::{BOUND, PW, ServerBuilder, ServerProcess, Session, server_url, wait_until};
use support::{ConfigDir, mu_async, reload, stderr, stdout};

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
async fn a_new_world_that_cannot_connect_is_told() {
    let (game, listening) = game().await;
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let dir = dir
        .file("games/beta.toml", &game_file(listening.addr().port()))
        .file(
            "characters/beta/bryn.toml",
            "autoconnect = true\n[login]\nname = \"Bryn\"\nsecret = \"env:MU_TEST_NO_SECRET\"\n",
        );
    let output = reload(server.socket()).await;
    assert_eq!(
        (
            output.status.code(),
            stderr(&output).contains("beta/bryn"),
            stdout(&output).contains("beta/bryn: added"),
            game.connects()
        ),
        (Some(0), true, true, 0)
    );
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

/// The lines of stdout of a reload on `server`, in the order of the lines.
async fn reload_lines(server: &ServerProcess) -> Vec<String> {
    stdout(&reload(server.socket()).await)
        .lines()
        .map(str::to_owned)
        .collect()
}

#[tokio::test]
async fn each_kind_of_change_prints_once() {
    let dir = ConfigDir::base().file("characters/alpha/ann.toml", "");
    let server = serving(&dir).start().await;
    let dir = dir
        .file("characters/alpha/aria.toml", "columns = 72\n")
        .file("characters/alpha/amy.toml", "");
    remove(&dir, "characters/alpha/ann.toml");
    let first = reload_lines(&server).await;
    let second = reload_lines(&server).await;
    assert_eq!(
        (first, second),
        (
            vec![
                "alpha/amy: added".to_owned(),
                "alpha/ann: removed".to_owned(),
                "alpha/aria: changed, applies at the next connect".to_owned(),
            ],
            Vec::<String>::new()
        )
    );
}

#[tokio::test]
async fn a_connected_removal_prints_that_it_stays() {
    let (_game, listening) = game().await;
    // Nothing listens on the port of a dropped listener, so that world waits to reconnect.
    let closed = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n")
        .file("games/beta.toml", &game_file(closed))
        .file("characters/beta/bryn.toml", "autoconnect = true\n");
    let mut session = Session::start(serving(&dir)).await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    session
        .kind("beta/bryn", EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    remove(&dir, "characters/alpha/aria.toml");
    remove(&dir, "characters/beta/bryn.toml");
    assert_eq!(
        reload_lines(&session.server).await,
        [
            "alpha/aria: removed, stays until it disconnects",
            "beta/bryn: removed",
        ]
    );
}

#[tokio::test]
async fn a_comment_is_no_change() {
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let dir = dir.file("characters/alpha/aria.toml", "# a note\n");
    assert_eq!(reload_lines(&server).await, Vec::<String>::new());
    drop(dir);
}

#[tokio::test]
async fn a_moved_value_is_no_change() {
    let dir = ConfigDir::base().file("characters/alpha/aria.toml", "columns = 72\n");
    let server = serving(&dir).start().await;
    let dir = dir
        .file(
            "games/alpha.toml",
            &format!("{}columns = 72\n", support::BASE_GAME),
        )
        .file("characters/alpha/aria.toml", "");
    assert_eq!(reload_lines(&server).await, Vec::<String>::new());
    drop(dir);
}

/// The revision of the configuration of a client, and whether a notice names the bad port of
/// `alpha/aria`.
async fn noticed(server: &ServerProcess) -> (String, bool) {
    let reply = server
        .client()
        .client_config("tui", "linux", "laptop")
        .await
        .unwrap();
    let names = reply.notices.iter().any(|notice| {
        notice.text.contains("characters/alpha/aria.toml") && notice.text.contains("port")
    });
    (reply.revision, names)
}

#[tokio::test]
async fn a_later_client_gets_the_world_notice() {
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let dir = dir.file("characters/alpha/aria.toml", "port = 0\n");
    reload(server.socket()).await;
    let after_reload = noticed(&server).await.1;
    // A write reads the directory again, and keeps the notices of the worlds.
    server
        .client()
        .use_layout("laptop", "default", None)
        .await
        .unwrap();
    assert_eq!((after_reload, noticed(&server).await.1), (true, true));
    drop(dir);
}

/// A count of list changes names a list only with the instance that counted it, so the watch
/// names the instance that the status reports.
#[tokio::test]
async fn the_watch_names_the_instance_of_the_server() {
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let mut watch = server.client().watch_config().await.unwrap();
    let first = wait_until(BOUND, "message of the watch", watch.next())
        .await
        .unwrap()
        .expect("an open watch");
    let status = server.client().server_status().await.unwrap();
    assert_eq!(first.instance_id, status.instance_id);
    assert_ne!(first.instance_id, "");
}

#[tokio::test]
async fn an_attached_client_gets_the_world_notice() {
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    let mut watch = server.client().watch_config().await.unwrap();
    let mut hash = async || {
        wait_until(BOUND, "message of the watch", watch.next())
            .await
            .unwrap()
            .expect("an open watch")
            .store_hash
    };
    let start = (hash().await, noticed(&server).await);

    let dir = dir.file("characters/alpha/aria.toml", "port = 0\n");
    reload(server.socket()).await;
    let bad = (hash().await, noticed(&server).await);

    let dir = dir.file("characters/alpha/aria.toml", "");
    reload(server.socket()).await;
    let good = (hash().await, noticed(&server).await);

    assert!(
        bad.0 != start.0
            && bad.1.0 != start.1.0
            && bad.1.1
            && good.0 != bad.0
            && good.1.0 != bad.1.0
            && !good.1.1,
        "{start:?} {bad:?} {good:?}"
    );
    drop(dir);
}

#[tokio::test]
async fn a_world_write_leaves_the_other_worlds() {
    let dir = ConfigDir::base();
    let server = serving(&dir).start().await;
    remove(&dir, "characters/alpha/aria.toml");
    let url = server_url(server.socket());
    let added = mu_async(
        &[
            "world",
            "add",
            "beta/bryn",
            "--host",
            "b.example.org",
            "--port",
            "4000",
            "--type",
            "tinymux",
            "--server",
            &url,
        ],
        &[],
    )
    .await;
    assert_eq!(
        (added.status.code(), states(&server).await),
        (Some(0), vec![down("alpha/aria"), down("beta/bryn")]),
        "{}",
        stderr(&added)
    );
}
