// ABOUTME: Prints a mise `[completions]` table for the installed tools that mise does not complete itself.
// ABOUTME: Turns registry commands into `{shell}` templates and asks an isolated mise what it already covers.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::registry::{Registry, ToolEntry};
use crate::sync::{self, Error, MiseLsFlags};

/// The shells mise's `[completions]` and this registry have in common.
const SHELLS: [&str; 3] = ["bash", "zsh", "fish"];

/// The first mise that reads `[completions]` and has `mise completion --tool`.
const MIN_MISE_VERSION: (u32, u32, u32) = (2026, 12, 9);

/// The exit status of `mise completion --tool` for a command mise has a source
/// for but cannot print a script from.
const MISE_NO_SCRIPT_STATUS: i32 = 3;

/// An installed tool's command that the registry knows how to complete.
#[derive(Debug)]
pub struct Candidate<'a> {
    pub command: String,
    pub tool_id: String,
    pub entry: &'a ToolEntry,
}

/// Why a shell of a command is left out, and which shells share that reason.
#[derive(Debug, PartialEq, Eq)]
pub struct Skip {
    pub shells: Vec<String>,
    pub reason: String,
}

/// What the table holds for one command: an entry, or only a comment.
#[derive(Debug, PartialEq, Eq)]
pub struct Item {
    pub command: String,
    pub run: Option<(String, Vec<String>)>,
    pub skips: Vec<Skip>,
}

/// Commands, one per installed tool, in the order the table lists them.
///
/// A registry key names a mise tool, but `[completions]` is keyed by command, so the
/// command is `completion_name` when the entry has one. Entries that share a command
/// (`hubble` and `cilium-hubble`) give one candidate, the first by key. The tool ID is the
/// one mise has installed, with any backend prefix, because mise decides by it.
pub fn candidates<'a>(
    registry: &'a Registry,
    installed_tools: &HashMap<String, String>,
) -> Vec<Candidate<'a>> {
    let mut by_command: BTreeMap<String, Candidate<'a>> = BTreeMap::new();
    let mut keys: Vec<&String> = registry.tools.keys().collect();
    keys.sort();
    for key in keys {
        let entry = &registry.tools[key];
        let runtime_tool = entry.provided_by.as_deref().unwrap_or(key);
        let Some(tool_id) = installed_tools.get(runtime_tool) else {
            continue;
        };
        let command = entry
            .completions
            .completion_name
            .clone()
            .unwrap_or_else(|| key.clone());
        by_command.entry(command.clone()).or_insert(Candidate {
            command,
            tool_id: tool_id.clone(),
            entry,
        });
    }
    by_command.into_values().collect()
}

/// Whether mise accepts `name` as a key of `[completions]`.
fn is_command_name(name: &str) -> bool {
    name.bytes()
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_')
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-.+".contains(&c))
}

/// Why mise cannot run `run`, which it splits into words and starts without a shell.
fn unrunnable_reason(run: &str) -> Option<String> {
    let mut words = run.split_whitespace();
    let first = words.next()?;
    if first == "env" || first.contains('=') {
        return Some(
            "the command starts with an env prefix, and mise runs it without a shell".to_string(),
        );
    }
    for word in run.split_whitespace() {
        match word {
            "|" => return Some(
                "the command pipes its output to another program, and mise runs it without a shell"
                    .to_string(),
            ),
            "||" | "&&" | ";" | "&" | ">" | ">>" | "<" => {
                return Some(format!(
                    "the command uses `{word}`, which needs a shell, and mise runs it without one"
                ))
            }
            _ => {}
        }
    }
    None
}

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric()
}

/// `run` with each whole occurrence of `shell` replaced by `{shell}`. An occurrence is
/// whole when letters and digits do not touch it, so `complete-zsh` counts and `zshrc` does not.
fn template(run: &str, shell: &str) -> String {
    let mut out = String::new();
    let mut last = 0;
    for (start, _) in run.match_indices(shell) {
        let end = start + shell.len();
        let before = run[..start].chars().next_back();
        let after = run[end..].chars().next();
        if before.is_some_and(is_word_char) || after.is_some_and(is_word_char) {
            continue;
        }
        out.push_str(&run[last..start]);
        out.push_str("{shell}");
        last = end;
    }
    out.push_str(&run[last..]);
    out
}

fn add_skip(skips: &mut Vec<Skip>, shell: &str, reason: String) {
    match skips.iter_mut().find(|skip| skip.reason == reason) {
        Some(skip) => skip.shells.push(shell.to_string()),
        None => skips.push(Skip {
            shells: vec![shell.to_string()],
            reason,
        }),
    }
}

/// The table entry for `command` in `shells`, or the reasons it has none.
///
/// One `{shell}` template has to reproduce the command for every shell the entry lists.
/// When the shells do not agree on one, the template that fits the most shells wins and
/// the others are skipped with a reason.
pub fn plan_item(command: &str, entry: &ToolEntry, shells: &[&str]) -> Item {
    let completions = &entry.completions;
    let have: Vec<&str> = shells
        .iter()
        .copied()
        .filter(|shell| completions.get(shell).is_some())
        .collect();
    let mut skips = Vec::new();

    let whole_command_reason = if completions.is_bundled() {
        Some("its completions are files bundled with the tool, not a command".to_string())
    } else if let Some(required) = &completions.requires {
        Some(format!(
            "it runs a binary from another tool ({required}), and mise runs only the tool's own executables"
        ))
    } else if !is_command_name(command) {
        Some("mise cannot register completions for this command name".to_string())
    } else {
        None
    };
    if let Some(reason) = whole_command_reason {
        for shell in &have {
            add_skip(&mut skips, shell, reason.clone());
        }
        return Item {
            command: command.to_string(),
            run: None,
            skips,
        };
    }

    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for shell in &have {
        let run = completions.get(shell).expect("filtered above");
        if let Some(reason) = unrunnable_reason(run) {
            add_skip(&mut skips, shell, reason);
            continue;
        }
        let template = template(run, shell);
        match groups.iter_mut().find(|(known, _)| *known == template) {
            Some((_, group)) => group.push(shell.to_string()),
            None => groups.push((template, vec![shell.to_string()])),
        }
    }

    // The first of the largest groups, so that ties follow the order of `shells`.
    let mut winner: Option<usize> = None;
    for (index, (_, group)) in groups.iter().enumerate() {
        if winner.is_none_or(|best| group.len() > groups[best].1.len()) {
            winner = Some(index);
        }
    }
    let winner_shells = winner.map(|index| groups[index].1.join(" and "));
    for (index, (_, group)) in groups.iter().enumerate() {
        if Some(index) != winner {
            let reason = format!(
                "its command differs from the one that {} share",
                winner_shells.as_deref().unwrap_or_default()
            );
            for shell in group {
                add_skip(&mut skips, shell, reason.clone());
            }
        }
    }

    Item {
        command: command.to_string(),
        run: winner.map(|index| groups.swap_remove(index)),
        skips,
    }
}

/// The items for `candidates`, leaving out each shell that mise already completes.
///
/// `covers(command, shell)` says whether mise completes `command` in `shell`. A command
/// mise covers in every shell the entry has is dropped without a comment.
pub fn plan(candidates: &[Candidate], covers: impl Fn(&str, &str) -> bool) -> Vec<Item> {
    candidates
        .iter()
        .filter_map(|candidate| {
            let uncovered: Vec<&str> = SHELLS
                .iter()
                .copied()
                .filter(|shell| candidate.entry.completions.get(shell).is_some())
                .filter(|shell| !covers(&candidate.command, shell))
                .collect();
            if uncovered.is_empty() {
                return None;
            }
            Some(plan_item(&candidate.command, candidate.entry, &uncovered))
        })
        .collect()
}

fn toml_string(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn toml_key(key: &str) -> String {
    let bare = !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if bare {
        key.to_string()
    } else {
        toml_string(key)
    }
}

fn comment(command: &str, item: &Item) -> Option<String> {
    let skips: Vec<String> = match (&item.run, item.skips.as_slice()) {
        (_, []) => return None,
        (None, [only]) => vec![format!("skipped, {}", only.reason)],
        (_, skips) => skips
            .iter()
            .map(|skip| format!("{} skipped, {}", skip.shells.join(", "), skip.reason))
            .collect(),
    };
    let text = format!("# {command}: {}", skips.join("; "));
    Some(text.replace(['\n', '\r'], " "))
}

/// The `[completions]` table for `items`, one key per command in sorted order. Each
/// key is the table form with its shells, so the output reads the same whatever mise does.
pub fn render(items: &[Item]) -> String {
    let mut sorted: Vec<&Item> = items.iter().collect();
    sorted.sort_by(|a, b| a.command.cmp(&b.command));
    let mut out = String::from("[completions]\n");
    for item in sorted {
        if let Some((run, shells)) = &item.run {
            let shells: Vec<String> = shells.iter().map(|shell| toml_string(shell)).collect();
            out.push_str(&format!(
                "{} = {{ run = {}, shells = [{}] }}\n",
                toml_key(&item.command),
                toml_string(run),
                shells.join(", ")
            ));
        }
        if let Some(line) = comment(&item.command, item) {
            out.push_str(&line);
            out.push('\n');
        }
    }
    out
}

/// The `(year, month, patch)` at the start of `mise --version` output.
pub fn parse_mise_version(output: &str) -> Option<(u32, u32, u32)> {
    let mut parts = output.split_whitespace().next()?.split('.');
    let version = (
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    );
    parts.next().is_none().then_some(version)
}

fn check_mise_version() -> Result<(), Error> {
    let output = Command::new("mise")
        .arg("--version")
        .output()
        .map_err(|e| Error::MiseVersion(e.to_string()))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let found = parse_mise_version(&stdout)
        .ok_or_else(|| Error::MiseVersion(format!("unexpected output: {}", stdout.trim())))?;
    if found < MIN_MISE_VERSION {
        return Err(Error::MiseTooOld {
            found: stdout
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_string(),
            required: format!(
                "{}.{}.{}",
                MIN_MISE_VERSION.0, MIN_MISE_VERSION.1, MIN_MISE_VERSION.2
            ),
        });
    }
    Ok(())
}

/// A mise config that requests each of `tools` and nothing else, as `id = version`.
pub fn sandbox_config(tools: &BTreeMap<String, String>) -> String {
    let mut out = String::from("[tools]\n");
    for (id, version) in tools {
        out.push_str(&format!("{} = {}\n", toml_key(id), toml_string(version)));
    }
    out
}

/// The installed version of `tool_id` in `mise ls --json` output: the active one if there is one.
pub fn installed_version(ls: &serde_json::Value, tool_id: &str) -> Option<String> {
    let versions = ls.get(tool_id)?.as_array()?;
    let is_active =
        |v: &&serde_json::Value| v.get("active").and_then(|a| a.as_bool()) == Some(true);
    versions
        .iter()
        .find(is_active)
        .or_else(|| versions.first())?
        .get("version")?
        .as_str()
        .map(str::to_string)
}

/// The candidates mise lists a version for, with the tools to pin in the sandbox.
pub fn pinned<'a>(
    candidates: Vec<Candidate<'a>>,
    ls: &serde_json::Value,
) -> (Vec<Candidate<'a>>, BTreeMap<String, String>) {
    let mut tools = BTreeMap::new();
    let mut found = Vec::new();
    for candidate in candidates {
        match installed_version(ls, &candidate.tool_id) {
            Some(version) => {
                tools.insert(candidate.tool_id.clone(), version);
                found.push(candidate);
            }
            None => eprintln!(
                "{}: skipped, mise lists no installed version of {}",
                candidate.command, candidate.tool_id
            ),
        }
    }
    (found, tools)
}

/// A scratch directory in which mise sees only the tools it was told about.
///
/// The user's own `[completions]` must not count as mise completing a command: a block
/// pasted from an earlier export would otherwise make the next export come out empty.
/// So the global, system and environment configs are replaced, and the project config
/// is a file that pins the installed tools and declares no completions. Installed tools
/// are shared through mise's data directory, which stays as it is.
struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    fn create(tools: &BTreeMap<String, String>) -> Result<Self, Error> {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        // Resolved first: mise reports /private/var where the temp dir says /var.
        let temp = std::fs::canonicalize(std::env::temp_dir())
            .map_err(|e| Error::MiseProbe(e.to_string()))?;
        let sandbox = Self {
            root: temp.join(format!(
                "misecompsync-export-{}-{unique}",
                std::process::id()
            )),
        };
        let setup = || -> std::io::Result<()> {
            std::fs::create_dir_all(sandbox.project())?;
            std::fs::write(sandbox.root.join("global.toml"), "")?;
            std::fs::write(sandbox.project().join("mise.toml"), sandbox_config(tools))
        };
        setup().map_err(|e| Error::MiseProbe(e.to_string()))?;
        Ok(sandbox)
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    fn mise(&self) -> Command {
        let global = self.root.join("global.toml");
        let mut command = Command::new("mise");
        command
            .current_dir(self.project())
            .env("MISE_GLOBAL_CONFIG_FILE", &global)
            .env("MISE_SYSTEM_CONFIG_FILE", &global)
            .env("MISE_CONFIG_DIR", self.root.join("config"))
            .env("MISE_CEILING_PATHS", &self.root)
            .env("MISE_TRUSTED_CONFIG_PATHS", &self.root)
            .env("MISE_EXPERIMENTAL", "1")
            .env_remove("MISE_ENV")
            .env_remove("MISE_OVERRIDE_CONFIG_FILENAMES")
            .env_remove("MISE_OVERRIDE_TOOL_VERSIONS_FILENAMES")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command
    }

    /// Whether mise has a completion for `command` in `shell`, without the user's config.
    /// Exit 0 is a script. Exit 3 is a source mise has but cannot print a script from for
    /// this version, which still makes the command mise's. Any other failure means mise
    /// does not know how, and so the entry is worth exporting.
    fn covers(&self, command: &str, shell: &str) -> bool {
        self.mise()
            .args(["completion", shell, "--tool", command])
            .status()
            .map(|status| matches!(status.code(), Some(0) | Some(MISE_NO_SCRIPT_STATUS)))
            .unwrap_or(false)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Print the `[completions]` table for the installed tools mise does not complete itself.
pub fn export_mise_config(flags: MiseLsFlags) -> Result<(), Error> {
    check_mise_version()?;
    let registry = crate::registry::load_registry()?;
    let ls = sync::mise_ls(flags)?;
    let installed = sync::installed_tool_map(&ls);

    let (found, tools) = pinned(candidates(&registry, &installed), &ls);
    let sandbox = Sandbox::create(&tools)?;
    let items = plan(&found, |command, shell| sandbox.covers(command, shell));
    print!("{}", render(&items));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(zsh: Option<&str>, bash: Option<&str>, fish: Option<&str>) -> ToolEntry {
        ToolEntry {
            completions: crate::registry::ToolCompletions {
                zsh: zsh.map(str::to_string),
                bash: bash.map(str::to_string),
                fish: fish.map(str::to_string),
                completion_name: None,
                requires: None,
                bundled: None,
            },
            provided_by: None,
        }
    }

    fn uniform(template: &str) -> ToolEntry {
        let run = |shell: &str| Some(template.replace("{shell}", shell));
        entry(
            run("zsh").as_deref(),
            run("bash").as_deref(),
            run("fish").as_deref(),
        )
    }

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    fn run_of(item: &Item) -> (&str, Vec<&str>) {
        let (run, shells) = item.run.as_ref().expect("an entry");
        (run, shells.iter().map(String::as_str).collect())
    }

    // Template derivation

    #[test]
    fn test_a_command_that_differs_only_by_shell_becomes_one_template() {
        let item = plan_item("just", &uniform("just --completions {shell}"), &SHELLS);
        assert_eq!(
            run_of(&item),
            ("just --completions {shell}", vec!["bash", "zsh", "fish"])
        );
        assert!(item.skips.is_empty());
    }

    #[test]
    fn test_the_shell_name_inside_a_word_is_part_of_the_template() {
        let item = plan_item("xh", &uniform("xh --generate=complete-{shell}"), &SHELLS);
        assert_eq!(run_of(&item).0, "xh --generate=complete-{shell}");
    }

    #[test]
    fn test_the_shell_name_in_the_middle_of_the_command_is_replaced() {
        let item = plan_item(
            "cargo",
            &uniform("rustup completions {shell} cargo"),
            &SHELLS,
        );
        assert_eq!(run_of(&item).0, "rustup completions {shell} cargo");
    }

    #[test]
    fn test_a_tool_name_that_contains_a_shell_name_is_left_alone() {
        let item = plan_item("bashly", &uniform("bashly completions {shell}"), &SHELLS);
        assert_eq!(run_of(&item).0, "bashly completions {shell}");
    }

    #[test]
    fn test_shells_are_limited_to_the_ones_the_entry_has() {
        let entry = entry(Some("kp --comp zsh"), Some("kp --comp bash"), None);
        let item = plan_item("kp", &entry, &["bash", "zsh"]);
        assert_eq!(run_of(&item), ("kp --comp {shell}", vec!["bash", "zsh"]));
    }

    #[test]
    fn test_only_the_shells_asked_for_are_emitted() {
        let item = plan_item("just", &uniform("just --completions {shell}"), &["fish"]);
        assert_eq!(run_of(&item), ("just --completions {shell}", vec!["fish"]));
    }

    // Shells that do not fit

    #[test]
    fn test_a_shell_that_pipes_is_skipped_while_the_others_are_kept() {
        let entry = entry(
            Some("pdm completion zsh | sed -n '/^#compdef/,$p'"),
            Some("pdm completion bash"),
            Some("pdm completion fish"),
        );
        let item = plan_item("pdm", &entry, &SHELLS);
        assert_eq!(
            run_of(&item),
            ("pdm completion {shell}", vec!["bash", "fish"])
        );
        assert_eq!(item.skips.len(), 1);
        assert_eq!(item.skips[0].shells, strings(&["zsh"]));
        assert!(item.skips[0].reason.contains("pipe"), "{:?}", item.skips[0]);
    }

    #[test]
    fn test_an_env_prefix_is_skipped() {
        let entry = entry(
            Some("env SHELL=zsh bun completions"),
            Some("env SHELL=bash bun completions"),
            Some("env SHELL=fish bun completions"),
        );
        let item = plan_item("bun", &entry, &SHELLS);
        assert!(item.run.is_none());
        assert_eq!(item.skips.len(), 1);
        assert_eq!(item.skips[0].shells, strings(&SHELLS));
        assert!(item.skips[0].reason.contains("env"), "{:?}", item.skips[0]);
    }

    #[test]
    fn test_a_leading_variable_assignment_is_skipped() {
        let entry = entry(Some("COMPLETE=zsh jj"), None, None);
        let item = plan_item("jj", &entry, &["zsh"]);
        assert!(item.run.is_none());
        assert!(item.skips[0].reason.contains("env"));
    }

    #[test]
    fn test_a_command_from_another_tool_is_skipped() {
        let mut entry = uniform("register-python-argcomplete -s {shell} pipx");
        entry.completions.requires = Some("pipx:argcomplete".to_string());
        let item = plan_item("pipx", &entry, &SHELLS);
        assert!(item.run.is_none());
        assert!(
            item.skips[0].reason.contains("pipx:argcomplete"),
            "{:?}",
            item.skips[0]
        );
    }

    #[test]
    fn test_bundled_files_are_skipped() {
        let mut entry = entry(Some("_zoxide"), Some("zoxide.bash"), Some("zoxide.fish"));
        entry.completions.bundled = Some(true);
        let item = plan_item("zoxide", &entry, &SHELLS);
        assert!(item.run.is_none());
        assert!(item.skips[0].reason.contains("bundled"));
    }

    #[test]
    fn test_shells_with_different_commands_keep_the_largest_group() {
        let entry = entry(
            Some("tool completion zsh"),
            Some("tool completion bash"),
            Some("tool --fish-completions"),
        );
        let item = plan_item("tool", &entry, &SHELLS);
        assert_eq!(
            run_of(&item),
            ("tool completion {shell}", vec!["bash", "zsh"])
        );
        assert_eq!(item.skips[0].shells, strings(&["fish"]));
    }

    #[test]
    fn test_a_name_mise_cannot_register_is_skipped() {
        let item = plan_item("a b", &uniform("tool completion {shell}"), &SHELLS);
        assert!(item.run.is_none());
        assert!(!item.skips.is_empty());
    }

    // Rendering

    fn render_one(item: Item) -> String {
        render(&[item])
    }

    #[test]
    fn test_an_entry_is_written_in_table_form_with_its_shells() {
        let item = plan_item("just", &uniform("just --completions {shell}"), &SHELLS);
        assert_eq!(
            render_one(item),
            "[completions]\njust = { run = \"just --completions {shell}\", shells = [\"bash\", \"zsh\", \"fish\"] }\n"
        );
    }

    #[test]
    fn test_a_skipped_command_is_a_one_line_comment_with_the_reason() {
        let mut bundled = entry(Some("_zoxide"), None, None);
        bundled.completions.bundled = Some(true);
        let out = render_one(plan_item("zoxide", &bundled, &["zsh"]));
        let comment: Vec<_> = out.lines().filter(|l| l.starts_with('#')).collect();
        assert_eq!(comment.len(), 1);
        assert!(comment[0].starts_with("# zoxide: skipped, "), "{out}");
    }

    #[test]
    fn test_a_partial_command_has_its_entry_and_a_comment_about_the_rest() {
        let entry = entry(
            Some("pdm completion zsh | sed 's/a/b/'"),
            Some("pdm completion bash"),
            Some("pdm completion fish"),
        );
        let out = render_one(plan_item("pdm", &entry, &SHELLS));
        assert!(out
            .contains("pdm = { run = \"pdm completion {shell}\", shells = [\"bash\", \"fish\"] }"));
        assert!(
            out.lines().any(|l| l.starts_with("# pdm: zsh skipped, ")),
            "{out}"
        );
    }

    #[test]
    fn test_quotes_and_backslashes_are_escaped_in_the_run_string() {
        let entry = entry(
            Some(
                "tool say \"hi\" \\ {shell}"
                    .replace("{shell}", "zsh")
                    .as_str(),
            ),
            None,
            None,
        );
        let out = render_one(plan_item("tool", &entry, &["zsh"]));
        let table: toml::Table = toml::from_str(&out).expect("valid TOML");
        assert_eq!(
            table["completions"]["tool"]["run"].as_str(),
            Some("tool say \"hi\" \\ {shell}")
        );
    }

    #[test]
    fn test_a_command_name_that_is_not_a_bare_key_is_quoted() {
        let item = plan_item("fd.rs", &uniform("fd.rs completion {shell}"), &SHELLS);
        let out = render_one(item);
        let table: toml::Table = toml::from_str(&out).expect("valid TOML");
        assert!(table["completions"]
            .as_table()
            .unwrap()
            .contains_key("fd.rs"));
    }

    #[test]
    fn test_keys_come_out_sorted_with_comments_in_place() {
        let mut bundled = entry(Some("_zoxide"), None, None);
        bundled.completions.bundled = Some(true);
        let items = vec![
            plan_item("zoxide", &bundled, &["zsh"]),
            plan_item("just", &uniform("just --completions {shell}"), &SHELLS),
            plan_item(
                "atuin",
                &uniform("atuin gen-completions --shell {shell}"),
                &SHELLS,
            ),
        ];
        let out = render(&items);
        let order: Vec<_> = out
            .lines()
            .skip(1)
            .map(|l| l.trim_start_matches("# ").split([' ', ':']).next().unwrap())
            .collect();
        assert_eq!(order, ["atuin", "just", "zoxide"]);
    }

    #[test]
    fn test_the_output_is_valid_toml_even_when_empty() {
        assert_eq!(render(&[]), "[completions]\n");
        toml::from_str::<toml::Table>(&render(&[])).unwrap();
    }

    // Choosing the commands

    fn registry_of(entries: Vec<(&str, ToolEntry)>) -> Registry {
        Registry {
            tools: entries
                .into_iter()
                .map(|(name, entry)| (name.to_string(), entry))
                .collect(),
            disabled: HashMap::new(),
        }
    }

    fn installed(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(name, id)| (name.to_string(), id.to_string()))
            .collect()
    }

    #[test]
    fn test_only_installed_tools_are_candidates() {
        let registry = registry_of(vec![
            ("just", uniform("just --completions {shell}")),
            ("kubectl", uniform("kubectl completion {shell}")),
        ]);
        let found = candidates(&registry, &installed(&[("just", "just")]));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].command, "just");
    }

    #[test]
    fn test_the_key_is_the_command_not_the_tool_name() {
        let mut docker = uniform("docker completion {shell}");
        docker.completions.completion_name = Some("docker".to_string());
        let registry = registry_of(vec![("docker-cli", docker)]);
        let found = candidates(&registry, &installed(&[("docker-cli", "docker-cli")]));
        assert_eq!(found[0].command, "docker");
        assert_eq!(found[0].tool_id, "docker-cli");
    }

    #[test]
    fn test_a_companion_command_uses_its_providers_tool_id() {
        let mut uvx = uniform("uvx --generate-shell-completion {shell}");
        uvx.provided_by = Some("uv".to_string());
        let registry = registry_of(vec![("uvx", uvx)]);
        let found = candidates(&registry, &installed(&[("uv", "aqua:astral-sh/uv")]));
        assert_eq!(found[0].command, "uvx");
        assert_eq!(found[0].tool_id, "aqua:astral-sh/uv");
    }

    #[test]
    fn test_two_entries_for_one_command_give_one_candidate() {
        let mut cilium = uniform("hubble completion {shell}");
        cilium.completions.completion_name = Some("hubble".to_string());
        let registry = registry_of(vec![
            ("hubble", uniform("hubble completion {shell}")),
            ("cilium-hubble", cilium),
        ]);
        let found = candidates(
            &registry,
            &installed(&[
                ("hubble", "aqua:cilium/hubble"),
                ("cilium-hubble", "cilium-hubble"),
            ]),
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].command, "hubble");
        assert_eq!(found[0].tool_id, "cilium-hubble");
    }

    // What mise already completes

    #[test]
    fn test_a_command_mise_completes_in_every_shell_is_left_out_without_a_comment() {
        let registry = registry_of(vec![("just", uniform("just --completions {shell}"))]);
        let found = candidates(&registry, &installed(&[("just", "just")]));
        let items = plan(&found, |_, _| true);
        assert!(items.is_empty());
    }

    #[test]
    fn test_only_the_shells_mise_does_not_complete_are_emitted() {
        let registry = registry_of(vec![("just", uniform("just --completions {shell}"))]);
        let found = candidates(&registry, &installed(&[("just", "just")]));
        let items = plan(&found, |_, shell| shell == "zsh");
        assert_eq!(
            run_of(&items[0]),
            ("just --completions {shell}", vec!["bash", "fish"])
        );
    }

    #[test]
    fn test_an_explicit_backend_id_is_what_the_sandbox_pins() {
        // mise uses its registry only for a shorthand install, so the sandbox has to
        // request the tool by the ID it is installed under, prefix included.
        let registry = registry_of(vec![("just", uniform("just --completions {shell}"))]);
        let found = candidates(&registry, &installed(&[("just", "aqua:casey/just")]));
        let ls = serde_json::json!({"aqua:casey/just": [{"version": "1.59.0", "installed": true}]});
        let (found, tools) = pinned(found, &ls);
        assert_eq!(found.len(), 1);
        assert_eq!(
            tools,
            BTreeMap::from([("aqua:casey/just".to_string(), "1.59.0".to_string())])
        );
        let table: toml::Table = toml::from_str(&sandbox_config(&tools)).unwrap();
        assert_eq!(table["tools"]["aqua:casey/just"].as_str(), Some("1.59.0"));
    }

    #[test]
    fn test_a_tool_without_an_installed_version_is_not_pinned() {
        let registry = registry_of(vec![("just", uniform("just --completions {shell}"))]);
        let found = candidates(&registry, &installed(&[("just", "just")]));
        let (found, tools) = pinned(found, &serde_json::json!({}));
        assert!(found.is_empty());
        assert!(tools.is_empty());
    }

    #[test]
    fn test_a_covered_command_is_not_commented_even_when_it_could_not_be_represented() {
        let registry = registry_of(vec![(
            "bun",
            entry(Some("env SHELL=zsh bun completions"), None, None),
        )]);
        let found = candidates(&registry, &installed(&[("bun", "bun")]));
        assert!(plan(&found, |_, _| true).is_empty());
        assert_eq!(plan(&found, |_, _| false).len(), 1);
    }

    #[test]
    fn test_planning_twice_over_the_same_answers_gives_the_same_table() {
        // The answers come from a sandbox without the user's [completions], so a
        // block pasted into the user's config cannot change them.
        let registry = registry_of(vec![
            ("just", uniform("just --completions {shell}")),
            ("atuin", uniform("atuin gen-completions --shell {shell}")),
        ]);
        let found = candidates(
            &registry,
            &installed(&[("just", "just"), ("atuin", "atuin")]),
        );
        let mise = |command: &str, _: &str| command == "atuin";
        let first = render(&plan(&found, mise));
        let second = render(&plan(&found, mise));
        assert_eq!(first, second);
        assert!(first.contains("just = "));
        assert!(!first.contains("atuin = "));
    }

    // The mise it talks to

    #[test]
    fn test_the_version_is_the_first_word_of_mise_version() {
        assert_eq!(
            parse_mise_version("2026.12.9 macos-arm64 (2026-12-15)"),
            Some((2026, 12, 9))
        );
        assert_eq!(parse_mise_version("2025.1.0\n"), Some((2025, 1, 0)));
        assert_eq!(parse_mise_version("not a version"), None);
        assert_eq!(parse_mise_version(""), None);
    }

    #[test]
    fn test_the_sandbox_config_pins_each_tool_and_declares_no_completions() {
        let tools = BTreeMap::from([
            ("just".to_string(), "1.59.0".to_string()),
            (
                "go:golang.org/x/tools/gopls".to_string(),
                "0.25.0".to_string(),
            ),
        ]);
        let table: toml::Table = toml::from_str(&sandbox_config(&tools)).unwrap();
        assert_eq!(table["tools"]["just"].as_str(), Some("1.59.0"));
        assert_eq!(
            table["tools"]["go:golang.org/x/tools/gopls"].as_str(),
            Some("0.25.0")
        );
        assert!(!table.contains_key("completions"));
    }

    #[test]
    fn test_the_installed_version_prefers_the_active_one() {
        let ls = serde_json::json!({
            "node": [
                {"version": "20.0.0", "installed": true, "active": false},
                {"version": "22.0.0", "installed": true, "active": true}
            ],
            "just": [{"version": "1.59.0", "installed": true}]
        });
        assert_eq!(installed_version(&ls, "node").as_deref(), Some("22.0.0"));
        assert_eq!(installed_version(&ls, "just").as_deref(), Some("1.59.0"));
        assert_eq!(installed_version(&ls, "missing"), None);
    }
}
