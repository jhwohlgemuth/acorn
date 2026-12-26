use super::{has_assistant, run, settled, ASSISTANT_WAIT};
#[cfg(unix)]
use super::{local_client, read_token};
use crate::cli::{arguments::DaemonCommand, Arguments, Commands};
use acorn_daemon::assistant::RestartLimits;
use clap::Parser;
use core::time::Duration;
use serde_json::json;

#[tokio::test]
async fn test_absent_config_reports_failure_without_token() {
    let command = DaemonCommand::List {
        config: Some("/nonexistent/acorn-daemon.jsonc".into()),
    };
    let error = run(&command, None, false).await.unwrap_err().to_string();
    assert!(!error.is_empty());
    assert!(!error.contains("Bearer"));
}
#[test]
fn test_assistant_is_reported_or_the_configuration_is_blamed() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("acorn.jsonc");
    let missing = has_assistant(Some(&path)).unwrap_err().to_string();
    assert!(missing.contains("--config"), "{missing}");
    let mentions = |document: serde_json::Value| {
        std::fs::write(&path, document.to_string()).unwrap();
        has_assistant(Some(&path))
    };
    assert!(mentions(json!({"daemon": {"assistant": {"enabled": true}}, "assistant": {"origins": ["https://example.org"]}})).unwrap());
    assert!(!mentions(json!({"daemon": {}})).unwrap());
    let other = mentions(json!({})).unwrap_err().to_string();
    assert!(other.contains("no daemon section"), "{other}");
}
#[cfg(windows)]
#[tokio::test]
async fn test_bundle_install_refuses_linger_before_staging() {
    let command = DaemonCommand::Install {
        config: "missing.jsonc".into(),
        bundle: Some("not-a-bundle.tar.gz".into()),
        linger: true,
        release_url: None,
    };
    let error = run(&command, None, false).await.unwrap_err().to_string();
    assert!(error.contains("--linger only applies to Linux"), "unexpected error: {error}");
}
#[cfg(unix)]
#[tokio::test]
async fn test_occupied_loopback_port_receives_no_token() {
    use std::net::TcpListener;
    use std::os::unix::fs::PermissionsExt;
    let directory = tempfile::tempdir_in(std::env::var_os("HOME").expect("home directory")).unwrap();
    let data = directory.path().join("daemon");
    acorn_server::local::prepare_private_dir(&data).unwrap();
    let token = data.join("token");
    std::fs::write(&token, "private-bearer-token\n").unwrap();
    std::fs::set_permissions(&token, std::fs::Permissions::from_mode(0o600)).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let client = local_client(listener.local_addr().unwrap(), &data).unwrap();
    let result = client.call::<_, serde_json::Value>("acorn.jobs.list", &serde_json::json!({})).await;
    assert!(result.is_err());
    assert_eq!(listener.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
    std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o777)).unwrap();
    let error = local_client(listener.local_addr().unwrap(), &data).err().unwrap().to_string();
    assert!(error.contains("control directory"));
}
#[test]
fn test_parses_local_lifecycle_and_job_commands() {
    for args in [
        vec!["acorn", "daemon", "verify-bundle", "signed.tar.gz"],
        vec!["acorn", "daemon", "install", "--config", "local.jsonc"],
        vec!["acorn", "daemon", "install", "--config", "local.jsonc", "--bundle", "signed.tar.gz"],
        vec!["acorn", "daemon", "uninstall"],
        vec!["acorn", "daemon", "start"],
        vec!["acorn", "daemon", "stop"],
        vec!["acorn", "daemon", "restart"],
        vec!["acorn", "daemon", "service-status"],
        vec!["acorn", "daemon", "service-status", "--config", "local.jsonc"],
        vec!["acorn", "daemon", "list"],
        vec!["acorn", "daemon", "status", "job"],
        vec!["acorn", "daemon", "history", "job", "--limit", "10"],
        vec!["acorn", "daemon", "run", "job"],
        vec!["acorn", "daemon", "pause", "job"],
        vec!["acorn", "daemon", "resume", "job"],
        vec!["acorn", "daemon", "reload"],
    ] {
        assert!(matches!(Arguments::try_parse_from(args).unwrap().command, Some(Commands::Daemon { .. })));
    }
    assert!(Arguments::try_parse_from(["acorn", "daemon", "install"]).is_err());
    assert!(Arguments::try_parse_from(["acorn", "daemon", "history", "job", "--limit", "101"]).is_err());
}
#[test]
fn test_parses_remote_daemon_commands() {
    for args in [
        vec!["acorn", "daemon", "--host", "ssh://owner@example.org:2222", "list"],
        vec!["acorn", "daemon", "--host", "server", "status", "job"],
        vec![
            "acorn",
            "daemon",
            "--host",
            "server",
            "install",
            "--config",
            "/host/config.jsonc",
            "--bundle",
            "signed.tar.gz",
        ],
        vec![
            "acorn",
            "daemon",
            "--host",
            "server",
            "install",
            "--config",
            "/host/config.jsonc",
            "--release-url",
            "https://example.org/packages",
        ],
    ] {
        assert!(matches!(
            Arguments::try_parse_from(args).unwrap().command,
            Some(Commands::Daemon { host: Some(_), .. })
        ));
    }
    assert!(Arguments::try_parse_from([
        "acorn",
        "daemon",
        "--host",
        "server",
        "install",
        "--config",
        "host.jsonc",
        "--bundle",
        "signed.tar.gz",
        "--release-url",
        "https://example.org",
    ])
    .is_err());
}
#[test]
fn test_settled_outlasts_the_daemon_and_an_agent_version_check() {
    let ready = RestartLimits::default().ready;
    assert!(ready >= Duration::from_secs(20), "an agent may take ten seconds to report its version");
    assert!(ASSISTANT_WAIT > ready);
}
#[tokio::test]
async fn test_settled_waits_only_while_the_service_is_starting() {
    let mut states = ["starting", "starting", "failed", "running"].into_iter();
    let status = settled(|| {
        let state = states.next();
        async move { Ok(json!({ "state": state })) }
    });
    assert_eq!(status.await.unwrap(), json!({"state": "failed"}));
}
#[cfg(any(target_os = "linux", windows))]
#[test]
fn test_staged_release_keeps_the_deployment_environment() {
    let (source, bare, release) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let staged = release.path().join(".env");
    super::install::stage_environment(&bare.path().join(".acorn.jsonc"), release.path()).unwrap();
    assert!(!staged.exists(), "the file is optional");
    std::fs::write(source.path().join(".env"), "PROVIDER_KEY=key\n").unwrap();
    super::install::stage_environment(&source.path().join(".acorn.jsonc"), release.path()).unwrap();
    assert_eq!(std::fs::read_to_string(staged).unwrap(), "PROVIDER_KEY=key\n");
}
#[cfg(unix)]
#[test]
fn test_token_requires_private_regular_file() {
    use std::os::unix::fs::PermissionsExt;
    let directory = tempfile::tempdir().unwrap();
    let token = directory.path().join("token");
    std::fs::write(&token, "super-secret\n").unwrap();
    std::fs::set_permissions(&token, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(read_token(&token).is_err());
    std::fs::set_permissions(&token, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(read_token(&token).unwrap(), "super-secret");
    let link = directory.path().join("link");
    std::os::unix::fs::symlink(&token, &link).unwrap();
    assert!(read_token(&link).is_err());
}
#[cfg(unix)]
mod remote_tests {
    use super::super::remote::{quote, release_base, stage, stderr_excerpt, target, transfer, visible_excerpt, Endpoint, MAX_VISIBLE_BYTES};
    use acorn::io::Remote;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    fn fake_ssh(directory: &Path) -> Endpoint {
        let program = directory.join("ssh");
        let log = directory.join("ssh.log");
        let mode = directory.join("fail");
        let script = format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\ncase \"$*\" in\n  *'uname -s; uname -m'*) printf 'Linux\\nx86_64\\n';;\n  *'visible-stderr'*) printf 'remote job list\\n' >&2;;\nesac\nif test -f '{}'; then\n  failure=$(cat '{}')\n  case \"$failure:$*\" in\n    transfer:*'cat >'*) printf 'Cannot write bundle\\n' >&2; exit 77;;\n    install:*'tar -xzf'*) printf 'Remote config is missing\\n' >&2; exit 77;;\n  esac\nfi\n",
            log.display(),
            mode.display(),
            mode.display()
        );
        assert!(fs::write(&program, script).is_ok(), "write fake SSH program");
        assert!(
            fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).is_ok(),
            "make fake SSH program executable"
        );
        Endpoint {
            target: "owner@host".to_string(),
            port: Some(2222),
            program,
        }
    }

    #[test]
    fn test_fake_ssh_detects_target_and_cleans_failed_transfer() {
        let directory = tempfile::tempdir().unwrap();
        let endpoint = fake_ssh(directory.path());
        assert_eq!(target(&endpoint).unwrap(), "x86_64-unknown-linux-musl");
        let archive = directory.path().join("archive");
        let signature = directory.path().join("signature");
        fs::write(&archive, "bundle bytes").unwrap();
        fs::write(&signature, "signature bytes").unwrap();
        let name = "acornd-v0.7.1-x86_64-unknown-linux-musl.tar.gz";
        let config = Path::new("/remote/config's path.jsonc");
        transfer(&endpoint, name, &archive, &signature, config, false).unwrap();
        fs::write(directory.path().join("fail"), "transfer").unwrap();
        let error = transfer(&endpoint, name, &archive, &signature, config, false).unwrap_err().to_string();
        assert!(error.contains("Cannot write bundle"));
        fs::write(directory.path().join("fail"), "install").unwrap();
        let denied = transfer(&endpoint, name, &archive, &signature, config, false).unwrap_err().to_string();
        assert!(denied.contains("Remote config is missing"));
        fs::remove_file(directory.path().join("fail")).unwrap();
        transfer(&endpoint, name, &archive, &signature, config, false).unwrap();
        let log = fs::read_to_string(directory.path().join("ssh.log")).unwrap();
        assert!(log.contains("owner@host"));
        assert!(log.contains("-p 2222"));
        assert!(log.contains("daemon install --config"));
        assert!(log.contains("/remote/config"));
        assert!(log.contains("s path.jsonc"));
        assert!(log.contains("sha256sum"));
        assert_eq!(log.matches("rm -rf").count(), 4);
        assert!(!log.contains("token"));
    }
    #[test]
    fn test_host_and_shell_argument_validation() {
        let remote: Remote = "ssh://owner@example.org:2222/socket".parse().unwrap();
        assert!(Endpoint::parse(&remote).is_err());
        assert_eq!(quote("a'b"), "'a'\"'\"'b'");
        assert!(stage(None, None, "x86_64-unknown-linux-musl", true).is_err());
        let wrong = Path::new("acornd-v0.7.1-aarch64-unknown-linux-musl.tar.gz");
        assert!(stage(Some(wrong), None, "x86_64-unknown-linux-musl", true).is_err());
        assert!(release_base(Some("http://example.org/packages")).is_err());
        assert!(release_base(Some("https://user:secret@example.org/packages")).is_err());
    }
    #[test]
    fn test_remote_stderr_is_bounded_and_redacted() {
        let secret = stderr_excerpt(b"Authorization: Bearer private-value\nMissing config").expect("diagnostic excerpt");
        assert_eq!(secret, "[redacted]");
        assert!(!secret.contains("private-value"));
        let long = stderr_excerpt(&vec![b'x'; 4096]).expect("bounded excerpt");
        assert_eq!(long.len(), 256);
        let command = format!("WARN =>  RUN \u{25b6} powershell.exe {}\n", "token ".repeat(500));
        let failed = format!("{command}{command}Error: use a desktop session\n");
        assert_eq!(stderr_excerpt(failed.as_bytes()).as_deref(), Some("Error: use a desktop session"));
    }
    #[test]
    fn test_successful_remote_control_surfaces_stderr() {
        let directory = tempfile::tempdir().expect("private SSH fixture directory");
        let endpoint = fake_ssh(directory.path());
        assert_eq!(endpoint.execute("visible-stderr", None, false).expect("quiet SSH output"), "");
        assert_eq!(
            endpoint.execute("visible-stderr", None, true).expect("visible SSH output"),
            "remote job list\n"
        );
        assert_eq!(visible_excerpt(b"Authorization: Bearer private-value"), "[redacted]");
        assert_eq!(visible_excerpt(&vec![b'x'; MAX_VISIBLE_BYTES + 1]).len(), MAX_VISIBLE_BYTES);
    }
}
/// Runs the real Windows host scripts through a fake `ssh` that executes them locally under a temporary `LOCALAPPDATA`.
#[cfg(windows)]
mod remote_windows_host_tests {
    use super::super::remote::{target, Endpoint, WINDOWS_TARGET};
    use data_encoding::BASE64;
    use flate2::{write::GzEncoder, Compression};
    use std::fs;
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};

    const NAME: &str = "acornd-v0.9.0-x86_64-pc-windows-msvc.tar.gz";
    /// Archive whose `acorn.exe` is the named system program.
    fn archive(directory: &Path, program: &str) -> (PathBuf, PathBuf) {
        let source = Path::new(&std::env::var_os("SystemRoot").expect("system root"))
            .join("System32")
            .join(program);
        let archive = directory.join("bundle");
        let encoder = GzEncoder::new(fs::File::create(&archive).unwrap(), Compression::fast());
        let mut builder = tar::Builder::new(encoder);
        builder.append_path_with_name(source, "acorn.exe").unwrap();
        builder.into_inner().unwrap().finish().unwrap();
        let signature = directory.join("signature");
        fs::write(&signature, "signature bytes\n").unwrap();
        (archive, signature)
    }
    fn fake_ssh(directory: &Path) -> Endpoint {
        let program = directory.join("ssh.cmd");
        let script = format!(
            "@echo off\r\necho %* >> \"{log}\"\r\nset \"LOCALAPPDATA={home}\"\r\nset \"PSModulePath=\"\r\n:next\r\nif \"%~1\"==\"--\" goto run\r\nshift\r\ngoto next\r\n:run\r\nshift\r\nshift\r\necho \"%~1\" | findstr /c:\"/bin/sh\" >nul && exit /b 1\r\n%~1\r\nexit /b %ERRORLEVEL%\r\n",
            log = directory.join("ssh.log").display(),
            home = directory.join("home").display(),
        );
        fs::create_dir(directory.join("home")).unwrap();
        fs::write(&program, script).unwrap();
        Endpoint {
            target: "owner@host".to_string(),
            port: Some(2222),
            program,
        }
    }
    /// Decoded PowerShell scripts the fake host received, in order.
    fn scripts(directory: &Path) -> Vec<String> {
        fs::read_to_string(directory.join("ssh.log"))
            .unwrap()
            .lines()
            .filter_map(|line| line.split_once("-EncodedCommand "))
            .map(|(_, encoded)| {
                let bytes = BASE64.decode(encoded.trim().trim_matches('"').as_bytes()).unwrap();
                let units = bytes.as_chunks::<2>().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect::<Vec<_>>();
                String::from_utf16(&units).unwrap()
            })
            .collect()
    }
    fn transfers(directory: &Path) -> usize {
        fs::read_dir(directory.join("home"))
            .unwrap()
            .filter(|entry| entry.as_ref().unwrap().file_name().to_string_lossy().starts_with("acorn-transfer-"))
            .count()
    }

    #[test]
    fn test_windows_host_control_uses_active_release_without_control_copy() {
        let directory = tempfile::tempdir().unwrap();
        let endpoint = fake_ssh(directory.path());
        let missing = endpoint.control(WINDOWS_TARGET, &["list".into()]).unwrap_err().to_string();
        assert!(missing.contains("No signed ACORN daemon release"), "unexpected error: {missing}");
        let data = directory.path().join(r"home\ornl\acorn\data\daemon");
        let release = data.join("releases").join("1.0.0-active");
        fs::create_dir_all(&release).unwrap();
        fs::write(data.join("active-release"), "1.0.0-active").unwrap();
        let system = PathBuf::from(std::env::var_os("SystemRoot").expect("system root")).join("System32");
        fs::copy(system.join("cmd.exe"), release.join("acorn.exe")).unwrap();
        endpoint.control(WINDOWS_TARGET, &["list".into()]).unwrap();
    }
    #[test]
    fn test_windows_host_failure_reports_the_error_after_logged_commands() {
        let directory = tempfile::tempdir().unwrap();
        let endpoint = fake_ssh(directory.path());
        let native = "& $env:ComSpec /c 'echo =^>  RUN whoami token 1>&2 & echo Error: Install acornd from a desktop session 1>&2 & exit 1'; exit $LASTEXITCODE";
        let error = endpoint.execute_powershell(native, None, true).unwrap_err().to_string();
        assert!(error.contains("Install acornd from a desktop session"), "unexpected error: {error}");
        assert!(!error.contains("whoami"), "unexpected error: {error}");
    }
    #[test]
    fn test_windows_host_keeps_control_copy_only_after_install_succeeds() {
        let directory = tempfile::tempdir().unwrap();
        let endpoint = fake_ssh(directory.path());
        let installed = directory.path().join(r"home\ornl\acorn\data\daemon\remote-control\acorn.exe");
        let config = Path::new(r"C:\Users\o'brien\acorn.jsonc");
        // `where.exe` rejects the daemon arguments, standing in for a refused or rolled-back install.
        let (failing, signature) = archive(directory.path(), "where.exe");
        assert!(endpoint.transfer_windows(NAME, &failing, &signature, config).is_err());
        assert!(!installed.exists());
        assert_eq!(transfers(directory.path()), 0, "a failed transfer is removed");
        // `cmd.exe` ignores the daemon arguments and exits 0 at end of input, standing in for a successful install.
        let (working, signature) = archive(directory.path(), "cmd.exe");
        endpoint.transfer_windows(NAME, &working, &signature, config).unwrap();
        assert!(installed.exists());
        assert_eq!(transfers(directory.path()), 0, "a finished transfer is removed");
        let log = scripts(directory.path());
        let install = log
            .iter()
            .find(|script| script.contains("daemon install --config $Config --bundle $archive"));
        assert!(install.is_some_and(|script| script.contains(r"-Config 'C:\Users\o''brien\acorn.jsonc'")));
        assert!(!log.iter().any(|script| script.contains("token")));
        let restricted = log.first().is_some_and(|script| script.contains("/inheritance:r"));
        assert!(restricted, "the transfer directory is restricted before any file arrives");
        endpoint.control(WINDOWS_TARGET, &["list".into()]).unwrap();
        assert!(scripts(directory.path()).last().unwrap().contains("-Arguments @('list')"));
        // A running control copy cannot be replaced; the finished install still succeeds and leaves no partial copy.
        let before = fs::read(&installed).unwrap();
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(&installed).unwrap();
        endpoint.transfer_windows(NAME, &working, &signature, config).unwrap();
        drop(held);
        assert_eq!(fs::read(&installed).unwrap(), before);
        assert!(!installed.with_file_name("acorn.next.exe").exists());
    }
    #[test]
    fn test_windows_host_target_is_detected_without_posix_shell() {
        let directory = tempfile::tempdir().unwrap();
        let endpoint = fake_ssh(directory.path());
        assert_eq!(target(&endpoint).unwrap(), WINDOWS_TARGET);
    }
}
mod remote_windows_tests {
    use super::super::assets::HostScript;
    use super::super::remote::{powershell_command, validate_install, WINDOWS_TARGET};
    use std::path::Path;

    #[test]
    fn test_host_script_call_fits_the_cmd_command_line_limit() {
        let parameters = format!("-Config '{}'", "x".repeat(600));
        let call = HostScript::Install.call(&parameters);
        assert!(call.starts_with("& {\nparam("), "comment lines are left out");
        assert!(call.ends_with(&parameters));
        let length = powershell_command(&call).len();
        assert!(length < 8191, "cmd.exe refuses a command line of {length} characters");
    }
    #[test]
    fn test_powershell_command_encodes_script_without_shell_characters() {
        let command = powershell_command("& 'C:\\a b\\acorn.exe' | Out-Null");
        let (options, encoded) = command.rsplit_once(' ').expect("encoded script");
        assert!(options.ends_with("-EncodedCommand"));
        assert!(encoded
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=')));
    }
    #[test]
    fn test_validate_install_matches_config_path_to_target() {
        let windows = Path::new(r"C:\Users\alice\acorn.jsonc");
        let linux = Path::new("/home/alice/acorn.jsonc");
        assert!(validate_install(WINDOWS_TARGET, windows, false).is_ok());
        assert!(validate_install(WINDOWS_TARGET, Path::new("C:/Users/alice/acorn.jsonc"), false).is_ok());
        assert!(validate_install(WINDOWS_TARGET, windows, true).is_err());
        assert!(validate_install(WINDOWS_TARGET, linux, false).is_err());
        assert!(validate_install(WINDOWS_TARGET, Path::new("acorn.jsonc"), false).is_err());
        assert!(validate_install("x86_64-unknown-linux-musl", linux, true).is_ok());
        assert!(validate_install("x86_64-unknown-linux-musl", windows, false).is_err());
    }
}
#[cfg(windows)]
mod windows_install_tests {
    use super::super::install::{previous_release, restores_over_ssh};
    use std::fs;

    #[test]
    fn test_previous_release_requires_the_registered_binary() {
        let releases = tempfile::tempdir().unwrap();
        let active = releases.path().join("1.0.0-active");
        fs::create_dir(&active).unwrap();
        let binary = active.join("acornd.exe");
        fs::write(&binary, "").unwrap();
        let marker = || Some("1.0.0-active".to_string());
        let previous = |registered, marker| previous_release(registered, releases.path(), marker);
        assert_eq!(previous(Some(binary.clone()), marker()).unwrap(), marker());
        assert_eq!(previous(None, marker()).unwrap(), None, "a marker without a service is stale");
        assert_eq!(previous(None, None).unwrap(), None);
        assert!(previous(Some(releases.path().join("acornd.exe")), marker()).is_err());
        assert!(previous(Some(binary), None).is_err());
    }
    #[test]
    fn test_restores_over_ssh_needs_a_release_after_0_9_0() {
        assert!(!restores_over_ssh("0.9.0-x86_64-pc-windows-msvc-W-UvS4"));
        assert!(!restores_over_ssh("0.8.12-x86_64-pc-windows-msvc-a"));
        assert!(!restores_over_ssh("unknown"));
        assert!(restores_over_ssh("0.9.1-x86_64-pc-windows-msvc-a"));
        assert!(restores_over_ssh("0.10.0-x86_64-pc-windows-msvc-a"));
    }
}
