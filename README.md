<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://brand.alltuner.com/logos/mise-completions/carved/horizontal-on-dark-plate.svg">
    <img src="https://brand.alltuner.com/logos/mise-completions/carved/horizontal.svg" alt="mise-completions-sync">
  </picture>
</p>

mise-completions-sync keeps the shell completions of your mise tools current. The command `misecompsync` asks mise for the installed tools, runs each tool's own completion command, and writes Zsh, Bash and Fish files into one folder that your shell loads. It is for anyone who manages command line tools with mise. Run it once, or add a mise hook so each new install gets its completions.

## mise's own completions

mise can now load the completions of many tools itself, with `mise activate` and `experimental = true`. `misecompsync` stays maintained for the cases mise does not cover. [Move to mise's own completions](https://mise-completions.alltuner.com/docs/guides/move-to-mises-own-completions/) shows who should move, the steps, and who should keep `misecompsync`.

## Install

```sh
brew install alltuner/tap/mise-completions-sync
```

Cargo and mise work too. See [Getting started](https://mise-completions.alltuner.com/docs/getting-started/). The package is `mise-completions-sync`. The command it installs is `misecompsync`.

## Example

```sh
misecompsync
```

This writes a completion file for every installed tool that has a registry entry, in `~/.local/share/mise-completions/<shell>/`. Add that folder to your shell once, as Getting started shows.

## Learn more

- [mise-completions.alltuner.com](https://mise-completions.alltuner.com/): the project site.
- [Getting started](https://mise-completions.alltuner.com/docs/getting-started/): install, shell setup and the first sync.
- [Sync on every install](https://mise-completions.alltuner.com/docs/guides/sync-on-every-install/): add a mise hook.
- [Add your own tools](https://mise-completions.alltuner.com/docs/guides/add-your-own-tools/): extend the registry.
- [Commands](https://mise-completions.alltuner.com/docs/reference/commands/): every command, flag and variable.
- [Supported tools](https://mise-completions.alltuner.com/docs/reference/supported-tools/): the built-in registry.
- [Changelog](https://mise-completions.alltuner.com/docs/changelog/)
- [Contributing](https://github.com/alltuner/mise-completions-sync/blob/main/CONTRIBUTING.md)
- [License](https://github.com/alltuner/mise-completions-sync/blob/main/LICENSE): MIT.
- [Sponsor the project](https://alltuner.com/sponsor/)

mise-completions-sync is an open source project by [All Tuner Labs](https://www.alltuner.com/).
