---
title: Build and test
description: The commands that build and test the project.
sidebar:
  order: 1
---

The project uses [`mise`](https://mise.jdx.dev) for its tools and its tasks. The file `mise.toml` in the root is the only list of both. `mise` is the supported way to get Node, `pnpm` and the other tools.

Rust is the one exception. The file `rust-toolchain.toml` states the Rust release, and `mise` reads it.

## Set up

Run this command in the root of the repository:

```sh
mise install
```

To run the checks before each commit and each push, install the git hooks once:

```sh
hk install --mise
```

## Commit messages

A commit message follows the [Conventional Commits](https://www.conventionalcommits.org) format, for example `fix: handle the empty verb`. The `commit-msg` hook refuses another message. CI checks the title of each pull request in the same way, because the title becomes the commit message on `main`.

## Check the Rust workspace

```sh
mise run check
```

This task runs the formatting check, the lints, the tests, the documentation build and the dependency policy. To see each task and its command, run `mise tasks`.

The build writes the binary to `target/debug/mu`.

## Check the documentation site

```sh
mise run docs:check
```

This task installs the packages of the site, reports errors in the architecture model and builds the site into `docs/dist/`. To read the site while you edit, run `pnpm dev` in `docs/`.

## Test against real games

The live tests connect the telnet engine to real TinyMUX, AresMUSH and Evennia games in containers. They need a running Docker engine, so `mise run check` does not run them. To run them, start Docker and run this command:

```sh
mise run test:games
```

Each test builds the image of its game from `crates/mu-server/tests/games/`. The first build of an image takes several minutes, and Docker keeps the layers for the next run. A test fails if Docker is not running.

The workflow `.github/workflows/games.yml` runs the same task on Linux. It runs for a pull request that changes a game image, the telnet engine, the Lua host, the world types or the code that finds the names of players. It also runs every Monday, and when you start it by hand. The rules for `main` do not require it.

Renovate reads the `tests/` directories, so it updates the pins in the game images. If a test fixture holds a package manifest, add its path to `ignorePaths` in `renovate.json`.

## What the tests cover

The project tests what it owns: its code, its configuration and its requirements. A test does not prove that a tool works. For example, a test makes sure that the `lint` task turns each warning into an error. No test proves that Clippy finds a defect.

## Continuous integration

The workflow `.github/workflows/ci.yml` runs the same tasks on each pull request. Each step of the workflow is one `mise` task, and the workflow states no command and no tool release itself.

## Rules for the main branch

The file `.github/rulesets/main.json` holds the rules for the `main` branch. A change needs a pull request, and the check `ci-ok` must pass.

To change the rules, change the file first. Then apply it to the repository. The command needs the id of the ruleset, which the first command prints:

```sh
gh api repos/seanb4t/mu-portal/rulesets
gh api --method PUT repos/seanb4t/mu-portal/rulesets/<id> --input .github/rulesets/main.json
```
