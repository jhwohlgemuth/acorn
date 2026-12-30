#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use alloc::sync::Arc;
use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs::{create_dir_all, read_dir, remove_dir_all};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use tracing_subscriber::fmt::MakeWriter;

static TEST_DIR_COUNTER: AtomicUsize = AtomicUsize::new(0);
/// Shared buffer that collects `tracing` output written by a test subscriber
#[derive(Clone, Default)]
pub(crate) struct LogBuffer(Arc<Mutex<Vec<u8>>>);
/// Writer handed to `tracing_subscriber` for one event; appends to its [`LogBuffer`]
pub(crate) struct LogBufferWriter(Arc<Mutex<Vec<u8>>>);
/// RAII cleanup helper for test directories
pub(crate) struct TestCleanup {
    path: PathBuf,
}
impl LogBuffer {
    /// Captured output as UTF-8 text (lossy, so a bad byte never hides the rest)
    pub fn text(&self) -> String {
        let bytes = self.0.lock().expect("lock log buffer").clone();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}
impl<'a> MakeWriter<'a> for LogBuffer {
    type Writer = LogBufferWriter;
    fn make_writer(&'a self) -> Self::Writer {
        LogBufferWriter(self.0.clone())
    }
}
impl Write for LogBufferWriter {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        match self.0.lock() {
            | Ok(mut logs) => {
                logs.extend_from_slice(buffer);
                Ok(buffer.len())
            }
            | Err(why) => Err(std::io::Error::other(why.to_string())),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl TestCleanup {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}
impl Drop for TestCleanup {
    fn drop(&mut self) {
        if self.path.exists() {
            let _ = remove_dir_all(&self.path);
        }
    }
}
/// Run `operation` under a plain-text `tracing` subscriber (default INFO level) and return its result with the captured logs
///
/// The result is returned unchanged, so callers can assert on errors and values alongside log content.
pub(crate) fn capture_logs<T>(operation: impl FnOnce() -> T) -> (T, String) {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt().with_ansi(false).with_writer(logs.clone()).finish();
    let result = tracing::subscriber::with_default(subscriber, operation);
    (result, logs.text())
}
/// Get path to test fixtures relative to workspace root
pub(crate) fn fixture_path(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("tests")
        .join("fixtures")
        .join(path)
}
/// Test helper to recursively check if a directory contains any files
pub(crate) fn has_any_file(path: &PathBuf) -> bool {
    match read_dir(path) {
        | Ok(entries) => entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .any(|entry_path| match entry_path.is_file() {
                | true => true,
                | false => has_any_file(&entry_path),
            }),
        | Err(_) => false,
    }
}
/// Create a temporary test directory under target/test_artifacts
pub(crate) fn temp_test_dir(test_name: &str) -> PathBuf {
    let unique = TEST_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("target")
        .join("test_artifacts")
        .join(format!("{test_name}-{}-{unique}", std::process::id()));
    let _ = remove_dir_all(&temp);
    let _ = create_dir_all(&temp);
    // A canonical Windows path starts with `\\?\`, which globs and path comparisons do not accept.
    if cfg!(windows) {
        temp
    } else {
        temp.canonicalize().unwrap_or(temp)
    }
}
