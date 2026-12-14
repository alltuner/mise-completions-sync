---
title: Choose what to sync
description: Sync some tools or some shells, limit the sync to a mise config scope, and remove stale files.
sidebar:
  order: 2
---

By default, `misecompsync` syncs every installed tool that has a registry entry, for Zsh, Bash and Fish.

## Pick shells

`--shell` (or `-s`) takes one shell or a comma-separated list.

```sh
misecompsync --shell zsh
misecompsync --shell zsh,fish
```

## Pick tools

Name the tools after the command.

```sh
misecompsync kubectl helm
```

:::caution[Naming a tool that is not installed installs it]
`misecompsync` runs each completion command through `mise x`. For a tool that mise has not installed, `mise x` installs it first.
:::

## Companion commands

Some mise tools install more than one command. Naming the tool syncs every command it provides. `misecompsync uv` syncs `uv` and `uvx`, and `misecompsync trash-cli` syncs `trash`, `trash-put` and the others.

Naming a companion command syncs only that command. `misecompsync uvx` leaves `uv` alone.

A full sync and `--new-only` work the same way: a companion command is included whenever the tool that provides it is installed.

`trash-cli` prints completions only when you install it with its `completion` extra:

```sh
mise use -g "pipx:trash-cli[extras=completion]"
```

## Limit the sync to a config scope

These flags narrow the list of installed tools. `misecompsync` passes them to `mise ls`.

- `--global`, `-g`: Tools that the global mise config requests.
- `--local`, `-l`: Tools that project config files request (`mise ls --local`).
- `--current`, `-c`: Tools that the loaded mise config files request, not every version you ever installed.

`--global` and `--local` exclude each other, as they do in `mise ls`. `--current` combines with either one. None of the three combines with tool names or `--new-only`.

mise lists `mise ls --local` as a deprecated alias for `--no-global`, to be removed in mise 2027.7.0. `misecompsync --local` passes the flag through, so it stops working when mise removes it.

## Remove stale files

`misecompsync clean` removes the completion files of tools that are no longer installed, and of entries you switched off in your own registry. It never touches a file that the registry does not know.

```sh
misecompsync clean
```

:::danger[Scope flags change what clean removes]
The scope flags apply to `clean`. `misecompsync --global clean` removes the files of every tool that is not in your global config. That includes tools you installed in a project, when both use the same output folders.
:::

Two registry entries can write the same file. `rg` and `ripgrep` both write `rg`. `clean` keeps that file while either tool is installed.
