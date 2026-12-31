pub(crate) mod agent;
pub(crate) mod server;
pub(crate) mod util;

#[test]
fn test_completion_scripts_include_nested_commands() {
    for shell in [
        super::CompletionShell::Bash,
        super::CompletionShell::Fish,
        super::CompletionShell::Powershell,
        super::CompletionShell::Zsh,
    ] {
        let mut output = Vec::new();
        super::write_completions(shell, &mut output);
        let script = String::from_utf8(output).unwrap();
        assert!(script.contains("check"), "{shell:?}");
        assert!(script.contains("export"), "{shell:?}");
        assert!(script.contains("runner"), "{shell:?}");
        assert!(script.contains("offline"), "{shell:?}");
    }
}
#[test]
fn test_completion_shells_are_limited_to_checked_in_formats() {
    use clap::Parser;
    for shell in ["bash", "fish", "powershell", "zsh"] {
        let parsed = super::Arguments::try_parse_from(["acorn", "--show-completions", shell]);
        assert!(parsed.is_ok(), "{shell}");
    }
    assert!(super::Arguments::try_parse_from(["acorn", "--show-completions", "elvish"]).is_err());
}
