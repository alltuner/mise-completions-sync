---
title: Move to mise's own completions
description: Let mise load the completions of your tools, with the steps to move over from misecompsync and the cases where to keep it.
sidebar:
  order: 5
---

mise can now complete your tools by itself. This guide shows who should move to mise's own completions, the steps to do it, and who should keep `misecompsync` for now. `misecompsync` stays maintained while it covers cases that mise does not.

mise's completions come in two parts:

- Since 2026.9.2, a tool from the `packslip:` backend can ship its completions, and mise loads them in a shell that runs `mise activate`.
- Since 2026.12.9, mise completes tools from any backend. This part is experimental: it needs `experimental = true`. mise knows the completion command of many tools by their registry shorthand. For any other command, you write the command in a `[completions]` table in your mise config.

mise's pages on this are [Completions](https://mise.jdx.dev/dev-tools/packslip-resources.html#completions), [Completions from the registry](https://mise.jdx.dev/dev-tools/packslip-resources.html#registry-completions) and [Declared completions](https://mise.jdx.dev/dev-tools/packslip-resources.html#declared-completions).

## Who should move

Move when all of these are true:

- Your shell runs `mise activate`. mise loads a tool's completion only when you press Tab, and only for the version that is active in your current folder.
- You accept an experimental mise feature. Registry completions and `[completions]` entries stop working when `experimental` is off.
- You can run mise 2026.12.20 or newer on every machine that reads your mise config.

Moving costs one line of config for each tool that mise does not complete by shorthand. `misecompsync export --mise-config` writes those lines for you.

## Move

1. **Update mise.** Run `mise --version`. If it is older than 2026.12.20, update it with the tool you installed it with, or with `mise self-update`. mise 2026.12.20 added the `files` entries that `export` can write. An older mise rejects the whole config when it contains a key it does not know. If you share your mise config between machines, update mise on all of them first.

2. **Activate mise in your shell.** Follow mise's [shell setup](https://mise.jdx.dev/shell-setup.html) if `mise activate` is not in your shell's startup file yet.

3. **Turn on the experimental setting.**

   ```sh
   mise settings experimental=true
   ```

   This writes `experimental = true` to your global mise config. See [`experimental`](https://mise.jdx.dev/configuration/settings.html#experimental) in mise's settings.

4. **Let mise complete the tools it knows.** A tool that you install by its registry shorthand (`mise use -g kubectl`) now completes without more setup, if mise knows its completion command. Check one:

   ```sh
   mise completion zsh --tool kubectl
   ```

   The command prints a completion script when mise can complete the tool. When it cannot, it says why.

5. **Write an entry for the rest.** A tool that you install with an explicit backend (`aqua:...`, `github:...`, `cargo:...`) gets no registry default. Some tools installed by shorthand have none either. `misecompsync export --mise-config` prints a `[completions]` table for the installed tools that mise does not complete yet, with the commands from this tool's registry:

   ```sh
   misecompsync export --mise-config
   ```

   ```toml
   [completions]
   bun = { run = "bun completions", env = { SHELL = "{shell}" }, shells = ["bash", "zsh", "fish"] }
   hyperfine = { files = { bash = "autocomplete/hyperfine.bash", zsh = "autocomplete/_hyperfine", fish = "autocomplete/hyperfine.fish" } }
   just = { run = "just --completions {shell}", shells = ["bash", "zsh", "fish"] }
   zoxide = { files = { bash = "completions/zoxide.bash", zsh = "completions/_zoxide", fish = "completions/zoxide.fish" } }
   ```

   Paste the table into your global mise config, `~/.config/mise/config.toml`. Put the scope flag before the command to limit it, as in `misecompsync --global export --mise-config`. A second run after you paste prints the same table, because `export` sets your own `[completions]` aside when it asks mise. A line that starts with `#` names a command that mise cannot run, and says why.

6. **Check it.** For each command in the table, run:

   ```sh
   mise completion zsh --tool just
   ```

   Each must print a script and exit 0. Then open a new shell and press Tab after a command. mise reads the script when you press Tab.

7. **Remove `misecompsync`.** Do this after step 6 works.

   - Delete the `postinstall` line from the `[hooks]` table in your mise config.
   - Delete the `fpath`, `source` or `fish_complete_path` lines that you added to your shell's startup file.
   - Delete the completion folders. `misecompsync dir zsh` prints the Zsh one, `~/.local/share/mise-completions/zsh` by default. Delete the folder for each shell you used.
   - Delete your own `registry.toml`, if you made one. A command in it can become an entry in `[completions]`: `mytool = "mytool completion {shell}"`.
   - Uninstall the package with the tool that installed it: `brew uninstall mise-completions-sync`, `cargo uninstall mise-completions-sync`, or `mise unuse -g github:alltuner/mise-completions-sync`.

## What `export` writes

`export` writes one line for each command that mise does not complete by itself. The line has one of three forms:

- `run`: mise runs the command and reads the script it prints. `{shell}` stands for the shell name.
- `run` and `env`: the same, with environment variables set for that command. The registry commands that start with `env SHELL=zsh` or `COMPLETE=zsh` take this form.
- `files`: the tool ships its completion files, and mise reads them from the install folder. Each path is relative to the folder of the tool's executable, so it is the same for every version of a tool that keeps its layout. If a tool changes its layout in an upgrade, mise keeps the previous completion. Run `export` again and paste the new line.

A command that no form can express becomes a comment with the reason. See the next section.

## Cases that need a line of config

mise covers these cases too, with a `[completions]` entry or a stub file.

- **A tool installed with an explicit backend.** mise has no registry default for it, so it needs a `[completions]` entry. `export` writes one for each.
- **A tool whose command needs environment variables, or whose files the download ships.** mise 2026.12.10 added `env` and 2026.12.20 added `files`. `export` writes both.
- **Shims without `mise activate`.** mise loads completions through shell activation. Without it, write a small stub file for each command, once:

  ```sh
  mise completion zsh --tool just --install
  ```

  The stub asks mise for the script when you press Tab, so it follows the version that is active. Run the command again for each tool and each shell. mise does not edit your shell startup file. It prints the line to add. Use the entry's command name for `--tool`. See [Manual setup without shell activation](https://mise.jdx.dev/dev-tools/packslip-resources.html#manual-setup-without-shell-activation).

## Keep misecompsync for now

mise cannot cover these cases yet. Keep `misecompsync` for them.

- **You want no experimental features.** mise's completions for tools from other backends, and the `[completions]` table, need `experimental = true`. Only the completions that a `packslip:` tool ships itself do not.
- **A completion command that pipes its output.** mise starts the command without a shell, so it cannot run a pipe. The `pdm` entry for Zsh pipes through `sed`, so `export` skips Zsh for `pdm` and writes Bash and Fish.
- **A completion command that needs a second program.** mise runs only an executable of the tool that provides the command. The Python tools `pipx`, `ipython`, `patool` and `ratarmount` print their completions through `register-python-argcomplete`, so `export` skips them. The `fnox`, `hk` and `pitchfork` entries in this tool's registry need `usage`, so `export` skips them too. Installed by their registry shorthand, these three come from the `packslip:` backend, and mise loads their completions without an entry.

To keep `misecompsync` for a few commands only, name them: `misecompsync pdm pipx`. Name only installed tools: when you name a tool that mise has not installed, mise installs it. Then delete, from the completion folders, the files of the commands that mise now completes.
