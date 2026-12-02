---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-02T00:30:33+00:00
head: bfc1f9579fa151179ee0dabeb3d695afbecde83a
round: 4
next_id: 25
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
| R-22 | verify | blocker | in-change | When global.toml is bad at the time of a remove, the remove deletes the character file, but WorldLoad::keeps is true for every id, so apply_one makes no Remove edit and the engine keeps the world in the applied set and in ListWorlds. The fallback added for R-20 then sets the change to Removed, so the command prints '<id>: removed' and exits 0 while the world stays listed, and prints 'removed' for a connected world instead of 'removed, stays until it disconnects'. The requirement asks for the second line for a connected world, and asks that the server apply the change of its own world at once. | specs/world-editing/spec.md > Requirement: mu world remove deletes the character file — "The command SHALL print `<id>: removed`, or `<id>: removed, stays until it disconnects` for a `connected` world, and exi" | Set the Removed fallback only when the applied set never held the id. When load.keeps(id) holds the world back, report it: return a notice (or an error) that says the file is deleted and the world stays until a reload with a good global.toml, and add a test with a bad global.toml. |  |  | wrong-behaviour |
| R-23 | verify | should-fix | in-change | D6 lists a field named type in AddWorldRequest, but the proto names the field extends, and design.md records no deviation. | design.md > D6: Two API calls — "`AddWorldRequest` holds the world id, `host`, `port` and `tls` as `optional` fields, `type`, `login_name` and `secret`." | Write extends in place of type in D6, or rename the proto field. |  |  | drift |
| R-24 | verify | should-fix | in-change | When global.toml is bad, a remove deletes the character file, but WorldLoad::keeps is true for every id. So apply_one makes no edit, the engine and every attached client keep the world, and remove_world still reports Removed. The CLI prints '<id>: removed' while ListWorlds and the top row of the client still hold the world until global.toml is fixed and a reload runs. | crates/mu-server/src/store/worlds.rs:131 — "if done.change.is_none() && done.failure.is_none() {" | In remove_world, report the synthetic Removed only when `applied` never held the id. For an applied world that load.keeps holds because global.toml is bad, either retire it (its character file is gone), or report that it stays until global.toml is fixed, and do not print '<id>: removed'. Add a test with a bad global.toml. |  | severity? blocker 0.60 | wrong-behaviour |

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

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Only a reload or a world write applies the worlds | MET | crates/mu-server/src/store.rs:953 — "self.reload_locked(false).await.0"; crates/mu-server/src/store/worlds.rs:174 — "let edit = match load.worlds().iter().find(\|world\| world.id == *id) {"; crates/mu-server/src/store/worlds.rs:179 — "None if !load.keeps(id) && applied.remove(id).is_some() => {"; crates/mu-cli/tests/world_reload.rs:157 — "(used.status.code(), states(&server).await),"; crates/mu-cli/tests/world_reload.rs:159 — "(Some(0), vec![down("alpha/aria")]),"; crates/mu-cli/tests/world_reload.rs:403 — "remove(&dir, "characters/alpha/aria.toml");"; crates/mu-cli/tests/world_reload.rs:424 — "(Some(0), vec![down("alpha/aria"), down("beta/bryn")])," |  | 4 |
| mu world add writes a new world | MET | crates/mu-server/src/store/worlds.rs:237 — "let text = NewGame {"; crates/mu-cli/src/world.rs:158 — "lines.push_str(&world_lines(&reply.worlds));"; crates/mu-cli/tests/world_edit.rs:141 — "assert!(read(dir.path(), "games/alpha.toml").contains("extends = \\"tinymux\\""));"; crates/mu-cli/tests/world_edit.rs:149 — "assert!(!show(dir.path(), "alpha/aria").contains("[login]"));" |  | 4 |
| An add reuses an existing game | MET | crates/mu-server/src/store/worlds.rs:300 — "let world = resolved(with_character, &request.id, &[game])?;"; crates/mu-server/src/store/worlds.rs:334 — "if current.as_deref() != Some(extends.as_str()) {"; crates/mu-cli/tests/world_edit.rs:219 — "exits_naming(&output, 1, &["games/alpha.toml", "port"]);"; crates/mu-cli/tests/world_edit.rs:242 — "assert_eq!(read(dir.path(), "games/alpha.toml"), game);" |  | 4 |
| An add checks the world before it writes | MET | crates/mu-server/src/store/worlds.rs:253 — "resolved(&full, id, &[&game, &character])?;"; crates/mu-server/src/store/worlds.rs:233 — ""{game}: a new game needs --type: a built-in type ({}) or a user type","; crates/mu-cli/tests/world_edit.rs:259 — "assert!(!exists(dir.path(), "games") && !exists(dir.path(), "characters"));"; crates/mu-cli/tests/world_edit.rs:287 — "assert!(!conf.exists());" |  | 4 |
| An add refuses a world that exists | MET | crates/mu-server/src/store/worlds.rs:209 — "if snapshot.get(&character).is_some() \|\| fs::symlink_metadata(root.join(&character)).is_ok() {"; crates/mu-server/src/store/worlds.rs:142 — "if self.fake_worlds.contains(id) {"; crates/mu-cli/tests/world_edit.rs:372 — "exits_naming(&output, 1, &["characters/alpha/aria.toml"]);"; crates/mu-cli/tests/world_edit.rs:388 — "assert!(!exists(dir.path(), "games/alpha.toml"));" |  | 4 |
| An add takes no password | MET | crates/mu-cli/src/world.rs:132 — "&& secret.parse::<SecretRef>().is_err()"; crates/mu-cli/src/world.rs:82 — "#[arg(long, value_name = "REF", requires = "login_name")]"; crates/mu-cli/tests/world_edit.rs:399 — "assert!(!stderr(&output).contains("hunter2") && !stdout(&output).contains("hunter2"));"; crates/mu-cli/tests/world_edit.rs:419 — "exits_naming(&output, 2, &["--login-name"]);" |  | 4 |
| An add writes both files or neither | MET | crates/mu-server/src/store/worlds.rs:366 — "let _ = fs::remove_file(root.join(game));"; crates/mu-cli/tests/world_edit.rs:443 — "exits_naming(&output, 1, &["characters/alpha/aria.toml"]);"; crates/mu-cli/tests/world_edit.rs:444 — "assert!(!exists(dir.path(), "games/alpha.toml"));" |  | 4 |
| mu world remove deletes the character file | MET | crates/mu-server/src/store/worlds.rs:115 — "Ok(found) if !found.is_dir() => fs::remove_file(&target)"; crates/mu-server/src/store.rs:861 — "Ok(Retired::Stays) => (Some(WorldChange::RemovedAfterDisconnect), None),"; crates/mu-cli/tests/world_edit.rs:482 — ""alpha/aria: removed, stays until it disconnects\\n""; crates/mu-cli/tests/world_edit.rs:526 — "(false, "columns = 72\\n".to_owned())" |  | 4 |
| A remove refuses a world that it cannot remove | MET | crates/mu-server/src/store/worlds.rs:121 — ""{shown}: no configured world has this id: {path} is not a file""; crates/mu-cli/tests/world_edit.rs:535 — "exits_naming(&output, 1, &["alpha/nobody"]);"; crates/mu-cli/tests/world_edit.rs:547 — "assert_eq!(ids(&server).await, ["alpha/aria"]);" |  | 4 |
| An add or a remove applies only its own world | MET | crates/mu-server/src/store/worlds.rs:174 — "let edit = match load.worlds().iter().find(\|world\| world.id == *id) {"; crates/mu-cli/tests/world_edit.rs:573 — "assert_eq!(ids(&server).await, ["alpha/aria", "gamma/gil"]);"; crates/mu-cli/tests/world_edit.rs:587 — "assert_eq!(ids(&server).await, ["alpha/ann", "beta/bryn"]);" |  | 4 |
| The world verbs start a server | MET | crates/mu-cli/src/client.rs:195 — "start_server(socket, &self.log, None)?;"; crates/mu-cli/src/world.rs:190 — "reach.list(&client).await?;"; crates/mu-cli/tests/world_edit.rs:604 — "assert!(exists(&conf, "characters/alpha/aria.toml"));"; crates/mu-cli/tests/world_edit.rs:612 — "assert_eq!(listed, ["alpha/aria"]);" |  | 4 |
| A world call needs a configuration directory | MET | crates/mu-server/src/store/worlds.rs:148 — "WriteError::Refused("the server has no configuration directory".to_owned())"; crates/mu-server/src/store/worlds.rs:351 — "write::ensure_dir(root, &root.display().to_string()).map_err(failed)?;"; crates/mu-cli/tests/world_edit.rs:621 — "assert!(exists(&conf, "characters/alpha/aria.toml"));"; crates/mu-cli/tests/world_edit.rs:633 — "exits_naming(&output, 1, &["no configuration directory"]);" |  | 4 |
| The world verbs reach only a private socket | MET | crates/mu-cli/src/client.rs:175 — "private_dir(dir, current_uid()).map_err(\|error\| error.to_string())?;"; crates/mu-cli/tests/world_edit.rs:644 — "exits_naming(&output, 1, &[socket_dir.to_str().unwrap(), "755"]);"; crates/mu-cli/tests/world_edit.rs:645 — "assert_eq!(stdout(&output), "");" |  | 4 |
| An attached client follows an add and a remove | MET | crates/mu-server/src/store/worlds.rs:177 — "WorldEdit::of(old.as_ref(), world)"; crates/mu-server/src/store/worlds.rs:186 — "let (id, change, failure) = edit.apply(portal, new_world).await;"; crates/mu-core/src/portal.rs:243 — "self.router.changed();"; crates/mu-server/src/service.rs:771 — ".add_world(self.portal.clone(), new_world, request)"; crates/mu-cli/tests/world_edit.rs:667 — ".wait_top("beta/bryn", \|top\| top.contains("beta/bryn"))"; crates/mu-cli/tests/world_edit.rs:684 — "top.contains("alpha/aria") && !top.contains("beta/bryn")" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A saved layout leaves the worlds | crates/mu-cli/tests/world_reload.rs: a_write_applies_no_world | covered | pass | 4 |
| A world write leaves the other worlds | crates/mu-cli/tests/world_reload.rs: a_world_write_leaves_the_other_worlds | covered | pass | 4 |
| A world on a new game | crates/mu-cli/tests/world_edit.rs: a_world_on_a_new_game | covered | pass | 4 |
| A world with no login | crates/mu-cli/tests/world_edit.rs: a_world_with_no_login | covered | pass | 4 |
| The new world joins the list | crates/mu-cli/tests/world_edit.rs: the_new_world_joins_the_list | covered | pass | 4 |
| A second character on a game | crates/mu-cli/tests/world_edit.rs: a_second_character_on_a_game | covered | pass | 4 |
| A game flag with the same value | crates/mu-cli/tests/world_edit.rs: a_game_flag_with_the_same_value | covered | pass | 4 |
| A game flag with another value | crates/mu-cli/tests/world_edit.rs: a_game_flag_with_another_value | covered | pass | 4 |
| A type flag with another value | crates/mu-cli/tests/world_edit.rs: a_type_flag_with_another_value | covered | pass | 4 |
| A flag that equals a value from a type | crates/mu-cli/tests/world_edit.rs: a_flag_that_equals_a_value_from_a_type | covered | pass | 4 |
| A bad port | crates/mu-cli/tests/world_edit.rs: a_bad_port_writes_nothing | covered | pass | 4 |
| A line break in the login name | crates/mu-cli/tests/world_edit.rs: a_line_break_in_the_login_name | covered | pass | 4 |
| A new game with no type | crates/mu-cli/tests/world_edit.rs: a_new_game_with_no_type_writes_nothing | covered | pass | 4 |
| A refused add makes no directory | crates/mu-cli/tests/world_edit.rs: a_refused_add_makes_no_directory | covered | pass | 4 |
| A new game with no host | crates/mu-cli/tests/world_edit.rs: a_new_game_with_no_host_writes_nothing | covered | pass | 4 |
| An unknown type | crates/mu-cli/tests/world_edit.rs: an_unknown_type_writes_nothing | covered | pass | 4 |
| A bad global file | crates/mu-cli/tests/world_edit.rs: a_bad_global_file_writes_nothing | covered | pass | 4 |
| A bad id | crates/mu-cli/tests/world_edit.rs: a_bad_id_is_a_usage_error | covered | pass | 4 |
| A character file that exists | crates/mu-cli/tests/world_edit.rs: a_character_file_that_exists_is_refused | covered | pass | 4 |
| A character file in another case | crates/mu-cli/tests/world_edit.rs: a_character_file_in_another_case_is_refused | covered | pass | 4 |
| A fake world with the id | crates/mu-cli/tests/world_edit.rs: an_add_of_a_fake_world_is_refused | covered | pass | 4 |
| A password as the secret | crates/mu-cli/tests/world_edit.rs: a_password_as_the_secret_is_not_printed | covered | pass | 4 |
| A name with no secret | crates/mu-cli/tests/world_edit.rs: a_name_with_no_secret_is_a_usage_error | covered | pass | 4 |
| A secret with no name | crates/mu-cli/tests/world_edit.rs: a_secret_with_no_name_is_a_usage_error | covered | pass | 4 |
| The secret is not read | crates/mu-cli/tests/world_edit.rs: the_secret_is_not_read | covered | pass | 4 |
| A character directory that refuses the write | crates/mu-cli/tests/world_edit.rs: a_character_directory_that_refuses_the_write | covered | pass | 4 |
| Remove a disconnected world | crates/mu-cli/tests/world_edit.rs: remove_a_disconnected_world | covered | pass | 4 |
| Remove a connected world | crates/mu-cli/tests/world_edit.rs: remove_a_connected_world | covered | pass | 4 |
| Remove the last character of a game | crates/mu-cli/tests/world_edit.rs: remove_the_last_character_of_a_game | covered | pass | 4 |
| Remove a linked character file | crates/mu-cli/tests/world_edit.rs: remove_a_linked_character_file | covered | pass | 4 |
| An unknown world | crates/mu-cli/tests/world_edit.rs: remove_an_unknown_world | covered | pass | 4 |
| A fake world | crates/mu-cli/tests/world_edit.rs: remove_a_fake_world | covered | pass | 4 |
| Another new file waits for the reload | crates/mu-cli/tests/world_edit.rs: another_new_file_waits_for_the_reload | covered | pass | 4 |
| A remove leaves the other new files | crates/mu-cli/tests/world_edit.rs: a_remove_leaves_the_other_new_files | covered | pass | 4 |
| No server listens | crates/mu-cli/tests/world_edit.rs: no_server_listens | covered | pass | 4 |
| A missing directory | crates/mu-cli/tests/world_edit.rs: a_missing_directory_is_made | covered | pass | 4 |
| No directory | crates/mu-cli/tests/world_edit.rs: no_directory_is_refused | covered | pass | 4 |
| An open socket directory | crates/mu-cli/tests/world_edit.rs: an_open_socket_directory_is_refused | covered | pass | 4 |
| A client sees a new world | crates/mu-cli/tests/world_edit.rs: a_client_sees_a_new_world | covered | pass | 4 |
| A client loses a removed world | crates/mu-cli/tests/world_edit.rs: a_client_loses_a_removed_world | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate world-add --strict`
- exit 0: `cargo nextest run -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_bad_global_file_writes_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_bad_id_is_a_usage_error)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_bad_port_writes_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_character_directory_that_refuses_the_write)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_character_file_in_another_case_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_character_file_that_exists_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_client_loses_a_removed_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_client_sees_a_new_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_flag_that_equals_a_value_from_a_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_game_flag_with_another_value)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_game_flag_with_the_same_value)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_line_break_in_the_login_name)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_missing_directory_is_made)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_name_with_no_secret_is_a_usage_error)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_new_game_with_no_host_writes_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_new_game_with_no_type_writes_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_password_as_the_secret_is_not_printed)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_refused_add_makes_no_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_remove_leaves_the_other_new_files)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_second_character_on_a_game)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_secret_with_no_name_is_a_usage_error)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_type_flag_with_another_value)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_world_on_a_new_game)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_world_with_no_login)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_add_of_a_fake_world_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_open_socket_directory_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=an_unknown_type_writes_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=another_new_file_waits_for_the_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=no_directory_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=no_server_listens)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_connected_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_disconnected_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_fake_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_linked_character_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_an_unknown_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_the_last_character_of_a_game)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=the_new_world_joins_the_list)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=the_secret_is_not_read)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_world_write_leaves_the_other_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_write_applies_no_world)'`

## Dropped

None.

## Lens notes

- verify: All ten tasks of apply.json are done at head, so the open-task rows R-17, R-18 and R-19 have no defect left and get no finding.
- verify: a_write_applies_no_world adds characters/alpha/ann.toml where the scenario names beta/bryn. The world is a good new world all the same, and the test asserts the exact list [alpha/aria], so it can fail for the reason the scenario names. Task 3.3 asks to keep this test as it is.
- verify: I3 names crates/mu-server/src/store.rs as its Enforced path. The one-world apply (apply_one) is in crates/mu-server/src/store/worlds.rs, the submodule that store.rs declares with mod worlds, and it calls WorldEdit::of of store.rs. The check is inside the store module, so no finding.
- verify: a_world_write_leaves_the_other_worlds would fail if AddWorld applied every world: alpha/aria, whose file the test removed by hand, would leave the list. It would also fail if the add applied nothing, since beta/bryn must be listed.
- verify: R-20 (fixed): remove_world now sets a Removed change for a world the engine never applied, and remove_a_world_before_its_reload asserts 'beta/bryn: removed'. The defect is gone. ver-1 is a new defect in that fallback for a world that a bad global.toml keeps.
- verify: R-21 (fixed): the scenario A world on a new game now asks that games/alpha.toml hold extends = "tinymux", and a_world_on_a_new_game reads the file. The defect is gone.
- verify: I1 and I3 to I6 cite crates/mu-server/src/store.rs as Enforced; the checks are in its child module crates/mu-server/src/store/worlds.rs (declared by mod worlds at store.rs line 29). Not raised: the module of the cited path holds the check. design.md can name the file.
- verify: a_character_file_in_another_case_is_refused returns with no assertion on a file system that keeps case, so on Linux it passes without a check; on darwin, where the recorded run was made, it asserts the refusal.
- verify: The store test a_character_write_that_fails_deletes_the_new_game reaches the delete path through ensure_dir on a file at characters/beta (Refused); the CLI test a_character_directory_that_refuses_the_write covers the scenario with a mode 0500 directory.
- verify: unlisted-edge: a remove while global.toml is bad keeps the world in the engine and in each attached client, and the CLI still prints that it was removed (ver-1). Design.md, Not covered, does not list it.
- verify: Both client tests drive a real mu client in a pseudo-terminal on a real server and wait on the top row (wait_top panics after BOUND). The remove test first waits until both worlds show, so it fails if the remove does not reach the client. The verification runs passed both.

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
| R-22 | 4 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["specs/world-editing/spec.md","Requirement: mu world remove deletes the character file"],"The command SHALL print `<id>: removed`, or `<id>: removed, stays until it disconnects` for a `connected` world, and exit with status 0."] | fixed | beb125af0e9857a6d6c5b6599c724917c5e67de6 | 4 |  |  | When global.toml is bad at the time of a remove, the remove deletes the character file, but WorldLoad::keeps is true for every id, so apply_one makes no Remove edit and the engine keeps the world in the applied set and in ListWorlds. The fallback added for R-20 then sets the change to Removed, so the command prints '<id>: removed' and exits 0 while the world stays listed, and prints 'removed' for a connected world instead of 'removed, stays until it disconnects'. The requirement asks for the second line for a connected world, and asks that the server apply the change of its own world at once. |
| R-23 | 4 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D6: Two API calls"],"`AddWorldRequest` holds the world id, `host`, `port` and `tls` as `optional` fields, `type`, `login_name` and `secret`."] | fixed | beb125af0e9857a6d6c5b6599c724917c5e67de6 | 4 |  |  | D6 lists a field named type in AddWorldRequest, but the proto names the field extends, and design.md records no deviation. |
| R-24 | 4 | 4 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/store/worlds.rs",131] | fixed | beb125af0e9857a6d6c5b6599c724917c5e67de6 | 4 |  | severity? blocker 0.60 | When global.toml is bad, a remove deletes the character file, but WorldLoad::keeps is true for every id. So apply_one makes no edit, the engine and every attached client keep the world, and remove_world still reports Removed. The CLI prints '<id>: removed' while ListWorlds and the top row of the client still hold the world until global.toml is fixed and a reload runs. |

## Reviewed files

| path | content |
|---|---|
| architecture/model.c4 | 75d4f12ca4b914680fc981ab7b62fa6090632ccf |
| crates/mu-cli/src/client.rs | bbfd8b3be25dc57d4ef904992f1f95a4698c1463 |
| crates/mu-cli/src/config_verb.rs | e3c20bd4fa1aab0ce9d96d3cfdc295a4c352a12a |
| crates/mu-cli/src/world.rs | 8242c1f82fb6a094e5345e8686ca063895261dfd |
| crates/mu-cli/tests/world_edit.rs | d2ac97dbdbd7ee80e150c684ef14cd44e6471bab |
| crates/mu-cli/tests/world_reload.rs | 55afaeb24e687b977cf3d893a851453127d2b8b4 |
| crates/mu-client/src/lib.rs | c612fc208bf271f3b27edf40c46974d60cce07ad |
| crates/mu-core/src/world/mod.rs | 6c1dccf990ada89d6284abdbd5297ac075166684 |
| crates/mu-core/src/world/new_files.rs | 5ec409024638753d6c922ca810b8e75574375506 |
| crates/mu-core/src/world/snapshot.rs | 207058c53220fcdafd39c4034762d8d74752b4c6 |
| crates/mu-core/tests/world_config.rs | 0ffbc3aea94f8e6b1927ff1b199ee01cb1bc9f30 |
| crates/mu-proto/proto/mu/v1/portal.proto | f58a40c77964fa14660794eacc69673c6c34fa0d |
| crates/mu-server/src/service.rs | b187b118e1c918ed09855d6a96028ed8181a2695 |
| crates/mu-server/src/store.rs | 6108670dc3a23cfeea29adc7523ab310c0b9a8dd |
| crates/mu-server/src/store/worlds.rs | de8b0e6bd88504084f04042b1bf4e795c8c4fe8d |
| crates/mu-server/tests/store.rs | ca1ff2f7147b70e4024224481aba435b87ecdb7c |
| docs/src/content/docs/decisions/configuration-ownership.md | 91979101bc775daf80eacd6118ff0757061c457e |
| docs/src/content/docs/guides/configuration.md | 79917f904a59434117074d1aed7ebe56c7b35312 |
| openspec/changes/world-add/.openspec.yaml | f3368f2656a14b25aabb7c27c0a0eddfb5808729 |
| openspec/changes/world-add/clarify.md | e6ba27dfdf3b587b8c233b88eb1bdb95397e66d3 |
| openspec/changes/world-add/design.md | d3252b61e25657a4fd81a75bd685a98f0326f37f |
| openspec/changes/world-add/proposal.md | 3de57e694f8f08f1176ae257b6f9333d5f805719 |
| openspec/changes/world-add/specs/config-store/spec.md | fba2b542ae5dfec56ab1a71232214c76598b2abf |
| openspec/changes/world-add/specs/world-editing/spec.md | 07906bfd2a8295cf1392cb565caada67855dbe2a |
| openspec/changes/world-add/tasks.md | sha256:02d3080d85be92a6dba016437e37046af739ed0d55092bc59d2705c56fd2617b |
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
