//! ACP agent stand-in that answers without a model.
use acorn_cmd::{find_executable, CommandSpec};
use std::{ffi::OsStr, path::PathBuf, sync::LazyLock};
use tempfile::{tempdir, TempDir};

/// The compiled stand-in with the directory that holds it.
pub(crate) static FAKE: LazyLock<(TempDir, PathBuf)> = LazyLock::new(|| {
    let directory = tempdir().expect("fake agent directory");
    let source = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/acp/fake_agent.rs");
    let executable = directory.path().join(format!("fake-agent{}", std::env::consts::EXE_SUFFIX));
    let rustc = find_executable("rustc").expect("rustc");
    let arguments = [OsStr::new(source), OsStr::new("-o"), executable.as_os_str()];
    let output = CommandSpec::new(rustc).args(arguments).output().expect("compile the fake agent");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    (directory, executable)
});
/// Run with the stand-in reporting a version that every agent accepts.
pub(crate) fn with_fake<T>(variables: &[(&str, Option<&str>)], run: impl FnOnce() -> T) -> T {
    let version = ("ACORN_FAKE_VERSION", Some("9.0.0"));
    temp_env::with_vars(variables.iter().copied().chain([version]).collect::<Vec<_>>(), run)
}
