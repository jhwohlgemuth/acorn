//! Status labels, and helpers for programs that read from and write to pipes.
//!
//! Results go to standard output with [`write_stdout`]; everything else goes to the log. Labels carry color codes, which
//! [`logging`](crate::logging) removes where they would not show.
pub use acorn_host::terminal::{escape_controls, stdout_text, Label};
use std::io::{self, IsTerminal, Write};

/// Whether another program or a file supplies standard input, as in `echo "text" | app`.
#[must_use]
pub fn is_stdin_piped() -> bool {
    !io::stdin().is_terminal()
}
/// Whether another program or a file receives standard output, as in `app | jq`.
#[must_use]
pub fn is_stdout_piped() -> bool {
    !io::stdout().is_terminal()
}
/// Reads all piped text, or nothing when a person would have to type it or the input is not UTF-8.
#[must_use]
pub fn read_stdin() -> Option<String> {
    is_stdin_piped().then(io::stdin).and_then(|input| io::read_to_string(input.lock()).ok())
}
/// Writes a result to standard output as it is, without adding a line break.
///
/// A reader that stops early, as `head` does, is not an error, so failures to write are ignored.
pub fn write_stdout(value: impl AsRef<str>) {
    let mut output = io::stdout().lock();
    let _ = output.write_all(value.as_ref().as_bytes());
    let _ = output.flush();
}

#[cfg(test)]
mod tests;
