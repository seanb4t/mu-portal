//! The verb `mu server`: the secrets, the socket directory, then `mu-server`.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::Arc;

use clap::Args;
use mu_core::connection::Quiet;
use mu_core::world::DirSnapshot;
use mu_core::{
    EnvSecretStore, LineBreak, Reconnect, ResolvedWorld, SecretRef, SecretSource, SecretStore,
    TcpTransport, TelnetFramer, TelnetSettings, WorldId, WorldSetup, load_password,
};
use mu_fake_server::FakeTransport;
use mu_server::{Control, Ending, Identity, NewWorld, Opened, Preflight, ServerCheck, Store};
use tokio::runtime::Runtime;
use tokio::sync::watch;
use tracing_subscriber::util::SubscriberInitExt as _;

use crate::build_info::{binary_mark, version_line};
use crate::config::{ConfigArgs, shown_dir};
use crate::restart::{self, RESTART_ENV};
use crate::server_config;
use crate::server_control::{self, Action};
use crate::socket::SocketArgs;
use crate::telemetry::{self, Export, Providers, STOP_BOUND, SdkDisabled};

/// Arguments of `mu server`.
#[derive(Clone, Debug, Default, Args)]
pub struct ServerArgs {
    /// With no verb, the server runs in the foreground.
    #[command(subcommand)]
    action: Option<Action>,

    #[command(flatten)]
    socket: SocketArgs,

    #[command(flatten)]
    config: ConfigArgs,

    /// A fake world for tests: `<id>=env:<NAME>`. The flag can repeat.
    #[arg(long = "fake-world", hide = true, value_name = "ID=env:NAME", value_parser = parse_fake_world)]
    fake_worlds: Vec<FakeWorld>,

    /// Load the start, then exit: the check of a restart.
    #[arg(long, hide = true)]
    check: bool,
}

/// One `--fake-world` value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FakeWorld {
    id: WorldId,
    secret: SecretRef,
}

/// Parses `<id>=env:<NAME>`.
///
/// # Errors
///
/// A text that names the bad part.
pub fn parse_fake_world(value: &str) -> Result<FakeWorld, String> {
    let (id, secret) = value
        .split_once('=')
        .ok_or_else(|| format!("{value:?} has no `=`: write <id>=env:<NAME>"))?;
    Ok(FakeWorld {
        id: id.parse().map_err(|error| format!("{error}"))?,
        secret: secret.parse().map_err(|error| format!("{error}"))?,
    })
}

fn fail(error: &dyn std::fmt::Display) -> ExitCode {
    crate::fail("server", error)
}

/// The flag of the check of a restart.
const CHECK_FLAG: &str = "--check";

/// Runs a verb of `mu server`, or the server until a signal or the API stops it.
pub fn run(args: &ServerArgs) -> ExitCode {
    if let Some(action) = &args.action {
        return server_control::run(action);
    }
    // The mark of the file that this process started from, before an upgrade can change it.
    let (binary_size, binary_modified_ns) = binary_mark();
    let identity = Identity {
        version: version_line().to_owned(),
        binary_size,
        binary_modified_ns,
    };
    // The crypto provider of the process, for reqwest and tonic. A second call finds it installed.
    let _ = rustls::crypto::ring::default_provider().install_default();
    if args.check {
        return match load(args, |_| Ok(())) {
            Ok(_) => ExitCode::SUCCESS,
            Err(error) => fail(&error),
        };
    }
    let mut providers = None;
    let loaded = load(args, |export| {
        let started = start_telemetry(export)?;
        providers = Some(started);
        Ok(())
    });
    // The runtime lives until after the shutdown of the telemetry, so a signal during that
    // shutdown still counts.
    let served = loaded.and_then(|loaded| serve_worlds(loaded, identity));
    // The reason of a failed start reaches the log before the telemetry stops.
    let failed = served.as_ref().err().map(|error| fail(error));
    if let Some(providers) = providers {
        providers.shutdown(STOP_BOUND);
    }
    match served {
        Ok(served) => match next(served.ending, *served.signalled.borrow()) {
            Next::Exit => ExitCode::SUCCESS,
            Next::RunAgain(record) => run_again(&record),
        },
        Err(_) => failed.unwrap_or(ExitCode::FAILURE),
    }
}

/// Starts the export of the traces and metrics, and the log.
fn start_telemetry(export: Option<&Export>) -> Result<Providers, String> {
    // With no export, the server writes no line about telemetry, so this warning too needs one.
    if export.is_some()
        && telemetry::sdk_disabled(|name| std::env::var_os(name)) == Ok(SdkDisabled::Ignored)
    {
        crate::warn(
            "server",
            &format_args!(
                "{}: the value is not true or false, so the server ignores it",
                telemetry::SDK_DISABLED
            ),
        );
    }
    let providers = match export.map(Providers::start).transpose() {
        Ok(providers) => providers.unwrap_or_else(Providers::none),
        Err(error) => return Err(error.to_string()),
    };
    // Only the server logs: the lines would break the screen of the client.
    // `try_init` also sends the records of the `log` crate to the subscriber.
    providers
        .subscriber()
        .try_init()
        .map_err(|error| format!("the log of the server: {error}"))?;
    Ok(providers)
}

/// What a start reads before it takes the socket.
struct Loaded {
    worlds: Vec<WorldSetup>,
    store: Store,
    /// The setup of a configured world that a reload adds or changes.
    new_world: NewWorld,
    config_dir: Option<String>,
    /// The configuration directory, if it was there at this start.
    found_dir: Option<PathBuf>,
    socket: PathBuf,
}

/// The load of a start, which the check of a restart runs too: the snapshot, `server.toml`,
/// the store, the worlds and the private socket directory. `telemetry` runs once
/// `server.toml` is read.
fn load(
    args: &ServerArgs,
    telemetry: impl FnOnce(Option<&Export>) -> Result<(), String>,
) -> Result<Loaded, String> {
    // `server.toml` and the variables decide the export before the socket opens. `telemetry`
    // runs here, outside the runtime of the engine, where it can build the HTTP exporters.
    // The snapshot comes first, so the check of `server.toml` and each later reload compare the
    // same bytes.
    let dir = args.config.dir_from_env();
    args.config.warn_missing("server");
    let snapshot = dir
        .as_deref()
        .map(DirSnapshot::take)
        .transpose()
        .map_err(|error| error.to_string())?
        .unwrap_or_default();
    let export = server_config::check(dir.as_deref(), snapshot.server_file(), |name| {
        std::env::var_os(name)
    })
    .map_err(|error| error.to_string())?;
    telemetry(export.as_ref())?;
    load_worlds(args, dir.as_deref(), snapshot)
}

/// The setup of a configured world: TCP, telnet in its character set and window size, the
/// login after a quiet second or after 10 seconds at the latest, and its secret read from
/// `store` at each connect. A TLS world
/// gets no transport.
fn configured_setup(
    world: ResolvedWorld,
    store: &Arc<dyn SecretStore + Send + Sync>,
) -> WorldSetup {
    if world.tls {
        return WorldSetup::without_transport(world);
    }
    let transport = TcpTransport::new(world.host.clone(), world.port);
    let settings = TelnetSettings {
        charset: world.charset,
        columns: world.columns,
        rows: world.rows,
        ..TelnetSettings::default()
    };
    let secret = world
        .login
        .as_ref()
        .map(|login| SecretSource::Store(login.secret().clone(), Arc::clone(store)));
    let setup = WorldSetup::new(world, None, Arc::new(transport))
        .with_framer(Arc::new(move || {
            Box::new(TelnetFramer::new(settings.clone()))
        }))
        .with_login_moment(Arc::new(Quiet::default()));
    match secret {
        Some(source) => setup.with_secret_source(source),
        None => setup,
    }
}

/// Opens the store over `snapshot`, the snapshot of `dir`, sets up each world and makes the
/// socket directory private.
fn load_worlds(
    args: &ServerArgs,
    dir: Option<&Path>,
    snapshot: DirSnapshot,
) -> Result<Loaded, String> {
    // The worlds resolve first, so a bad world file stops the start before the socket opens.
    let check_dir = dir.map(Path::to_path_buf);
    let check: ServerCheck = Box::new(move |entry| {
        server_config::check(check_dir.as_deref(), entry, |name| std::env::var_os(name))
            .map(|_| ())
            .map_err(|error| error.to_string())
    });
    let Opened {
        store: mut config_store,
        worlds: mut configured,
        global_rules,
        ..
    } = Store::open(
        dir,
        snapshot,
        check,
        Box::new(|notice| crate::warn("server", notice)),
    )
    .map_err(|error| error.to_string())?;
    if let Some(fake) = args
        .fake_worlds
        .iter()
        .find(|fake| configured.iter().any(|world| world.id == fake.id))
    {
        return Err(format!(
            "{}: the id is both a fake world and a configured world",
            fake.id
        ));
    }
    // The record of a restart says which worlds connect at this start.
    let record = restart_record(std::env::var_os(RESTART_ENV));
    let as_before = |world: &mut ResolvedWorld| {
        if let Some(up) = record.get(&world.id) {
            world.autoconnect = *up;
        }
    };
    let store: Arc<dyn SecretStore + Send + Sync> = Arc::new(EnvSecretStore::new());
    config_store.reserve(args.fake_worlds.iter().map(|fake| fake.id.clone()));
    configured.iter_mut().for_each(as_before);
    let mut worlds: Vec<WorldSetup> = configured
        .into_iter()
        .map(|world| configured_setup(world, &store))
        .collect();
    let line_break = LineBreak::new("%r").map_err(|error| error.to_string())?;
    for fake in &args.fake_worlds {
        let password = load_password(store.as_ref(), &fake.secret)
            .map_err(|error| format!("{}: {error}", fake.id))?;
        let transport = FakeTransport::with_secret(fake.id.character(), &password);
        let mut world = ResolvedWorld {
            autoconnect: true,
            reconnect: Reconnect::Off,
            line_break: Some(line_break.clone()),
            rules: global_rules.clone(),
            ..ResolvedWorld::with_default_login(fake.id.clone(), fake.secret.clone())
        };
        as_before(&mut world);
        worlds.push(WorldSetup::new(world, Some(password), Arc::new(transport)));
    }
    let socket = args
        .socket
        .private_socket()
        .map_err(|error| error.to_string())?;
    Ok(Loaded {
        worlds,
        store: config_store,
        new_world: Box::new(move |world| configured_setup(world, &store)),
        config_dir: dir.map(shown_dir),
        found_dir: dir.filter(|dir| dir.is_dir()).map(Path::to_path_buf),
        socket,
    })
}

/// The record in `value`, the variable of a restart. A value that does not parse is ignored
/// with a warning.
fn restart_record(value: Option<OsString>) -> BTreeMap<WorldId, bool> {
    let Some(value) = value else {
        return BTreeMap::new();
    };
    restart::decode(&value.to_string_lossy()).unwrap_or_else(|error| {
        crate::warn(
            "server",
            &format_args!("{RESTART_ENV}: {error}, so each world follows its autoconnect"),
        );
        BTreeMap::new()
    })
}

/// A server that stopped, with the runtime that still listens for signals.
struct Served {
    ending: Ending,
    signalled: watch::Receiver<bool>,
    _runtime: Runtime,
}

/// Opens the socket and serves until a signal or the API stops the server.
fn serve_worlds(loaded: Loaded, identity: Identity) -> Result<Served, String> {
    let runtime = Runtime::new().map_err(|error| error.to_string())?;
    let (signal_sender, signalled) = watch::channel(false);
    let mut stop = signalled.clone();
    let ending = runtime.block_on(async {
        let signal = mu_server::signals().map_err(|error| error.to_string())?;
        // This task, and not the server, listens: Tokio keeps its handler for the life of the
        // process, so a signal after the server returns must still be seen before an exec.
        tokio::spawn(async move {
            signal.await;
            signal_sender.send_replace(true);
        });
        let shutdown = async move {
            // A sender that is gone also means stop.
            let _ = stop.wait_for(|signalled| *signalled).await;
        };
        let control = Control::new(identity, preflight(loaded.found_dir));
        mu_server::serve(
            &loaded.socket,
            loaded.worlds,
            Arc::new(loaded.store),
            loaded.new_world,
            loaded.config_dir,
            Arc::new(control),
            shutdown,
        )
        .await
        .map_err(|error| error.to_string())
    })?;
    Ok(Served {
        ending,
        signalled,
        _runtime: runtime,
    })
}

/// The command name and the arguments of this process.
fn command_line() -> (OsString, Vec<OsString>) {
    let mut args = std::env::args_os();
    let program = args.next().unwrap_or_else(|| OsString::from("mu"));
    (program, args.collect())
}

/// The check of a restart: the command of this server, run with [`CHECK_FLAG`]. Its status and
/// stderr are the reason of a failure. The check also fails if `found_dir`, the configuration
/// directory of the start, is gone: the new run would start with no worlds.
fn preflight(found_dir: Option<PathBuf>) -> Preflight {
    Box::new(move || {
        let found_dir = found_dir.clone();
        Box::pin(async move {
            if let Some(dir) = found_dir.filter(|dir| !dir.is_dir()) {
                return Err(format!(
                    "{}: the configuration directory of the running server is gone",
                    dir.display()
                ));
            }
            let (program, args) = command_line();
            let name = program.to_string_lossy().into_owned();
            let output = tokio::process::Command::new(program)
                .args(args)
                .arg(CHECK_FLAG)
                .env_remove(RESTART_ENV)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                // The bound of the check drops this future, which ends the child.
                .kill_on_drop(true)
                .output()
                .await
                .map_err(|error| format!("{name}: {error}"))?;
            if output.status.success() {
                return Ok(());
            }
            let reason = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            Err(format!("{name} ended with {}: {reason}", output.status))
        })
    })
}

/// What the process does after the server stopped.
#[derive(Debug, PartialEq, Eq)]
enum Next {
    Exit,
    /// Run the command again, with this record of the worlds.
    RunAgain(String),
}

/// A signal wins over a restart.
fn next(ending: Ending, signalled: bool) -> Next {
    match ending {
        Ending::Restart(worlds) if !signalled => Next::RunAgain(restart::encode(&worlds)),
        Ending::Restart(_) | Ending::Exit => Next::Exit,
    }
}

/// Runs the command of this process again in its place. It returns only if that fails.
fn run_again(record: &str) -> ExitCode {
    let (program, args) = command_line();
    let error = Command::new(&program)
        .args(args)
        .env(RESTART_ENV, record)
        .exec();
    fail(&format!(
        "{}: the restart cannot run the command: {error}",
        program.to_string_lossy()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signal_beats_restart() {
        assert_eq!(next(Ending::Restart(Vec::new()), true), Next::Exit);
        assert_eq!(next(Ending::Exit, false), Next::Exit);
        assert_eq!(
            next(Ending::Restart(Vec::new()), false),
            Next::RunAgain(String::new())
        );
    }
}
