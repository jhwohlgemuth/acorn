#![allow(clippy::expect_used)]
//! End-to-end coverage of `acorn serve assistant`.
use core::time::Duration;
use serde_json::{json, Value};
use std::fs::write;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::sleep;
use std::time::Instant;

const ORIGIN: &str = "http://localhost:8080";
/// Stops the service when a test ends, however it ends.
struct Service(Child);
impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
impl Service {
    /// Start a fixture service in `directory` with a known access bearer.
    fn start(directory: &Path, bearer: &str, flags: &[&str]) -> Self {
        let access = directory.join("access");
        write(&access, bearer).expect("write access bearer");
        let child = Command::new(env!("CARGO_BIN_EXE_acorn"))
            .current_dir(directory)
            .args(["--no-local-database", "-vvv", "serve", "assistant", "--bind", "127.0.0.1:0"])
            .args(["--provider", "fixture", "--origin", ORIGIN, "--access-file"])
            .arg(&access)
            .args(flags)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn assistant service");
        Self(child)
    }
    /// Start the service the way acornd does and send it `settings`. The configuration beside it is saved halfway.
    fn supervised(directory: &Path, settings: &str) -> Self {
        let config = directory.join("acorn.jsonc");
        write(&config, r#"{"assistant": {"origins""#).expect("write configuration");
        let mut child = Command::new(env!("CARGO_BIN_EXE_acorn"))
            .current_dir(directory)
            .args(["--no-local-database", "serve", "assistant", "--supervised"])
            .arg(&config)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn supervised service");
        let input = child.stdin.as_mut().expect("service stdin");
        writeln!(input, "{settings}").expect("send settings");
        Self(child)
    }
    /// Wait for the service to end by itself.
    fn ended(&mut self) -> Option<ExitStatus> {
        let started = Instant::now();
        loop {
            let status = self.0.try_wait().expect("service status");
            if status.is_some() || started.elapsed() > Duration::from_secs(20) {
                break status;
            }
            sleep(Duration::from_millis(20));
        }
    }
}

#[tokio::test(flavor = "current_thread")]
async fn test_serve_assistant_answers_sessions_and_keeps_the_bearer_off_stderr() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let bearer = "b".repeat(43);
    let mut service = Service::start(directory.path(), &bearer, &["--print-access"]);
    let mut lines = BufReader::new(service.0.stdout.take().expect("service stdout")).lines();
    assert_eq!(lines.next().expect("bearer line").expect("UTF-8 bearer"), bearer);
    let line = lines.next().expect("readiness line").expect("UTF-8 readiness");
    let ready = serde_json::from_str::<Value>(&line).expect("readiness is JSON");
    assert_eq!(ready.get("event").expect("event"), "ready");
    assert_eq!(ready.get("service").expect("service"), "acorn-assistant");
    assert_eq!(ready.get("provider").expect("provider"), "fixture");
    let address = ready.get("address").expect("address").as_str().expect("bound address");
    assert!(!address.ends_with(":0"));
    let client = reqwest::Client::new();
    let open = |authorization: String| {
        client
            .post(format!("http://{address}/v1/sessions"))
            .header("origin", ORIGIN)
            .header("authorization", authorization)
            .header("content-type", "application/json")
            .body("{}")
            .send()
    };
    let refused = open(format!("Bearer {}", "x".repeat(43))).await.expect("refused session");
    assert_eq!(refused.status(), 401);
    let opened = open(format!("Bearer {bearer}")).await.expect("open session");
    assert!(opened.status().is_success(), "{}", opened.status());
    let _ = service.0.kill();
    let mut status = String::new();
    let mut stderr = service.0.stderr.take().expect("service stderr");
    stderr.read_to_string(&mut status).expect("read status output");
    assert!(status.contains(address), "{status}");
    assert!(!status.contains(&bearer));
    assert!(lines.next().is_none());
}
#[test]
fn test_serve_assistant_prints_the_bearer_only_on_request() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let bearer = "b".repeat(43);
    let mut service = Service::start(directory.path(), &bearer, &[]);
    let mut lines = BufReader::new(service.0.stdout.take().expect("service stdout")).lines();
    let line = lines.next().expect("readiness line").expect("UTF-8 readiness");
    let ready = serde_json::from_str::<Value>(&line).expect("readiness is JSON");
    assert_eq!(ready.get("event").expect("event"), "ready");
    assert!(!line.contains(&bearer));
    let _ = service.0.kill();
    assert!(lines.next().is_none());
}
#[test]
fn test_supervised_service_refuses_unusable_settings() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let mut service = Service::supervised(directory.path(), r#"{"origins": []}"#);
    assert!(service.ended().is_some_and(|status| !status.success()));
}
#[test]
fn test_supervised_service_uses_the_sent_settings_and_stops_when_standard_input_closes() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let access = directory.path().join("access");
    write(&access, "b".repeat(43)).expect("write access bearer");
    let settings = json!({"access": {"file": access}, "bind": "127.0.0.1:0", "origins": [ORIGIN]});
    let mut service = Service::supervised(directory.path(), &settings.to_string());
    let mut lines = BufReader::new(service.0.stdout.take().expect("service stdout")).lines();
    let line = lines.next().expect("readiness line").expect("UTF-8 readiness");
    let ready = serde_json::from_str::<Value>(&line).expect("readiness is JSON");
    assert_eq!(ready.get("event").expect("event"), "ready");
    assert!(service.0.try_wait().expect("service status").is_none());
    drop(service.0.stdin.take());
    assert!(service.ended().expect("service ends").success());
}
