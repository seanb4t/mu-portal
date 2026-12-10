//! The 1Password backend: the program `op`, run with a service account and nothing else.

use std::ffi::OsString;
use std::io;
use std::process::{Output, Stdio};

use mu_core::{Secret, SecretError, SecretRef};
use process_wrap::tokio::{CommandWrap, KillOnDrop, ProcessSession};
use tokio::io::AsyncWriteExt as _;

/// The longest part of the stderr of `op` that an error keeps, in characters.
const CAUSE_LIMIT: usize = 200;

/// The variables of the server that `op` gets. Each other variable is cleared.
const KEPT: [&str; 2] = ["HOME", "PATH"];

/// Runs `op`, the 1Password CLI.
pub struct OnePassword {
    program: OsString,
}

impl OnePassword {
    /// Runs `program` for each access.
    #[must_use]
    pub fn new(program: OsString) -> Self {
        Self { program }
    }

    /// Runs `op` with `args`, the token of the service account, and `stdin` or a closed stdin.
    /// `op` starts in a new session with no controlling terminal, and ends when the future drops.
    pub(crate) async fn run(
        &self,
        token: &Secret,
        args: &[&str],
        stdin: Option<&[u8]>,
    ) -> io::Result<Output> {
        let mut command = CommandWrap::with_new(&self.program, |command| {
            command.env_clear();
            for name in KEPT {
                if let Some(value) = std::env::var_os(name) {
                    command.env(name, value);
                }
            }
            command
                .env("OP_SERVICE_ACCOUNT_TOKEN", token.expose())
                .env("OP_BIOMETRIC_UNLOCK_ENABLED", "false")
                .args(args)
                .stdin(if stdin.is_some() {
                    Stdio::piped()
                } else {
                    Stdio::null()
                })
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
        });
        command.wrap(ProcessSession).wrap(KillOnDrop);
        let mut child = command.spawn()?;
        if let (Some(bytes), Some(mut pipe)) = (stdin, child.stdin().take()) {
            pipe.write_all(bytes).await?;
        }
        Box::into_pin(child.wait_with_output()).await
    }

    /// The value of `reference`: stdout of `op read` with one line end taken off.
    ///
    /// # Errors
    ///
    /// A [`SecretError`] that names the reference.
    pub async fn read(&self, reference: &SecretRef, token: &Secret) -> Result<Secret, SecretError> {
        let text = reference.to_string();
        let output = self
            .run(token, &["read", &text], None)
            .await
            .map_err(|error| self.not_run(reference, &error))?;
        if !output.status.success() {
            return Err(failure(reference, &output, None));
        }
        let mut value = String::from_utf8(output.stdout)
            .map_err(|_| SecretError::NotUnicode(reference.clone()))?;
        if value.ends_with('\n') {
            value.pop();
            if value.ends_with('\r') {
                value.pop();
            }
        }
        if value.is_empty() {
            return Err(SecretError::Empty(reference.clone()));
        }
        Ok(Secret::new(value))
    }

    fn not_run(&self, reference: &SecretRef, error: &io::Error) -> SecretError {
        SecretError::Store {
            reference: reference.clone(),
            cause: format!("cannot run {}: {error}", self.program.to_string_lossy()),
        }
    }
}

/// The error of a run of `op` that failed: the first line of its stderr, with `password` masked.
pub(crate) fn failure(
    reference: &SecretRef,
    output: &Output,
    password: Option<&Secret>,
) -> SecretError {
    SecretError::Store {
        reference: reference.clone(),
        cause: cause(&output.stderr, password)
            .unwrap_or_else(|| format!("op ended with {}", output.status)),
    }
}

/// The first line of `stderr`, masked and cut to [`CAUSE_LIMIT`] characters. None if it is empty.
fn cause(stderr: &[u8], password: Option<&Secret>) -> Option<String> {
    let text = String::from_utf8_lossy(stderr);
    let line = text.lines().next().unwrap_or_default().trim();
    let line = password.map_or_else(|| line.to_owned(), |password| password.mask(line));
    let cut: String = line.chars().take(CAUSE_LIMIT).collect();
    (!cut.is_empty()).then_some(cut)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::Value;
    use tempfile::TempDir;

    use super::*;

    /// A folder with the fake `op`, its state and its records.
    pub(crate) struct FakeOp {
        dir: TempDir,
    }

    impl FakeOp {
        /// A fake `op` that answers from `state`.
        pub(crate) fn new(state: &Value) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/support/fake_op.py");
            let program = dir.path().join("op");
            fs::copy(script, &program).unwrap();
            fs::write(dir.path().join("op-state.json"), state.to_string()).unwrap();
            Self { dir }
        }

        pub(crate) fn path(&self) -> &Path {
            self.dir.path()
        }

        pub(crate) fn program(&self) -> PathBuf {
            self.dir.path().join("op")
        }

        /// The record of each run, in order.
        pub(crate) fn runs(&self) -> Vec<Value> {
            fs::read_to_string(self.dir.path().join("op-runs.jsonl"))
                .unwrap_or_default()
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect()
        }
    }

    fn output(stderr: &str) -> Output {
        std::process::Command::new("false")
            .output()
            .map(|mut output| {
                output.stderr = stderr.as_bytes().to_vec();
                output
            })
            .unwrap()
    }

    #[test]
    fn the_stderr_line_is_cut_on_a_character() {
        let reference: SecretRef = "op://MUSH/aria/password".parse().unwrap();
        let long = "é".repeat(201);
        let SecretError::Store { cause, .. } = failure(&reference, &output(&long), None) else {
            panic!("a store error");
        };
        assert_eq!(cause, "é".repeat(200));
        let exact = "a".repeat(200);
        let SecretError::Store { cause, .. } = failure(&reference, &output(&exact), None) else {
            panic!("a store error");
        };
        assert_eq!(cause, exact);
        let error = failure(&reference, &output(""), None);
        assert!(
            error.to_string().contains("op://MUSH/aria/password"),
            "{error}"
        );
    }

    #[test]
    fn a_failure_masks_the_password() {
        let reference: SecretRef = "op://MUSH/aria/password".parse().unwrap();
        let password = Secret::new("s3cret-pw".to_owned());
        let error = failure(&reference, &output("bad s3cret-pw\nmore"), Some(&password));
        assert!(!error.to_string().contains("s3cret-pw"), "{error}");
    }

    #[tokio::test]
    async fn a_read_takes_off_one_line_end() {
        let fake = FakeOp::new(&serde_json::json!({
            "values": {"op://MUSH/aria/password": "s3cret-pw\n"}
        }));
        let op = OnePassword::new(fake.program().into());
        let reference: SecretRef = "op://MUSH/aria/password".parse().unwrap();
        let token = Secret::new("tok".to_owned());
        assert_eq!(
            op.read(&reference, &token).await.unwrap().expose(),
            "s3cret-pw\n"
        );
    }
}
