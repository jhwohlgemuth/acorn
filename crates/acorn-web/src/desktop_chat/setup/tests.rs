use super::{Shell, Source};

#[test]
fn test_choice_values_round_trip() {
    assert!([Source::Hosted, Source::LmStudio, Source::Ollama]
        .into_iter()
        .all(|source| Source::from_value(source.value()) == source));
    assert!([Shell::Posix, Shell::PowerShell]
        .into_iter()
        .all(|shell| Shell::from_value(shell.value()) == shell));
}
#[test]
fn test_ollama_variables_name_the_page_origin_and_local_base() {
    let variables = Source::Ollama.variables("s".repeat(64).as_str(), "http://localhost:8080");
    assert_eq!(variables.first(), Some(&("ACORN_ASSISTANT_ACCESS", "s".repeat(64))));
    assert_eq!(variables.get(1), Some(&("ACORN_ASSISTANT_ORIGINS", "http://localhost:8080".to_owned())));
    assert!(variables.contains(&("ACORN_ASSISTANT_BASE_URL", "http://127.0.0.1:11434/v1".to_owned())));
    assert!(variables.contains(&("ACORN_ASSISTANT_MODEL", "llama3.2".to_owned())));
}
#[test]
fn test_posix_command_quotes_values_and_continues_lines() {
    let command = Shell::Posix.command(&[("ACORN_ASSISTANT_DATA_HANDLING", "It's local".to_owned())]);
    assert_eq!(
        command,
        "cd crates/acorn-web/assistant\nACORN_ASSISTANT_DATA_HANDLING='It'\\''s local' \\\nnpm start"
    );
}
#[test]
fn test_powershell_command_sets_environment_then_starts() {
    let command = Shell::PowerShell.command(&[("ACORN_ASSISTANT_DATA_HANDLING", "It's local".to_owned())]);
    assert_eq!(
        command,
        "cd crates/acorn-web/assistant\n$env:ACORN_ASSISTANT_DATA_HANDLING = 'It''s local'\nnpm start"
    );
}
