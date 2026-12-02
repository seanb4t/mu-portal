---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-01T23:37:40+00:00
head: 83c403f74e479792d8c6919044a06c197c7d22c3
round: 3
next_id: 22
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
| R-17 | verify | blocker | in-change | ver-1.1: Task 5.1 is not done: the configuration guide, the decision page and architecture/model.c4 are not updated with the two verbs and calls.; ver-2.1: Task 5.1 is not done: the configuration guide, the decision page and the model of the API do not yet name mu world add and mu world remove.; ver-3.1: Task 5.1 (docs, decision page and architecture model for the two calls) is not done at head. | tasks.md > 5. Documentation and checks — "- [ ] 5.1 Update `docs/src/content/docs/guides/configuration.md` with `mu world add` and `mu world remove`" | ver-1.1, ver-3.1: Do task 5.1, run `mise run docs:check`, and tick its box when it exits 0.; ver-2.1: Do task 5.1, run mise run docs:check, and tick the box when it exits 0. |  | severity? should-fix 0.79 | unmet-requirement |
| R-18 | verify | blocker | in-change | Task 5.2 is not done: no recorded run of every workspace check. | tasks.md > 5. Documentation and checks — "- [ ] 5.2 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`. Covers: none" | Run `mise run check`, fix what fails, and tick task 5.2 when it exits 0. |  | severity? should-fix 0.68 | unmet-requirement |
| R-19 | verify | blocker | in-change | ver-2.2: Task 5.2 is not done: no record shows that every check of the workspace passes at head.; ver-3.2: Task 5.2 (every check of the workspace) is not done at head. | tasks.md > 5. Documentation and checks — "- [ ] 5.2 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`." | ver-2.2: Run mise run check, fix what fails, and tick the box when it exits 0.; ver-3.2: Run `mise run check`, fix any failure, and tick task 5.2 when it exits 0. |  | severity? should-fix 0.62 | unmet-requirement |
| R-21 | verify | blocker | in-change | the requirement 'mu world add writes a new world' is PARTIAL: The scenario A world on a new game says mu world show shows extends = "tinymux" with the source games/alpha.toml. FIELD_PATHS has no extends, so show never prints it. The file does hold it, and the test reads the file. Fix the scenario to name the file, or make show print extends. | review > requirement — "mu world add writes a new world" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-20 | verify | should-fix | in-change | A remove of a world whose character file exists but that the engine never applied (a hand-written file not yet reloaded, or a world bad from its first reload) deletes the file and exits 0, but prints nothing: apply_one makes no edit, so the reply has no WorldChange and world_lines prints no line. | crates/mu-server/src/store/worlds.rs:173 — "None if !load.keeps(id) && applied.remove(id).is_some() => {" | When remove_world deleted the file and apply_one makes no edit, report WorldChange::Removed for the id, so the verb prints `<id>: removed`. Add a test that removes a hand-written beta/bryn before a reload. |  |  | wrong-behaviour |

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

## Judge

judge: 8 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Only a reload or a world write applies the worlds | MET | crates/mu-server/src/store.rs:1272 — "let (reloaded, _) = self.reload_locked(false).await;"; crates/mu-server/src/store/worlds.rs:168 — "let edit = match load.worlds().iter().find(\|world\| world.id == *id) {"; crates/mu-server/src/store/worlds.rs:173 — "None if !load.keeps(id) && applied.remove(id).is_some() => {"; crates/mu-cli/tests/world_reload.rs:159 — "(Some(0), vec![down("alpha/aria")]),"; crates/mu-cli/tests/world_reload.rs:424 — "(Some(0), vec![down("alpha/aria"), down("beta/bryn")])," |  | 3 |
| mu world add writes a new world | PARTIAL | crates/mu-server/src/store/worlds.rs:231 — "let text = NewGame {"; crates/mu-core/src/world/resolve.rs:26 — "pub const FIELD_PATHS: &[&str] = &["; crates/mu-cli/tests/world_edit.rs:141 — "assert!(read(dir.path(), "games/alpha.toml").contains("extends = \\"tinymux\\""));"; crates/mu-cli/tests/world_edit.rs:149 — "assert!(!show(dir.path(), "alpha/aria").contains("[login]"));" | The scenario A world on a new game says mu world show shows extends = "tinymux" with the source games/alpha.toml. FIELD_PATHS has no extends, so show never prints it. The file does hold it, and the test reads the file. Fix the scenario to name the file, or make show print extends. | 3 |
| An add reuses an existing game | MET | crates/mu-server/src/store/worlds.rs:297 — ""{game}: {field} is {old}, not {new}: edit the game file to change it""; crates/mu-cli/tests/world_edit.rs:219 — "exits_naming(&output, 1, &["games/alpha.toml", "port"]);"; crates/mu-cli/tests/world_edit.rs:242 — "assert_eq!(read(dir.path(), "games/alpha.toml"), game);" |  | 3 |
| An add checks the world before it writes | MET | crates/mu-server/src/store/worlds.rs:247 — "resolved(&full, id, &[&game, &character])?;"; crates/mu-server/src/store/worlds.rs:227 — ""{game}: a new game needs --type: a built-in type ({}) or a user type","; crates/mu-cli/tests/world_edit.rs:259 — "assert!(!exists(dir.path(), "games") && !exists(dir.path(), "characters"));"; crates/mu-cli/tests/world_edit.rs:287 — "assert!(!conf.exists());" |  | 3 |
| An add refuses a world that exists | MET | crates/mu-server/src/store/worlds.rs:203 — "if snapshot.get(&character).is_some() \|\| fs::symlink_metadata(root.join(&character)).is_ok() {"; crates/mu-server/src/store/worlds.rs:136 — "if self.fake_worlds.contains(id) {"; crates/mu-cli/tests/world_edit.rs:354 — "exits_naming(&output, 1, &["alpha/aria"]);"; crates/mu-cli/tests/world_edit.rs:388 — "assert!(!exists(dir.path(), "games/alpha.toml"));" |  | 3 |
| An add takes no password | MET | crates/mu-cli/src/world.rs:131 — "if let Some(secret) = &args.secret"; crates/mu-cli/src/world.rs:79 — "#[arg(long, value_name = "NAME", requires = "secret")]"; crates/mu-server/src/service.rs:368 — ""secret: the value is no secret reference of the form env:<NAME>".to_owned(),"; crates/mu-cli/tests/world_edit.rs:399 — "assert!(!stderr(&output).contains("hunter2") && !stdout(&output).contains("hunter2"));"; crates/mu-cli/tests/world_edit.rs:419 — "exits_naming(&output, 2, &["--login-name"]);" |  | 3 |
| An add writes both files or neither | MET | crates/mu-server/src/store/worlds.rs:360 — "let _ = fs::remove_file(root.join(game));"; crates/mu-cli/tests/world_edit.rs:443 — "exits_naming(&output, 1, &["characters/alpha/aria.toml"]);"; crates/mu-server/tests/store.rs:1201 — "assert!(!dir.path().join("games/beta.toml").exists());" |  | 3 |
| mu world remove deletes the character file | MET | crates/mu-server/src/store/worlds.rs:115 — "Ok(found) if !found.is_dir() => fs::remove_file(&target)"; crates/mu-cli/tests/world_edit.rs:461 — ""alpha/aria: removed\\n".to_owned(),"; crates/mu-cli/tests/world_edit.rs:482 — ""alpha/aria: removed, stays until it disconnects\\n""; crates/mu-cli/tests/world_edit.rs:526 — "(false, "columns = 72\\n".to_owned())" |  | 3 |
| A remove refuses a world that it cannot remove | MET | crates/mu-server/src/store/worlds.rs:121 — ""{shown}: no configured world has this id: {path} is not a file""; crates/mu-cli/tests/world_edit.rs:535 — "exits_naming(&output, 1, &["alpha/nobody"]);"; crates/mu-cli/tests/world_edit.rs:547 — "assert_eq!(ids(&server).await, ["alpha/aria"]);" |  | 3 |
| An add or a remove applies only its own world | MET | crates/mu-server/src/store/worlds.rs:168 — "let edit = match load.worlds().iter().find(\|world\| world.id == *id) {"; crates/mu-cli/tests/world_edit.rs:573 — "assert_eq!(ids(&server).await, ["alpha/aria", "gamma/gil"]);"; crates/mu-cli/tests/world_edit.rs:587 — "assert_eq!(ids(&server).await, ["alpha/ann", "beta/bryn"]);" |  | 3 |
| The world verbs start a server | MET | crates/mu-cli/src/client.rs:195 — "start_server(socket, &self.log, None)?;"; crates/mu-cli/tests/world_edit.rs:612 — "assert_eq!(listed, ["alpha/aria"]);" |  | 3 |
| A world call needs a configuration directory | MET | crates/mu-server/src/store/worlds.rs:142 — "WriteError::Refused("the server has no configuration directory".to_owned())"; crates/mu-server/src/store/worlds.rs:345 — "write::ensure_dir(root, &root.display().to_string()).map_err(failed)?;"; crates/mu-cli/tests/world_edit.rs:621 — "assert!(exists(&conf, "characters/alpha/aria.toml"));"; crates/mu-cli/tests/world_edit.rs:633 — "exits_naming(&output, 1, &["no configuration directory"]);" |  | 3 |
| The world verbs reach only a private socket | MET | crates/mu-cli/src/client.rs:175 — "private_dir(dir, current_uid()).map_err(\|error\| error.to_string())?;"; crates/mu-cli/tests/world_edit.rs:644 — "exits_naming(&output, 1, &[socket_dir.to_str().unwrap(), "755"]);"; crates/mu-cli/tests/world_edit.rs:645 — "assert_eq!(stdout(&output), "");" |  | 3 |
| An attached client follows an add and a remove | MET | crates/mu-server/src/store/worlds.rs:84 — ".apply_one(&mut applied, &portal, &new_world, &id)"; crates/mu-server/src/store/worlds.rs:173 — "None if !load.keeps(id) && applied.remove(id).is_some() => {"; crates/mu-server/src/store/worlds.rs:180 — "let (id, change, failure) = edit.apply(portal, new_world).await;"; crates/mu-core/src/portal.rs:243 — "self.router.changed();"; crates/mu-cli/tests/world_edit.rs:667 — ".wait_top("beta/bryn", \|top\| top.contains("beta/bryn"))"; crates/mu-cli/tests/world_edit.rs:684 — "top.contains("alpha/aria") && !top.contains("beta/bryn")" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A saved layout leaves the worlds | crates/mu-cli/tests/world_reload.rs: a_write_applies_no_world | covered | pass | 3 |
| A world write leaves the other worlds | crates/mu-cli/tests/world_reload.rs: a_world_write_leaves_the_other_worlds | covered | pass | 3 |
| A world on a new game | crates/mu-cli/tests/world_edit.rs: a_world_on_a_new_game | partial | pass | 3 |
| A world with no login | crates/mu-cli/tests/world_edit.rs: a_world_with_no_login | covered | pass | 3 |
| The new world joins the list | crates/mu-cli/tests/world_edit.rs: the_new_world_joins_the_list | covered | pass | 3 |
| A second character on a game | crates/mu-cli/tests/world_edit.rs: a_second_character_on_a_game | covered | pass | 3 |
| A game flag with the same value | crates/mu-cli/tests/world_edit.rs: a_game_flag_with_the_same_value | covered | pass | 3 |
| A game flag with another value | crates/mu-cli/tests/world_edit.rs: a_game_flag_with_another_value | covered | pass | 3 |
| A type flag with another value | crates/mu-cli/tests/world_edit.rs: a_type_flag_with_another_value | covered | pass | 3 |
| A flag that equals a value from a type | crates/mu-cli/tests/world_edit.rs: a_flag_that_equals_a_value_from_a_type | covered | pass | 3 |
| A bad port | crates/mu-cli/tests/world_edit.rs: a_bad_port_writes_nothing | covered | pass | 3 |
| A line break in the login name | crates/mu-cli/tests/world_edit.rs: a_line_break_in_the_login_name | covered | pass | 3 |
| A new game with no type | crates/mu-cli/tests/world_edit.rs: a_new_game_with_no_type_writes_nothing | covered | pass | 3 |
| A refused add makes no directory | crates/mu-cli/tests/world_edit.rs: a_refused_add_makes_no_directory | covered | pass | 3 |
| A new game with no host | crates/mu-cli/tests/world_edit.rs: a_new_game_with_no_host_writes_nothing | covered | pass | 3 |
| An unknown type | crates/mu-cli/tests/world_edit.rs: an_unknown_type_writes_nothing | covered | pass | 3 |
| A bad global file | crates/mu-cli/tests/world_edit.rs: a_bad_global_file_writes_nothing | covered | pass | 3 |
| A bad id | crates/mu-cli/tests/world_edit.rs: a_bad_id_is_a_usage_error | covered | pass | 3 |
| A character file that exists | crates/mu-cli/tests/world_edit.rs: a_character_file_that_exists_is_refused | covered | pass | 3 |
| A character file in another case | crates/mu-cli/tests/world_edit.rs: a_character_file_in_another_case_is_refused | covered | pass | 3 |
| A fake world with the id | crates/mu-cli/tests/world_edit.rs: an_add_of_a_fake_world_is_refused | covered | pass | 3 |
| A password as the secret | crates/mu-cli/tests/world_edit.rs: a_password_as_the_secret_is_not_printed | covered | pass | 3 |
| A name with no secret | crates/mu-cli/tests/world_edit.rs: a_name_with_no_secret_is_a_usage_error | covered | pass | 3 |
| A secret with no name | crates/mu-cli/tests/world_edit.rs: a_secret_with_no_name_is_a_usage_error | covered | pass | 3 |
| The secret is not read | crates/mu-cli/tests/world_edit.rs: the_secret_is_not_read | covered | pass | 3 |
| A character directory that refuses the write | crates/mu-cli/tests/world_edit.rs: a_character_directory_that_refuses_the_write | covered | pass | 3 |
| Remove a disconnected world | crates/mu-cli/tests/world_edit.rs: remove_a_disconnected_world | covered | pass | 3 |
| Remove a connected world | crates/mu-cli/tests/world_edit.rs: remove_a_connected_world | covered | pass | 3 |
| Remove the last character of a game | crates/mu-cli/tests/world_edit.rs: remove_the_last_character_of_a_game | covered | pass | 3 |
| Remove a linked character file | crates/mu-cli/tests/world_edit.rs: remove_a_linked_character_file | covered | pass | 3 |
| An unknown world | crates/mu-cli/tests/world_edit.rs: remove_an_unknown_world | covered | pass | 3 |
| A fake world | crates/mu-cli/tests/world_edit.rs: remove_a_fake_world | covered | pass | 3 |
| Another new file waits for the reload | crates/mu-cli/tests/world_edit.rs: another_new_file_waits_for_the_reload | covered | pass | 3 |
| A remove leaves the other new files | crates/mu-cli/tests/world_edit.rs: a_remove_leaves_the_other_new_files | covered | pass | 3 |
| No server listens | crates/mu-cli/tests/world_edit.rs: no_server_listens | covered | pass | 3 |
| A missing directory | crates/mu-cli/tests/world_edit.rs: a_missing_directory_is_made | covered | pass | 3 |
| No directory | crates/mu-cli/tests/world_edit.rs: no_directory_is_refused | covered | pass | 3 |
| An open socket directory | crates/mu-cli/tests/world_edit.rs: an_open_socket_directory_is_refused | covered | pass | 3 |
| A client sees a new world | crates/mu-cli/tests/world_edit.rs: a_client_sees_a_new_world | covered | pass | 3 |
| A client loses a removed world | crates/mu-cli/tests/world_edit.rs: a_client_loses_a_removed_world | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate world-add --strict`
- exit 0: `cargo nextest run -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked`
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

- verify: The open tasks 5.1 and 5.2 belong to no requirement; batch 1 raises them so that the other batches need not.
- verify: a_write_applies_no_world adds alpha/ann where the scenario names beta/bryn. Both are the good files of a new world, so the test still fails if a layout write applies worlds.
- verify: The requirement maps to D5 and I3: Store::apply_one in crates/mu-server/src/store/worlds.rs changes the applied set and the Portal only for the named id, and Store::write_locked ends with reload_locked(false), which applies no world.
- verify: unlisted-edge: an add of an id that the engine still holds because its character file was deleted by hand with no reload gets no Add edit from WorldEdit::of (crates/mu-server/src/store/worlds.rs:171), so the verb prints the written path but no `<id>: added` line, or a `changed` line when the values differ.
- verify: The open-task findings ver-1 and ver-2 do not depend on the requirements of this batch; another batch may raise the same two tasks.
- verify: Proto field AddWorldRequest.extends carries what D6 calls `type`; the behaviour matches D6.
- verify: The open-task findings ver-1 and ver-2 are not tied to a requirement, so another verify batch may raise the same two tasks; the merge can treat them as one row each.
- verify: Both client tests drive one attached client; the requirement says each attached client, and the fan-out rests on the pre-existing list counter of Portal (router.changed), which the add and the retire both reach through WorldEdit::apply.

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
| R-17 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Documentation and checks"],"- [ ] 5.1 Update `docs/src/content/docs/guides/configuration.md` with `mu world add` and `mu world remove`"] | fixed | afa7fe43ba879b0844b76dff2143b8cf0b755c7d | 3 |  | severity? should-fix 0.79 | ver-1.1: Task 5.1 is not done: the configuration guide, the decision page and architecture/model.c4 are not updated with the two verbs and calls.; ver-2.1: Task 5.1 is not done: the configuration guide, the decision page and the model of the API do not yet name mu world add and mu world remove.; ver-3.1: Task 5.1 (docs, decision page and architecture model for the two calls) is not done at head. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Documentation and checks"],"- [ ] 5.2 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`. Covers: none"] | fixed | 24a08b55ce03a148360ab9629ae44e700fa15c31 | 3 |  | severity? should-fix 0.68 | Task 5.2 is not done: no recorded run of every workspace check. |
| R-19 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Documentation and checks"],"- [ ] 5.2 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`."] | fixed | 24a08b55ce03a148360ab9629ae44e700fa15c31 | 3 |  | severity? should-fix 0.62 | ver-2.2: Task 5.2 is not done: no record shows that every check of the workspace passes at head.; ver-3.2: Task 5.2 (every check of the workspace) is not done at head. |
| R-20 | 3 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/store/worlds.rs",173] | fixed | e836c986917cb44e7f62848b5a098848407a229d | 3 |  |  | A remove of a world whose character file exists but that the engine never applied (a hand-written file not yet reloaded, or a world bad from its first reload) deletes the file and exits 0, but prints nothing: apply_one makes no edit, so the reply has no WorldChange and world_lines prints no line. |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"mu world add writes a new world"] | fixed | 4561cf5fb797d5ce6128002365d65528ec9525a3 | 3 |  |  | the requirement 'mu world add writes a new world' is PARTIAL: The scenario A world on a new game says mu world show shows extends = "tinymux" with the source games/alpha.toml. FIELD_PATHS has no extends, so show never prints it. The file does hold it, and the test reads the file. Fix the scenario to name the file, or make show print extends. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/client.rs | bbfd8b3be25dc57d4ef904992f1f95a4698c1463 |
| crates/mu-cli/src/config_verb.rs | e3c20bd4fa1aab0ce9d96d3cfdc295a4c352a12a |
| crates/mu-cli/src/world.rs | 8242c1f82fb6a094e5345e8686ca063895261dfd |
| crates/mu-cli/tests/world_edit.rs | 0441de157aa734d4ea1f3f810e6dfa4a68f2891e |
| crates/mu-cli/tests/world_reload.rs | 55afaeb24e687b977cf3d893a851453127d2b8b4 |
| crates/mu-client/src/lib.rs | c612fc208bf271f3b27edf40c46974d60cce07ad |
| crates/mu-core/src/world/mod.rs | 6c1dccf990ada89d6284abdbd5297ac075166684 |
| crates/mu-core/src/world/new_files.rs | 5ec409024638753d6c922ca810b8e75574375506 |
| crates/mu-core/src/world/snapshot.rs | 207058c53220fcdafd39c4034762d8d74752b4c6 |
| crates/mu-core/tests/world_config.rs | 0ffbc3aea94f8e6b1927ff1b199ee01cb1bc9f30 |
| crates/mu-proto/proto/mu/v1/portal.proto | f58a40c77964fa14660794eacc69673c6c34fa0d |
| crates/mu-server/src/service.rs | b187b118e1c918ed09855d6a96028ed8181a2695 |
| crates/mu-server/src/store.rs | 6108670dc3a23cfeea29adc7523ab310c0b9a8dd |
| crates/mu-server/src/store/worlds.rs | 7e8ad5415c2a43bd5343d555ecb0fd8e8ddf51cd |
| crates/mu-server/tests/store.rs | ca1ff2f7147b70e4024224481aba435b87ecdb7c |
| openspec/changes/world-add/.openspec.yaml | f3368f2656a14b25aabb7c27c0a0eddfb5808729 |
| openspec/changes/world-add/clarify.md | e6ba27dfdf3b587b8c233b88eb1bdb95397e66d3 |
| openspec/changes/world-add/design.md | d3252b61e25657a4fd81a75bd685a98f0326f37f |
| openspec/changes/world-add/proposal.md | 3de57e694f8f08f1176ae257b6f9333d5f805719 |
| openspec/changes/world-add/specs/config-store/spec.md | fba2b542ae5dfec56ab1a71232214c76598b2abf |
| openspec/changes/world-add/specs/world-editing/spec.md | 5ba2ac8ee14e2015943fc5b14f2a4c0d88d746af |
| openspec/changes/world-add/tasks.md | sha256:6f8ffa08f24e35c1a8add0a01d7b79b2089a7dd82e31f850c12fc4b3623c2533 |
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
