---
title: Registry format
description: The fields of registry.toml, for the built-in registry and for your own.
sidebar:
  order: 2
---

The built-in registry is `registry.toml` in the repository. The binary embeds it. Your own `registry.toml` has the same format and merges on top. See [Add your own tools](/docs/guides/add-your-own-tools/).

## File layout

The examples on this page list one or two shells to stay short. An entry lists every shell its tool supports.

```toml
schema_version = 1

[patterns]
standard = { zsh = "{} completion zsh", bash = "{} completion bash" }

[tools]
kubectl = "standard"
```

- `schema_version` is required. The only value is `1`. A file without it, or with another value, is an error.
- `[patterns]` holds command templates. `{}` stands for the tool name.
- `[tools]` maps a tool name to an entry. The name is the mise tool name, without a backend prefix.

## Entry forms

A tool entry takes one of three forms.

- A pattern name, as in `kubectl = "standard"`. Use the commands of that pattern, with `{}` replaced by the tool name.
- A table, as in `pnpm = { zsh = "pnpm completion zsh" }`. Spell out the command for each shell. A missing shell means the tool does not support it.
- `false`, as in `usage = false`. Switch off a built-in entry. Use it in your own registry.

## Fields of a table

- `zsh`, `bash`, `fish` (string): The command that prints the completion script for that shell. With `bundled = true`, the file name to look for.
- `completion_name` (string): The name the files are written under. Use it when the mise tool name is not the command a user types.
- `requires` (string): Another mise tool that must be on `PATH` while the command runs.
- `provided_by` (string): The mise tool that installs this command. Only a table entry has it.
- `bundled` (boolean): The tool ships its completion files and has no command that prints them.

A pattern is a table too, so it can hold `requires` and `bundled`. Every tool that uses the pattern then inherits them.

### `completion_name`

A shell loads a file only when its name matches the command a user types. The mise tool `television` installs the command `tv`:

```toml
television = { completion_name = "tv", zsh = "tv init zsh" }
```

Two entries can share one `completion_name`. `rg` and `ripgrep` do, because both mise names reach the same binary. They write the same file, and `clean` keeps it while either tool is installed.

### `requires`

Some tools run a second program to print completions. `fnox` renders them through `usage`:

```toml
fnox = { requires = "usage", zsh = "fnox completion zsh" }
```

The helper joins the same `mise x` command. mise installs it when it is missing.

### `provided_by`

A mise tool can install more than one command. `uv` installs `uvx`:

```toml
uvx = { provided_by = "uv", zsh = "uvx --generate-shell-completion zsh" }
```

A sync writes the file of `uvx` whenever `uv` is installed. `misecompsync uv` syncs both. `misecompsync uvx` syncs only `uvx`. The link is one hop deep, and a pattern name cannot carry it.

### `bundled`

Some tools have no completion command and ship the files in their download. Set `bundled = true` and give each shell the file name:

```toml
hyperfine = { bundled = true, zsh = "_hyperfine", bash = "hyperfine.bash" }
```

`misecompsync` searches for the file by name below the folder that `mise where <tool>` prints. The folder name holds the version and platform, such as `hyperfine-v1.20.0-x86_64-apple-darwin/autocomplete`, so it cannot be written in advance. The shallowest match wins. A bundled entry runs no command. The file is copied.

## Merge rules

- Your entries replace built-in entries with the same name. Other built-in entries stay.
- Patterns merge the same way, by name, before any entry resolves.
- A name set to `false` moves the built-in entry to the switched-off list. Sync skips it and `clean` removes its files.
- A name set to `true` is an error.
