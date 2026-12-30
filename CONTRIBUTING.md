<!-- ABOUTME: How to contribute to mise-completions-sync: building, testing, adding a registry entry and sending a PR. -->
<!-- ABOUTME: Overrides the All Tuner Labs default and keeps the parts of it that still apply. -->

# Contributing

Thanks for taking the time to help. This guide covers mise-completions-sync. It replaces the
[All Tuner Labs default](https://github.com/alltuner/.github/blob/main/CONTRIBUTING.md) and keeps what still applies.

## Before you start

- For a small fix (a typo, a clear bug, a docs correction, a registry entry), open a PR directly.
- For anything bigger (a new feature, a behavior change, a refactor), open an issue first. We can agree on the approach before you spend time on code.
- Look through existing issues and PRs to avoid duplicates.

## Set up

Install the development tools with [mise](https://mise.jdx.dev/). From a clone of the repo, run:

```sh
mise install
```

This installs `rust`, `uv` and `prek` (see `mise.toml`). To install the commit hooks, run:

```sh
mise run install-hooks
```

The hooks run `cargo fmt --check` and `cargo clippy`, refuse commits to `main`, and regenerate the supported tools page when `registry.toml` changes.

## Build and test

The binary is `misecompsync`. Run these tasks, or the `cargo` commands they wrap:

| Task | Command | What it does |
|---|---|---|
| `mise run build` | `cargo build --release` | Build the release binary. |
| `mise run test` | `cargo test` | Run the tests. |
| `mise run lint` | `cargo clippy -- -D warnings` | Run clippy. CI treats warnings as errors. |
| `mise run format` | `cargo fmt` | Format the code. CI runs `cargo fmt --check`. |
| `mise run install-dev` | `cargo install --path .` | Install your build to try it. |

CI runs `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo build --release` and `cargo test`.
It also runs the docs checks below.

Add tests for any change in behavior. A bug fix should include a test that fails without the fix.
The zsh completion tests drive a real zsh. Without zsh they skip, except in CI, where they fail.

## Add a tool to the registry

The registry is `registry.toml`. The binary embeds it, so a new entry ships with the next release. The
[Registry format](https://mise-completions.alltuner.com/docs/reference/registry-format/) page describes every field.

1. Find the command that prints the tool's completion script. Try `tool completion --help`.
2. Add an entry to `[tools]` in `registry.toml`. Reuse a pattern from `[patterns]` when the command fits one:

   ```toml
   mytool = "standard"
   ```

   Otherwise write the command for each shell the tool supports:

   ```toml
   othertool = { zsh = "othertool completions --shell zsh", bash = "othertool completions --shell bash" }
   ```

3. Check the entry against the tools you have installed:

   ```sh
   mise run validate-registry
   ```

4. Regenerate the supported tools page:

   ```sh
   mise run docs-tools
   ```

5. Open a PR. The title is a Conventional Commit, such as `feat(registry): add mytool`.

`mise run validate-registry` checks only the tools that are installed on your machine.
The `Registry Audit` workflow runs every week. It installs every tool in the registry, runs each completion
command, and opens an issue when an entry is broken. A tool that does not install on the runner is reported
separately, because that says nothing about the entry. To run the audit on your machine, run
`mise run audit-registry`. It installs every tool in the registry, so it is slow and leaves a lot behind.

Two tables help the audit:

- `[audit_install]` maps a mise tool name to the install spec the audit uses, for a tool that mise knows only
  under a backend prefix. Sync never reads it.

  ```toml
  grafanactl = "aqua:grafana/grafanactl"
  ```

- `audit_skip` on an entry gives a reason why the audit cannot judge the tool. It reports the tool as
  unverified instead of broken. Use it rarely: it turns off the check that would catch the entry going stale.

  ```toml
  kubeseal = { audit_skip = "needs a reachable cluster config even to print completions", zsh = "kubeseal completion zsh" }
  ```

## Docs

The site at <https://mise-completions.alltuner.com/> is built from `docs/` and the changelog with the All Tuner
docs kit. Run these from the repo root (they need [Bun](https://bun.sh/) and [just](https://just.systems/)):

```sh
just site
just serve
```

`just site` builds the site into `site/`. `just serve` serves it with live reload.

`docs/reference/supported-tools.md` is generated from `registry.toml`. Do not edit it by hand. Run
`mise run docs-tools` after you change the registry. CI runs `scripts/check-docs-sync.py` and fails when the page
and the registry list different tools. `CHANGELOG.md` is written by release-please. Do not edit it.

## Sending a pull request

- Keep PRs small and focused: one change per PR. Unrelated cleanups go in their own PR.
- Make the PR title a [Conventional Commit](https://www.conventionalcommits.org/), for example
  `fix: handle empty config file` or `feat: add --json output`. The repo checks the title, and release-please
  builds the changelog and picks the version bump from it.
- Run `mise run format`, `mise run lint` and `mise run test` before you push.
- Update the README or the docs when the change affects how people use the tool.

## CI on your first PR

GitHub does not run CI on a first-time contributor's PR until a maintainer approves it. This is normal. We will
approve it as soon as we can, so you don't need to ping us.

## AI-assisted work

You are welcome to use AI tools. Please say so in the PR description, and tell us which tool and roughly how you
used it. You must understand every line you submit and be able to explain it in review. We may close PRs that look
generated and unchecked.

## Security issues

Do not report vulnerabilities in public issues or PRs. Follow our
[security policy](https://github.com/alltuner/.github/security/policy) instead.

## Conduct

Everyone taking part is expected to follow our
[Code of Conduct](https://github.com/alltuner/.github/blob/main/CODE_OF_CONDUCT.md).

## License

By contributing, you agree that your contribution is licensed under the license of the repo you contribute to.
