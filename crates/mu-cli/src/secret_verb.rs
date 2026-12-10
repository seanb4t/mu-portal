//! The verb `mu secret`: the secrets of the server, which it keeps in the Keychain, and a check
//! that the server can read a secret reference.

use std::fmt::Write as _;
use std::process::ExitCode;

use clap::{Args, CommandFactory as _, Subcommand};
use mu_core::secret::SecretRef;
use mu_server::secrets::check_secret_name;

use crate::bootstrap::BootstrapArgs;
use crate::password::{self, PromptError};
use crate::reached::{Reached, reached};

/// Arguments of `mu secret`.
#[derive(Clone, Debug, Args)]
pub struct SecretArgs {
    #[command(subcommand)]
    command: SecretCommand,
}

/// The commands of `mu secret`.
#[derive(Clone, Debug, Subcommand)]
enum SecretCommand {
    /// Ask for a value, and ask the server to store it as a secret of the server
    Set {
        /// The name of the secret: 1 to 64 letters, digits, `-` and `_`
        name: String,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Print the name of each secret of the server
    List(BootstrapArgs),
    /// Ask the server to delete a secret of the server
    Remove {
        /// The name of the secret
        name: String,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Ask the server to read a secret reference, as a connect reads it
    Check {
        /// `env:<NAME>`, `keychain:<service>/<account>` or `op://<vault>/<item>/<field>`
        #[arg(allow_hyphen_values = true)]
        reference: String,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
}

fn fail(error: &dyn std::fmt::Display) -> ExitCode {
    crate::fail("secret", error)
}

/// Runs `mu secret`.
pub fn run(args: &SecretArgs) -> ExitCode {
    match &args.command {
        SecretCommand::Set { name, bootstrap } => set(name, bootstrap),
        SecretCommand::List(bootstrap) => list(bootstrap),
        SecretCommand::Remove { name, bootstrap } => remove(name, bootstrap),
        SecretCommand::Check {
            reference,
            bootstrap,
        } => check(reference, bootstrap),
    }
}

/// The usage error `message` of `mu secret <command>`, with its usage.
fn usage(command: &str, message: &str) -> ExitCode {
    let mut cli = crate::Cli::command();
    cli.build();
    let command = cli
        .find_subcommand_mut("secret")
        .and_then(|secret| secret.find_subcommand_mut(command))
        .expect("the command is a command of mu secret");
    let error = command.error(clap::error::ErrorKind::ValueValidation, message);
    // A failed print of the error leaves the exit status, as for any usage error of clap.
    let _ = error.print();
    ExitCode::from(2)
}

/// The usage error of a name that is no name of a secret, or `None`.
fn bad_name(command: &str, name: &str) -> Option<ExitCode> {
    check_secret_name(name).err().map(|error| {
        let shown = mu_config::filter(name, &mu_config::REPORT);
        usage(command, &format!("{shown:?}: {error}"))
    })
}

fn set(name: &str, bootstrap: &BootstrapArgs) -> ExitCode {
    if let Some(code) = bad_name("set", name) {
        return code;
    }
    // A server with no Keychain fails the list, so the verb asks for no value that it cannot
    // store.
    let server = match Reached::first(bootstrap, async |client| client.list_server_secrets().await)
    {
        Ok((server, _)) => server,
        Err(error) => return fail(&error),
    };
    let value = match password::ask("value", name) {
        Ok(value) => value,
        Err(PromptError::Empty(_)) => {
            return usage("set", "stdin gave no value: give the value on stdin");
        }
        Err(error) => return fail(&error),
    };
    match server.store_call(async |client| client.set_server_secret(name, value).await) {
        Ok(reply) => crate::print("secret", &format!("{}\n", reply.reference)),
        Err(error) => fail(&error),
    }
}

fn list(bootstrap: &BootstrapArgs) -> ExitCode {
    match reached(bootstrap, async |client| client.list_server_secrets().await) {
        Ok(reply) => {
            let mut names = reply.names;
            names.sort();
            let lines = names.iter().fold(String::new(), |mut text, name| {
                let _ = writeln!(text, "{name}");
                text
            });
            crate::print("secret", &lines)
        }
        Err(error) => fail(&error),
    }
}

fn remove(name: &str, bootstrap: &BootstrapArgs) -> ExitCode {
    if let Some(code) = bad_name("remove", name) {
        return code;
    }
    match reached(bootstrap, async |client| {
        client.remove_server_secret(name).await
    }) {
        Ok(_) => crate::print("secret", &format!("{name}: removed\n")),
        Err(error) => fail(&error),
    }
}

fn check(reference: &str, bootstrap: &BootstrapArgs) -> ExitCode {
    if reference.parse::<SecretRef>().is_err() {
        return usage(
            "check",
            "the reference takes the form env:<NAME>, keychain:<service>/<account> or op://<vault>/<item>/<field>",
        );
    }
    let server = match Reached::first(bootstrap, async |_| Ok(())) {
        Ok((server, ())) => server,
        Err(error) => return fail(&error),
    };
    match server.store_call(async |client| client.check_secret(reference).await) {
        Ok(_) => crate::print("secret", &format!("{reference}: readable\n")),
        Err(error) => fail(&error),
    }
}
