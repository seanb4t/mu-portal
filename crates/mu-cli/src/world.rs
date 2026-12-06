//! The verb `mu world`: the configured worlds, read from the files with no server, and the
//! add and the remove of a world and the forget of its certificate through the server.

use std::fmt::Write as _;
use std::io::Read as _;
use std::process::ExitCode;

use clap::{Args, Subcommand};
use mu_core::rules::RuleState;
use mu_core::world::{Entry, FIELD_PATHS};
use mu_core::{Framer as _, Inbound, LineFramer, Reconnect, ReconnectMode, ResolvedWorld};

use clap::CommandFactory as _;
use mu_client::{ClientError, PortalClient};
use mu_config::{STORE, WorldId, filter};
use mu_core::secret::SecretRef;
use mu_proto as proto;

use crate::bootstrap::BootstrapArgs;
use crate::client::Reach;
use crate::config::ConfigArgs;
use crate::config_verb::world_lines;

/// Arguments of `mu world`.
#[derive(Clone, Debug, Args)]
pub struct WorldArgs {
    #[command(subcommand)]
    command: WorldCommand,
}

/// The commands of `mu world`.
#[derive(Clone, Debug, Subcommand)]
enum WorldCommand {
    /// Print the id of each configured world
    List(ConfigArgs),
    /// Print a resolved world as TOML, with the source of each field
    Show {
        /// The id of the world, `<game>/<character>`
        id: String,
        #[command(flatten)]
        config: ConfigArgs,
    },
    /// Read lines from stdin as lines from the game of a world, and print the streams of each
    Match {
        /// The id of the world, `<game>/<character>`
        id: String,
        #[command(flatten)]
        config: ConfigArgs,
    },
    /// Ask the server to write a new world, and its game if the game is new
    Add(AddArgs),
    /// Ask the server to delete the character file of a world
    Remove {
        /// The id of the world, `<game>/<character>`
        id: WorldId,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Ask the server to forget the pin or the roots mark of a TLS world, so that the next connect pins again
    ForgetCertificate {
        /// The id of the world, `<game>/<character>`
        id: WorldId,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
}

/// Arguments of `mu world add`.
#[derive(Clone, Debug, Args)]
struct AddArgs {
    /// The id of the world, `<game>/<character>`
    id: WorldId,
    /// The host of a new game. For a game that exists, it must equal the host of the world
    #[arg(long)]
    host: Option<String>,
    /// The port of a new game. For a game that exists, it must equal the port of the world
    #[arg(long)]
    port: Option<u16>,
    /// Connect with TLS, or not with `--tls=false`. For a game that exists, it must equal the
    /// value of the world
    #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true", value_name = "BOOL")]
    tls: Option<bool>,
    /// The type that a new game extends: a built-in type or a file of `types/`. For a game that
    /// exists, it must equal the `extends` of the game file
    #[arg(long = "type", value_name = "TYPE", value_parser = clap::builder::NonEmptyStringValueParser::new())]
    kind: Option<String>,
    /// The login name of the character
    #[arg(long, value_name = "NAME", requires = "secret")]
    login_name: Option<String>,
    /// Where the password is: `env:<NAME>`, never the password itself
    #[arg(
        long,
        value_name = "REF",
        requires = "login_name",
        allow_hyphen_values = true
    )]
    secret: Option<String>,
    #[command(flatten)]
    bootstrap: BootstrapArgs,
}

fn fail(error: &dyn std::fmt::Display) -> ExitCode {
    crate::fail("world", error)
}

/// Runs `mu world`.
pub fn run(args: &WorldArgs) -> ExitCode {
    match &args.command {
        WorldCommand::List(config) => match config.worlds("world") {
            Ok(worlds) => crate::print(
                "world",
                &worlds.iter().fold(String::new(), |mut text, world| {
                    let _ = writeln!(text, "{}", world.id);
                    text
                }),
            ),
            Err(error) => fail(&error),
        },
        WorldCommand::Show { id, config } => match world_of(config, id).map(|world| render(&world))
        {
            Ok(Ok(text)) => crate::print("world", &text),
            Ok(Err(error)) => fail(&error),
            Err(code) => code,
        },
        WorldCommand::Match { id, config } => match world_of(config, id) {
            Ok(world) => run_match(&world),
            Err(code) => code,
        },
        WorldCommand::Add(args) => add(args),
        WorldCommand::Remove { id, bootstrap } => remove(id, bootstrap),
        WorldCommand::ForgetCertificate { id, bootstrap } => forget_certificate(id, bootstrap),
    }
}

/// The usage error of a `--secret` that is no secret reference, with the usage of
/// `mu world add`. It does not hold the value.
fn bad_secret() -> ExitCode {
    let mut cli = crate::Cli::command();
    cli.build();
    let command = cli
        .find_subcommand_mut("world")
        .and_then(|world| world.find_subcommand_mut("add"))
        .expect("mu world add is a verb");
    let error = command.error(
        clap::error::ErrorKind::ValueValidation,
        "--secret takes only a secret reference of the form env:<NAME>, never a password",
    );
    // A failed print of the error leaves the exit status, as for any usage error of clap.
    let _ = error.print();
    ExitCode::from(2)
}

fn add(args: &AddArgs) -> ExitCode {
    if let Some(secret) = &args.secret
        && secret.parse::<SecretRef>().is_err()
    {
        return bad_secret();
    }
    let request = proto::AddWorldRequest {
        world: args.id.to_string(),
        host: args.host.clone(),
        port: args.port.map(u32::from),
        tls: args.tls,
        extends: args.kind.clone(),
        login: args
            .login_name
            .clone()
            .zip(args.secret.clone())
            .map(|(name, secret)| proto::NewLogin {
                name,
                secret,
                ..Default::default()
            })
            .into(),
        ..Default::default()
    };
    let reply = reached(&args.bootstrap, async |client| {
        client.add_world(request).await
    });
    match reply {
        Ok(reply) => {
            for notice in &reply.failures {
                crate::warn("world", &notice.text);
            }
            let mut lines = reply.written.iter().fold(String::new(), |mut text, path| {
                let _ = writeln!(text, "{}", filter(path, &STORE));
                text
            });
            lines.push_str(&world_lines(
                reply.world.as_option().map_or(&[], std::slice::from_ref),
            ));
            finished(crate::print("world", &lines), &reply.failures)
        }
        Err(error) => fail(&error),
    }
}

fn remove(id: &WorldId, bootstrap: &BootstrapArgs) -> ExitCode {
    let world = id.to_string();
    match reached(bootstrap, async |client| client.remove_world(&world).await) {
        Ok(reply) => {
            for notice in &reply.failures {
                crate::warn("world", &notice.text);
            }
            finished(
                crate::print(
                    "world",
                    &world_lines(reply.world.as_option().map_or(&[], std::slice::from_ref)),
                ),
                &reply.failures,
            )
        }
        Err(error) => fail(&error),
    }
}

fn forget_certificate(id: &WorldId, bootstrap: &BootstrapArgs) -> ExitCode {
    let world = id.to_string();
    match reached(bootstrap, async |client| {
        client.forget_certificate(&world).await
    }) {
        Ok(reply) => {
            let port = u16::try_from(reply.port).unwrap_or_default();
            let key = mu_core::pins::host_port(&reply.host, port);
            let line = if reply.forgot {
                format!("{world}: forgot the certificate of {key}\n")
            } else {
                format!("{world}: no certificate is pinned for {key}\n")
            };
            crate::print("world", &line)
        }
        Err(error) => fail(&error),
    }
}

/// The exit code of a verb that printed with `printed`: 1 if the server sent a failure.
fn finished(printed: ExitCode, failures: &[proto::Notice]) -> ExitCode {
    if failures.is_empty() {
        printed
    } else {
        ExitCode::from(1)
    }
}

/// The answer of `call` on the server of `bootstrap`. If nothing listens, it starts a server
/// first. The start, the first list and the call share one wait. If the wait ends after the
/// call started, the server can have got it, so the text says that the server can still make
/// the change.
fn reached<T>(
    bootstrap: &BootstrapArgs,
    call: impl AsyncFnOnce(&PortalClient) -> Result<T, ClientError>,
) -> Result<T, String> {
    let server = bootstrap.server()?;
    let reach = Reach::new(&server)?;
    let runtime = tokio::runtime::Runtime::new().map_err(|error| error.to_string())?;
    runtime.block_on(async {
        let client = PortalClient::unix(&server.socket);
        let called = std::cell::Cell::new(false);
        let steps = async {
            reach.list(&client).await?;
            called.set(true);
            call(&client).await.map_err(|error| error.to_string())
        };
        mu_tui::timed(steps, server.wait, || {
            if called.get() {
                format!(
                    "{}; the server can have got the call and can still make the change",
                    reach.late()
                )
            } else {
                reach.late()
            }
        })
        .await
    })
}

/// The configured world `id`, or the exit code after the failure is reported.
fn world_of(config: &ConfigArgs, id: &str) -> Result<ResolvedWorld, ExitCode> {
    let worlds = config.worlds("world").map_err(|error| fail(&error))?;
    worlds
        .into_iter()
        .find(|world| world.id.as_str() == id)
        .ok_or_else(|| fail(&format!("{id}: no configured world has this id")))
}

/// Runs `mu world match`: one capture state for the whole of stdin.
fn run_match(world: &ResolvedWorld) -> ExitCode {
    let mut input = Vec::new();
    if let Err(error) = std::io::stdin().read_to_end(&mut input) {
        return fail(&format!("stdin: {error}"));
    }
    if !input.is_empty() && !input.ends_with(b"\n") {
        input.push(b'\n');
    }
    let mut state = RuleState::default();
    let mut text = String::new();
    for inbound in LineFramer::new().feed(&input) {
        let Inbound::Line(line) = inbound else {
            continue;
        };
        let route = state.route(&world.rules, &line);
        for error in &route.errors {
            crate::warn("world", error);
        }
        let _ = writeln!(text, "{}\t{line}", route.streams);
    }
    crate::print("world", &text)
}

/// The world as TOML. Each field ends with a comment that names its source, and each rule
/// and each script has a comment line with its source above it. The fields come in the order
/// of [`FIELD_PATHS`]. A field with no recorded source has the comment `unknown`.
///
/// # Errors
///
/// The id of a rule or a script that does not serialize as TOML, and why.
pub fn render(world: &ResolvedWorld) -> Result<String, String> {
    let mut text = String::new();
    let mut table = "";
    for path in FIELD_PATHS {
        let Some(value) = value_of(world, path) else {
            continue;
        };
        let (head, key) = path.split_once('.').unwrap_or(("", path));
        if head != table {
            let _ = write!(text, "\n[{head}]\n");
            table = head;
        }
        let source = world
            .sources
            .get(*path)
            .map_or_else(|| "unknown".to_owned(), ToString::to_string);
        let _ = writeln!(text, "{key} = {value} # {source}");
    }
    for (array, entries) in [
        ("rules", world.rules.entries()),
        ("scripts", &world.scripts),
    ] {
        for entry in entries {
            text.push_str(&render_entry(array, entry)?);
        }
    }
    Ok(text)
}

/// The value of the field at `path`, or `None` when the world does not have its table.
fn value_of(world: &ResolvedWorld, path: &str) -> Option<toml::Value> {
    let login = world.login.as_ref();
    let keepalive = world.keepalive.as_ref();
    let backoff = match &world.reconnect {
        Reconnect::Backoff(backoff) => Some(backoff),
        Reconnect::Off => None,
    };
    Some(match path {
        "host" => world.host.clone().into(),
        "port" => i64::from(world.port).into(),
        "tls" => world.tls.into(),
        "autoconnect" => world.autoconnect.into(),
        "charset" => world.charset.name().to_ascii_lowercase().into(),
        "columns" => i64::from(world.columns).into(),
        "rows" => i64::from(world.rows).into(),
        "line_break" => world.line_break.as_ref()?.as_str().into(),
        "login.template" => login?.template().into(),
        "login.name" => login?.name().into(),
        "login.secret" => login?.secret().to_string().into(),
        "keepalive.mode" => toml::Value::try_from(world.keepalive_mode).ok()?,
        "keepalive.command" => keepalive?.command().into(),
        "keepalive.seconds" => i64::from(keepalive?.seconds()).into(),
        "reconnect.mode" => toml::Value::try_from(match world.reconnect {
            Reconnect::Backoff(_) => ReconnectMode::Backoff,
            Reconnect::Off => ReconnectMode::Off,
        })
        .ok()?,
        "reconnect.initial" => i64::from(backoff?.initial()).into(),
        "reconnect.max" => i64::from(backoff?.max()).into(),
        "reconnect.attempts" => i64::from(backoff?.attempts()).into(),
        _ => return None,
    })
}

/// One entry as its own document, `{ <array> = [entry] }`, under a comment with its source.
fn render_entry(array: &str, entry: &Entry) -> Result<String, String> {
    let mut document = toml::Table::new();
    document.insert(
        array.to_owned(),
        toml::Value::Array(vec![toml::Value::Table(entry.table.clone())]),
    );
    let body =
        toml::to_string(&document).map_err(|error| format!("{array} {}: {error}", entry.id))?;
    Ok(format!("\n# {}\n{body}", entry.origin))
}

#[cfg(test)]
mod tests {
    use mu_core::{Keepalive, LineBreak, Login};

    use super::*;

    #[test]
    fn each_field_path_has_a_value() {
        let world = ResolvedWorld {
            login: Some(
                Login::new(
                    "connect {login} {password}",
                    "Aria",
                    "env:ARIA_PW".parse().unwrap(),
                )
                .unwrap(),
            ),
            keepalive: Some(Keepalive::new("idle", 60).unwrap()),
            line_break: Some(LineBreak::new("%r").unwrap()),
            ..ResolvedWorld::new("alpha/aria".parse().unwrap())
        };
        for path in FIELD_PATHS {
            assert!(value_of(&world, path).is_some(), "{path}");
        }
    }
}
