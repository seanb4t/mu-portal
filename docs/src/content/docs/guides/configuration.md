---
title: The configuration files
description: Configure the worlds with TOML files, and see the result with mu world.
sidebar:
  order: 2
---

This guide shows how to configure your worlds. A world is one character on one game. The configuration is a directory of TOML files. `mu server` reads it at the start, and `mu world` shows what it holds. The server owns the configuration, so `mu client` reads no file of it.

## Where the directory is

`mu server`, `mu world list`, `mu world show` and `mu world match` find the directory in this order:

1. The flag `--config <dir>`.
2. The variable `MU_CONFIG`.
3. `$XDG_CONFIG_HOME/mu`.
4. `$HOME/.config/mu`.

`mu` skips a variable that is empty. It also skips an `XDG_CONFIG_HOME` or a `HOME` that is not an absolute path.

If the directory does not exist, there are no configured worlds.

If `mu client`, `mu world add`, `mu world remove` or `mu world forget-certificate` starts a server, that server finds the directory by the same rule, from the environment of the command. `mu world add` and `mu world remove` take no `--config`: they write the directory of the server.

The directory can also hold `server.toml`, the configuration of the server, and the directory `clients/`, the configuration of the clients. Neither makes a world. The guide [The server file and telemetry](/guides/telemetry/) describes `server.toml`. The guide [The client configuration](/guides/client/) describes the layers in `clients/`. Those layers hold the fields `layout`, `[tabs]`, `[statusline]` and `[world-layouts]`, and the guide [The layout of the client](/guides/layouts/) describes the layout files in `clients/layouts/`.

## The layout

The directory holds four kinds of files:

| File | What it configures |
|---|---|
| `global.toml` | Defaults for every world |
| `types/<name>.toml` | Defaults that several games share |
| `games/<game>.toml` | One game: the host, the port and the type |
| `characters/<game>/<character>.toml` | One world: a character on the game |

Each character file makes one world. Its id is `<game>/<character>`. A name holds 1 to 64 characters of `a` to `z`, `0` to `9` and `-`, and starts with a letter. Any other file that ends in `.toml` is an error. The exceptions are `server.toml` at the top of the directory and the files in `clients/`. If the file system ignores case, the same name in another case is that file too. A file `client.toml` at the top of the directory is an error. The error tells you to move its content to `clients/global.toml`.

This example configures the world `alpha/aria`:

```toml
# games/alpha.toml
extends = "tinymux"
host = "mux.example.org"
port = 4201
```

```toml
# characters/alpha/aria.toml
[login]
name = "Aria"
secret = "env:ARIA_PW"
```

## The fields

| Field | Meaning |
|---|---|
| `host`, `port`, `tls` | The place to connect |
| `autoconnect` | Whether the world connects at the start of the server |
| `charset` | The text encoding, `utf-8` or `iso-8859-1` |
| `line_break` | The text that the game reads as a line break inside one command, such as `%r` |
| `columns`, `rows` | The size of the window that the game sees |
| `login.template` | The login line, with `{login}` and `{password}` in it |
| `login.name` | The login name |
| `login.secret` | A reference to the password, such as `env:ARIA_PW` |
| `keepalive.mode`, `keepalive.command`, `keepalive.seconds` | When to send a line that keeps the connection open, the line, and its seconds |
| `reconnect.mode`, `reconnect.initial`, `reconnect.max`, `reconnect.attempts` | Whether the world connects again after a drop, and how long it waits |
| `rules`, `scripts` | Entries, each with an `id` |
| `disable` | The ids of inherited rules and scripts to remove |

A password is never a value in a file. `login.secret` names a place that holds it. Each world must set a host and a port. `login.name` and `login.secret` go together. A world with neither of them logs in by hand.

## Connect, keepalive and reconnect

Each of these fields has a default and a range:

| Field | Default | Range |
|---|---|---|
| `autoconnect` | `false` | `true` or `false` |
| `keepalive.mode` | `"idle"` | `"idle"`, `"interval"` or `"off"` |
| `keepalive.seconds` | none | 1 to 86400 |
| `reconnect.mode` | `"backoff"` | `"backoff"` or `"off"` |
| `reconnect.initial` | `1` | 1 to 3600 |
| `reconnect.max` | `60` | 1 to 86400 |
| `reconnect.attempts` | `30` | 0 to 10000 |

If no file sets one of these fields, `mu world show` names the source `default` for it.

A world with `autoconnect = true` connects at the start of the server. After `mu server restart`, each world is up or down as it was before. Any other world waits for a client to ask it to connect.

A world with `tls = false` connects over plain TCP. The login line then goes to the game with no encryption, so a host on the network path can read the password. A world with `tls = true` connects over TLS, which the next section describes. A wrong `host` or `port` sends the line to another service. Use a password for the game that you use nowhere else.

The keepalive sends `keepalive.command` to the game. In the mode `"idle"`, the server sends it after `keepalive.seconds` with no write to the game. In the mode `"interval"`, the server sends it every `keepalive.seconds`. In the mode `"off"`, the server sends nothing. Unless the mode is `"off"`, a world that sets the command or the seconds must set both. A world that sets neither has no keepalive.

After a drop that the player did not ask for, the world connects again. The first wait is `reconnect.initial` seconds. Each next wait is twice as long, up to `reconnect.max` seconds. The server adds a random extra time of at most 20% of the wait. `reconnect.initial` must not be greater than `reconnect.max`.

An attempt fails unless its connection stays up for `reconnect.max` seconds. After `reconnect.attempts` failed attempts in a row, the world stops. With `reconnect.attempts = 0`, the world never stops. With `reconnect.mode = "off"`, the world does not connect again.

This game connects at the start of the server. It sends the keepalive line of `tinymux` every 60 seconds. Between two attempts, it waits from 5 to 300 seconds, with no limit on the attempts:

```toml
# games/alpha.toml
extends = "tinymux"
host = "mux.example.org"
port = 4201
autoconnect = true

[keepalive]
mode = "interval"

[reconnect]
initial = 5
max = 300
attempts = 0
```

## TLS and the pins

A world with `tls = true` connects with TLS 1.2 or TLS 1.3. If the `host` is a DNS name, the handshake sends it to the game. The certificate of the game must be for the `host` of the world.

The server trusts the roots of the system first. A certificate from a public authority, or from an authority that you installed on the machine, connects with no more step. The server then marks the `host:port` as trusted by the roots. If the game later shows a certificate that the roots refuse, the server refuses it, and does not pin it. So after that connect, a host on the network path cannot put its own certificate in place of the certificate of the game. The first connect has no such protection. To protect it, add the line `"<host>:<port>" = "roots"` under `[pins]` in the pins file before the first connect.

Many games show a certificate that signs itself, or one that expired. The roots refuse such a certificate. At the first connect to its `host:port`, the server then pins the certificate. A pin is the SHA-256 fingerprint of the certificate, which the server keeps. The world records a line such as this one before its connect event:

```text
pinned the certificate of mux.example.org:4201: SHA-256 3F:9A:…:C2
```

To compare the fingerprint with the one that the owner of the game gives, run `openssl x509 -fingerprint -sha256` on the certificate. At each later connect, the game must show the pinned certificate, or a certificate that the roots accept. The mark `roots` then replaces the pin. The worlds of one game on one `host` and `port` share one pin.

The server refuses a certificate for another name, a revoked certificate, and a certificate that differs from its pin. It also refuses a certificate that the roots refuse, for a game that the roots trusted before. A refused certificate ends the connect, and the world does not connect again by itself. The text of the disconnect event names the cause.

The pins are in the file `certificates.toml`, in the directory `mu` under `XDG_DATA_HOME`. If `XDG_DATA_HOME` is not set, empty or relative, the directory is `~/.local/share/mu`. The server creates the file at the first pin. If the file does not parse, a connect that needs a pin fails, and the server does not write over the file.

If the game changed its certificate, and you trust the new one, remove the pin or the mark:

```bash
mu world forget-certificate alpha/aria
```

The command prints `alpha/aria: forgot the certificate of mux.example.org:4201`. The next connect pins the new certificate. If the server has no pin for the game, the command says so and exits with status 0. A world with `tls = false` has no certificate, so the command fails for it.

## The layers

The files of one world merge in this order, from first to last:

1. `global.toml`.
2. The types, from the most general to the type that the game names.
3. The game.
4. The character.

A field takes its value from the last file that sets it. A table, such as `login`, merges field by field. Thus the game can set the login template and the character can set the name.

## Types and extends

A game must name its type with `extends`. A type in `types/` names its parent with `extends` too. The chain ends at a built-in type or at a type in `types/` with no `extends`. A built-in type sets only the quirks of its server, for example the encoding, the login template, the keepalive and the line break. It does not set a preference such as `columns`, so a value in `global.toml` reaches each world.

The built-in types are:

| Type | Line break | Notes |
|---|---|---|
| `tinymux` | `%r` | |
| `pennmush` | `%r` | Extends `tinymux`. |
| `rhostmush` | `%r` | Extends `tinymux`, with the keepalive line `idle`. |
| `aresmush` | `%r` | |
| `evennia` | `\|/` | |

The types `pennmush` and `rhostmush` come from the documentation of those servers. No live game checked them. If a game differs, set the field in its game file.

## The line break of a world

A pose can have several lines. The server sends it to the game as one command, and writes the `line_break` of the world in place of each line break. A built-in type sets the value for its server. A game file or a type in `types/` can set another value of 1 to 16 characters:

```toml
# games/alpha.toml
line_break = "%r%t"
```

A world with no `line_break` refuses a text of several lines. That is a world whose type chain ends at a type in `types/` that sets none.

A file in `types/` cannot have the name of a built-in type. A loop in the chain is an error. The global file and the character files cannot use `extends`.

## Rules, scripts and disable

Rules and scripts do not replace each other. Each layer adds its entries to the entries of the layers before it. An entry with the id of an inherited entry replaces that entry in its place. To remove an inherited entry, put its id in `disable`:

```toml
# characters/alpha/aria.toml
disable = ["hl-ooc"]
```

An id in `disable` must name an inherited entry. A rule and a script cannot have the same id.

## Line rules

A line rule sends a line from the game to one or more streams. A stream is a named set of lines, and an output of the layout of the client shows the streams that it names. A line that no rule sends elsewhere is in the stream `main`.

```toml
# global.toml
[[rules]]
id = "chan"
pattern = '^\[([\w-]+)\] '
stream = "chan-$1"
```

A rule has a match part and actions:

| Field | What it does |
|---|---|
| `pattern` | A regular expression. A line that it matches gets the actions |
| `stream` | The action: a name, or a list of 1 to 8 names, for the streams of the line |
| `until` | A regular expression that ends a capture of several lines |
| `lines` | The most lines of a capture, the first included: 1 to 1000. The default is 100. A rule with `lines` must have `until` |

A rule with no `stream` does nothing, and mu checks only its id. A rule with `stream` must have `pattern`, and another field in it is an error.

The rules run on each line from the game, after the scripts, in their merged order. The first rule whose `pattern` matches applies, and no later rule runs on that line. The server matches only the lines from the game. A prompt, a line that the player sends and a notice of the server are always in `main`.

A pattern has the full syntax of fancy-regex: named groups, lookahead, lookbehind, back-references and flags such as `(?i)`. Case counts unless a flag says otherwise. A pattern sees the text of the line without its color codes, as the screen shows it, and with the password of the world masked. If a match takes too many steps, it stops and counts as no match. The next rule then runs, and the server records one script error that names the rule.

### Names from the match

An entry of `stream` with `$` is a template. `$1` is the text of group 1, `$name` and `${name}` are the text of a named group, and `$$` is one `$`. A group that did not take part in the match gives an empty text. Write `${1}a` for group 1 and then `a`, because the longest name wins in `$1a`.

A stream name has 1 to 32 characters from `a` to `z`, `0` to `9` and `-`, and starts with a letter. It cannot be a word of the layout sentences, such as `with` or `showing`. mu turns each upper-case letter of a name to lower case, so `chan-$1` gives `chan-public` for `[Public]`. A prefix such as `chan-` keeps the names of one rule together, and an output can show all of them with `showing chan-*`.

If a template gives a name that is not valid, such as `chan-role play`, the line goes to `main`. The name `notices` from a template is also bad, because only the client writes that stream. The server records one script error that names the rule and the name. It records no other such error for that rule until the world connects again.

### Captures of several lines

If a rule has `until`, the line that matches `pattern` starts a capture. Each later line from the game gets the same streams, and no other rule runs. The first later line that matches `until` is in the capture and ends it. The line that starts a capture does not end it. A capture also ends when it holds `lines` lines, and when the world disconnects.

```toml
# global.toml
[[rules]]
id = "who"
pattern = '^Player Name'
until = 'players are connected\.$'
stream = "who"
```

### Try the rules

`mu world match` reads lines from stdin as lines from the game of one world. For each line, it prints the streams with commas between them, a tab, and the line. It prints each script error on stderr. It needs no server.

```text
$ printf '[Public] hi\nBob says, "hi"\n' | mu world match alpha/aria
chan-public	[Public] hi
main	Bob says, "hi"
```

## See the result

To list the configured worlds, run:

```bash
mu world list
```

To see one world after the merge, run:

```bash
mu world show alpha/aria
```

The output is TOML. A comment after each field names the file that set it, or `default`. A comment above each rule and script names its file. `mu world show` does not read the password.

If a file has an error, `mu world list`, `mu world show` and `mu server` print the file, the field and the problem, and stop with the exit status 1.

## Add and remove a world

To add a world, run `mu world add` with its id. For a new game, give the host, the port and the type:

```bash
mu world add alpha/aria --host mux.example.org --port 4201 --type tinymux --login-name Aria --secret env:ARIA_PW
```

The server checks the new world with every check of `mu world list` before it writes. Then it writes `games/alpha.toml` and `characters/alpha/aria.toml`, and applies the new world at once. The command prints each path that it wrote, then `alpha/aria: added`. If a check fails, the server writes no file, and the command prints the file and the field and exits with status 1. The add never writes over a file that is there.

If the game file exists, the add does not change it, and a second character needs no game flag. If you give a game flag, it must equal the value that the world already gets. To change a value of a game, edit its file.

`--tls` turns on TLS for a new game, and `--tls=false` turns it off. `--login-name` and `--secret` go together. `--secret` takes only a secret reference such as `env:ARIA_PW`, never the password. A world with neither of them logs in by hand.

To remove a world, run:

```bash
mu world remove alpha/aria
```

The server deletes `characters/alpha/aria.toml`, and keeps the game file. If the character file is a link, the server deletes the link and keeps the file that it names. The command prints a line of the table of the next section.

If nothing listens on the socket, both commands start a server, as `mu client` does. An add or a remove applies only its own world. A change of another file waits for `mu config reload`. Neither command can add or remove a fake world. If the files changed but the server cannot apply the world, the command writes the notice to stderr and exits with status 1.

## A change while the server runs

To make the server apply a change of its worlds, run:

```bash
mu config reload
```

The command applies the client layers and the worlds. It prints one line on stdout for each world that it changed:

| Line | What happened |
|---|---|
| `<id>: added` | The world is new. With `autoconnect = true`, it connects. Otherwise it waits for a client to ask it to connect |
| `<id>: changed, applies at the next connect` | The world keeps its open session. The new values apply at its next connect, which you ask for or which the reconnect makes |
| `<id>: removed` | The character file is gone, and the world left the list. A connect or a wait of it stopped |
| `<id>: removed, stays until it disconnects` | The character file is gone, and the world is connected. It does not reconnect, and it leaves the list when it disconnects |

A world with the same values gets no line. A value that moves to another file of the same world is no change.

A reload never closes a session. It connects a disconnected world only when a new world sets `autoconnect = true`, or when a change turns `autoconnect` from off to on. So a world that you disconnected by hand stays disconnected.

If a file of a world is bad, the world keeps its last good values. The server adds no new world that takes values from that file. The other worlds apply. A bad `global.toml` holds back each world. A file or a directory that the server cannot read removes no world. The command writes one line to stderr for each bad file and exits with status 1. Each client shows a notice for each bad world file, until a reload finds the file good. If a world that the reload connects refuses the connect, for example because its secret is missing, the command writes a line to stderr that names the world. That line does not change the exit status.

A reload does not change a fake world. If a new world has the id of a fake world, the server ignores it, and the command says so.

A save of a layout does not apply a change of a world. Only `mu config reload`, `mu world add` and `mu world remove` do, and the last two apply only their own world.

The server reads `server.toml` once, at its start. If that file changed, `mu config reload` prints a line that says that the change applies at the restart of the server. To apply it, run `mu server restart`. A restart does not apply a changed `autoconnect`, as [The server process](/guides/server/) tells.
