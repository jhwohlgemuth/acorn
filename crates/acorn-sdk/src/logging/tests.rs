use super::*;
use crate::terminal::write_stdout;
use std::process::{Command, Output};
use tracing::debug;

const LEVEL: &str = "SDK_TEST_LOG_LEVEL";
const PROGRAM: &str = "SDK_TEST_PROGRAM";
/// Run [`test_program`] in its own process, because logging starts once for each process.
fn program(kind: &str, variables: &[(&str, &str)]) -> Output {
    let path = env::current_exe().unwrap();
    let mut command = Command::new(path);
    command.args(["--exact", "logging::tests::test_program", "--nocapture"]);
    command
        .env_remove(LEVEL)
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .env(PROGRAM, kind);
    command.envs(variables.iter().copied()).output().unwrap()
}
fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn test_filter_rejects_a_level_that_does_not_exist() {
    let output = program("result", &[(LEVEL, "sprout=loud")]);
    let shown = text(&output.stderr);
    assert_eq!(output.status.code(), Some(exitcode::SOFTWARE));
    assert!(shown.contains("FAIL") && shown.contains("Read SDK_TEST_LOG_LEVEL"), "{shown}");
}
#[test]
fn test_program() {
    let kind = env::var(PROGRAM).unwrap_or_default();
    if !kind.is_empty() {
        let code = run(LEVEL, LevelFilter::DEBUG, || {
            write_stdout("{\"kind\": \"result\"}\n");
            debug!("=> {} details", Label::using());
            match kind.as_str() {
                | "result" => Ok(()),
                | _ => Err(eyre!("inner\u{1b}[2J").wrap_err("Read note.json")),
            }
        });
        // `ExitCode` hides its value, so compare it with the two that `run` returns.
        let codes = [exitcode::OK, exitcode::SOFTWARE];
        let value = codes.into_iter().find(|value| ExitCode::from(u8::try_from(*value).unwrap()) == code);
        std::process::exit(value.unwrap_or(1));
    }
}
#[test]
fn test_run_colors_the_log_unless_told_not_to() {
    let forced = [("CLICOLOR_FORCE", "1")];
    let colored = text(&program("result", &forced).stderr);
    let piped = text(&program("result", &[]).stderr);
    assert!(colored.contains("\u{1b}["));
    assert!(!piped.contains('\u{1b}'), "a pipe has no color");
    assert!(
        !colored.contains("\\x1b") && !piped.contains("\\x1b"),
        "color codes are not shown as text"
    );
    assert!(!text(&program("result", &[("NO_COLOR", "1")]).stderr).contains('\u{1b}'));
}
#[test]
fn test_run_exits_with_a_named_code_and_the_reason() {
    let output = program("failure", &[("CLICOLOR_FORCE", "1")]);
    let shown = text(&output.stderr);
    assert_eq!(output.status.code(), Some(exitcode::SOFTWARE));
    assert!(shown.contains("Read note.json: inner\\u{1b}[2J"), "{shown}");
}
#[test]
fn test_run_keeps_the_log_out_of_standard_output() {
    let output = program("result", &[]);
    assert_eq!(output.status.code(), Some(exitcode::OK));
    assert!(text(&output.stdout).lines().any(|line| line == "{\"kind\": \"result\"}"));
    assert!(!text(&output.stdout).contains("details"));
    assert!(text(&output.stderr).contains("details"));
}
#[test]
fn test_run_lets_the_variable_replace_the_level() {
    assert!(!text(&program("result", &[(LEVEL, "error")]).stderr).contains("details"));
    assert!(
        text(&program("result", &[(LEVEL, "")]).stderr).contains("details"),
        "an empty value does not count"
    );
}
