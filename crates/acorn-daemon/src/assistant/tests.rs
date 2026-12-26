use super::{AssistantHandle, AssistantState, AssistantStatus, ExitReason, Launcher, RestartLimits, Supervisor};
use crate::config::{AssistantSettings, DaemonConfig};
use crate::run_composed;
use crate::tests::{address, ready, rpc};
use acorn_store::daemon::DaemonStore;
use alloc::sync::Arc;
use core::time::Duration;
use serde_json::json;
use std::env;
use std::ffi::OsStr;
use std::fs::{read_to_string, write};
use std::path::{Path, PathBuf};
use tempfile::{tempdir, TempDir};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout};

const READY: &str = r#"{"event":"ready","service":"acorn-assistant","address":"127.0.0.1:8787","provider":"fixture"}"#;
/// What the stand-in service does after it writes to standard output.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Behavior {
    /// Announce readiness, then exit with a code.
    Exit(i32),
    /// Announce readiness, then run until a file named `crash` appears, delete it and exit with code 3.
    Serve,
    /// Run without announcing readiness.
    Silent,
}
/// Stand-in for the `acorn` executable, with its own directory. It writes the variables it receives to a file named `environment` and
/// appends the settings of each start to one named `settings`.
struct Service {
    directory: TempDir,
}
impl Service {
    /// Run a supervisor over the service.
    fn supervise(&self, limits: RestartLimits) -> (AssistantHandle, JoinHandle<()>) {
        let (supervisor, handle) = Supervisor::new(Launcher::new(self.binary(), self.path("acorn.jsonc")), limits);
        (handle, tokio::spawn(supervisor.run()))
    }
    fn binary(&self) -> PathBuf {
        self.path(if cfg!(windows) { "acorn.cmd" } else { "acorn" })
    }
    /// Count the processes started so far.
    fn launches(&self) -> usize {
        read_to_string(self.path("launches")).map_or(0, |launches| launches.lines().count())
    }
    /// Wait until `count` processes have been started.
    async fn launched(&self, count: usize) {
        let launched = timeout(Duration::from_secs(20), async {
            while self.launches() < count {
                sleep(Duration::from_millis(5)).await;
            }
        });
        launched.await.unwrap();
    }
    fn new(behavior: Behavior) -> Self {
        let service = Self {
            directory: tempdir().unwrap(),
        };
        write(service.binary(), service.script(behavior)).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(service.binary(), std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        service
    }
    fn path(&self, name: &str) -> PathBuf {
        self.directory.path().join(name)
    }
    #[cfg(unix)]
    fn script(&self, behavior: Behavior) -> String {
        let directory = self.directory.path().display();
        let ready = if behavior == Behavior::Silent { "still starting" } else { READY };
        let ending = match behavior {
            | Behavior::Exit(code) => format!("exit {code}"),
            | Behavior::Serve | Behavior::Silent => "while [ ! -f crash ]; do sleep 0.05; done\nrm crash\nexit 3".to_string(),
        };
        format!("#!/bin/sh\ncd '{directory}'\nenv > environment\necho launched >> launches\nIFS= read -r settings\nprintf '%s\\n' \"$settings\" >> settings\necho starting\nprintf '%s\\n' '{ready}'\n{ending}\n")
    }
    #[cfg(windows)]
    fn script(&self, behavior: Behavior) -> String {
        let directory = self.directory.path().display();
        let ready = if behavior == Behavior::Silent { "still starting" } else { READY };
        let ending = match behavior {
            | Behavior::Exit(code) => format!("exit {code}"),
            | Behavior::Serve | Behavior::Silent => {
                let pause = "%SystemRoot%\\System32\\ping.exe -n 1 127.0.0.1 >nul";
                format!(":wait\r\nif exist crash goto crash\r\n{pause}\r\ngoto wait\r\n:crash\r\ndel crash\r\nexit 3")
            }
        };
        format!("@echo off\r\ncd /d \"{directory}\"\r\nset>environment\r\necho launched>>launches\r\nset /p settings=\r\necho %settings%>>settings\r\necho starting\r\necho {ready}\r\n{ending}\r\n")
    }
}
/// Settings of a fixture service that allows `origin`.
fn fixture(origin: &str, restart: &str) -> AssistantSettings {
    settings(&json!({"origins": [origin]}), restart)
}
/// Tell whether no stand-in service is left: a running one deletes the `crash` file within a moment.
async fn is_gone(crash: &Path) -> bool {
    write(crash, "").unwrap();
    sleep(Duration::from_millis(700)).await;
    crash.exists()
}
/// Limits short enough for tests.
fn limits() -> RestartLimits {
    RestartLimits {
        failures: 3,
        initial_delay: Duration::from_millis(20),
        maximum_delay: Duration::from_millis(40),
        ..RestartLimits::default()
    }
}
/// Load assistant settings the way the daemon does.
fn settings(assistant: &serde_json::Value, restart: &str) -> AssistantSettings {
    let directory = tempdir().unwrap();
    let path = directory.path().join("acorn.jsonc");
    let daemon = json!({"assistant": {"enabled": true, "restart": restart}});
    write(&path, json!({"assistant": assistant, "daemon": daemon}).to_string()).unwrap();
    DaemonConfig::load(path).unwrap().assistant().unwrap().clone()
}
async fn until(handle: &AssistantHandle, state: AssistantState) -> AssistantStatus {
    let reached = timeout(Duration::from_secs(20), async {
        while handle.status().state != state {
            sleep(Duration::from_millis(5)).await;
        }
        handle.status()
    });
    reached
        .await
        .unwrap_or_else(|_| unreachable!("expected {state:?}, got {:?}", handle.status()))
}

#[tokio::test]
async fn test_control_reports_the_service_and_reload_stops_it() {
    let service = Service::new(Behavior::Serve);
    let address = address();
    let path = service.path("acorn.jsonc");
    let document = |enabled: bool| {
        json!({
            "assistant": {"origins": ["https://example.org"]},
            "daemon": {"assistant": {"enabled": enabled}, "bind": {"grpc": null, "rpc": address.to_string()}}
        })
    };
    write(&path, document(true).to_string()).unwrap();
    let (stop, stopped) = oneshot::channel::<()>();
    let daemon = tokio::spawn(run_composed(
        DaemonConfig::load(&path).unwrap(),
        path.clone(),
        Arc::new(DaemonStore::open(service.path("history.db")).unwrap()),
        service.binary(),
        "test-secret".into(),
        None,
        async move { stopped.await.map_err(std::io::Error::other) },
    ));
    let client = reqwest::Client::new();
    ready(&client, address).await;
    let reported = |state: &'static str| {
        let client = &client;
        async move {
            let reached = timeout(Duration::from_secs(20), async {
                loop {
                    let status = rpc(client, address, "acorn.assistant.status", json!({})).await;
                    let result = status.get("result").cloned().unwrap_or_default();
                    if result.get("state") == Some(&json!(state)) {
                        break result;
                    }
                    sleep(Duration::from_millis(20)).await;
                }
            });
            reached.await.unwrap()
        }
    };
    assert_eq!(
        reported("running").await,
        json!({"address": "127.0.0.1:8787", "lastExit": null, "state": "running"})
    );
    write(&path, document(false).to_string()).unwrap();
    assert!(rpc(&client, address, "acorn.jobs.reload", json!({})).await.get("result").is_some());
    assert_eq!(reported("stopped").await, json!({"address": null, "lastExit": null, "state": "stopped"}));
    assert!(is_gone(&service.path("crash")).await);
    std::fs::remove_file(service.path("crash")).unwrap();
    write(&path, document(true).to_string()).unwrap();
    assert!(rpc(&client, address, "acorn.jobs.reload", json!({})).await.get("result").is_some());
    reported("running").await;
    stop.send(()).unwrap();
    timeout(Duration::from_secs(20), daemon).await.unwrap().unwrap().unwrap();
    assert_eq!(service.launches(), 2);
    assert!(is_gone(&service.path("crash")).await);
}
#[tokio::test]
async fn test_crashed_service_starts_again() {
    let service = Service::new(Behavior::Serve);
    let (handle, _supervision) = service.supervise(limits());
    let settings = fixture("https://example.org", "on-failure");
    handle.apply(Some(&settings));
    let first = until(&handle, AssistantState::Running).await;
    // An edit that nobody loaded, saved halfway.
    write(service.path("acorn.jsonc"), r#"{"assistant": {"origins": ["https://edited"#).unwrap();
    assert_eq!(first.address, Some("127.0.0.1:8787".parse().unwrap()));
    assert_eq!(first.last_exit, None);
    write(service.path("crash"), "").unwrap();
    service.launched(2).await;
    let second = until(&handle, AssistantState::Running).await;
    let exit = second.last_exit.unwrap();
    assert_eq!((exit.code, exit.reason), (Some(3), ExitReason::Exited));
    let received = read_to_string(service.path("settings")).unwrap();
    assert_eq!(received.lines().collect::<Vec<_>>(), [settings.document().trim_end(); 2]);
}
#[test]
fn test_delay_doubles_up_to_its_maximum_and_then_gives_up() {
    let limits = RestartLimits::default();
    let delays = (1..=6)
        .map(|failures| limits.delay(failures).map(|delay| delay.as_secs()))
        .collect::<Vec<_>>();
    assert_eq!(delays, [Some(1), Some(2), Some(4), Some(8), None, None]);
    let patient = RestartLimits { failures: 50, ..limits };
    assert_eq!(patient.delay(40), Some(Duration::from_secs(30)));
}
#[tokio::test]
async fn test_failing_service_is_given_up_until_the_next_reload() {
    let service = Service::new(Behavior::Exit(3));
    let (handle, _supervision) = service.supervise(limits());
    let settings = fixture("https://example.org", "on-failure");
    handle.apply(Some(&settings));
    let status = until(&handle, AssistantState::Failed).await;
    assert_eq!(status.address, None);
    assert_eq!(status.last_exit.unwrap().code, Some(3));
    assert_eq!(service.launches(), 3);
    write(service.binary(), service.script(Behavior::Serve)).unwrap();
    handle.apply(Some(&settings));
    until(&handle, AssistantState::Running).await;
    assert_eq!(service.launches(), 4);
}
#[tokio::test]
async fn test_finished_service_stays_stopped() {
    let service = Service::new(Behavior::Exit(0));
    let (handle, _supervision) = service.supervise(limits());
    handle.apply(Some(&fixture("https://example.org", "on-failure")));
    let ended = timeout(Duration::from_secs(20), async {
        while handle.status().last_exit.is_none() {
            sleep(Duration::from_millis(5)).await;
        }
    });
    ended.await.unwrap();
    assert_eq!(handle.status().state, AssistantState::Stopped);
    sleep(Duration::from_millis(200)).await;
    assert_eq!(service.launches(), 1);
}
#[test]
fn test_launcher_passes_an_agent_its_own_sign_in() {
    let variables = [
        ("CODEX_HOME", Some("codex-directory")),
        ("ANTHROPIC_API_KEY", Some("claude-secret-value")),
        ("ASSISTANT_TEST_OTHER", Some("other-secret-value")),
        ("PATH", Some("programs")),
    ];
    let agent = json!({"provider": {"type": "acp", "agent": "codex"}});
    let launcher = Launcher::new(PathBuf::from("acorn"), PathBuf::from("acorn.jsonc"));
    let command = temp_env::with_vars(variables, || launcher.command(&settings(&agent, "never")));
    let passed = |name: &str| command.as_std().get_envs().any(|(known, _)| known.eq_ignore_ascii_case(name));
    assert!(passed("CODEX_HOME") && passed("PATH"));
    assert!(!passed("ANTHROPIC_API_KEY") && !passed("ASSISTANT_TEST_OTHER"));
}
#[test]
fn test_launcher_passes_the_config_path_and_only_needed_variables() {
    let provider = json!({
        "type": "openai-compatible",
        "baseUrl": "https://models.example.org/v1",
        "model": "m",
        "key": {"env": "${ASSISTANT_TEST_KEY}"}
    });
    let hosted = json!({
        "origins": ["https://example.org"],
        "access": {"env": "${ASSISTANT_TEST_ACCESS}"},
        "privacyNotice": "Hosted.",
        "provider": provider
    });
    let variables = [
        ("ASSISTANT_TEST_ACCESS", Some("access-secret-value")),
        ("ASSISTANT_TEST_KEY", Some("key-secret-value")),
        ("ASSISTANT_TEST_OTHER", Some("other-secret-value")),
        ("HOME", Some("home-directory")),
        ("HTTPS_PROXY", Some("http://proxy.example.org:3128")),
        ("NO_PROXY", Some("example.org")),
    ];
    let launcher = Launcher::new(PathBuf::from("acorn"), PathBuf::from("acorn.jsonc"));
    let command = temp_env::with_vars(variables, || launcher.command(&settings(&hosted, "never")));
    let command = command.as_std();
    let arguments = command.get_args().collect::<Vec<_>>();
    assert_eq!(arguments, ["--no-local-database", "serve", "assistant", "--supervised", "acorn.jsonc"]);
    let value = |name: &str| {
        let mut environment = command.get_envs();
        environment.find(|(known, _)| *known == OsStr::new(name)).and_then(|(_, value)| value)
    };
    assert_eq!(value("ASSISTANT_TEST_ACCESS"), Some(OsStr::new("access-secret-value")));
    assert_eq!(value("ASSISTANT_TEST_KEY"), Some(OsStr::new("key-secret-value")));
    assert_eq!(value("HOME"), Some(OsStr::new("home-directory")));
    assert_eq!(value("HTTPS_PROXY"), Some(OsStr::new("http://proxy.example.org:3128")));
    assert_eq!(value("NO_PROXY"), Some(OsStr::new("example.org")));
    assert_eq!(value("ASSISTANT_TEST_OTHER"), None);
    assert_eq!(value("PATH"), None);
}
#[tokio::test]
async fn test_missing_binary_fails_without_a_process() {
    let service = Service::new(Behavior::Serve);
    let launcher = Launcher::new(service.path("missing"), service.path("acorn.jsonc"));
    let (supervisor, handle) = Supervisor::new(launcher, limits());
    let _supervision = tokio::spawn(supervisor.run());
    handle.apply(Some(&fixture("https://example.org", "never")));
    let exit = until(&handle, AssistantState::Failed).await.last_exit.unwrap();
    assert_eq!((exit.code, exit.reason), (None, ExitReason::NotStarted));
}
#[tokio::test]
async fn test_never_policy_leaves_a_crashed_service_down() {
    let service = Service::new(Behavior::Exit(3));
    let (handle, _supervision) = service.supervise(limits());
    handle.apply(Some(&fixture("https://example.org", "never")));
    until(&handle, AssistantState::Failed).await;
    assert_eq!(service.launches(), 1);
}
#[tokio::test]
async fn test_new_and_reloaded_settings_replace_the_process() {
    let service = Service::new(Behavior::Serve);
    let (handle, _supervision) = service.supervise(limits());
    let settings = fixture("https://example.org", "on-failure");
    handle.apply(Some(&settings));
    until(&handle, AssistantState::Running).await;
    // The settings are the same, but a file they name may hold a new secret.
    handle.apply(Some(&settings));
    until(&handle, AssistantState::Running).await;
    assert_eq!(service.launches(), 2);
    handle.apply(Some(&fixture("https://other.example.org", "on-failure")));
    until(&handle, AssistantState::Running).await;
    assert_eq!(service.launches(), 3);
    handle.apply(None);
    assert_eq!(until(&handle, AssistantState::Stopped).await, AssistantStatus::default());
    assert!(is_gone(&service.path("crash")).await);
}
#[tokio::test]
async fn test_process_receives_none_of_the_other_variables() {
    let service = Service::new(Behavior::Serve);
    let (handle, supervisor) = service.supervise(limits());
    handle.apply(Some(&fixture("https://example.org", "never")));
    until(&handle, AssistantState::Running).await;
    handle.shutdown();
    supervisor.await.unwrap();
    // Cargo and nextest both set this one for the test itself.
    let other = "CARGO_MANIFEST_DIR";
    assert!(env::var_os(other).is_some());
    let received = read_to_string(service.path("environment")).unwrap();
    assert!(!received.is_empty());
    assert!(!received.contains(other), "{received}");
}
#[tokio::test]
async fn test_reload_ends_the_wait_after_a_failure() {
    let service = Service::new(Behavior::Exit(3));
    let limits = RestartLimits {
        initial_delay: Duration::from_secs(600),
        maximum_delay: Duration::from_secs(600),
        ..limits()
    };
    let (handle, _supervision) = service.supervise(limits);
    let settings = fixture("https://example.org", "on-failure");
    handle.apply(Some(&settings));
    until(&handle, AssistantState::BackingOff).await;
    write(service.binary(), service.script(Behavior::Serve)).unwrap();
    handle.apply(Some(&settings));
    until(&handle, AssistantState::Running).await;
    assert_eq!(service.launches(), 2);
}
#[test]
fn test_requested_service_counts_as_starting_before_the_supervisor_acts() {
    let launcher = Launcher::new(PathBuf::from("acorn"), PathBuf::from("acorn.jsonc"));
    let (_supervisor, handle) = Supervisor::new(launcher, limits());
    assert_eq!(handle.status().state, AssistantState::Stopped);
    handle.apply(Some(&fixture("https://example.org", "on-failure")));
    assert_eq!(handle.status().state, AssistantState::Starting);
}
#[tokio::test]
async fn test_shutdown_leaves_no_process() {
    let service = Service::new(Behavior::Serve);
    let (handle, supervision) = service.supervise(limits());
    let settings = fixture("https://example.org", "on-failure");
    handle.apply(Some(&settings));
    until(&handle, AssistantState::Running).await;
    handle.shutdown();
    handle.apply(Some(&settings));
    timeout(Duration::from_secs(20), supervision).await.unwrap().unwrap();
    assert_eq!(handle.status().state, AssistantState::Stopped);
    assert!(is_gone(&service.path("crash")).await);
}
#[tokio::test]
async fn test_silent_service_is_stopped() {
    let service = Service::new(Behavior::Silent);
    // Long enough for a busy computer to start the process, which records its launch first.
    let limits = RestartLimits {
        ready: Duration::from_secs(3),
        ..limits()
    };
    let (handle, _supervision) = service.supervise(limits);
    handle.apply(Some(&fixture("https://example.org", "never")));
    let exit = until(&handle, AssistantState::Failed).await.last_exit.unwrap();
    assert_eq!(exit.reason, ExitReason::NotReady);
    assert_eq!(service.launches(), 1);
    assert!(is_gone(&service.path("crash")).await);
}
#[tokio::test]
async fn test_stable_runs_clear_earlier_failures() {
    let service = Service::new(Behavior::Exit(3));
    let limits = RestartLimits {
        stable: Duration::ZERO,
        ..limits()
    };
    let allowed = usize::try_from(limits.failures).unwrap();
    let (handle, _supervision) = service.supervise(limits);
    handle.apply(Some(&fixture("https://example.org", "on-failure")));
    service.launched(allowed + 2).await;
    assert_ne!(handle.status().state, AssistantState::Failed);
}
