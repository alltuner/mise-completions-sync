---
title: Sync on every install
description: Add a mise hook so each new tool gets its completions without a manual sync.
sidebar:
  order: 1
---

mise runs a `postinstall` hook after it installs a tool. Point the hook at `misecompsync`, and each new install gets its completion files.

## Add the hook

Add a `[hooks]` table to your global mise config.

```toml title="~/.config/mise/config.toml"
[hooks]
postinstall = "misecompsync --new-only --quiet"
```

Two flags keep the hook fast and quiet:

- `--new-only` syncs only the tools that mise just installed or updated. mise passes them in the `MISE_INSTALLED_TOOLS` environment variable. Without the flag, the hook syncs every installed tool after each install.
- `--quiet` (or `-q`) hides the line for each file. Warnings and errors still print.

`--new-only` does not combine with tool names or with `--global`, `--local` and `--current`.

## Check that it works

Install a tool that has a registry entry:

```sh
mise use -g bat
```

mise prints the install, and the hook writes the completion files. Run `misecompsync dir zsh` to see the folder.

:::note[Removing tools]
The hook does not remove anything. When you uninstall a tool, run `misecompsync clean` to remove its files. See [Choose what to sync](/docs/guides/choose-what-to-sync/#remove-stale-files).
:::
