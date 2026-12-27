use super::*;
use std::{
    env,
    process::{Command, Stdio},
};

const PROGRAM: &str = "SDK_TEST_ECHO";

#[test]
fn test_echo() {
    if env::var_os(PROGRAM).is_some() {
        let streams = [is_stdin_piped(), is_stdout_piped()];
        write_stdout(format!("{streams:?} {}", read_stdin().unwrap_or_default()));
    }
}
#[test]
fn test_piped_text_is_read_and_written_as_it_is() {
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["--exact", "terminal::tests::test_echo", "--nocapture"])
        .env(PROGRAM, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all("één\n<two>\n\n".as_bytes()).unwrap();
    let output = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    assert!(output.contains("[true, true] één\n<two>\n\n"), "{output}");
}
