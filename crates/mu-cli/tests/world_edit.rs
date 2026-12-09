//! `mu world add` and `mu world remove` on the binary, with a real server.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::Output;

use mu_fake_server::{Script, ScriptedGame};
use mu_proto::{EventKind, WorldState};
use support::process::{
    BOUND, PW, PtyClient, Reaper, ServerBuilder, ServerProcess, Session, private_tempdir,
    server_url, wait_until,
};
use support::{ConfigDir, mu_async, mu_with, reload, stderr, stdout};

mod support;

/// The game flags of a new game on `mux.example.org:4201` of the type `tinymux`.
const NEW_GAME: &[&str] = &[
    "--host",
    "mux.example.org",
    "--port",
    "4201",
    "--type",
    "tinymux",
];

fn serving(dir: &Path) -> ServerBuilder {
    ServerBuilder::new().arg("--config").arg(dir)
}

/// Runs `mu world <args> --server <socket of server>`.
async fn world(server: &ServerProcess, args: &[&str]) -> Output {
    let url = server_url(server.socket());
    let mut all = vec!["world"];
    all.extend(args);
    all.extend(["--server", url.as_str()]);
    mu_async(&all, &[]).await
}

/// Runs `mu world add <id>` with `flags` on the server.
async fn add(server: &ServerProcess, id: &str, flags: &[&str]) -> Output {
    let mut args = vec!["add", id];
    args.extend(flags);
    world(server, &args).await
}

/// The ids of the worlds of the server, in order.
async fn ids(server: &ServerProcess) -> Vec<String> {
    server
        .client()
        .list_worlds()
        .await
        .unwrap()
        .into_iter()
        .map(|world| world.id)
        .collect()
}

fn read(dir: &Path, path: &str) -> String {
    fs::read_to_string(dir.join(path)).unwrap()
}

fn exists(dir: &Path, path: &str) -> bool {
    fs::symlink_metadata(dir.join(path)).is_ok()
}

/// `mu world show <id>` on the files of `dir`, with no server.
fn show(dir: &Path, id: &str) -> String {
    let output = mu_with(
        &["world", "show", id, "--config", dir.to_str().unwrap()],
        &[],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    stdout(&output)
}

/// Asserts that `output` exited with `code` and that stderr names each of `names`.
fn exits_naming(output: &Output, code: i32, names: &[&str]) {
    let error = stderr(output);
    assert_eq!(output.status.code(), Some(code), "stderr: {error}");
    for name in names {
        assert!(error.contains(name), "stderr names {name}: {error}");
    }
}

fn ok(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(output));
}

/// Sets the mode of `path` to 0500, and fails the test if that mode does not keep a write out, as
/// for root.
fn read_only(path: &Path) {
    fs::set_permissions(path, fs::Permissions::from_mode(0o500)).unwrap();
    let probe = path.join("probe");
    let refused = fs::write(&probe, "").is_err();
    let _ = fs::remove_file(probe);
    assert!(
        refused,
        "the mode 0500 does not keep this user out: run the tests as a user that is not root"
    );
}

#[tokio::test]
async fn a_world_on_a_new_game() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = add(
        &server,
        "alpha/aria",
        &[
            "--host",
            "mux.example.org",
            "--port",
            "4201",
            "--tls",
            "--type",
            "tinymux",
            "--login-name",
            "Aria",
            "--secret",
            "env:ARIA_PW",
        ],
    )
    .await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "games/alpha.toml\ncharacters/alpha/aria.toml\nalpha/aria: added\n"
    );
    let shown = show(dir.path(), "alpha/aria");
    for line in [
        "host = \"mux.example.org\" # games/alpha.toml",
        "port = 4201 # games/alpha.toml",
        "enabled = true # games/alpha.toml",
        "name = \"Aria\" # characters/alpha/aria.toml",
        "secret = \"env:ARIA_PW\" # characters/alpha/aria.toml",
    ] {
        assert!(shown.contains(line), "{line} in {shown}");
    }
    assert!(read(dir.path(), "games/alpha.toml").contains("extends = \"tinymux\""));
}

#[tokio::test]
async fn a_world_with_no_login() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    ok(&add(&server, "alpha/aria", NEW_GAME).await);
    assert!(!show(dir.path(), "alpha/aria").contains("[login]"));
}

#[tokio::test]
async fn a_new_game_with_tls_off() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let mut flags = NEW_GAME.to_vec();
    flags.push("--tls=false");
    ok(&add(&server, "alpha/aria", &flags).await);
    assert!(
        read(dir.path(), "games/alpha.toml").contains("[tls]\nenabled = false"),
        "{}",
        read(dir.path(), "games/alpha.toml")
    );
}

#[tokio::test]
async fn an_add_after_a_hand_delete() {
    // The deleted file holds a login and the add writes none, so the values differ. The world is
    // not connected, so the add reports `added`.
    let dir = ConfigDir::base().file(
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"env:ARIA_PW\"\n",
    );
    let server = serving(dir.path()).start().await;
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).unwrap();
    let output = add(&server, "alpha/aria", &[]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "characters/alpha/aria.toml\nalpha/aria: added\n"
    );
}

#[tokio::test]
async fn the_new_world_joins_the_list() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let flags = [
        "--host",
        "b.example.org",
        "--port",
        "4000",
        "--type",
        "tinymux",
    ];
    ok(&add(&server, "beta/bryn", &flags).await);
    let worlds = server.client().list_worlds().await.unwrap();
    let states: Vec<(String, Option<WorldState>)> = worlds
        .into_iter()
        .map(|world| (world.id, world.state.as_known()))
        .collect();
    assert_eq!(
        states,
        [
            (
                "alpha/aria".to_owned(),
                Some(WorldState::WORLD_STATE_DISCONNECTED)
            ),
            (
                "beta/bryn".to_owned(),
                Some(WorldState::WORLD_STATE_DISCONNECTED)
            ),
        ]
    );
}

#[tokio::test]
async fn a_second_character_on_a_game() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/ann", &[]).await;
    ok(&output);
    assert_eq!(
        (
            stdout(&output),
            read(dir.path(), "games/alpha.toml"),
            ids(&server).await
        ),
        (
            "characters/alpha/ann.toml\nalpha/ann: added\n".to_owned(),
            support::BASE_GAME.to_owned(),
            vec!["alpha/ann".to_owned(), "alpha/aria".to_owned()]
        )
    );
}

#[tokio::test]
async fn a_game_flag_with_the_same_value() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let flags = ["--host", "mux.example.org", "--port", "4201"];
    ok(&add(&server, "alpha/ann", &flags).await);
    assert_eq!(read(dir.path(), "games/alpha.toml"), support::BASE_GAME);
}

#[tokio::test]
async fn a_game_flag_with_another_value() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/ann", &["--port", "4202"]).await;
    exits_naming(&output, 1, &["games/alpha.toml", "port"]);
    assert!(!exists(dir.path(), "characters/alpha/ann.toml"));
}

#[tokio::test]
async fn a_type_flag_with_another_value() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/ann", &["--type", "evennia"]).await;
    exits_naming(&output, 1, &["games/alpha.toml", "extends"]);
    assert!(!exists(dir.path(), "characters/alpha/ann.toml"));
}

#[tokio::test]
async fn a_flag_that_equals_a_value_from_a_type() {
    let game = "extends = \"secure\"\nhost = \"mux.example.org\"\nport = 4201\n";
    let dir = ConfigDir::empty()
        .file("types/secure.toml", "extends = \"tinymux\"\n")
        .file("global.toml", "[tls]\nenabled = true\n")
        .file("games/alpha.toml", game)
        .file("characters/alpha/aria.toml", "");
    let server = serving(dir.path()).start().await;
    ok(&add(&server, "alpha/ann", &["--tls"]).await);
    assert_eq!(read(dir.path(), "games/alpha.toml"), game);
}

#[tokio::test]
async fn a_bad_port_writes_nothing() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let flags = [
        "--host",
        "mux.example.org",
        "--port",
        "0",
        "--type",
        "tinymux",
    ];
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 1, &["games/alpha.toml", "port"]);
    assert!(!exists(dir.path(), "games") && !exists(dir.path(), "characters"));
}

#[tokio::test]
async fn a_new_game_with_no_type_writes_nothing() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let flags = ["--host", "mux.example.org", "--port", "4201"];
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 1, &["--type", "tinymux"]);
    assert!(!exists(dir.path(), "games"));
}

#[tokio::test]
async fn a_refused_add_makes_no_directory() {
    let root = tempfile::tempdir().unwrap();
    let conf = root.path().join("conf");
    let server = serving(&conf).start().await;
    let flags = [
        "--host",
        "mux.example.org",
        "--port",
        "0",
        "--type",
        "tinymux",
    ];
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 1, &[]);
    assert!(!conf.exists());
}

#[tokio::test]
async fn a_line_break_in_the_login_name() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--login-name", "Aria\nconnect x", "--secret", "env:ARIA_PW"]);
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 1, &["characters/alpha/aria.toml", "login.name"]);
    assert!(!exists(dir.path(), "games/alpha.toml"));
}

#[tokio::test]
async fn a_new_game_with_no_host_writes_nothing() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let flags = ["--port", "4201", "--type", "tinymux"];
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 1, &["alpha/aria", "host"]);
    assert!(!exists(dir.path(), "games/alpha.toml"));
}

#[tokio::test]
async fn an_unknown_type_writes_nothing() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let flags = [
        "--host",
        "mux.example.org",
        "--port",
        "4201",
        "--type",
        "nope",
    ];
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 1, &["nope"]);
    assert!(!exists(dir.path(), "games/alpha.toml"));
}

#[tokio::test]
async fn a_bad_global_file_writes_nothing() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let dir = dir.file("global.toml", "columns = \"wide\"\n");
    let output = add(&server, "alpha/aria", NEW_GAME).await;
    exits_naming(&output, 1, &["global.toml", "columns"]);
    assert!(!exists(dir.path(), "games/alpha.toml"));
}

#[tokio::test]
async fn a_bad_id_is_a_usage_error() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    for id in ["Alpha/aria", "alpha"] {
        let output = add(&server, id, NEW_GAME).await;
        exits_naming(&output, 2, &[id]);
    }
    assert!(!exists(dir.path(), "games") && !exists(dir.path(), "characters"));
}

#[tokio::test]
async fn a_character_file_that_exists_is_refused() {
    let dir = ConfigDir::base().file("characters/alpha/aria.toml", "columns = 72\n");
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/aria", &[]).await;
    exits_naming(&output, 1, &["alpha/aria"]);
    assert_eq!(
        read(dir.path(), "characters/alpha/aria.toml"),
        "columns = 72\n"
    );
}

#[tokio::test]
async fn a_character_file_in_another_case_is_refused() {
    let dir = ConfigDir::empty().file("games/alpha.toml", support::BASE_GAME);
    let server = serving(dir.path()).start().await;
    // The hand edit comes after the start, which refuses the name `Aria`.
    let dir = dir.file("characters/alpha/Aria.toml", "columns = 72\n");
    if !exists(dir.path(), "characters/alpha/aria.toml") {
        // This file system tells case apart, so the two names are two files and the check does
        // not apply.
        return;
    }
    let output = add(&server, "alpha/aria", &[]).await;
    exits_naming(&output, 1, &["characters/alpha/aria.toml"]);
    assert_eq!(
        read(dir.path(), "characters/alpha/Aria.toml"),
        "columns = 72\n"
    );
}

#[tokio::test]
async fn an_add_of_a_fake_world_is_refused() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path())
        .fake_world("alpha/aria", "PW", PW)
        .start()
        .await;
    let output = add(&server, "alpha/aria", NEW_GAME).await;
    exits_naming(&output, 1, &["alpha/aria"]);
    assert!(!exists(dir.path(), "games/alpha.toml"));
}

#[tokio::test]
async fn a_password_as_the_secret_is_not_printed() {
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--login-name", "Aria", "--secret", "hunter2"]);
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 2, &["--secret", "Usage: mu world add"]);
    assert!(!stderr(&output).contains("hunter2") && !stdout(&output).contains("hunter2"));
}

#[tokio::test]
async fn a_password_with_two_hyphens_is_not_printed() {
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--login-name", "Aria", "--secret", "--hunter2"]);
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 2, &["--secret", "Usage: mu world add"]);
    assert!(!stderr(&output).contains("hunter2") && !stdout(&output).contains("hunter2"));
}

#[tokio::test]
async fn a_name_with_no_secret_is_a_usage_error() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--login-name", "Aria"]);
    exits_naming(&add(&server, "alpha/aria", &flags).await, 2, &["--secret"]);
    assert!(!exists(dir.path(), "games"));
}

#[tokio::test]
async fn a_secret_with_no_name_is_a_usage_error() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--secret", "env:ARIA_PW"]);
    let output = add(&server, "alpha/aria", &flags).await;
    exits_naming(&output, 2, &["--login-name"]);
}

#[tokio::test]
async fn the_secret_is_not_read() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path())
        .env("MU_TEST_UNSET_PW", None::<&str>)
        .start()
        .await;
    let mut flags = NEW_GAME.to_vec();
    flags.extend(["--login-name", "Aria", "--secret", "env:MU_TEST_UNSET_PW"]);
    ok(&add(&server, "alpha/aria", &flags).await);
}

#[tokio::test]
async fn a_character_directory_that_refuses_the_write() {
    let dir = ConfigDir::empty();
    fs::create_dir_all(dir.path().join("characters/alpha")).unwrap();
    let locked = dir.path().join("characters/alpha");
    read_only(&locked);
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/aria", NEW_GAME).await;
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    exits_naming(&output, 1, &["characters/alpha/aria.toml"]);
    assert!(!exists(dir.path(), "games/alpha.toml"));
}

#[tokio::test]
async fn remove_a_disconnected_world() {
    let dir = ConfigDir::base().file("characters/alpha/ann.toml", "");
    let server = serving(dir.path()).start().await;
    let output = world(&server, &["remove", "alpha/aria"]).await;
    ok(&output);
    assert_eq!(
        (
            stdout(&output),
            exists(dir.path(), "characters/alpha/aria.toml"),
            exists(dir.path(), "games/alpha.toml"),
            ids(&server).await
        ),
        (
            "alpha/aria: removed\n".to_owned(),
            false,
            true,
            vec!["alpha/ann".to_owned()]
        )
    );
}

#[tokio::test]
async fn remove_a_connected_world() {
    let game = ScriptedGame::new(Script::new().wait_for("bye").close());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let mut session = Session::start(serving(dir.path())).await;
    let connected = session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    let output = world(&session.server, &["remove", "alpha/aria"]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "alpha/aria: removed, stays until it disconnects\n"
    );
    session.client.send("alpha/aria", "bye").await.unwrap();
    session
        .kind(
            "alpha/aria",
            EventKind::EVENT_KIND_DISCONNECTED,
            connected.seq,
        )
        .await;
    wait_until(BOUND, "the removal of alpha/aria", async {
        while !ids(&session.server).await.is_empty() {
            tokio::task::yield_now().await;
        }
    })
    .await;
    session.no_connect_after("alpha/aria", connected.seq).await;
    assert_eq!(game.connects(), 1);
}

#[tokio::test]
async fn remove_the_last_character_of_a_game() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    assert_eq!(read(dir.path(), "games/alpha.toml"), support::BASE_GAME);
}

#[tokio::test]
async fn remove_a_linked_character_file() {
    let root = tempfile::tempdir().unwrap();
    let shared = root.path().join("shared/aria.toml");
    fs::create_dir_all(shared.parent().unwrap()).unwrap();
    fs::write(&shared, "columns = 72\n").unwrap();
    let dir = ConfigDir::at(root.path(), "conf").file("games/alpha.toml", support::BASE_GAME);
    fs::create_dir_all(dir.path().join("characters/alpha")).unwrap();
    std::os::unix::fs::symlink(&shared, dir.path().join("characters/alpha/aria.toml")).unwrap();
    let server = serving(dir.path()).start().await;
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    assert_eq!(
        (
            exists(dir.path(), "characters/alpha/aria.toml"),
            fs::read_to_string(&shared).unwrap()
        ),
        (false, "columns = 72\n".to_owned())
    );
}

/// Whether `mu world list` reads the files of `dir` with no error.
fn lists(dir: &Path) -> bool {
    let output = mu_with(&["world", "list", "--config", dir.to_str().unwrap()], &[]);
    output.status.success()
}

#[tokio::test]
async fn remove_a_world_with_scripts() {
    let scripts = "scripts/characters/alpha/aria";
    let dir = ConfigDir::base()
        .file(&format!("{scripts}/a.lua"), "")
        .file("scripts/characters/alpha/ann/a.lua", "")
        .file("characters/alpha/ann.toml", "");
    let server = serving(dir.path()).start().await;
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    assert_eq!(
        (
            exists(dir.path(), scripts),
            exists(dir.path(), "scripts/characters/alpha/ann/a.lua"),
            lists(dir.path())
        ),
        (false, true, true)
    );
}

#[tokio::test]
async fn remove_a_linked_scripts_directory() {
    let root = tempfile::tempdir().unwrap();
    let shared = root.path().join("shared/aria/a.lua");
    fs::create_dir_all(shared.parent().unwrap()).unwrap();
    fs::write(&shared, "").unwrap();
    let dir = ConfigDir::at(root.path(), "conf")
        .file("games/alpha.toml", support::BASE_GAME)
        .file("characters/alpha/aria.toml", "");
    let scripts = dir.path().join("scripts/characters/alpha");
    fs::create_dir_all(&scripts).unwrap();
    std::os::unix::fs::symlink(shared.parent().unwrap(), scripts.join("aria")).unwrap();
    let server = serving(dir.path()).start().await;
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    assert_eq!(
        (
            exists(dir.path(), "scripts/characters/alpha/aria"),
            shared.exists()
        ),
        (false, true)
    );
}

#[tokio::test]
async fn remove_an_unknown_world() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let output = world(&server, &["remove", "alpha/nobody"]).await;
    exits_naming(&output, 1, &["alpha/nobody"]);
}

#[tokio::test]
async fn remove_a_fake_world() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path())
        .fake_world("alpha/aria", "PW", PW)
        .start()
        .await;
    let output = world(&server, &["remove", "alpha/aria"]).await;
    exits_naming(&output, 1, &["alpha/aria"]);
    assert_eq!(ids(&server).await, ["alpha/aria"]);
}

/// Writes the good files of `beta/bryn` by hand.
fn by_hand(dir: ConfigDir) -> ConfigDir {
    dir.file(
        "games/beta.toml",
        "extends = \"tinymux\"\nhost = \"b.example.org\"\nport = 4000\n",
    )
    .file("characters/beta/bryn.toml", "")
}

#[tokio::test]
async fn another_new_file_waits_for_the_reload() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let dir = by_hand(dir);
    let flags = [
        "--host",
        "g.example.org",
        "--port",
        "4000",
        "--type",
        "tinymux",
    ];
    ok(&add(&server, "gamma/gil", &flags).await);
    assert_eq!(ids(&server).await, ["alpha/aria", "gamma/gil"]);
    ok(&reload(server.socket()).await);
    assert_eq!(ids(&server).await, ["alpha/aria", "beta/bryn", "gamma/gil"]);
    drop(dir);
}

#[tokio::test]
async fn a_remove_leaves_the_other_new_files() {
    let dir = ConfigDir::base().file("characters/alpha/ann.toml", "");
    let server = serving(dir.path()).start().await;
    let dir = by_hand(dir);
    ok(&world(&server, &["remove", "alpha/aria"]).await);
    assert_eq!(ids(&server).await, ["alpha/ann"]);
    ok(&reload(server.socket()).await);
    assert_eq!(ids(&server).await, ["alpha/ann", "beta/bryn"]);
    drop(dir);
}

#[tokio::test]
async fn no_server_listens() {
    let root = private_tempdir();
    let conf = root.path().join("conf");
    fs::create_dir_all(&conf).unwrap();
    let run = root.path().join("run");
    let socket = run.join("s.sock");
    let _reaper = Reaper(run.join("server.log"));
    let url = server_url(&socket);
    let mut args = vec!["world", "add", "alpha/aria", "--server", url.as_str()];
    args.extend(NEW_GAME);
    let output = mu_async(&args, &[("MU_CONFIG", Some(conf.to_str().unwrap()))]).await;
    ok(&output);
    assert!(exists(&conf, "characters/alpha/aria.toml"));
    let listed: Vec<String> = mu_client::PortalClient::unix(&socket)
        .list_worlds()
        .await
        .unwrap()
        .into_iter()
        .map(|world| world.id)
        .collect();
    assert_eq!(listed, ["alpha/aria"]);
}

#[tokio::test]
async fn a_missing_directory_is_made() {
    let root = tempfile::tempdir().unwrap();
    let conf = root.path().join("conf");
    let server = serving(&conf).start().await;
    ok(&add(&server, "alpha/aria", NEW_GAME).await);
    assert!(exists(&conf, "characters/alpha/aria.toml"));
}

#[tokio::test]
async fn no_directory_is_refused() {
    let server = ServerBuilder::new()
        .env("MU_CONFIG", None::<&str>)
        .env("XDG_CONFIG_HOME", None::<&str>)
        .env("HOME", Some(""))
        .start()
        .await;
    let output = add(&server, "alpha/aria", NEW_GAME).await;
    exits_naming(&output, 1, &["no configuration directory"]);
}

#[tokio::test]
async fn an_open_socket_directory_is_refused() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let socket_dir = server.socket().parent().unwrap().to_owned();
    fs::set_permissions(&socket_dir, fs::Permissions::from_mode(0o755)).unwrap();
    let output = world(&server, &["remove", "alpha/aria"]).await;
    fs::set_permissions(&socket_dir, fs::Permissions::from_mode(0o700)).unwrap();
    exits_naming(&output, 1, &[socket_dir.to_str().unwrap(), "755"]);
    assert_eq!(stdout(&output), "");
    assert!(exists(dir.path(), "characters/alpha/aria.toml"));
}

#[tokio::test]
async fn a_client_sees_a_new_world() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let client = PtyClient::start(server.socket(), server.dir().path());
    client
        .wait_top("alpha/aria", |top| top.contains("alpha/aria"))
        .await;
    let flags = [
        "--host",
        "b.example.org",
        "--port",
        "4000",
        "--type",
        "tinymux",
    ];
    ok(&add(&server, "beta/bryn", &flags).await);
    client
        .wait_top("beta/bryn", |top| top.contains("beta/bryn"))
        .await;
}

#[tokio::test]
async fn a_client_loses_a_removed_world() {
    let dir = by_hand(ConfigDir::base());
    let server = serving(dir.path()).start().await;
    let client = PtyClient::start(server.socket(), server.dir().path());
    client
        .wait_top("both worlds", |top| {
            top.contains("alpha/aria") && top.contains("beta/bryn")
        })
        .await;
    ok(&world(&server, &["remove", "beta/bryn"]).await);
    client
        .wait_top("alpha/aria alone", |top| {
            top.contains("alpha/aria") && !top.contains("beta/bryn")
        })
        .await;
}

#[tokio::test]
async fn remove_a_world_before_its_reload() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let dir = by_hand(dir);
    let output = world(&server, &["remove", "beta/bryn"]).await;
    ok(&output);
    assert_eq!(
        (
            stdout(&output),
            exists(dir.path(), "characters/beta/bryn.toml"),
            ids(&server).await
        ),
        (
            "beta/bryn: removed\n".to_owned(),
            false,
            vec!["alpha/aria".to_owned()]
        )
    );
}

#[tokio::test]
async fn remove_a_world_while_the_global_file_is_bad() {
    let dir = ConfigDir::base().file("characters/alpha/ann.toml", "");
    let server = serving(dir.path()).start().await;
    let dir = dir.file("global.toml", "columns = \"wide\"\n");
    let output = world(&server, &["remove", "alpha/aria"]).await;
    ok(&output);
    assert_eq!(
        (
            stdout(&output),
            exists(dir.path(), "characters/alpha/aria.toml"),
            ids(&server).await
        ),
        (
            "alpha/aria: removed\n".to_owned(),
            false,
            vec!["alpha/ann".to_owned()]
        )
    );
}

#[tokio::test]
async fn a_file_where_a_directory_goes() {
    let dir = ConfigDir::empty().file("characters/alpha", "");
    let server = serving(dir.path()).start().await;
    let output = add(&server, "alpha/aria", NEW_GAME).await;
    exits_naming(&output, 1, &["characters/alpha"]);
    assert!(!exists(dir.path(), "games"));
}

#[tokio::test]
async fn an_add_over_a_connected_world_after_a_hand_delete() {
    let game = ScriptedGame::new(Script::new().wait_for("bye").close());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let mut session = Session::start(serving(dir.path())).await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).unwrap();
    let output = add(&session.server, "alpha/aria", &[]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "characters/alpha/aria.toml\nalpha/aria: changed, applies at the next connect\n"
    );
}

#[tokio::test]
async fn remove_a_world_after_a_hand_delete() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).unwrap();
    let output = world(&server, &["remove", "alpha/aria"]).await;
    ok(&output);
    assert_eq!(
        (stdout(&output), ids(&server).await),
        ("alpha/aria: removed\n".to_owned(), Vec::<String>::new())
    );
}

#[tokio::test]
async fn a_remove_that_cannot_read_the_directory_again() {
    let dir = ConfigDir::base().file("characters/alpha/ann.toml", "");
    let server = serving(dir.path()).start().await;
    // Mode 0300 lets the server reach the character file, but not list the directory.
    let hidden = dir.path().to_path_buf();
    fs::set_permissions(&hidden, fs::Permissions::from_mode(0o300)).unwrap();
    let unlisted = fs::read_dir(&hidden).is_err();
    let output = world(&server, &["remove", "alpha/aria"]).await;
    fs::set_permissions(&hidden, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(unlisted, "mode 0300 keeps no listing out, as for root");
    exits_naming(
        &output,
        1,
        &["could not read the configuration directory again"],
    );
    assert_eq!(stdout(&output), "alpha/aria: removed\n");
}

#[tokio::test]
async fn an_add_after_a_remove_of_a_connected_world() {
    let game = ScriptedGame::new(Script::new().wait_for("bye").close());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "autoconnect = true\n");
    let mut session = Session::start(serving(dir.path())).await;
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    ok(&world(&session.server, &["remove", "alpha/aria"]).await);
    let output = add(&session.server, "alpha/aria", &[]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "characters/alpha/aria.toml\nalpha/aria: changed, applies at the next connect\n"
    );
}

#[tokio::test]
async fn a_refusal_names_only_its_own_world() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    // Bad files written by hand after the start. The error of aria names `alpha/a` as a part.
    fs::create_dir_all(dir.path().join("characters/alpha")).unwrap();
    fs::create_dir_all(dir.path().join("types")).unwrap();
    fs::write(dir.path().join("characters/alpha/aria.toml"), "port = 0\n").unwrap();
    fs::write(dir.path().join("types/broken.toml"), "port = 0\n").unwrap();
    let output = add(&server, "alpha/a", &["--port", "4201", "--type", "tinymux"]).await;
    exits_naming(&output, 1, &["alpha/a", "host"]);
    assert!(!stderr(&output).contains("aria"), "{}", stderr(&output));
    let flags = ["--host", "mux.example.org", "--type", "broken"];
    let output = add(&server, "alpha/a", &flags).await;
    exits_naming(&output, 1, &["types/broken.toml: port"]);
}

#[tokio::test]
async fn remove_a_directory_at_the_character_path() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let path = dir.path().join("characters/alpha/aria.toml");
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    let output = world(&server, &["remove", "alpha/aria"]).await;
    exits_naming(
        &output,
        1,
        &["characters/alpha/aria.toml is a directory, not a character file"],
    );
    assert!(!stderr(&output).contains("no configured world"));
    assert!(path.is_dir());
}

#[tokio::test]
async fn the_api_refuses_a_remove_of_a_bad_id() {
    let dir = ConfigDir::base();
    let session = Session::start(serving(dir.path())).await;
    let error = session.client.remove_world("Alpha/Aria").await.unwrap_err();
    assert_eq!(error.code, "invalid_argument", "{error}");
    assert!(error.message.starts_with("\"Alpha/Aria\": "), "{error}");
}

#[tokio::test]
async fn a_world_verb_takes_the_server_variable() {
    let dir = ConfigDir::base();
    let server = serving(dir.path()).start().await;
    let url = server_url(server.socket());
    let args = ["world", "remove", "alpha/aria"];
    let output = mu_async(&args, &[("MU_SERVER", Some(url.as_str()))]).await;
    ok(&output);
    assert_eq!(stdout(&output), "alpha/aria: removed\n");
}

#[tokio::test]
async fn an_add_with_the_same_values_after_a_remove_of_a_connected_world() {
    let game = ScriptedGame::new(Script::new().wait_for("bye").close());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let mut session = Session::start(serving(dir.path())).await;
    session.client.connect("alpha/aria").await.unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    ok(&world(&session.server, &["remove", "alpha/aria"]).await);
    let output = add(&session.server, "alpha/aria", &[]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "characters/alpha/aria.toml\nalpha/aria: added\n"
    );
}

#[tokio::test]
async fn an_add_with_the_same_values_after_a_reload_of_a_connected_world() {
    let game = ScriptedGame::new(Script::new().wait_for("bye").close());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let mut session = Session::start(serving(dir.path())).await;
    session.client.connect("alpha/aria").await.unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).unwrap();
    ok(&reload(session.server.socket()).await);
    let output = add(&session.server, "alpha/aria", &[]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "characters/alpha/aria.toml\nalpha/aria: added\n"
    );
}

#[tokio::test]
async fn a_remove_after_a_hand_recreate_of_a_leaving_world() {
    let game = ScriptedGame::new(Script::new().wait_for("bye").close());
    let listening = game.listen().await.unwrap();
    let dir = ConfigDir::tcp_world(listening.addr().port(), "");
    let mut session = Session::start(serving(dir.path())).await;
    session.client.connect("alpha/aria").await.unwrap();
    session
        .kind("alpha/aria", EventKind::EVENT_KIND_CONNECTED, 0)
        .await;
    let file = dir.path().join("characters/alpha/aria.toml");
    let text = fs::read_to_string(&file).unwrap();
    ok(&world(&session.server, &["remove", "alpha/aria"]).await);
    fs::write(&file, text).unwrap();
    let output = world(&session.server, &["remove", "alpha/aria"]).await;
    ok(&output);
    assert_eq!(
        stdout(&output),
        "alpha/aria: removed, stays until it disconnects\n"
    );
}

#[tokio::test]
async fn a_refusal_names_the_type_file_of_an_existing_game() {
    let dir = ConfigDir::empty();
    let server = serving(dir.path()).start().await;
    // Bad files written by hand after the start. The error of aria names `alpha/a` as a part.
    for (path, text) in [
        (
            "games/alpha.toml",
            "extends = \"broken\"\nhost = \"mux.example.org\"\n",
        ),
        ("types/broken.toml", "port = 0\n"),
        ("characters/alpha/aria.toml", "port = 0\n"),
    ] {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let output = add(&server, "alpha/a", &[]).await;
    exits_naming(&output, 1, &["types/broken.toml: port"]);
    assert!(!stderr(&output).contains("aria"), "{}", stderr(&output));
    assert!(!dir.path().join("characters/alpha/a.toml").exists());
}
