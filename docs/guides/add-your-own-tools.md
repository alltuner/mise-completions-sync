---
title: Add your own tools
description: Add a tool, change a built-in entry or switch one off with a registry.toml of your own.
sidebar:
  order: 4
---

The list of supported tools is built into the binary. You do not have to wait for a release to change it. Put a `registry.toml` in one of these places, and `misecompsync` lays it on top of the built-in registry:

1. The folder of the `misecompsync` executable.
2. `${XDG_DATA_HOME:-$HOME/.local/share}/mise-completions-sync/registry.toml`.

Only one file applies. The executable's folder wins.

## An example

```toml title="registry.toml"
schema_version = 1

[tools]
# A tool the built-in registry does not cover
graphite-cli = { zsh = "gt completion zsh", bash = "gt completion bash" }

# A built-in pattern, used by your own entry
mytool = "standard"

# Replace a built-in entry
yq = { zsh = "yq shell-completion zsh" }

# Switch a built-in entry off
usage = false
```

`schema_version` is required, and its value is `1`.

Your entries merge with the built-in ones. Tools you do not mention keep working.

## Rules

- Merging happens before patterns resolve. Your entries can use the built-in patterns. If you redefine a pattern, the change reaches every tool that uses it.
- `usage = false` switches an entry off. Sync skips it, and `misecompsync clean` removes the files it wrote before, even while the tool stays installed. Only `false` is valid. `true` is an error, because there is nothing for it to switch on.
- Switching off a tool does not switch off its companion commands. With `uv = false`, `uvx` still syncs while `uv` is installed.
- `misecompsync list` shows the merged registry.

[Registry format](/docs/reference/registry-format/) describes every field an entry can have.

If your entry helps other people, open a pull request. [CONTRIBUTING](https://github.com/alltuner/mise-completions-sync/blob/main/CONTRIBUTING.md) explains how.
