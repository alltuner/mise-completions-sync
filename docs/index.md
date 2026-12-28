---
tagline: Shell completions for every tool mise installs.
lede: "`misecompsync` writes Zsh, Bash and Fish completion files for the tools mise manages. Run it once, or add a mise hook so each new install gets its completions."
install:
  - label: Homebrew
    command: brew install alltuner/tap/mise-completions-sync
  - label: Cargo
    command: cargo install mise-completions-sync
  - label: mise
    command: mise use -g github:alltuner/mise-completions-sync
notice: mise now loads many tools' completions itself. [See who should move, and who should keep misecompsync](/docs/guides/move-to-mises-own-completions/).
install_note: The command is `misecompsync`. After the first run, add its output folder to your shell.
usage:
  lang: sh
  code: |
    misecompsync
  caption: Runs `misecompsync` to write a completion file for each installed mise tool in the registry, for each shell.
demo:
  - terminal: |
      # With uv, fd and kubectl installed in mise
      $ misecompsync
      Syncing completions for 4 tools...

      [zsh] -> ~/.local/share/mise-completions/zsh
        fd -> _fd
        kubectl -> _kubectl
        uv -> _uv
        uvx -> _uvx

      [bash] -> ~/.local/share/mise-completions/bash
        fd -> fd
        kubectl -> kubectl
        uv -> uv
        uvx -> uvx

      [fish] -> ~/.local/share/mise-completions/fish
        fd -> fd.fish
        kubectl -> kubectl.fish
        uv -> uv.fish
        uvx -> uvx.fish

      Done!
    caption: Four files for each shell. `uvx` is a companion command, so it follows `uv`.
facts:
  - Written in Rust
  - MIT licensed
  - macOS and Linux
  - Zsh, Bash and Fish
steps:
  - title: Install it
    body: Use Homebrew, Cargo or mise. Release binaries exist for macOS and Linux.
    code: |
      brew install alltuner/tap/mise-completions-sync
  - title: Run the first sync
    body: It writes one completion file for each installed tool and shell. The command is `misecompsync`.
    code: |
      misecompsync
  - title: Add the folder to your shell
    body: Tell your shell where the files are. This is the line for Zsh. Put it in `~/.zshrc` before `compinit`. Getting started has Bash and Fish.
    code: |
      fpath=(${XDG_DATA_HOME:-$HOME/.local/share}/mise-completions/zsh $fpath)
  - title: Add the mise hook
    body: Put this in your global mise config. Each new install then gets its completions.
    code: |
      [hooks]
      postinstall = "misecompsync --new-only --quiet"
    lang: toml
features:
  - title: One command, three shells
    body: Writes Zsh, Bash and Fish files in one run. Use `--shell` to pick shells, or name tools to sync only those.
  - title: Matches the installed version
    body: Each file comes from the tool's own completion command, run through `mise x`, so it fits the version mise installed.
  - title: Keeps up with mise
    body: A mise `postinstall` hook syncs new installs. `misecompsync clean` removes the files of tools you no longer have.
  - title: A registry inside the binary
    body: The built-in registry maps each tool to its completion command. Companion commands such as `uvx` come with their tool.
  - title: Your own entries on top
    body: Add a tool, fix a command or switch an entry off in a `registry.toml` of your own. It merges with the built-in one.
faq:
  - q: Doesn't mise complete tools by itself now?
    a: Yes, for many tools. With mise 2026.12.20 or newer, `mise activate` and `experimental = true`, mise loads completions for registry tools and for each command you list in a `[completions]` table. misecompsync stays maintained for the cases mise does not cover, such as completion commands that pipe or need a second program, and setups that want no experimental features. The guide [Move to mise's own completions](/docs/guides/move-to-mises-own-completions/) has the steps. `misecompsync export --mise-config` writes the table.
  - q: Why is the command not called mise-completions-sync?
    a: mise treats any binary named `mise-*` as mise itself, so its shim never reached ours. The package keeps its name. The command it installs is `misecompsync`.
  - q: Does it change my shell configuration?
    a: No. It only writes completion files. You add the output folder to your shell once, and Getting started shows how.
  - q: Does it need mise?
    a: Yes. It asks mise for the installed tools and runs each completion command through `mise x`. Naming a tool that mise has not installed makes mise install it.
  - q: Which tools does it support?
    a: The Supported tools page lists them. If a tool is missing, add it to your own `registry.toml` or open a pull request.
  - q: Does it remove files for tools I uninstall?
    a: Only when you run `misecompsync clean`. The mise hook syncs new installs and does not clean.
  - q: Which systems does it run on?
    a: macOS and Linux. Release binaries exist for macOS on Apple silicon and Intel, and for Linux on x86_64 and aarch64.
---
