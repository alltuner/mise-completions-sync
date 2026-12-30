// ABOUTME: Shell-specific handling for completion files.
// ABOUTME: Each shell has different naming conventions and file-content needs for completions.

/// Get the completion filename for a given shell and tool
pub fn completion_filename(shell: &str, tool: &str) -> String {
    match shell {
        // ZSH: completions are named _toolname
        "zsh" => format!("_{tool}"),
        // Bash: completions are named toolname or toolname.bash
        "bash" => tool.to_string(),
        // Fish: completions are named toolname.fish
        "fish" => format!("{tool}.fish"),
        _ => tool.to_string(),
    }
}

/// Appended to the zsh completion files generated from a tool's command.
///
/// A zsh completion file in fpath is the body of an autoloaded function: the
/// first Tab runs it, and it must produce the matches itself. Some tools print a
/// script meant to be sourced instead (pnpm, gog's `compdef _gog gog`, bw's
/// `function _bw {...}`): run as the autoloaded body, it defines or registers
/// its completer but never calls it, so the first Tab completes nothing.
///
/// When the script added no matches, this calls the completer it registered for
/// the command, or else `_<command>`:
///
/// - If that is the running function and the script redefined it (its body no
///   longer holds this snippet), the script only defined the completer, so it is
///   called. The new body has no snippet, so the call cannot recurse.
/// - A function already on `funcstack` is never called otherwise. Two files that
///   claim the same command would call each other until zsh's nesting limit.
///
/// Scripts that call their completer when autoloaded (cobra and clap's
/// `funcstack` check, plain `_arguments` bodies) have added matches by then, so
/// they are not called twice. At a position with no matches they are, which only
/// repeats work that found nothing.
///
/// The function returns the status of the completer it called, or else the
/// script's own status, because `_main_complete` stops at the first completer
/// that returns 0 (`_approximate` after `_complete`, for example).
///
/// Bundled files (`bundled = true`) are copied as they are: tools ship them to be
/// autoloaded from fpath.
const ZSH_AUTOLOAD_SHIM: &str = r#"
# Added by mise-completions-sync: call the completer when this script was
# written to be sourced and so only defined or registered it.
local __mcs_ret=$?
if [[ -n ${service-} ]]; then
  if (( ! ${compstate[nmatches]:-0} )); then
    local __mcs_fn=${_comps[$service]-}
    [[ $__mcs_fn == ${funcstack[1]} ]] && __mcs_fn=_$service
    if [[ $__mcs_fn == ${funcstack[1]} ]]; then
      # Call the running function only if the script redefined it: the new
      # body has no shim, so it cannot recurse.
      [[ ${functions[$__mcs_fn]} == *__mcs_fn* ]] && __mcs_fn=
    elif (( ${funcstack[(Ie)$__mcs_fn]} )); then
      # Already running: two files claim this command.
      __mcs_fn=
    fi
    if [[ -n $__mcs_fn ]] && (( ${+functions[$__mcs_fn]} )); then
      $__mcs_fn "$@"
      return
    fi
  fi
  # Keep the script's status: a completer that returns 0 stops later ones.
  return __mcs_ret
fi
"#;

/// Turn a tool's completion output into the file written for a shell.
pub fn completion_contents(shell: &str, output: &[u8]) -> Vec<u8> {
    let mut contents = output.to_vec();
    if shell == "zsh" {
        if !contents.ends_with(b"\n") {
            contents.push(b'\n');
        }
        contents.extend_from_slice(ZSH_AUTOLOAD_SHIM.as_bytes());
    }
    contents
}

/// Extract tool name from a completion filename
pub fn tool_from_filename(shell: &str, filename: &str) -> Option<String> {
    match shell {
        "zsh" => filename.strip_prefix('_').map(String::from),
        "bash" => Some(filename.to_string()),
        "fish" => filename.strip_suffix(".fish").map(String::from),
        _ => Some(filename.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zsh_filename() {
        assert_eq!(completion_filename("zsh", "kubectl"), "_kubectl");
        assert_eq!(
            tool_from_filename("zsh", "_kubectl"),
            Some("kubectl".to_string())
        );
    }

    #[test]
    fn test_bash_filename() {
        assert_eq!(completion_filename("bash", "kubectl"), "kubectl");
        assert_eq!(
            tool_from_filename("bash", "kubectl"),
            Some("kubectl".to_string())
        );
    }

    #[test]
    fn test_fish_filename() {
        assert_eq!(completion_filename("fish", "kubectl"), "kubectl.fish");
        assert_eq!(
            tool_from_filename("fish", "kubectl.fish"),
            Some("kubectl".to_string())
        );
    }

    #[test]
    fn test_zsh_contents_get_autoload_shim() {
        let contents = completion_contents("zsh", b"#compdef gog\ncompdef _gog gog");
        let text = String::from_utf8(contents).unwrap();
        assert!(text.starts_with("#compdef gog\ncompdef _gog gog\n"));
        assert!(text.ends_with(ZSH_AUTOLOAD_SHIM));
    }

    #[test]
    fn test_zsh_output_ending_in_newline_gets_no_extra_line() {
        let output = b"#compdef bw\nfunction _bw {\n  _arguments\n}\n";
        let mut expected = output.to_vec();
        expected.extend_from_slice(ZSH_AUTOLOAD_SHIM.as_bytes());
        assert_eq!(completion_contents("zsh", output), expected);
    }

    #[test]
    fn test_zsh_shim_keeps_compdef_on_the_first_line() {
        let contents = completion_contents("zsh", b"#compdef uv uvx\n_arguments\n");
        assert!(contents.starts_with(b"#compdef uv uvx\n"));
    }

    /// The fpath a real zsh test gets: one folder per slice, in fpath order,
    /// each file as (name, tool output).
    type Fpath<'a> = &'a [&'a [(&'a str, &'a str)]];

    /// Write `fpath` through `completion_contents`, start an interactive zsh
    /// with only those folders in front of its own fpath, type `line`, press Tab
    /// once and return the number of matches and the terminal output.
    ///
    /// Returns `None` when zsh is not installed, except in CI, where that fails.
    fn zsh_first_tab(
        name: &str,
        fpath: Fpath,
        completer: Option<&str>,
        line: &str,
    ) -> Option<(u32, String)> {
        if std::process::Command::new("zsh")
            .arg("--version")
            .output()
            .is_err()
        {
            assert!(
                std::env::var_os("CI").is_none(),
                "zsh is required for this test in CI"
            );
            eprintln!("skipping {name}: zsh is not installed");
            return None;
        }

        let root =
            std::env::temp_dir().join(format!("misecompsync-zsh-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut dirs = Vec::new();
        for (i, files) in fpath.iter().enumerate() {
            let dir = root.join(format!("fpath{i}"));
            std::fs::create_dir_all(&dir).unwrap();
            for (file, output) in *files {
                std::fs::write(
                    dir.join(file),
                    completion_contents("zsh", output.as_bytes()),
                )
                .unwrap();
            }
            dirs.push(format!("'{}'", dir.display()));
        }
        let zdotdir = root.join("zdotdir");
        std::fs::create_dir_all(&zdotdir).unwrap();
        let log = zdotdir.join("log");
        let completer = completer
            .map(|c| format!("zstyle ':completion:*' completer {c}\n"))
            .unwrap_or_default();
        // `-u`: compaudit can flag temp folders as insecure, and its prompt would
        // swallow the typed line.
        let zshrc = format!(
            "fpath=({dirs} $fpath)\n\
             autoload -Uz compinit && compinit -u -D\n\
             FUNCNEST=50\n\
             {completer}\
             _mcs_test_tab() {{ _main_complete; print -r -- $compstate[nmatches] > '{log}'; }}\n\
             zle -C mcs-test-tab complete-word _mcs_test_tab\n\
             bindkey '^I' mcs-test-tab\n\
             print READY\n",
            dirs = dirs.join(" "),
            log = log.display(),
        );
        std::fs::write(zdotdir.join(".zshrc"), zshrc).unwrap();
        let driver = root.join("first_tab.zsh");
        std::fs::write(&driver, include_str!("first_tab.zsh")).unwrap();

        let status = std::process::Command::new("zsh")
            .arg("-f")
            .arg(&driver)
            .arg(&zdotdir)
            .arg(line)
            .status()
            .unwrap();
        assert!(status.success(), "the zsh driver failed for {name}");
        let terminal = std::fs::read_to_string(zdotdir.join("pty")).unwrap_or_default();
        let matches = std::fs::read_to_string(&log)
            .unwrap_or_else(|_| panic!("no Tab result for {name}; terminal:\n{terminal}"));
        let _ = std::fs::remove_dir_all(&root);
        Some((matches.trim().parse().unwrap(), terminal))
    }

    #[test]
    fn test_zsh_script_that_only_registers_its_completer_completes_on_first_tab() {
        let output = "#compdef mcsfx_src\n\
                      _mcsfx_src_impl() { compadd alpha beta }\n\
                      compdef _mcsfx_src_impl mcsfx_src\n";
        let fpath: Fpath = &[&[("_mcsfx_src", output)]];
        if let Some((matches, terminal)) = zsh_first_tab("registers", fpath, None, "mcsfx_src ") {
            assert_eq!(matches, 2, "{terminal}");
        }
    }

    #[test]
    fn test_zsh_file_that_only_defines_its_function_completes_on_first_tab() {
        let output = "#compdef mcsfx_fn\n\nfunction _mcsfx_fn {\n  compadd one two\n}\n";
        let fpath: Fpath = &[&[("_mcsfx_fn", output)]];
        if let Some((matches, terminal)) = zsh_first_tab("defines", fpath, None, "mcsfx_fn ") {
            assert_eq!(matches, 2, "{terminal}");
        }
    }

    #[test]
    fn test_zsh_script_that_calls_itself_runs_once() {
        // `-2` keeps duplicate matches, so a second call would show.
        let output = "#compdef mcsfx_self\n\
                      _mcsfx_self() { compadd -2 -V self -- x y z }\n\
                      if [ \"$funcstack[1]\" = \"_mcsfx_self\" ]; then _mcsfx_self \"$@\"; fi\n";
        let fpath: Fpath = &[&[("_mcsfx_self", output)]];
        if let Some((matches, terminal)) = zsh_first_tab("self", fpath, None, "mcsfx_self ") {
            assert_eq!(matches, 3, "{terminal}");
        }
    }

    #[test]
    fn test_zsh_files_that_claim_one_command_do_not_recurse() {
        let both = "#compdef mcsfx_a mcsfx_b\n_arguments '1: :(sync lock)'\n";
        let own = "#compdef mcsfx_b\n_arguments '1: :(run tool)'\n";
        let fpath: Fpath = &[&[("_mcsfx_a", both)], &[("_mcsfx_b", own)]];
        if let Some((matches, terminal)) = zsh_first_tab("claims", fpath, None, "mcsfx_b zzz") {
            assert_eq!(matches, 0, "{terminal}");
            assert!(!terminal.contains("maximum nested"), "{terminal}");
        }
    }

    #[test]
    fn test_zsh_completer_status_lets_approximate_run() {
        let output = "#compdef mcsfx_plain\n_arguments '1: :(alpha)'\n";
        let fpath: Fpath = &[&[("_mcsfx_plain", output)]];
        let completer = Some("_complete _approximate");
        if let Some((matches, terminal)) =
            zsh_first_tab("status", fpath, completer, "mcsfx_plain alpah")
        {
            assert_eq!(matches, 1, "{terminal}");
        }
    }

    #[test]
    fn test_bash_and_fish_contents_unchanged() {
        let output = b"complete -F _gog gog\n";
        assert_eq!(completion_contents("bash", output), output);
        assert_eq!(completion_contents("fish", output), output);
    }
}
