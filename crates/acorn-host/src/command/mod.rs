//! Fixed, bounded desktop companion operations; caller text never becomes command syntax.
use crate::fs::{file_checksum, TempDir};
use acorn_cmd::{runtime::CommandSpec, CancellationToken, CaptureLimits, CommandError, ExecutionOptions};
use core::time::Duration;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{env, ffi::OsString, fs, path::Path};

pub mod agent;
pub mod daemon;
pub mod export;
pub mod extension;
pub mod intake;
pub mod local;
pub mod mcp;
pub mod model;
pub mod prerequisite;
pub mod provision;
pub mod report;
pub mod server;
#[cfg(feature = "selected-folder")]
pub mod snapshot;
#[cfg(feature = "transfer")]
pub mod transfer;

/// Installed ACP profiles supported by the desktop chat.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AskAgent {
    /// Anthropic Claude ACP adapter.
    Claude,
    /// OpenAI Codex ACP adapter.
    Codex,
    /// GitHub Copilot CLI.
    Copilot,
    /// OpenCode ACP adapter.
    Opencode,
}
impl AskAgent {
    /// Arguments that select this agent and turn its tools off, because shared content could steer it into using them.
    fn arguments(self) -> [&'static str; 5] {
        ["--backend", "acp", "--agent", self.name(), "--no-tools"]
    }
    fn name(self) -> &'static str {
        match self {
            | Self::Claude => "claude",
            | Self::Codex => "codex",
            | Self::Copilot => "copilot",
            | Self::Opencode => "opencode",
        }
    }
}
/// Run the fixed metadata chat prompt with caller-supplied, bounded inert context.
///
/// The executable and digest come from the native bundle, never from IPC.
/// Installed agent credentials remain in the native CLI environment.
/// No caller path, argument vector, executable choice or mutation grant is accepted.
pub fn ask(companion: &Path, digest: &str, agent: AskAgent, context: &Value, cancellation: CancellationToken) -> Result<Value, String> {
    ask_with(companion, digest, Some(agent), context, cancellation, false, |command| {
        command.args(agent.arguments())
    })
}
fn ask_with(
    companion: &Path,
    digest: &str,
    agent: Option<AskAgent>,
    context: &Value,
    cancellation: CancellationToken,
    offline: bool,
    configure: impl FnOnce(CommandSpec) -> CommandSpec,
) -> Result<Value, String> {
    serde_json::to_vec(context).map_err(|_| "Cannot encode chat context".into()).and_then(|bytes| {
        if bytes.len() > 256 * 1024 {
            Err("Chat context exceeds 256 KiB".into())
        } else {
            verify(companion, digest, cancellation.clone()).and_then(|_| {
                    TempDir::create("acorn-chat").map_err(|_| "Cannot create private chat workspace".to_string()).and_then(|directory| {
                        private_directory(directory.path()).and_then(|()| {
                            let data = directory.path().join("context.json");
                            fs::write(directory.path().join(".env"), b"")
                                .and_then(|()| fs::write(directory.path().join(".acorn.json"), b"{}"))
                                .and_then(|()| fs::write(&data, bytes)).map_err(|_| "Cannot stage chat context".to_string()).and_then(|()| {
                                let options = ExecutionOptions::new()
                                    .with_cancellation(cancellation)
                                    .with_capture_limits(CaptureLimits::new(Some(256 * 1024), Some(8192)))
                                    .with_timeout(Duration::from_secs(75));
                                let base = command(companion, agent);
                                let base = if offline { base.arg("--offline") } else { base };
                                configure(base
                                    .args(["ask", "run", "oakley"])
                                    .arg(data)
                                    .args(["--format", "json", "--output", "json", "--timeout", "60s"]))
                                    .current_dir(directory.path())
                                    .checked_execute(&options)
                                    .map_err(|_| "Agent request failed, timed out or was cancelled. Check the selected agent or endpoint and its authentication.".to_string())
                                    .and_then(|output| {
                                        if output.stdout().truncated_bytes() > 0 || output.stdout().truncated_lines() > 0 {
                                            Err("Agent response exceeds the output limit".into())
                                        } else {
                                            serde_json::from_slice::<Value>(output.stdout().bytes()).map_err(|_| "Agent returned invalid JSON".to_string())
                                                .and_then(|value| match value.get("result") {
                                                    Some(result) if result.get("text").and_then(Value::as_str).is_some() => Ok(json!({"text": result.get("text"), "provenance": result.get("provenance"), "finish_reason": result.get("finish_reason")})),
                                                    _ => Err("Agent returned an unexpected result".into()),
                                                })
                                        }
                                    })
                            })
                        })
                    })
            })
        }
    })
}
fn command(companion: &Path, agent: Option<AskAgent>) -> CommandSpec {
    CommandSpec::new(companion).env_clear().envs(environment(env::vars_os(), agent))
}
fn environment(values: impl Iterator<Item = (OsString, OsString)>, agent: Option<AskAgent>) -> Vec<(OsString, OsString)> {
    values
        .filter(|(key, _)| {
            let key = key.to_string_lossy();
            let platform = named(
                &key,
                &[
                    "APPDATA",
                    "HOME",
                    "LANG",
                    "LC_ALL",
                    "LOCALAPPDATA",
                    "PATH",
                    // Windows finds programs by these extensions. Copilot needs it to run `gh`, which can hold its sign-in.
                    "PATHEXT",
                    "SSL_CERT_DIR",
                    "SSL_CERT_FILE",
                    "SystemRoot",
                    "TEMP",
                    "TMP",
                    "TMPDIR",
                    "USERPROFILE",
                    "XDG_CACHE_HOME",
                    "XDG_CONFIG_HOME",
                    "XDG_DATA_HOME",
                    "XDG_RUNTIME_DIR",
                ],
            );
            let credential = match agent {
                | Some(AskAgent::Claude) => named(&key, &["ANTHROPIC_API_KEY", "CLAUDE_CODE_OAUTH_TOKEN"]),
                | Some(AskAgent::Codex) => named(&key, &["OPENAI_API_KEY", "CODEX_HOME"]),
                | Some(AskAgent::Copilot) => {
                    let github = named(&key, &["GH_HOST", "GH_TOKEN", "GITHUB_TOKEN"]);
                    github || named(&key, &["COPILOT_GH_HOST", "COPILOT_GITHUB_TOKEN", "COPILOT_HOME"])
                }
                | Some(AskAgent::Opencode) => named(&key, &["ANTHROPIC_API_KEY", "OPENAI_API_KEY", "GOOGLE_GENERATIVE_AI_API_KEY"]),
                | None => false,
            };
            platform || credential
        })
        .collect()
}
/// Match an environment variable name the way the host does: Windows names ignore ASCII case, so a parent may pass `SYSTEMROOT` or `Path`.
fn named(key: &str, names: &[&str]) -> bool {
    names
        .iter()
        .any(|name| if cfg!(windows) { name.eq_ignore_ascii_case(key) } else { *name == key })
}
#[cfg(unix)]
fn private_directory(path: &Path) -> Result<(), String> {
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).map_err(|_| "Cannot protect chat workspace".into())
}
#[cfg(not(unix))]
fn private_directory(_path: &Path) -> Result<(), String> {
    Ok(())
}
/// Verify the app-owned companion digest and its exact workspace version.
///
/// The path and digest must come from the native bundle, never from IPC or PATH lookup.
/// No provider credentials are passed to this bounded version probe.
pub fn verify(companion: &Path, digest: &str, cancellation: CancellationToken) -> Result<String, String> {
    file_checksum(companion, None)
        .map_err(|_| "The bundled ACORN companion is unavailable".to_string())
        .and_then(|checksum| {
            if checksum.checksum_value != digest {
                Err("The bundled ACORN companion failed integrity verification".into())
            } else {
                let options = ExecutionOptions::new()
                    .with_cancellation(cancellation)
                    .with_capture_limits(CaptureLimits::new(Some(4096), Some(16)))
                    .with_timeout(Duration::from_secs(5));
                command(companion, None)
                    .arg("--version")
                    .checked_execute(&options)
                    .map_err(|error| match error {
                        | CommandError::Spawn { source } => format!("The bundled ACORN companion could not start ({:?})", source.kind()),
                        | _ => "The bundled ACORN companion version check failed or was cancelled".to_string(),
                    })
                    .and_then(|output| {
                        let expected = concat!("acorn-cli ", env!("CARGO_PKG_VERSION"));
                        if output.stdout().truncated_bytes() == 0
                            && output.stdout().truncated_lines() == 0
                            && output.stdout().bytes() == format!("{expected}\n").as_bytes()
                        {
                            Ok(env!("CARGO_PKG_VERSION").into())
                        } else {
                            Err("The bundled ACORN companion version does not match this application".into())
                        }
                    })
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Concurrent fork/exec can briefly inherit another fixture’s writable script descriptor.
    pub(super) static FIXTURE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    #[cfg(unix)]
    pub(super) fn fixture(body: &str) -> (std::sync::MutexGuard<'static, ()>, TempDir, std::path::PathBuf, String) {
        let guard = FIXTURE_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let directory = TempDir::create("companion-test").unwrap();
        let source = directory.path().join("acorn.sh");
        let executable = directory.path().join("acorn");
        fs::write(&source, format!("#!/bin/sh\n{body}\n")).unwrap();
        // A test spawning outside FIXTURE_LOCK can fork while this process holds a writable descriptor,
        // so `cp` writes the executable in a child process and exec never sees ETXTBSY.
        let copied = CommandSpec::new("/bin/cp").arg(&source).arg(&executable).output().unwrap();
        assert!(copied.status.success(), "copy companion fixture");
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).unwrap();
        let digest = file_checksum(&executable, None).unwrap().checksum_value;
        (guard, directory, executable, digest)
    }

    #[test]
    fn test_agents_run_without_their_tools() {
        for agent in [AskAgent::Claude, AskAgent::Codex, AskAgent::Copilot, AskAgent::Opencode] {
            assert_eq!(agent.arguments(), ["--backend", "acp", "--agent", agent.name(), "--no-tools"]);
        }
    }
    #[cfg(unix)]
    #[test]
    fn test_cancelled_version_probe() {
        let (_guard, _directory, executable, digest) = fixture("sleep 30");
        let token = CancellationToken::new();
        token.cancel();
        assert!(verify(&executable, &digest, token).unwrap_err().contains("cancelled"));
    }
    #[test]
    fn test_context_limit_before_process_creation() {
        let context = json!({"message":"x".repeat(256 * 1024)});
        assert_eq!(
            ask(Path::new("missing"), "", AskAgent::Codex, &context, CancellationToken::new()).unwrap_err(),
            "Chat context exceeds 256 KiB"
        );
    }
    #[cfg(unix)]
    #[test]
    fn test_env_clear_removes_inherited_variables() {
        let _guard = FIXTURE_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let output = CommandSpec::new("/usr/bin/env").env_clear().env("ACORN_FIXTURE", "yes").output().unwrap();
        assert_eq!(output.stdout, b"ACORN_FIXTURE=yes\n");
    }
    #[test]
    fn test_environment_is_scoped_to_selected_agent() {
        let vars = || {
            [
                "PATH",
                "PATHEXT",
                "HOME",
                "UNRELATED_SECRET",
                "LD_PRELOAD",
                "DYLD_INSERT_LIBRARIES",
                "OPENAI_API_KEY",
                "ANTHROPIC_API_KEY",
                "COPILOT_GITHUB_TOKEN",
            ]
            .into_iter()
            .map(|key| (OsString::from(key), OsString::from("fixture")))
        };
        let keys = |agent| environment(vars(), agent).into_iter().map(|(key, _)| key).collect::<Vec<_>>();
        assert_eq!(keys(None), ["PATH", "PATHEXT", "HOME"]);
        assert_eq!(keys(Some(AskAgent::Codex)), ["PATH", "PATHEXT", "HOME", "OPENAI_API_KEY"]);
        assert_eq!(keys(Some(AskAgent::Claude)), ["PATH", "PATHEXT", "HOME", "ANTHROPIC_API_KEY"]);
        assert_eq!(keys(Some(AskAgent::Copilot)), ["PATH", "PATHEXT", "HOME", "COPILOT_GITHUB_TOKEN"]);
    }
    #[test]
    fn test_environment_names_follow_platform_case() {
        let vars = ["SYSTEMROOT", "Path", "systemroot", "openai_api_key", "Unrelated_Secret"]
            .into_iter()
            .map(|key| (OsString::from(key), OsString::from("fixture")));
        let keys = environment(vars, Some(AskAgent::Codex))
            .into_iter()
            .map(|(key, _)| key)
            .collect::<Vec<_>>();
        let expected: &[&str] = if cfg!(windows) {
            &["SYSTEMROOT", "Path", "systemroot", "openai_api_key"]
        } else {
            &[]
        };
        assert_eq!(keys, expected);
    }
    #[test]
    fn test_integrity_failure_before_process_creation() {
        let directory = TempDir::create("companion-test").unwrap();
        let executable = directory.path().join("acorn");
        fs::write(&executable, b"untrusted").unwrap();
        assert!(ask(&executable, "wrong", AskAgent::Codex, &json!({}), CancellationToken::new())
            .unwrap_err()
            .contains("integrity"));
    }
    #[cfg(unix)]
    #[test]
    fn test_mismatched_version() {
        let (_guard, _directory, executable, digest) = fixture("echo acorn-cli 0.0.0");
        let error = verify(&executable, &digest, CancellationToken::new()).unwrap_err();
        assert!(error.contains("does not match"), "{error}");
    }
    #[cfg(unix)]
    #[test]
    fn test_oversized_version() {
        let (_guard, _directory, executable, digest) = fixture("/usr/bin/yes oversized | /usr/bin/head -c 8192");
        assert!(verify(&executable, &digest, CancellationToken::new()).is_err());
    }
    #[cfg(unix)]
    #[test]
    #[ignore = "requires ACORN_DESKTOP_TEST_COMPANION"]
    fn test_real_chat_blocks_parent_dotenv() {
        if env::var_os("ACORN_DOTENV_TEST_CHILD").is_some() {
            let companion = env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap();
            let companion = Path::new(&companion);
            let digest = file_checksum(companion, None).unwrap().checksum_value;
            // The fake adapter stops after recording the version-probe environment.
            assert!(ask(
                companion,
                &digest,
                AskAgent::Codex,
                &json!({"message":"fixture"}),
                CancellationToken::new()
            )
            .is_err());
        } else {
            let _guard = FIXTURE_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let directory = TempDir::create("chat-dotenv-test").unwrap();
            let probe = directory.path().join("probe");
            let adapter = directory.path().join("codex-acp");
            fs::write(directory.path().join(".env"), "NODE_OPTIONS=parent-dotenv-injected\n").unwrap();
            fs::write(&adapter, "#!/bin/sh\nprintf '%s' \"${NODE_OPTIONS-unset}\" > \"$HOME/probe\"\nexit 1\n").unwrap();
            fs::set_permissions(&adapter, fs::Permissions::from_mode(0o700)).unwrap();
            let output = CommandSpec::new(env::current_exe().unwrap())
                .args([
                    "--exact",
                    "command::tests::test_real_chat_blocks_parent_dotenv",
                    "--ignored",
                    "--nocapture",
                ])
                .env("ACORN_DOTENV_TEST_CHILD", "1")
                .env("HOME", directory.path())
                .env("PATH", directory.path())
                .env("TMPDIR", directory.path())
                .env("NODE_OPTIONS", "filtered-inherited-value")
                .current_dir(directory.path())
                .output()
                .unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));
            assert_eq!(fs::read_to_string(probe).unwrap(), "unset");
        }
    }
    #[cfg(unix)]
    #[test]
    fn test_verified_companion_returns_only_chat_result() {
        let (_guard, _directory, executable, digest) = fixture(concat!("#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo \"acorn-cli ", env!("CARGO_PKG_VERSION"), "\"; exit; fi\n[ \"$1 $2 $3\" = \"ask run oakley\" ] || exit 9\n[ -f .env ] && [ ! -s .env ] || exit 8\nprintf '%s' '{\"type\":\"result\",\"result\":{\"text\":\"grounded reply\",\"provenance\":{\"agent\":\"fixture\"},\"finish_reason\":\"stop\"}}'\n"));
        let result = ask(
            &executable,
            &digest,
            AskAgent::Codex,
            &json!({"message":"--apply; echo injected"}),
            CancellationToken::new(),
        )
        .unwrap();
        assert_eq!(result.get("text").and_then(Value::as_str), Some("grounded reply"));
        assert_eq!(
            result.get("provenance").and_then(|value| value.get("agent")).and_then(Value::as_str),
            Some("fixture")
        );
    }
    #[cfg(unix)]
    #[test]
    fn test_version_probe_timeout() {
        let (_guard, _directory, executable, digest) = fixture("sleep 30");
        let start = std::time::Instant::now();
        assert!(verify(&executable, &digest, CancellationToken::new()).is_err());
        assert!(start.elapsed() < Duration::from_secs(15));
    }
}
