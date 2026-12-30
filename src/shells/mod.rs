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
/// Bundled files (`bundled = true`) are copied as they are: tools ship them to be
/// autoloaded from fpath.
const ZSH_AUTOLOAD_SHIM: &str = r#"
# Added by mise-completions-sync: call the completer when this script was
# written to be sourced and so only defined or registered it.
if [[ -n ${service-} ]] && (( ! ${compstate[nmatches]:-0} )); then
  local __mcs_fn=${_comps[$service]-}
  [[ $__mcs_fn == ${funcstack[1]} ]] && __mcs_fn=_$service
  if [[ $__mcs_fn == ${funcstack[1]} ]]; then
    # Call the running function only if the script redefined it: the new body
    # has no shim, so it cannot recurse.
    [[ ${functions[$__mcs_fn]} == *__mcs_fn* ]] && __mcs_fn=
  elif (( ${funcstack[(Ie)$__mcs_fn]} )); then
    # Already running: two files claim this command.
    __mcs_fn=
  fi
  if [[ -n $__mcs_fn ]] && (( ${+functions[$__mcs_fn]} )); then
    $__mcs_fn "$@"
  fi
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

    #[test]
    fn test_bash_and_fish_contents_unchanged() {
        let output = b"complete -F _gog gog\n";
        assert_eq!(completion_contents("bash", output), output);
        assert_eq!(completion_contents("fish", output), output);
    }
}
