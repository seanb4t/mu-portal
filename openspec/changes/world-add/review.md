---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-02T01:51:45+00:00
head: 95d04da7f259a45b0e351ac8336a672ad8aac5b7
round: 8
next_id: 38
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-37 | verify | blocker | in-change | When the add wrote its files but the second read of the directory fails, apply_added returns WriteError::Failed. The service turns it into an error, so the CLI prints no written path and no change line on stdout and only the error on stderr. The requirement asks an add in that case to print the lines of the change, write each notice to stderr and exit 1, as remove_world does with its unread notice. It is reached when the directory becomes unreadable between the check and the second read, such as a hand-written unreadable file. No scenario covers the add side, and Not covered of design.md does not list it. | specs/world-editing/spec.md > Requirement: A call that the server cannot finish exits with status 1 — "THEN the command SHALL print the lines of the change, write each notice to stderr, and exit with status 1." | In apply_added, on a failed second read return Ok(WorldWritten) with a Notice in failures, as remove_world builds its unread notice, so add_world keeps the written paths and the CLI prints them and exits 1 through finished. Add a store test that drives that path. |  |  | wrong-behaviour |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-14 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/286 |
| R-15 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/286 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 39c397e8dd88cba3b21ec271fa10c23d982d0714 | eb20feb9bb3879c1fc9d9fee8f82ef1a1762495ecab5f6f8c609094078508d82 | 11794fa86875 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | 379ad78bae690a920044ebceeaea1cae6c9397c0 | a5205f01a60fdacae5b35b88f9c48d873a544ef4a979efd1089c1f9a372fca83 | 3bd64c9121d0 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 83c403f74e479792d8c6919044a06c197c7d22c3 | 984ba73e26f2d5d2a9db9fa931a58160314435d5daaddd489c5ecefcd123d6ef | 3bd64c9121d0 | changes-requested | 5 | 0 | 0 | 14 |  |
| 4 | implementation | pass | bfc1f9579fa151179ee0dabeb3d695afbecde83a | 106348f32a1b3718c6d3ee02203701fd555895b1021c3c27e860f94a78466099 | 9fcde9c885a8 | changes-requested | 3 | 0 | 0 | 5 |  |
| 5 | implementation | retry | eadde9adf148a848a98b615df4b787b5e54333ad | ef876544783c4f9c2cf8977978d23e7d5cf1ce86790d84c833e53d50f476add7 | 9fcde9c885a8 | approve | 0 | 0 | 0 | 3 |  |
| 6 | implementation | pass | 96982abf6ef16be1490e961d47fcd76e79b183d1 | 891be4fdeaa295181b19ba9344b4dac9dce43782ff9417a3d31fae1968c2a1eb | 8df29ce5750f | approve-with-notes | 2 | 0 | 0 | 0 |  |
| 7 | implementation | pass | b1edb48a90ce492666f5f8fd320d29ed392ffba7 | 891be4fdeaa295181b19ba9344b4dac9dce43782ff9417a3d31fae1968c2a1eb | 8df29ce5750f | approve | 0 | 0 | 0 | 2 |  |
| 8 | implementation | pass | 95d04da7f259a45b0e351ac8336a672ad8aac5b7 | 060a444b7a4d623c7e1c8eb455464f229eabf70a55e2b698fd7a100e89497dc2 | 4a6edf56bc03 | changes-requested | 1 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Only a reload or a world write applies the worlds | MET | crates/mu-server/src/store.rs:1272 — "let (reloaded, _) = self.reload_locked(false).await;"; crates/mu-server/src/store/worlds.rs:212 — "let old = applied.insert(id.clone(), world.clone());"; crates/mu-server/src/store/worlds.rs:154 — "if applied.remove(&id).is_some() {"; crates/mu-cli/tests/world_reload.rs:159 — "(Some(0), vec![down("alpha/aria")]),"; crates/mu-cli/tests/world_reload.rs:424 — "(Some(0), vec![down("alpha/aria"), down("beta/bryn")])," |  | 8 |
| The configuration directory | MET | crates/mu-cli/src/config.rs:41 — "if let Some(dir) = self.config.as_ref().and_then(PathValue::path) {"; crates/mu-cli/src/config.rs:44 — "xdg_base(config_home)"; crates/mu-cli/src/config.rs:66 — "if let Some(named) = self.named()"; crates/mu-cli/src/world.rs:35 — "List(ConfigArgs),"; crates/mu-cli/src/world.rs:57 — "bootstrap: BootstrapArgs,"; crates/mu-cli/src/server.rs:42 — "config: ConfigArgs,"; crates/mu-cli/tests/world_config.rs:102 — "assert_eq!(succeeds(&output), "beta/bryn\\n");"; crates/mu-cli/tests/world_config.rs:188 — "error.starts_with("mu world: warning: ") && error.contains(none.to_str().unwrap()),"; crates/mu-cli/tests/world_config.rs:205 — "assert_eq!(stderr(&output), "");"; crates/mu-cli/tests/client.rs:1129 — "output.status.code() == Some(2) && stderr(&output).contains("--config"),"; crates/mu-cli/tests/client.rs:1154 — "assert!(log.contains(&missing.display().to_string()), "{log}");" |  | 8 |
| mu world add writes a new world | MET | crates/mu-core/src/world/new_files.rs:39 — "table.insert("extends".to_owned(), Value::String(self.extends.clone()));"; crates/mu-server/src/store/worlds.rs:91 — "write_plan(&root, plan)"; crates/mu-cli/src/world.rs:168 — "lines.push_str(&world_lines(&reply.worlds));"; crates/mu-cli/tests/world_edit.rs:129 — ""games/alpha.toml\\ncharacters/alpha/aria.toml\\nalpha/aria: added\\n""; crates/mu-cli/tests/world_edit.rs:141 — "assert!(read(dir.path(), "games/alpha.toml").contains("extends = \\"tinymux\\""));"; crates/mu-cli/tests/world_edit.rs:160 — "read(dir.path(), "games/alpha.toml").contains("tls = false")," |  | 8 |
| An add reuses an existing game | MET | crates/mu-server/src/store/worlds.rs:293 — "check_game_flags(snapshot, &with_character(snapshot), request, &game)?;"; crates/mu-server/src/store/worlds.rs:372 — ""{game}: {field} is {old}, not {new}: edit the game file to change it""; crates/mu-cli/tests/world_edit.rs:250 — "exits_naming(&output, 1, &["games/alpha.toml", "port"]);"; crates/mu-cli/tests/world_edit.rs:259 — "exits_naming(&output, 1, &["games/alpha.toml", "extends"]);"; crates/mu-cli/tests/world_edit.rs:273 — "assert_eq!(read(dir.path(), "games/alpha.toml"), game);" |  | 8 |
| An add checks the world before it writes | MET | crates/mu-server/src/store/worlds.rs:299 — "let Some(extends) = request.extends.clone() else {"; crates/mu-server/src/store/worlds.rs:322 — "resolved(&full, id, &[&game, &character])?;"; crates/mu-server/src/store/worlds.rs:265 — "return Err(WriteError::Refused(format!("{dir} is not a directory")));"; crates/mu-cli/tests/world_edit.rs:290 — "assert!(!exists(dir.path(), "games") && !exists(dir.path(), "characters"));"; crates/mu-cli/tests/world_edit.rs:365 — "exits_naming(&output, 1, &["global.toml", "columns"]);"; crates/mu-cli/tests/world_edit.rs:318 — "assert!(!conf.exists());"; crates/mu-cli/tests/world_edit.rs:375 — "exits_naming(&output, 2, &[id]);" |  | 8 |
| An add refuses a world that exists | MET | crates/mu-server/src/store/worlds.rs:278 — "if there \|\| snapshot.get(&character).is_some() {"; crates/mu-server/src/store/worlds.rs:172 — "if self.fake_worlds.contains(id) {"; crates/mu-cli/tests/world_edit.rs:404 — "exits_naming(&output, 1, &["characters/alpha/aria.toml"]);"; crates/mu-cli/tests/world_edit.rs:385 — "exits_naming(&output, 1, &["alpha/aria"]);"; crates/mu-cli/tests/world_edit.rs:420 — "assert!(!exists(dir.path(), "games/alpha.toml"));" |  | 8 |
| An add takes no password | MET | crates/mu-cli/src/world.rs:134 — "&& secret.parse::<SecretRef>().is_err()"; crates/mu-cli/src/world.rs:84 — "#[arg(long, value_name = "REF", requires = "login_name")]"; crates/mu-server/src/service.rs:374 — ""secret: the value is no secret reference of the form env:<NAME>".to_owned(),"; crates/mu-cli/tests/world_edit.rs:431 — "assert!(!stderr(&output).contains("hunter2") && !stdout(&output).contains("hunter2"));"; crates/mu-cli/tests/world_edit.rs:451 — "exits_naming(&output, 2, &["--login-name"]);"; crates/mu-server/tests/store.rs:1155 — "assert!(!message.contains("hunter2"), "{message}");" |  | 8 |
| An add writes both files or neither | MET | crates/mu-server/src/store/worlds.rs:457 — "&& let Err(undo) = fs::remove_file(root.join(game))"; crates/mu-server/src/write.rs:110 — "let failed = \|error: &dyn std::fmt::Display\| NewFileError::Failed(format!("{shown}: {error}"));"; crates/mu-cli/tests/world_edit.rs:475 — "exits_naming(&output, 1, &["characters/alpha/aria.toml"]);"; crates/mu-server/tests/store.rs:1229 — "matches!(&error, WriteError::Failed(text) if text.starts_with("characters/beta/bryn.toml: "))," |  | 8 |
| mu world remove deletes the character file | MET | crates/mu-server/src/store/worlds.rs:129 — "Ok(found) if !found.is_dir() => fs::remove_file(&target)"; crates/mu-server/src/store/worlds.rs:155 — "let (id, change, failure) = WorldEdit::Remove(id).apply(&portal, &new_world).await;"; crates/mu-cli/tests/world_edit.rs:514 — ""alpha/aria: removed, stays until it disconnects\\n""; crates/mu-cli/tests/world_edit.rs:539 — "assert_eq!(read(dir.path(), "games/alpha.toml"), support::BASE_GAME);"; crates/mu-cli/tests/world_edit.rs:558 — "(false, "columns = 72\\n".to_owned())" |  | 8 |
| A remove refuses a world that it cannot remove | MET | crates/mu-server/src/store/worlds.rs:136 — ""{shown}: no configured world has this id: {path} is not a file""; crates/mu-server/src/store/worlds.rs:174 — ""{id}: a fake world has this id, so the server does not write it""; crates/mu-cli/tests/world_edit.rs:567 — "exits_naming(&output, 1, &["alpha/nobody"]);"; crates/mu-cli/tests/world_edit.rs:579 — "assert_eq!(ids(&server).await, ["alpha/aria"]);" |  | 8 |
| An add or a remove after a hand delete | MET | crates/mu-server/src/store/worlds.rs:228 — "WorldChange::Changed if connected => (id.clone(), WorldChange::Changed),"; crates/mu-server/src/store/worlds.rs:131 — "Err(error) if error.kind() == io::ErrorKind::NotFound && applied_has => Ok(()),"; crates/mu-cli/tests/world_edit.rs:179 — ""characters/alpha/aria.toml\\nalpha/aria: added\\n""; crates/mu-cli/tests/world_edit.rs:786 — ""characters/alpha/aria.toml\\nalpha/aria: changed, applies at the next connect\\n""; crates/mu-cli/tests/world_edit.rs:799 — "("alpha/aria: removed\\n".to_owned(), Vec::<String>::new())" |  | 8 |
| A call that the server cannot finish exits with status 1 | MET | crates/mu-server/src/store/worlds.rs:144 — "let unread = snapshot.is_none().then(\|\| {"; crates/mu-cli/src/world.rs:193 — "fn finished(printed: ExitCode, failures: &[proto::Notice]) -> ExitCode {"; crates/mu-cli/tests/world_edit.rs:817 — "&["could not read the configuration directory again"],"; crates/mu-cli/tests/world_edit.rs:819 — "assert_eq!(stdout(&output), "alpha/aria: removed\\n");" |  | 8 |
| An add or a remove applies only its own world | MET | crates/mu-server/src/store/worlds.rs:200 — "let Some(world) = load.worlds().iter().find(\|world\| world.id == *id) else {"; crates/mu-server/src/store/worlds.rs:212 — "let old = applied.insert(id.clone(), world.clone());"; crates/mu-cli/tests/world_edit.rs:605 — "assert_eq!(ids(&server).await, ["alpha/aria", "gamma/gil"]);"; crates/mu-cli/tests/world_edit.rs:619 — "assert_eq!(ids(&server).await, ["alpha/ann", "beta/bryn"]);" |  | 8 |
| The world verbs start a server | MET | crates/mu-cli/src/client.rs:195 — "start_server(socket, &self.log, None)?;"; crates/mu-cli/src/world.rs:214 — "reach.list(&client).await?;"; crates/mu-cli/tests/world_edit.rs:636 — "assert!(exists(&conf, "characters/alpha/aria.toml"));"; crates/mu-cli/tests/world_edit.rs:644 — "assert_eq!(listed, ["alpha/aria"]);" |  | 8 |
| A world call needs a configuration directory | MET | crates/mu-server/src/store/worlds.rs:177 — "self.root.clone().ok_or_else(\|\| {"; crates/mu-server/src/store/worlds.rs:178 — "WriteError::Refused("the server has no configuration directory".to_owned())"; crates/mu-server/src/store/worlds.rs:438 — "write::ensure_dir(root, &root.display().to_string()).map_err(dir_failed)?;"; crates/mu-cli/tests/world_edit.rs:665 — "exits_naming(&output, 1, &["no configuration directory"]);"; crates/mu-cli/tests/world_edit.rs:653 — "assert!(exists(&conf, "characters/alpha/aria.toml"));"; crates/mu-server/tests/store.rs:1198 — "for error in [add, remove] {" |  | 8 |
| The world verbs reach only a private socket | MET | crates/mu-cli/src/world.rs:209 — "let reach = Reach::new(&server)?;"; crates/mu-cli/src/client.rs:175 — "private_dir(dir, current_uid()).map_err(\|error\| error.to_string())?;"; crates/mu-cli/src/socket.rs:98 — "#[error("{} has the mode {mode:04o}; the group and others must have no access", path.display())]"; crates/mu-cli/tests/world_edit.rs:676 — "exits_naming(&output, 1, &[socket_dir.to_str().unwrap(), "755"]);"; crates/mu-cli/tests/world_edit.rs:677 — "assert_eq!(stdout(&output), "");" |  | 8 |
| An attached client follows an add and a remove | MET | crates/mu-server/src/store/worlds.rs:155 — "let (id, change, failure) = WorldEdit::Remove(id).apply(&portal, &new_world).await;"; crates/mu-server/src/store/worlds.rs:221 — "let (_, change, failure) = edit.apply(portal, new_world).await;"; crates/mu-cli/tests/world_edit.rs:699 — ".wait_top("beta/bryn", \|top\| top.contains("beta/bryn"))"; crates/mu-cli/tests/world_edit.rs:716 — "top.contains("alpha/aria") && !top.contains("beta/bryn")"; crates/mu-cli/tests/support/process.rs:94 — ".unwrap_or_else(\|elapsed\| panic!("no {what} within {bound:?}: {elapsed}"))" |  | 8 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A saved layout leaves the worlds | crates/mu-cli/tests/world_reload.rs: a_write_applies_no_world | covered | pass | 8 |
| A world write leaves the other worlds | crates/mu-cli/tests/world_reload.rs: a_world_write_leaves_the_other_worlds | covered | pass | 8 |
| The flag wins over the environment | crates/mu-cli/tests/world_config.rs: flag_wins_over_the_environment | covered | pass | 8 |
| The default directory | crates/mu-cli/tests/world_config.rs: default_directory | covered | pass | 8 |
| The directory under the home directory | crates/mu-cli/tests/world_config.rs: directory_under_home | covered | pass | 8 |
| An empty MU_CONFIG | crates/mu-cli/tests/world_config.rs: empty_mu_config | covered | pass | 8 |
| A relative XDG_CONFIG_HOME | crates/mu-cli/tests/world_config.rs: relative_xdg_config_home | covered | pass | 8 |
| No home directory | crates/mu-cli/tests/world_config.rs: no_home_directory | covered | pass | 8 |
| A missing directory | crates/mu-cli/tests/world_config.rs: missing_directory | covered | pass | 8 |
| A missing default directory | crates/mu-cli/tests/world_config.rs: missing_default_directory_is_quiet | covered | pass | 8 |
| The client warns of a missing directory | crates/mu-cli/tests/client.rs: the_client_warns_of_a_missing_directory | covered | pass | 8 |
| The client takes the flag | crates/mu-cli/tests/client.rs: the_client_takes_the_flag | covered | pass | 8 |
| A world on a new game | crates/mu-cli/tests/world_edit.rs: a_world_on_a_new_game | covered | pass | 8 |
| A world with no login | crates/mu-cli/tests/world_edit.rs: a_world_with_no_login | covered | pass | 8 |
| The new world joins the list | crates/mu-cli/tests/world_edit.rs: the_new_world_joins_the_list | covered | pass | 8 |
| A new game with TLS off | crates/mu-cli/tests/world_edit.rs: a_new_game_with_tls_off | covered | pass | 8 |
| A second character on a game | crates/mu-cli/tests/world_edit.rs: a_second_character_on_a_game | covered | pass | 8 |
| A game flag with the same value | crates/mu-cli/tests/world_edit.rs: a_game_flag_with_the_same_value | covered | pass | 8 |
| A game flag with another value | crates/mu-cli/tests/world_edit.rs: a_game_flag_with_another_value | covered | pass | 8 |
| A type flag with another value | crates/mu-cli/tests/world_edit.rs: a_type_flag_with_another_value | covered | pass | 8 |
| A flag that equals a value from a type | crates/mu-cli/tests/world_edit.rs: a_flag_that_equals_a_value_from_a_type | covered | pass | 8 |
| A bad port | crates/mu-cli/tests/world_edit.rs: a_bad_port_writes_nothing | covered | pass | 8 |
| A line break in the login name | crates/mu-cli/tests/world_edit.rs: a_line_break_in_the_login_name | covered | pass | 8 |
| A new game with no type | crates/mu-cli/tests/world_edit.rs: a_new_game_with_no_type_writes_nothing | covered | pass | 8 |
| A refused add makes no directory | crates/mu-cli/tests/world_edit.rs: a_refused_add_makes_no_directory | covered | pass | 8 |
| A file where a directory goes | crates/mu-cli/tests/world_edit.rs: a_file_where_a_directory_goes | covered | pass | 8 |
| A new game with no host | crates/mu-cli/tests/world_edit.rs: a_new_game_with_no_host_writes_nothing | covered | pass | 8 |
| An unknown type | crates/mu-cli/tests/world_edit.rs: an_unknown_type_writes_nothing | covered | pass | 8 |
| A bad global file | crates/mu-cli/tests/world_edit.rs: a_bad_global_file_writes_nothing | covered | pass | 8 |
| A bad id | crates/mu-cli/tests/world_edit.rs: a_bad_id_is_a_usage_error | covered | pass | 8 |
| A character file that exists | crates/mu-cli/tests/world_edit.rs: a_character_file_that_exists_is_refused | covered | pass | 8 |
| A character file in another case | crates/mu-cli/tests/world_edit.rs: a_character_file_in_another_case_is_refused | covered | pass | 8 |
| A fake world with the id | crates/mu-cli/tests/world_edit.rs: an_add_of_a_fake_world_is_refused | covered | pass | 8 |
| A password as the secret | crates/mu-cli/tests/world_edit.rs: a_password_as_the_secret_is_not_printed | covered | pass | 8 |
| A name with no secret | crates/mu-cli/tests/world_edit.rs: a_name_with_no_secret_is_a_usage_error | covered | pass | 8 |
| A secret with no name | crates/mu-cli/tests/world_edit.rs: a_secret_with_no_name_is_a_usage_error | covered | pass | 8 |
| The secret is not read | crates/mu-cli/tests/world_edit.rs: the_secret_is_not_read | covered | pass | 8 |
| A character directory that refuses the write | crates/mu-cli/tests/world_edit.rs: a_character_directory_that_refuses_the_write | covered | pass | 8 |
| Remove a disconnected world | crates/mu-cli/tests/world_edit.rs: remove_a_disconnected_world | covered | pass | 8 |
| Remove a connected world | crates/mu-cli/tests/world_edit.rs: remove_a_connected_world | covered | pass | 8 |
| Remove the last character of a game | crates/mu-cli/tests/world_edit.rs: remove_the_last_character_of_a_game | covered | pass | 8 |
| Remove a linked character file | crates/mu-cli/tests/world_edit.rs: remove_a_linked_character_file | covered | pass | 8 |
| An unknown world | crates/mu-cli/tests/world_edit.rs: remove_an_unknown_world | covered | pass | 8 |
| A fake world | crates/mu-cli/tests/world_edit.rs: remove_a_fake_world | covered | pass | 8 |
| An add after a hand delete | crates/mu-cli/tests/world_edit.rs: an_add_after_a_hand_delete | covered | pass | 8 |
| An add over a connected world after a hand delete | crates/mu-cli/tests/world_edit.rs: an_add_over_a_connected_world_after_a_hand_delete | covered | pass | 8 |
| A remove after a hand delete | crates/mu-cli/tests/world_edit.rs: remove_a_world_after_a_hand_delete | covered | pass | 8 |
| A remove that cannot read the directory again | crates/mu-cli/tests/world_edit.rs: a_remove_that_cannot_read_the_directory_again | covered | pass | 8 |
| Another new file waits for the reload | crates/mu-cli/tests/world_edit.rs: another_new_file_waits_for_the_reload | covered | pass | 8 |
| A remove leaves the other new files | crates/mu-cli/tests/world_edit.rs: a_remove_leaves_the_other_new_files | covered | pass | 8 |
| No server listens | crates/mu-cli/tests/world_edit.rs: no_server_listens | covered | pass | 8 |
| A missing directory | crates/mu-cli/tests/world_edit.rs: a_missing_directory_is_made | covered | pass | 8 |
| No directory | crates/mu-cli/tests/world_edit.rs: no_directory_is_refused | covered | pass | 8 |
| An open socket directory | crates/mu-cli/tests/world_edit.rs: an_open_socket_directory_is_refused | covered | pass | 8 |
| A client sees a new world | crates/mu-cli/tests/world_edit.rs: a_client_sees_a_new_world | covered | pass | 8 |
| A client loses a removed world | crates/mu-cli/tests/world_edit.rs: a_client_loses_a_removed_world | covered | pass | 8 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate world-add --strict`
- exit 0: `cargo nextest run -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_client_takes_the_flag)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_client_warns_of_a_missing_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=default_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=directory_under_home)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=empty_mu_config)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=flag_wins_over_the_environment)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=missing_default_directory_is_quiet)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=missing_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=no_home_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=relative_xdg_config_home)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_bad_global_file_writes_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_bad_id_is_a_usage_error)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_bad_port_writes_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_character_directory_that_refuses_the_write)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_character_file_in_another_case_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_character_file_that_exists_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_client_loses_a_removed_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_client_sees_a_new_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_file_where_a_directory_goes)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_flag_that_equals_a_value_from_a_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_game_flag_with_another_value)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_game_flag_with_the_same_value)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_line_break_in_the_login_name)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_missing_directory_is_made)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_name_with_no_secret_is_a_usage_error)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_new_game_with_no_host_writes_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_new_game_with_no_type_writes_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_new_game_with_tls_off)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_password_as_the_secret_is_not_printed)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_refused_add_makes_no_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_remove_leaves_the_other_new_files)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_remove_that_cannot_read_the_directory_again)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_second_character_on_a_game)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_secret_with_no_name_is_a_usage_error)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_type_flag_with_another_value)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_world_on_a_new_game)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_world_with_no_login)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_add_after_a_hand_delete)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_add_of_a_fake_world_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_add_over_a_connected_world_after_a_hand_delete)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_open_socket_directory_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_unknown_type_writes_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=another_new_file_waits_for_the_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=no_directory_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=no_server_listens)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_connected_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_disconnected_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_fake_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_linked_character_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_world_after_a_hand_delete)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_an_unknown_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_the_last_character_of_a_game)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=the_new_world_joins_the_list)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=the_secret_is_not_read)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_world_write_leaves_the_other_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_write_applies_no_world)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_character_write_that_fails_deletes_the_new_game)'`

## Dropped

None.

## Lens notes

- verify: All 11 tasks of apply.json are done; verification-runs.txt records 0 failed runs, including both tests of this requirement.
- verify: A remove applies only its own world too: Store::remove_world reads no world edits and takes only its id out of the applied set (crates/mu-server/src/store/worlds.rs:154). Its scenarios belong to world-editing, graded in another batch.
- verify: The change narrows the --config sentence only: the scenarios equal those of openspec/specs/world-config/spec.md, and their tests are unchanged at head. The read verbs List, Show and Match keep ConfigArgs, and Add and Remove take BootstrapArgs, as D7 says.
- verify: No scenario shows that mu world add --config is a usage error; with BootstrapArgs it has no such flag, and the configuration guide says the two verbs take no --config. The requirement asks for nothing past that.
- verify: All 11 tasks of apply.json are done, and every recorded verification run exited 0.
- verify: Prior rows R-20, R-22, R-24, R-25 and R-26 (fixed as resolved) hold at head: remove_world reports Removed for a world the engine never had, a remove under a bad global.toml takes the world out of the engine, apply_added reports Added for a disconnected world after a hand delete, and the failed character directory names the character file.
- verify: unlisted-edge: a remove whose character path is a directory while the engine still has the world (a hand delete that left a directory named <character>.toml) is refused with is not a file, where the hand-delete requirement could be read to take the world out of the engine. The input is contrived, so it is a note.
- verify: A remove whose retire fails with PortalError::Stopped (server shutting down) deletes the file, prints no change line and exits 1. It is only reached during server stop, so it is a note.
- verify: a_character_file_in_another_case_is_refused returns early on a case-sensitive file system, as task 3.2 plans; its run proves the scenario only on a case-insensitive temp volume.
- verify: unlisted-edge: a socket directory owned by another user is refused through private_dir, but its error (socket.rs line 88) names the owner ids and not the mode, while the requirement sentence asks for the directory and the mode. No binary test runs the owner case for the world verbs; the unit test private_dir_refuses_another_owner covers the shared check.
- verify: The scenario No directory runs only an add; the store test a_world_write_with_no_root_is_refused also asserts the same refusal text for remove_world.
- verify: an_open_socket_directory_is_refused asserts the substring 755 where the error prints 0755 (mode {mode:04o}); the substring still pins the value.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-editing/spec.md","Scenario: A world with no login"],"**THEN** the exit status is 0, and `mu world show alpha/aria --config <dir>/conf` shows no login"] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | A new game file written without --type has no extends. The file check that D1 runs refuses a game with no extends, and the world also lacks the charset and login template a type gives. So every add of a new game without --type fails, while most scenarios expect success. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-editing/spec.md","Requirement: An add takes no password"],"`--login-name` and `--secret` SHALL go together."] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  | severity? should-fix 0.68 | D7 makes the pair one-way: --login-name requires --secret, but nothing refuses --secret without --login-name. The file check refuses it only when no layer sets login.name, so with global.toml or a type that sets it, the add writes a lone secret. |
| R-3 | 1 | 3 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/world-editing/spec.md","Requirement: mu world add writes a new world"],"the server SHALL write it with `host`, `port`, and `tls` and `extends` if given."] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  | scope? in-change 0.91 | A new game file written without --type has no extends, and the file check refuses a game with no extends, so every new-game add without --type fails the D1 check. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: Apply one world"],"It then gets the edits of `world_edits` for its own id only, and makes them in the `Portal`. The applied set changes only for that id."] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | D5 takes the edits of world_edits for its own id only, but world_edits updates the applied set for every world it sees. A hand-added beta/bryn then counts as applied, so the later mu config reload makes no Add edit for it, and a hand-removed world is dropped from the set without a retire. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D7: The verbs"],"and `--secret` as a `SecretRef`, and `--login-name` requires `--secret`."] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  | scope? deviates-design 0.70 | D7 has clap parse --secret as a SecretRef, but the parse error of SecretRef quotes the value, and clap's invalid-value error also prints the value. So the refused password reaches stderr. |
| R-6 | 1 | 3 | should-fix | deviates-design | unmet-requirement | ["artifact",["design.md","Invariants"],"I2: No secret value leaves the call in an error or an output. Enforced: `crates/mu-server/src/service.rs` and `crates/mu-cli/src/world.rs`."] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  | scope? in-change 0.65 | I2 names clap parsing --secret as a SecretRef as the guard, but clap and BadSecretRef both print the refused value, so no planned enforcement point keeps hunter2 out of stderr. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices the owner will notice"],"`--login-name` and `--secret` go together. One without the other is refused."] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | The proposal refuses --secret without --login-name, but D7 only makes --login-name require --secret, so a lone --secret writes login.secret with no name. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-editing/spec.md","Requirement: An add reuses an existing game"],"For `--type`, that value is the `extends` of the game file."] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | D3 compares --type with extends and --tls and --port with values resolved from a type or global.toml, but planned tests cover only host and port read from the game file itself. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I1: A refused add writes no file and makes no directory."] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | I1 forbids a refused add from making any directory, and D4 makes a missing root, but no test runs a refused add against a missing root. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-editing/spec.md","Requirement: An add or a remove applies only its own world"],"WHEN an add or a remove succeeds, the server SHALL apply the change of its own world at once"] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | I3 and its requirement cover a remove too, but both named tests run only an add, so a remove that applies another hand-written world passes. |
| R-11 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: The add never writes over an existing character file. Enforced: `crates/mu-server/src/store.rs`. Test: `a_character_file_that_exists_is_refused`."] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | On a case-insensitive file system, an existing characters/alpha/Aria.toml or aria.TOML is not the snapshot path of alpha/aria, so the add can replace it, against I4. |
| R-12 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-editing/spec.md","Requirement: An attached client follows an add and a remove"],"each attached terminal client SHALL show the added world and hide the removed world, with no restart."] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | Task 4.1 plans a mu-tui test with a server that calls AddWorld, but mu-tui has no server dev-dependency, and no task proves the list counter moves on a remove. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["tasks.md","3. Verbs"],"and keep `a_saved_layout_leaves_the_worlds` as it is"] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | Task 3.3 keeps the test a_saved_layout_leaves_the_worlds, which does not exist at head. The test of that scenario is a_write_applies_no_world. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","1. Core"],"Add the tests `a_game_file_round_trips` (host, port, tls and extends resolve to the same values)"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/286; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The new-file text of D2 must round trip through the file check for any host and login name string, an unbounded domain that four fixed examples sample thinly. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: Store::add_world and Store::remove_world"],"If the game is new, it writes the game file. Then it writes the character file. If the character write fails, it deletes the new game file."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/286; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | If games/Alpha.toml exists on a case-insensitive file system, the add sees no game file, writes games/alpha.toml over it, and on a failed character write deletes it. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: mu-core makes the text of the new files"],"It uses `toml_edit`, as `write.rs` does"] | resolved | resolved in round 3 from fixed 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  | severity? should-fix 0.72 | D2 puts toml_edit text builders in mu-core, but only mu-server and mu-cli use toml_edit; mu-core's allowed dependencies exclude it, and the design names no boundary change. |
| R-17 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Documentation and checks"],"- [ ] 5.1 Update `docs/src/content/docs/guides/configuration.md` with `mu world add` and `mu world remove`"] | resolved | resolved in round 4 from fixed afa7fe43ba879b0844b76dff2143b8cf0b755c7d | 3 |  | severity? should-fix 0.79 | ver-1.1: Task 5.1 is not done: the configuration guide, the decision page and architecture/model.c4 are not updated with the two verbs and calls.; ver-2.1: Task 5.1 is not done: the configuration guide, the decision page and the model of the API do not yet name mu world add and mu world remove.; ver-3.1: Task 5.1 (docs, decision page and architecture model for the two calls) is not done at head. |
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Documentation and checks"],"- [ ] 5.2 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`. Covers: none"] | resolved | resolved in round 4 from fixed 24a08b55ce03a148360ab9629ae44e700fa15c31 | 3 |  | severity? should-fix 0.68 | Task 5.2 is not done: no recorded run of every workspace check. |
| R-19 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Documentation and checks"],"- [ ] 5.2 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`."] | resolved | resolved in round 4 from fixed 24a08b55ce03a148360ab9629ae44e700fa15c31 | 3 |  | severity? should-fix 0.62 | ver-2.2: Task 5.2 is not done: no record shows that every check of the workspace passes at head.; ver-3.2: Task 5.2 (every check of the workspace) is not done at head. |
| R-20 | 3 | 4 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/store/worlds.rs",173] | resolved | resolved in round 4 from fixed e836c986917cb44e7f62848b5a098848407a229d | 3 |  |  | A remove of a world whose character file exists but that the engine never applied (a hand-written file not yet reloaded, or a world bad from its first reload) deletes the file and exits 0, but prints nothing: apply_one makes no edit, so the reply has no WorldChange and world_lines prints no line. |
| R-21 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"mu world add writes a new world"] | resolved | resolved in round 4 from fixed 4561cf5fb797d5ce6128002365d65528ec9525a3 | 3 |  |  | the requirement 'mu world add writes a new world' is PARTIAL: The scenario A world on a new game says mu world show shows extends = "tinymux" with the source games/alpha.toml. FIELD_PATHS has no extends, so show never prints it. The file does hold it, and the test reads the file. Fix the scenario to name the file, or make show print extends. |
| R-22 | 4 | 5 | blocker | in-change | wrong-behaviour | ["artifact",["specs/world-editing/spec.md","Requirement: mu world remove deletes the character file"],"The command SHALL print `<id>: removed`, or `<id>: removed, stays until it disconnects` for a `connected` world, and exit with status 0."] | resolved | resolved in round 5 from fixed beb125af0e9857a6d6c5b6599c724917c5e67de6 | 4 |  |  | When global.toml is bad at the time of a remove, the remove deletes the character file, but WorldLoad::keeps is true for every id, so apply_one makes no Remove edit and the engine keeps the world in the applied set and in ListWorlds. The fallback added for R-20 then sets the change to Removed, so the command prints '<id>: removed' and exits 0 while the world stays listed, and prints 'removed' for a connected world instead of 'removed, stays until it disconnects'. The requirement asks for the second line for a connected world, and asks that the server apply the change of its own world at once. |
| R-23 | 4 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D6: Two API calls"],"`AddWorldRequest` holds the world id, `host`, `port` and `tls` as `optional` fields, `type`, `login_name` and `secret`."] | resolved | resolved in round 5 from fixed beb125af0e9857a6d6c5b6599c724917c5e67de6 | 4 |  |  | D6 lists a field named type in AddWorldRequest, but the proto names the field extends, and design.md records no deviation. |
| R-24 | 4 | 5 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/store/worlds.rs",131] | resolved | resolved in round 5 from fixed beb125af0e9857a6d6c5b6599c724917c5e67de6 | 4 |  | severity? blocker 0.60 | When global.toml is bad, a remove deletes the character file, but WorldLoad::keeps is true for every id. So apply_one makes no edit, the engine and every attached client keep the world, and remove_world still reports Removed. The CLI prints '<id>: removed' while ListWorlds and the top row of the client still hold the world until global.toml is fixed and a reload runs. |
| R-25 | 6 | 7 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-editing/spec.md","Requirement: mu world add writes a new world"],"The command SHALL print each path that it wrote, then `<id>: added`, and exit with status 0."] | resolved | resolved in round 7 from fixed 3e4b8d52db3de0c57c5d87dcac3b8c97c4477279 | 6 |  |  | An add after a hand delete of a character file whose values differ from the new file (for example a deleted file with a login, re-added with none) prints '<id>: changed, applies at the next connect' and not '<id>: added'. apply_added takes the edit from the applied world, which still holds the old values, so WorldEdit::of gives a Change edit. The requirement says the command prints each written path, then '<id>: added'. The scenario An add after a hand delete holds only because the base character file is empty. |
| R-26 | 6 | 7 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-editing/spec.md","Requirement: An add writes both files or neither"],"The call SHALL fail with an error that names the character file."] | resolved | resolved in round 7 from fixed 3e4b8d52db3de0c57c5d87dcac3b8c97c4477279 | 6 |  |  | When the add cannot make the character directory after it wrote a new game file (the path is a file, or create_dir_all fails), it deletes the game file, but the error names only the directory, such as 'characters/beta is not a directory', not the character file. The requirement says the error names the character file. The store test of this path asserts only WriteError::Refused(_), so it does not catch the text. |
| R-37 | 8 | 8 | blocker | in-change | wrong-behaviour | ["artifact",["specs/world-editing/spec.md","Requirement: A call that the server cannot finish exits with status 1"],"THEN the command SHALL print the lines of the change, write each notice to stderr, and exit with status 1."] | fixed | aa856262c5a91d4f280ff70d432d16bc23c8cd60 | 8 |  |  | When the add wrote its files but the second read of the directory fails, apply_added returns WriteError::Failed. The service turns it into an error, so the CLI prints no written path and no change line on stdout and only the error on stderr. The requirement asks an add in that case to print the lines of the change, write each notice to stderr and exit 1, as remove_world does with its unread notice. It is reached when the directory becomes unreadable between the check and the second read, such as a hand-written unreadable file. No scenario covers the add side, and Not covered of design.md does not list it. |

## Reviewed files

| path | content |
|---|---|
| architecture/model.c4 | 5bad67d0e2b72ee2297a5f40f8012fa6f544ef48 |
| architecture/views.c4 | e2238a575b82bd568e1b9f8fc748eaf3da02fcde |
| crates/mu-cli/src/client.rs | e9f3333e52d14438bd537896ee78c9963f16f79b |
| crates/mu-cli/src/config_verb.rs | e3c20bd4fa1aab0ce9d96d3cfdc295a4c352a12a |
| crates/mu-cli/src/lib.rs | 34806a54fa5e6c76052c8f4daae48fea53931b6d |
| crates/mu-cli/src/world.rs | 9a5c9ec1b7ca56704def0dd71079d4eca5b3760e |
| crates/mu-cli/tests/world_edit.rs | 6b556a26a4fb7a1c45eb691563d86db8b4520d38 |
| crates/mu-cli/tests/world_reload.rs | 55afaeb24e687b977cf3d893a851453127d2b8b4 |
| crates/mu-client/src/lib.rs | db047c232778e04c8c1f25f312d2eb25237717d4 |
| crates/mu-core/src/world/mod.rs | 6c1dccf990ada89d6284abdbd5297ac075166684 |
| crates/mu-core/src/world/new_files.rs | 5ec409024638753d6c922ca810b8e75574375506 |
| crates/mu-core/src/world/snapshot.rs | 207058c53220fcdafd39c4034762d8d74752b4c6 |
| crates/mu-core/tests/world_config.rs | 789dbec4137d4f1886a6177387a8d7877fa043de |
| crates/mu-proto/proto/mu/v1/portal.proto | 28ff28c98e9c75218ed6d24d06e09edca0896d1d |
| crates/mu-server/src/service.rs | f0358068a0d106e7e3792772350603179c5d4e0a |
| crates/mu-server/src/store.rs | 6108670dc3a23cfeea29adc7523ab310c0b9a8dd |
| crates/mu-server/src/store/worlds.rs | bf2cbdb7b544238a6cee2c32bc3f9fc27d426202 |
| crates/mu-server/src/write.rs | cccf1931c23774fce98045c96156da324a360dae |
| crates/mu-server/tests/store.rs | 809ea5c03832e031e67c5f65dcd16adbb073fc58 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 4ead0854942bb546e2d608b833e35c04be2ceaaa |
| docs/src/content/docs/decisions/configuration-ownership.md | a93242e2ba28b66593c52a03473ae79e3e6761b7 |
| docs/src/content/docs/guides/configuration.md | 0495423cd17e7657c1665e3271793cdea3210351 |
| docs/src/content/docs/index.md | 080fb99d7e9e82d96cc2ce127ec62c215625f231 |
| openspec/changes/world-add/.openspec.yaml | f3368f2656a14b25aabb7c27c0a0eddfb5808729 |
| openspec/changes/world-add/clarify.md | e6ba27dfdf3b587b8c233b88eb1bdb95397e66d3 |
| openspec/changes/world-add/design.md | 308a18398e4afe2d50441de04e627394c332997d |
| openspec/changes/world-add/proposal.md | c26e6855c526d7c587474b6da1917f91248ba29d |
| openspec/changes/world-add/specs/config-store/spec.md | fba2b542ae5dfec56ab1a71232214c76598b2abf |
| openspec/changes/world-add/specs/world-config/spec.md | 17f70b877b95fb951987aff5ec29f6a398f47fbf |
| openspec/changes/world-add/specs/world-editing/spec.md | 67c1942d5eafc1f212fc74c4af6787e8fc72e642 |
| openspec/changes/world-add/tasks.md | sha256:c2563ea98c9936f18a95980dda74ef3d2e7775e6907c6459593717fee14d0bfa |
| openspec/review.json | absent |

## Plan review (2026-12-01)

Verdict approve at head 379ad78bae690a920044ebceeaea1cae6c9397c0.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
