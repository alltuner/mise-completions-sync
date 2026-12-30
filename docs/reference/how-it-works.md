---
title: How it works
description: What a sync does, step by step, and how it names the files it writes.
sidebar:
  order: 3
---

## A sync

1. **Find the installed tools.** `misecompsync` runs `mise ls --installed --json`, with any scope flag you gave. With `--new-only` it reads `MISE_INSTALLED_TOOLS` instead.
2. **Match them against the registry.** A tool installed under a backend prefix, such as `aqua:reteps/dockerfmt`, matches on its short name, `dockerfmt`. When a bare tool and a prefixed one share a short name, the bare one wins. A tool whose entry has `provided_by` matches when its provider is installed.
3. **Run the completion command.** For each tool and shell, it runs the registry command through `mise x <tool> -- <command>`. The command resolves against the version that mise installed, not against whatever is on your `PATH`. An entry with `requires` adds the helper to the same `mise x`. A bundled entry runs nothing and copies a file from the install folder.
4. **Write the file.** The output goes to the shell's folder. A command that exits with 0 but prints nothing is an error, and no file is written. A zsh file gets a short snippet at the end. Some tools print a script that is meant to be sourced, and zsh autoloads it from `fpath` instead. The snippet calls the completer that the script defines, so the first Tab completes. A bundled file is copied as it is.

When a command writes to stderr and still succeeds, the lines print with the tool name in front. mise reports an on-demand install of a `requires` tool this way.

## File names

Each tool gets one file for each shell.

| Shell | File name | Example |
|---|---|---|
| Zsh | `_<name>` | `_kubectl` |
| Bash | `<name>` | `kubectl` |
| Fish | `<name>.fish` | `kubectl.fish` |

`<name>` is the tool's `completion_name`, or its registry name when there is none. Bash files have no extension.

The default folder is `$XDG_DATA_HOME/mise-completions/<shell>`. See [Change the output folders](/docs/guides/change-the-output-folders/).

## Companion commands

An entry with `provided_by` follows its provider. A full sync writes its file whenever the provider is installed. `misecompsync uv` syncs the commands that `uv` provides. `misecompsync uvx` syncs only `uvx`.

## What `clean` does

`clean` reads the files in each shell folder and works out the registry name behind each file. It removes a file when no enabled entry that writes it has an installed tool, and when an entry you switched off wrote it. It never removes a file that no registry entry, enabled or switched off, accounts for.
