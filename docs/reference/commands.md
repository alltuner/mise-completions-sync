---
title: Commands
description: Every command, flag and environment variable of misecompsync.
sidebar:
  order: 1
---

```sh
misecompsync [OPTIONS] [TOOL]... [COMMAND]
```

With no command, `misecompsync` syncs completions. The tool names narrow what it syncs.

## Sync

`misecompsync [OPTIONS] [TOOL]...` writes completion files. See [How it works](/docs/reference/how-it-works/) for what happens in a sync.

- `TOOL...`: Sync only these tools, or the tools that provide these commands. Default: every installed tool with a registry entry.
- `-s`, `--shell <SHELL>`: Sync only these shells. Takes a comma-separated list of `zsh`, `bash` and `fish`. Default: all three.
- `-g`, `--global`: Only tools that the global mise config requests. Passed to `mise ls --global`.
- `-l`, `--local`: Only tools that project config files request. Passed to `mise ls --no-global`.
- `-c`, `--current`: Only tools that the loaded mise config files request. Passed to `mise ls --current`.
- `--new-only`: Only the tools that `MISE_INSTALLED_TOOLS` lists, for a mise `postinstall` hook.
- `-q`, `--quiet`: Hide progress output. Warnings and errors still go to stderr.
- `-h`, `--help`: Print help.
- `-V`, `--version`: Print the version.

`--global` and `--local` exclude each other. The three scope flags and `--new-only` do not combine with tool names. `--new-only` does not combine with the scope flags. [Choose what to sync](/docs/guides/choose-what-to-sync/) has examples.

When a tool fails, `misecompsync` prints the error to stderr and goes on with the next tool. The exit code stays 0. A failure that stops the whole run, such as a `mise` command that does not work or a registry that does not parse, prints `error: ...` and exits with code 1.

## `list`

```sh
misecompsync list
```

Prints the tools in the registry, after merging your own `registry.toml`. A companion command shows its provider, as in `uvx (provided by uv)`. The order is not sorted.

## `dir`

```sh
misecompsync dir [SHELL]
```

Prints the folder where `misecompsync` writes completions for a shell. `SHELL` is `zsh`, `bash` or `fish`. The default is `zsh`. Any other value is an error.

## `clean`

```sh
misecompsync clean
```

Removes the completion files of tools that are no longer installed or that your registry switches off. The scope flags change which tools count as installed, so use them with care. See [Remove stale files](/docs/guides/choose-what-to-sync/#remove-stale-files).

## `export`

```sh
misecompsync export --mise-config
```

Prints a `[completions]` table for your mise config, for installed tools that mise does not complete by itself, such as tools you install with an explicit backend (`aqua:...`, `github:...`). It needs mise 2026.12.20 or newer, and the table needs `experimental = true` in mise. You paste the output into your config yourself. [Move to mise's own completions](/docs/guides/move-to-mises-own-completions/) has the steps.

Each key is a command. Its value is one of three forms:

- `run` and `shells`: mise runs the command and reads the script it prints. `{shell}` stands for the shell name.
- `run`, `env` and `shells`: the same, with environment variables set for that command. A registry command that starts with `env NAME=value` or `NAME=value` takes this form.
- `files`: a path for each shell to a completion file that the tool ships, relative to the folder of its executable. `export` finds the file in the install folder of the version mise lists. It leaves the shell out when it does not find the file, or when the path holds the version number.

A command that mise already completes is left out. `misecompsync` asks mise with your own `[completions]` set aside, so a second run after you paste the table prints the same table. A command that mise cannot run, such as one that uses a pipe or needs a second program, becomes a one-line comment with the reason. Put the scope flags before the command: `misecompsync --global export --mise-config`.

## `completion`

```sh
misecompsync completion <SHELL>
```

Prints completions for `misecompsync` itself. `SHELL` is `bash`, `elvish`, `fish`, `powershell` or `zsh`.

## Environment variables

- `XDG_DATA_HOME`: the base for the completion folders and for your own registry. Default: `~/.local/share`.
- `MISE_COMPLETIONS_SYNC_HOME`: replaces `$XDG_DATA_HOME/mise-completions` as the base folder.
- `MISE_COMPLETIONS_SYNC_ZSH_DIR`: the folder for Zsh files. It wins over the base folder.
- `MISE_COMPLETIONS_SYNC_BASH_DIR`: the folder for Bash files. It wins over the base folder.
- `MISE_COMPLETIONS_SYNC_FISH_DIR`: the folder for Fish files. It wins over the base folder.
- `MISE_INSTALLED_TOOLS`: set by mise in a `postinstall` hook. `--new-only` reads it.

## Files

- `${XDG_DATA_HOME:-$HOME/.local/share}/mise-completions/<shell>/`: the default output folders.
- `${XDG_DATA_HOME:-$HOME/.local/share}/mise-completions-sync/registry.toml`: your own registry.
- `registry.toml` next to the executable: your own registry. It wins over the one above.
