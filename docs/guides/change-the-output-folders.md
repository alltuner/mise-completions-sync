---
title: Change the output folders
description: Write completion files to other folders, for all shells or for one shell.
sidebar:
  order: 3
---

By default, `misecompsync` writes to `$XDG_DATA_HOME/mise-completions/<shell>`. When `XDG_DATA_HOME` is not set, the folder is `~/.local/share/mise-completions/<shell>`. This holds on macOS too. `misecompsync` creates a folder that does not exist.

Two kinds of environment variable change the folders. Set them in your shell startup file, so every run and every mise hook sees them.

## Change the base folder

`MISE_COMPLETIONS_SYNC_HOME` replaces `$XDG_DATA_HOME/mise-completions`. Each shell still gets its own subfolder.

```sh
export MISE_COMPLETIONS_SYNC_HOME="$XDG_DATA_HOME/custom-vendor-completions"
```

## Change the folder of one shell

`MISE_COMPLETIONS_SYNC_ZSH_DIR`, `MISE_COMPLETIONS_SYNC_BASH_DIR` and `MISE_COMPLETIONS_SYNC_FISH_DIR` set the folder for one shell. They win over `MISE_COMPLETIONS_SYNC_HOME`. Use them to write into a folder that your shell already searches.

```sh
export MISE_COMPLETIONS_SYNC_BASH_DIR="$XDG_DATA_HOME/bash-completion/completions"
export MISE_COMPLETIONS_SYNC_ZSH_DIR="$XDG_DATA_HOME/zsh/site-functions"
export MISE_COMPLETIONS_SYNC_FISH_DIR="$HOME/.config/fish/completions"
```

## Find the folder

`misecompsync dir` prints the folder for a shell. The default shell is `zsh`.

```sh
misecompsync dir fish
```

Update your shell setup to match the new folders. See [Getting started](/docs/getting-started/#add-the-completion-folder-to-your-shell).

:::note[Registry folder]
These variables move only the completion files. The folder that holds your own `registry.toml` follows `XDG_DATA_HOME` and does not change with them.
:::
