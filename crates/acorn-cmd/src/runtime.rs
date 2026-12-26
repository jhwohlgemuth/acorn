//! Command runtime and process specifications
use crate::execution::{self, CaptureLimits, CommandError, ExecutionOptions, ExecutionResult, ProcessTermination};
use core::{
    iter::{once, repeat_n},
    time::Duration,
};
#[cfg(feature = "shell-lint")]
use shuck_linter::{lint, AnalysisRequest, Diagnostic, LinterSettings, Severity as LintSeverity, ShellDialect};
#[cfg(feature = "shell-lint")]
use shuck_parser::parser::Parser;
use std::{
    env,
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Output, Stdio},
};
use tracing::warn;

#[cfg(feature = "shell-lint")]
const SHELL_LINT_MIN_SEVERITY: &str = "ACORN_SHELL_LINT_MIN_SEVERITY";
#[cfg(feature = "shell-lint")]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum Severity {
    Hint,
    Warning,
    Error,
}
/// Immutable specification for one native command invocation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandSpec {
    args: Vec<OsString>,
    clear_env: bool,
    current_dir: Option<PathBuf>,
    envs: Vec<(OsString, OsString)>,
    program: OsString,
    withheld: Vec<OsString>,
}
#[cfg(feature = "shell-lint")]
pub(crate) struct Linter;
impl From<&CommandSpec> for Command {
    fn from(spec: &CommandSpec) -> Self {
        let mut command = Self::new(&spec.program);
        if spec.clear_env {
            command.env_clear();
        }
        spec.withheld.iter().for_each(|key| {
            command.env_remove(key);
        });
        command.args(&spec.args).envs(spec.envs.iter().map(|(key, value)| (key, value)));
        if let Some(path) = &spec.current_dir {
            command.current_dir(path);
        }
        command
    }
}
impl CommandSpec {
    /// Append one command argument.
    pub fn arg(mut self, argument: impl Into<OsString>) -> Self {
        self.args.push(argument.into());
        self
    }
    /// Append command arguments in iterator order.
    pub fn args<I, S>(mut self, arguments: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        self.args.extend(arguments.into_iter().map(Into::into));
        self
    }
    /// Return whether the configured program can be discovered on this host.
    pub fn available(&self) -> bool {
        find_executable(&self.program).is_some()
    }
    /// Run the command with managed process-group lifecycle and checked outcome semantics.
    pub fn checked_execute(&self, options: &ExecutionOptions) -> Result<ExecutionResult, CommandError> {
        self.execute(options).and_then(|result| match result.termination() {
            | ProcessTermination::Cancelled => Err(CommandError::Cancelled(Box::new(result))),
            | ProcessTermination::TimedOut => Err(CommandError::TimedOut(Box::new(result))),
            | ProcessTermination::Exited if result.status().is_some_and(|status| status.success()) => Ok(result),
            | ProcessTermination::Exited => Err(CommandError::NonZeroExit(Box::new(result))),
        })
    }
    /// Run the command and return an error for a non-success exit status.
    pub fn checked_output(&self) -> io::Result<Output> {
        checked(self.output())
    }
    /// Run the command within `timeout` and return an error for a non-success exit status.
    pub fn checked_output_with_timeout(&self, timeout: Duration) -> io::Result<Output> {
        checked(self.output_with_timeout(timeout))
    }
    /// Set the child process working directory.
    pub fn current_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.current_dir = Some(path.into());
        self
    }
    /// Set one child environment override.
    pub fn env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.envs.push((key.into(), value.into()));
        self
    }
    /// Remove inherited environment variables before applying explicit overrides.
    pub fn env_clear(mut self) -> Self {
        self.clear_env = true;
        self
    }
    /// Keep one inherited environment variable from the child. An explicit override with the same name still applies.
    pub fn env_remove(mut self, key: impl Into<OsString>) -> Self {
        self.withheld.push(key.into());
        self
    }
    /// Set child environment overrides in iterator order.
    pub fn envs<I, K, V>(mut self, envs: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<OsString>,
        V: Into<OsString>,
    {
        self.envs.extend(envs.into_iter().map(|(key, value)| (key.into(), value.into())));
        self
    }
    /// Run the command with managed process-group lifecycle and structured output.
    pub fn execute(&self, options: &ExecutionOptions) -> Result<ExecutionResult, CommandError> {
        execution::execute(&mut Command::from(self), options)
    }
    /// Create a command specification for `program`.
    pub fn new(program: impl Into<OsString>) -> Self {
        Self {
            args: Vec::new(),
            clear_env: false,
            current_dir: None,
            envs: Vec::new(),
            program: program.into(),
            withheld: Vec::new(),
        }
    }
    /// Run the command and capture standard output and error.
    pub fn output(&self) -> io::Result<Output> {
        into_process_output(self.execute(&ExecutionOptions::new().with_capture_limits(CaptureLimits::unlimited())))
    }
    /// Run the command within `timeout` and capture standard output and error.
    pub fn output_with_timeout(&self, timeout: Duration) -> io::Result<Output> {
        let options = ExecutionOptions::new()
            .with_capture_limits(CaptureLimits::unlimited())
            .with_timeout(timeout);
        into_process_output(self.execute(&options))
    }
    /// Spawn the configured command without managed descendant cleanup.
    ///
    /// The caller owns the returned direct child and every descendant lifecycle. Use [`Self::execute`] for supervised execution.
    pub fn spawn(&self) -> io::Result<Child> {
        Command::from(self).spawn()
    }
}
#[cfg(feature = "shell-lint")]
impl Linter {
    pub(crate) fn dialect(shell: &str) -> Option<ShellDialect> {
        match shell {
            | "bash" => Some(ShellDialect::Bash),
            | "sh" => Some(ShellDialect::Sh),
            | "dash" => Some(ShellDialect::Dash),
            | "ksh" => Some(ShellDialect::Ksh),
            | "mksh" => Some(ShellDialect::Mksh),
            | "zsh" => Some(ShellDialect::Zsh),
            | _ => None,
        }
    }
    fn error(diagnostics: &[Diagnostic]) -> io::Error {
        let extra = diagnostics.len().saturating_sub(5);
        let rendered = diagnostics
            .iter()
            .take(5)
            .map(|diagnostic| format!("{} {}", diagnostic.code(), diagnostic.message))
            .chain((extra > 0).then(|| format!("... and {extra} more")))
            .collect::<Vec<String>>()
            .join(" | ");
        io::Error::other(format!("shell lint failed: {rendered}"))
    }
    pub(crate) fn run(shell: &str, command: &str) -> io::Result<()> {
        match Self::dialect(shell) {
            | Some(dialect) => {
                let parse_result = Parser::with_dialect(command, dialect.parser_dialect()).parse();
                let settings = LinterSettings::default().with_shell(dialect);
                let diagnostics = lint(AnalysisRequest::from_parse_result(&parse_result, command, &settings));
                let filtered = Severity::at_or_above(diagnostics, Severity::minimum());
                if filtered.is_empty() {
                    Ok(())
                } else {
                    Err(Self::error(&filtered))
                }
            }
            | None => Ok(()),
        }
    }
}
#[cfg(feature = "shell-lint")]
impl From<Severity> for LintSeverity {
    fn from(value: Severity) -> Self {
        match value {
            | Severity::Hint => LintSeverity::Hint,
            | Severity::Warning => LintSeverity::Warning,
            | Severity::Error => LintSeverity::Error,
        }
    }
}
#[cfg(feature = "shell-lint")]
impl From<&str> for Severity {
    fn from(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            | "warning" | "warn" => Self::Warning,
            | "error" | "err" => Self::Error,
            | _ => Self::Hint,
        }
    }
}
#[cfg(feature = "shell-lint")]
impl From<LintSeverity> for Severity {
    fn from(value: LintSeverity) -> Self {
        match value {
            | LintSeverity::Hint => Severity::Hint,
            | LintSeverity::Warning => Severity::Warning,
            | LintSeverity::Error => Severity::Error,
        }
    }
}
#[cfg(feature = "shell-lint")]
impl Severity {
    pub(crate) fn at_or_above(diagnostics: Vec<Diagnostic>, minimum_severity: Self) -> Vec<Diagnostic> {
        diagnostics
            .into_iter()
            .filter(|diagnostic| Self::from(diagnostic.severity) >= minimum_severity)
            .collect()
    }
    pub(crate) fn minimum() -> Self {
        env::var(SHELL_LINT_MIN_SEVERITY)
            .ok()
            .map(|value| Self::from(value.as_str()))
            .unwrap_or(Self::Hint)
    }
}
fn checked(result: io::Result<Output>) -> io::Result<Output> {
    result.and_then(|output| match output.status.success() {
        | true => Ok(output),
        | false => {
            let detail = redact(String::from_utf8_lossy(&output.stderr).trim());
            let message = match detail.is_empty() {
                | true => format!("command exited with status {}", output.status),
                | false => format!("command exited with status {} — {detail}", output.status),
            };
            Err(io::Error::other(message))
        }
    })
}
/// Render a program and arguments using the diagnostic grammar accepted by [`parse_sh`].
///
/// Execution never uses this string. Non-UTF-8 operating-system strings are rendered lossily for diagnostics.
pub fn command_string(binary: impl AsRef<OsStr>, args: &[OsString]) -> String {
    once(escape(&binary.as_ref().to_string_lossy()))
        .chain(args.iter().map(|argument| escape(&argument.to_string_lossy())))
        .collect::<Vec<_>>()
        .join(" ")
}
fn command_with_args<I, S>(binary: &str, args: I, dir: Option<&Path>) -> Command
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    let mut cmd = Command::new(binary);
    cmd.args(args);
    if let Some(dir) = dir {
        cmd.current_dir(dir);
    }
    cmd
}
fn escape(value: &str) -> String {
    if value.is_empty() {
        "\"\"".to_string()
    } else if value.chars().any(|ch| ch.is_whitespace() || matches!(ch, '"' | '\'' | '\\' | '#')) {
        format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        value.to_string()
    }
}
#[cfg(not(windows))]
fn executable_candidates(directory: &Path, program: &Path) -> Vec<PathBuf> {
    vec![directory.join(program)]
}
#[cfg(windows)]
fn executable_candidates(directory: &Path, program: &Path) -> Vec<PathBuf> {
    match program.extension().is_some() {
        | true => vec![directory.join(program)],
        | false => env::var_os("PATHEXT")
            .and_then(|value| value.into_string().ok())
            .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".to_string())
            .split(';')
            .filter(|extension| !extension.is_empty())
            .map(|extension| directory.join(program).with_extension(extension.trim_start_matches('.')))
            .collect(),
    }
}
/// Find an executable by explicit path or by searching the process `PATH`.
pub fn find_executable(program: impl AsRef<OsStr>) -> Option<PathBuf> {
    let program = PathBuf::from(program.as_ref());
    match program.components().count() > 1 {
        | true => is_executable(&program).then_some(program),
        | false => env::var_os("PATH")
            .into_iter()
            .flat_map(|paths| env::split_paths(&paths).collect::<Vec<_>>())
            .flat_map(|directory| executable_candidates(&directory, &program))
            .find(|candidate| is_executable(candidate)),
    }
}
fn into_process_output(result: Result<ExecutionResult, CommandError>) -> io::Result<Output> {
    match result {
        | Ok(result) => match result.termination() {
            | ProcessTermination::Exited => result
                .into_output()
                .ok_or_else(|| io::Error::other("managed command exited without a process status")),
            | ProcessTermination::TimedOut => Err(io::Error::new(io::ErrorKind::TimedOut, "command timed out")),
            | ProcessTermination::Cancelled => Err(io::Error::new(io::ErrorKind::Interrupted, "command was cancelled")),
        },
        | Err(why) => Err(io::Error::other(why)),
    }
}
#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}
#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}
fn log_command(binary: &str, args: &[OsString], dir: Option<&Path>) {
    let rendered = once(escape(binary)).chain(redact_args(args)).collect::<Vec<_>>().join(" ");
    let cwd = dir.map(|path| path.display().to_string()).unwrap_or_else(|| "<current>".to_string());
    warn!(cwd, "=>  RUN ▶ {rendered}");
}
fn log_shell_command(shell: &str, shell_args: &[&str], command: &str, dir: Option<&Path>) {
    let args = shell_args
        .iter()
        .map(|value| OsString::from(*value))
        .chain(once(OsString::from(command)))
        .collect::<Vec<OsString>>();
    log_command(shell, &args, dir);
}
/// Parse a command string using `shell-words` syntax without expansion or shell execution.
///
/// Returns exactly one program and its ordered arguments, preserving quoted spaces and empty quoted arguments.
pub fn parse_sh(cmd: &str) -> io::Result<(String, Vec<String>)> {
    shell_words::split(cmd)
        .map_err(|e| io::Error::other(format!("failed to parse command string: {e}")))
        .and_then(|parts| {
            let mut parts = parts.into_iter();
            match parts.next() {
                | Some(binary) => {
                    let args: Vec<String> = parts.collect();
                    Ok((binary, args))
                }
                | None => Err(io::Error::other("empty command string")),
            }
        })
}
/// Quote `value` as one PowerShell argument for a native program.
///
/// PowerShell treats typographic single quotes as quotes too, so all of them are doubled.
pub fn quote_powershell(value: &str) -> io::Result<String> {
    if value.contains('"') || value.chars().any(char::is_control) {
        let message = "PowerShell arguments must not contain double quotes or control characters";
        Err(io::Error::new(io::ErrorKind::InvalidInput, message))
    } else {
        let doubled = value.chars().flat_map(|character| {
            let quote = matches!(character, '\'' | '\u{2018}'..='\u{201B}');
            repeat_n(character, if quote { 2 } else { 1 })
        });
        Ok(format!("'{}'", doubled.collect::<String>()))
    }
}
/// Remove registry authorization details from diagnostic text.
pub fn redact(value: &str) -> String {
    value
        .lines()
        .map(|line| match line.to_ascii_lowercase().contains("authorization") {
            | true => "auth=[REDACTED]",
            | false => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}
/// Render command arguments while replacing values of common secret flags.
pub fn redact_args(args: &[OsString]) -> Vec<String> {
    let sensitive_flags = ["--api-key", "--api-token", "--password", "--registration-token", "--secret", "--token"];
    args.iter()
        .scan(false, |redact_next, arg| {
            let raw = arg.to_string_lossy();
            let rendered = if *redact_next {
                *redact_next = false;
                "[REDACTED]".to_string()
            } else {
                match raw.split_once('=') {
                    | Some((flag, _)) if sensitive_flags.contains(&flag) => format!("{flag}=[REDACTED]"),
                    | _ => {
                        *redact_next = sensitive_flags.contains(&raw.as_ref());
                        escape(&raw)
                    }
                }
            };
            Some(rendered)
        })
        .collect::<Vec<_>>()
}
/// Run a command, capture output, with optional working directory.
#[doc(hidden)]
pub fn run_output<I, S>(binary: impl AsRef<str>, args: I, dir: Option<&Path>) -> io::Result<Output>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    run_output_with_env(binary, args, dir, core::iter::empty::<(OsString, OsString)>())
}
/// Run a command, capture output, with an optional working directory and child-process environment overrides.
#[doc(hidden)]
pub fn run_output_with_env<I, S, E, K, V>(binary: impl AsRef<str>, args: I, dir: Option<&Path>, envs: E) -> io::Result<Output>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
    E: IntoIterator<Item = (K, V)>,
    K: AsRef<OsStr>,
    V: AsRef<OsStr>,
{
    let binary = binary.as_ref();
    let args = args.into_iter().map(|value| value.as_ref().to_os_string()).collect::<Vec<OsString>>();
    log_command(binary, &args, dir);
    let mut cmd = command_with_args(binary, &args, dir);
    cmd.envs(envs);
    cmd.output()
}
/// Run a command with standard-input bytes and capture its output.
#[doc(hidden)]
pub fn run_output_with_stdin<I, S>(binary: impl AsRef<str>, args: I, dir: Option<&Path>, input: &[u8]) -> io::Result<Output>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let binary = binary.as_ref();
    let args = args.into_iter().map(|value| value.as_ref().to_os_string()).collect::<Vec<OsString>>();
    log_command(binary, &args, dir);
    let mut cmd = command_with_args(binary, &args, dir);
    cmd.stdin(Stdio::piped());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    cmd.spawn().and_then(|mut child| {
        child
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("failed to open command standard input"))
            .and_then(|mut stdin| stdin.write_all(input))
            .and_then(|()| child.wait_with_output())
    })
}
/// Run a command with standard input streamed from a file and capture its output.
#[doc(hidden)]
pub fn run_output_with_stdin_file<I, S>(binary: impl AsRef<OsStr>, args: I, path: &Path) -> io::Result<Output>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let binary = binary.as_ref();
    let args = args.into_iter().map(|value| value.as_ref().to_os_string()).collect::<Vec<OsString>>();
    log_command(&binary.to_string_lossy(), &args, None);
    File::open(path).and_then(|file| Command::new(binary).args(&args).stdin(Stdio::from(file)).output())
}
/// Run a command string using a shell, capture output, with optional working directory.
#[doc(hidden)]
pub fn run_shell_output(shell: &str, shell_args: &[&str], command: &str, dir: Option<&Path>) -> io::Result<Output> {
    log_shell_command(shell, shell_args, command, dir);
    #[cfg(feature = "shell-lint")]
    {
        Linter::run(shell, command).and_then(|()| {
            let mut cmd = shell_command(shell, shell_args, command, dir);
            cmd.output()
        })
    }
    #[cfg(not(feature = "shell-lint"))]
    {
        let mut cmd = shell_command(shell, shell_args, command, dir);
        cmd.output()
    }
}
/// Run a command string using a shell, check status only, with optional working directory.
#[doc(hidden)]
pub fn run_shell_status(shell: &str, shell_args: &[&str], command: &str, dir: Option<&Path>) -> io::Result<ExitStatus> {
    log_shell_command(shell, shell_args, command, dir);
    #[cfg(feature = "shell-lint")]
    {
        Linter::run(shell, command).and_then(|()| {
            let mut cmd = shell_command(shell, shell_args, command, dir);
            cmd.status()
        })
    }
    #[cfg(not(feature = "shell-lint"))]
    {
        let mut cmd = shell_command(shell, shell_args, command, dir);
        cmd.status()
    }
}
/// Run a command, check status only, with optional working directory.
#[doc(hidden)]
pub fn run_status<I, S>(binary: &str, args: I, dir: Option<&Path>) -> io::Result<ExitStatus>
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    let args = args.into_iter().map(|value| value.as_ref().to_os_string()).collect::<Vec<OsString>>();
    log_command(binary, &args, dir);
    let mut cmd = command_with_args(binary, &args, dir);
    cmd.status()
}
fn shell_command(shell: &str, shell_args: &[&str], command: &str, dir: Option<&Path>) -> Command {
    let mut cmd = command_with_args(shell, shell_args, dir);
    cmd.arg(command);
    cmd
}
/// Spawn a detached-input command with inherited standard error.
#[doc(hidden)]
pub fn spawn<I, S>(binary: impl AsRef<OsStr>, args: I, dir: Option<&Path>) -> io::Result<Child>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let binary = binary.as_ref();
    let args = args.into_iter().map(|value| value.as_ref().to_os_string()).collect::<Vec<OsString>>();
    log_command(&binary.to_string_lossy(), &args, dir);
    let mut command = Command::new(binary);
    command.args(&args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::inherit());
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    command.spawn()
}
/// Spawn a detached-input command with inherited standard error and explicit environment overrides.
#[doc(hidden)]
pub fn spawn_with_env<I, S, E, K, V>(binary: impl AsRef<OsStr>, args: I, dir: Option<&Path>, env: E) -> io::Result<Child>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
    E: IntoIterator<Item = (K, V)>,
    K: AsRef<OsStr>,
    V: AsRef<OsStr>,
{
    let binary = binary.as_ref();
    let args = args.into_iter().map(|value| value.as_ref().to_os_string()).collect::<Vec<OsString>>();
    log_command(&binary.to_string_lossy(), &args, dir);
    let mut command = Command::new(binary);
    command
        .args(&args)
        .envs(env)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    command.spawn()
}
/// Convert a command result to `Result<String, String>`.
///
/// Returns stdout (trimmed) on success, or a descriptive error message on failure.
#[doc(hidden)]
pub fn try_from_output(result: io::Result<Output>) -> Result<String, String> {
    match result {
        | Ok(output) if output.status.success() => match String::from_utf8(output.stdout) {
            | Ok(value) => Ok(value.trim().to_string()),
            | Err(why) => Err(format!("stdout is not valid UTF-8: {why}")),
        },
        | Ok(output) => {
            let msg = match String::from_utf8(output.stderr) {
                | Ok(value) => value.trim().to_string(),
                | Err(_) => String::new(),
            };
            if msg.is_empty() {
                Err(format!("process exited with status {}", output.status))
            } else {
                Err(msg)
            }
        }
        | Err(e) => Err(format!("command execution failed: {e}")),
    }
}
