use super::*;
use std::sync::Mutex;

static ELEVATED: Mutex<Vec<String>> = Mutex::new(Vec::new());
fn account() -> ServiceAccount {
    ServiceAccount {
        groups: vec!["S-1-1-0".into(), "S-1-5-32-545".into()],
        name: r"EXIA\jason".into(),
        sid: "S-1-5-21-1-2-3-1001".into(),
    }
}
fn elevate_ok(script: &str) -> io::Result<i32> {
    ELEVATED.lock().expect("elevation log").push(script.to_string());
    Ok(0)
}
fn elevate_unmanaged(_script: &str) -> io::Result<i32> {
    Ok(EXIT_UNMANAGED)
}
fn encodes(script: &str, text: &str) -> bool {
    script.contains(&literal(text))
}
/// Output of the prelude's logon-right functions run against a fake `secedit` that exports `exported` and records what it applies.
fn logon_right_run(exported: &str, body: &str) -> (String, String) {
    let directory = tempfile::tempdir().expect("secedit fixture");
    let sample = directory.path().join("exported.inf");
    let applied = directory.path().join("applied.inf");
    let fake = directory.path().join("secedit.ps1");
    fs::write(&sample, format!("[Privilege Rights]\r\n{exported}\r\n")).expect("exported template");
    let record = format!(
        "if ($args[0] -eq '/export') {{ Copy-Item -LiteralPath {} -Destination $args[4] }} else {{ Copy-Item -LiteralPath $args[4] -Destination {} }}; exit 0",
        literal(&sample.to_string_lossy()),
        literal(&applied.to_string_lossy())
    );
    fs::write(&fake, record).expect("fake secedit");
    let script = format!(
        "{}; $secedit = {}; $header = {}; {body}",
        prelude(),
        literal(&fake.to_string_lossy()),
        literal(LOGON_RIGHT_TEMPLATE)
    );
    let output = powershell(&script).expect("logon right run");
    assert!(
        output.status.success(),
        "logon right run failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let written = fs::read(&applied)
        .map(|bytes| {
            let units = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .skip(1)
                .map(|pair| u16::from_le_bytes(*pair))
                .collect::<Vec<_>>();
            String::from_utf16_lossy(&units).trim_end().to_string()
        })
        .unwrap_or_default();
    (String::from_utf8_lossy(&output.stdout).trim().to_string(), written)
}
fn missing() -> io::Result<bool> {
    Ok(false)
}
/// Syntax errors Windows PowerShell's parser reports for `script`, without running it.
fn parse_errors(script: &str) -> String {
    let directory = tempfile::tempdir().expect("script directory");
    let path = directory.path().join("script.ps1");
    fs::write(&path, script).expect("script file");
    let check = format!(
        "$errors = $null; $tokens = $null; [void][System.Management.Automation.Language.Parser]::ParseFile({}, [ref]$tokens, [ref]$errors); $errors | ForEach-Object {{ $_.Message }}",
        literal(&path.to_string_lossy())
    );
    let output = powershell(&check).expect("parser run");
    assert!(output.status.success(), "parser run failed: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}
fn present() -> io::Result<bool> {
    Ok(true)
}
fn registration() -> Registration {
    Registration {
        account: account(),
        binary: PathBuf::from(r"C:\Program Files\ACORN\acornd.exe"),
        config: PathBuf::from(r"C:\Users\jason\AppData\Roaming\ornl\acorn\config\acorn.jsonc"),
    }
}
/// Exit code and calls of `script` acting on this account's managed service, with every service command replaced.
///
/// `stopped` is the state a stop leads to, and `starts` are the exit codes of successive `sc.exe start` calls.
fn service_run(script: &str, stopped: &str, starts: &[i32]) -> (Option<i32>, String) {
    let directory = tempfile::tempdir().expect("service fixture");
    let log = directory.path().join("calls.log");
    let control = directory.path().join("sc.ps1");
    let secedit = directory.path().join("secedit.ps1");
    let rights = "$state = Join-Path $PSScriptRoot 'state.inf'; if ($args[0] -eq '/configure') { Note 'grant'; Copy-Item -LiteralPath $args[4] -Destination $state } elseif (Test-Path -LiteralPath $state) { Copy-Item -LiteralPath $state -Destination $args[4] } else { Set-Content -LiteralPath $args[4] -Value '[Privilege Rights]' }; exit 0";
    fs::write(&secedit, rights).expect("fake secedit");
    let start = "if ($args[0] -eq 'delete') { Note 'delete'; $global:existing = $false }; if ($args[0] -ne 'start') { exit 0 }; Note 'start'; $code, $global:starts = $global:starts; if ($code -eq 0) { $global:state = 'Running' }; exit $code";
    fs::write(&control, start).expect("fake sc");
    let codes = starts.iter().map(ToString::to_string).collect::<Vec<_>>().join(",");
    let stubs = format!(
        "$env:SSH_CONNECTION = 'test'; $env:COMPUTERNAME = 'EXIA'; $global:state = 'Running'; $global:starts = @({codes}); $global:existing = $true; $global:owner = '.\\jason'; \
         function Note($text) {{ Add-Content -LiteralPath {log} -Value $text }}; \
         function Start-Sleep {{ }}; \
         function Get-Service {{ [pscustomobject]@{{ Status = $global:state }} }}; \
         function Stop-Service {{ if ($args -contains '-NoWait') {{ Note 'stop' }} else {{ Note 'blocking stop' }}; $global:state = '{stopped}' }}; \
         function Get-CimInstance {{ if ($global:existing) {{ [pscustomobject]@{{ Description = {marker}; PathName = 'old'; StartName = $global:owner }} }} }}; \
         function Invoke-CimMethod($InputObject, $MethodName, $Arguments) {{ Note ('change ' + $Arguments.PathName); [pscustomobject]@{{ ReturnValue = 0 }} }}; ",
        log = literal(&log.to_string_lossy()),
        marker = literal(MANAGED_MARKER),
    );
    let script = script
        .replace("Join-Path $env:SystemRoot $ServiceControl", &literal(&control.to_string_lossy()))
        .replace("Join-Path $env:SystemRoot $SecurityEditor", &literal(&secedit.to_string_lossy()));
    let encoded = encoded(&format!("{stubs}{script}"));
    let output = windows_powershell(args!["-NoLogo", "-NoProfile", "-NonInteractive", "-EncodedCommand", encoded]).expect("script run");
    let calls = fs::read_to_string(&log).unwrap_or_default();
    (output.status.code(), calls.lines().collect::<Vec<_>>().join("|"))
}

#[test]
fn test_account_parses_whoami_user_and_groups() {
    let user = "\"exia\\jason\",\"S-1-5-21-718408382-2263925345-1474413551-1001\"\r\n";
    let groups = "\"Everyone\",\"Well-known group\",\"S-1-1-0\",\"Mandatory group\"\r\n\"BUILTIN\\Administrators\",\"Alias\",\"S-1-5-32-544\",\"Group used for deny only\"\r\n";
    let parsed = ServiceAccount::parse(user, groups).expect("whoami account");
    assert_eq!(parsed.name, r"exia\jason");
    assert_eq!(parsed.sid, "S-1-5-21-718408382-2263925345-1474413551-1001");
    assert_eq!(parsed.groups, ["S-1-1-0", "S-1-5-32-544"]);
}
#[test]
fn test_account_rejects_malformed_whoami_output() {
    assert!(ServiceAccount::parse("", "").is_none());
    assert!(ServiceAccount::parse("\"exia\\jason\",\"not-a-sid\"", "").is_none());
    assert!(ServiceAccount::parse("\"exia\\jason\"", "").is_none());
}
#[test]
fn test_binary_path_name_quotes_both_paths_and_runs_service() {
    assert_eq!(
        registration().binary_path_name().expect("service command line"),
        r#""C:\Program Files\ACORN\acornd.exe" service "C:\Users\jason\AppData\Roaming\ornl\acorn\config\acorn.jsonc""#
    );
}
#[test]
fn test_configured_binary_reads_quoted_and_plain_commands() {
    let quoted = r#""C:\Users\josé\ACORN 1\acornd.exe" service "C:\a\acorn.jsonc""#;
    assert_eq!(configured_binary(quoted), Some(PathBuf::from(r"C:\Users\josé\ACORN 1\acornd.exe")));
    assert_eq!(
        configured_binary(r"C:\ACORN\acornd.exe service"),
        Some(PathBuf::from(r"C:\ACORN\acornd.exe"))
    );
    assert_eq!(configured_binary(""), None);
    assert_eq!(configured_binary("\"\""), None);
}
#[test]
fn test_elevate_in_session_requires_administrator_rights() {
    let denied = account().elevate_in_session("exit 0").expect_err("unelevated session");
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    let elevated = ServiceAccount {
        groups: vec!["S-1-16-12288".into()],
        ..account()
    };
    assert_eq!(elevated.elevate_in_session("exit 13").expect("direct run"), 13);
    let failed = elevated.elevate_in_session("Write-Host 'Changing the service failed.'; exit 20");
    assert_eq!(failed.expect_err("script failure").to_string(), "Changing the service failed.");
}
#[test]
fn test_elevated_outcomes_map_to_errors() {
    assert!(elevated_outcome(0, "install").is_ok());
    let kind = |code| elevated_outcome(code, "install").expect_err("failure").kind();
    assert_eq!(kind(EXIT_NO_LOGON_RIGHT), ErrorKind::PermissionDenied);
    assert_eq!(kind(EXIT_UNMANAGED), ErrorKind::AlreadyExists);
    assert_eq!(kind(EXIT_CREDENTIAL_CANCELLED), ErrorKind::Interrupted);
    assert_eq!(kind(EXIT_DELETE_PENDING), ErrorKind::Other);
    assert_eq!(kind(EXIT_FAILED), ErrorKind::Other);
    assert_eq!(kind(EXIT_NEEDS_DESKTOP), ErrorKind::PermissionDenied);
    assert_eq!(kind(EXIT_START_FAILED), ErrorKind::Other);
    let desktop = elevated_outcome(EXIT_NEEDS_DESKTOP, "install").expect_err("failure").to_string();
    assert!(desktop.contains("desktop session"));
    assert!(!desktop.to_lowercase().contains("password"), "the SSH client hides lines with that word");
    assert!(!desktop.contains("the service is stopped"), "a first install has no service to stop");
    assert!(elevated_outcome(EXIT_START_FAILED, "install")
        .expect_err("start failure")
        .to_string()
        .contains("registered but did not start"));
    assert_eq!(kind(77), ErrorKind::Other);
}
#[test]
fn test_install_and_uninstall_scripts_parse_in_windows_powershell() {
    assert_eq!(parse_errors(&registration().install_script().expect("install script")), "");
    assert_eq!(parse_errors(&uninstall_script()), "");
    ServiceScript::ALL
        .iter()
        .for_each(|script| assert_eq!(parse_errors(script.source()), "", "{script:?}"));
}
#[test]
fn test_install_and_uninstall_scripts_stop_only_through_the_bounded_function() {
    let install = registration().install_script().expect("install script");
    let stops = |script: &str| (script.matches("Stop-Service").count(), script.matches("-Force -NoWait").count());
    assert_eq!(stops(&install), (1, 1));
    assert_eq!(stops(&uninstall_script()), (1, 1));
}
#[test]
fn test_install_script_in_place_update_runs() {
    let new = registration().binary_path_name().expect("service command line");
    let script = registration().install_script().expect("install script");
    let update_run = |stopped, starts: &[i32]| service_run(&script, stopped, starts);
    let updated = update_run("Stopped", &[0]);
    assert_eq!(updated, (Some(0), format!("stop|change {new}|start")));
    let raced = update_run("Stopped", &[1056, 0]);
    assert_eq!(
        raced,
        (Some(0), format!("stop|change {new}|start|stop|start")),
        "an automatic restart is replaced"
    );
    let rejected = update_run("Stopped", &[1069]);
    assert_eq!(rejected, (Some(EXIT_NEEDS_DESKTOP), format!("stop|change {new}|start|change old")));
    let (code, stuck) = update_run("StopPending", &[0]);
    assert_eq!(code, Some(EXIT_FAILED));
    assert!(
        stuck.split('|').all(|call| call == "stop"),
        "a service that will not stop keeps its paths: {stuck}"
    );
}
#[test]
fn test_install_script_prompts_before_granting_and_replacing() {
    let script = registration().install_script().expect("install script");
    let rights = script.find("SeServiceLogonRight").expect("logon right check");
    let managed = script.find("Test-Managed $existing").expect("managed check");
    let prompt = script.find("Get-Credential").expect("credential prompt");
    let grant = script.find("Set-LogonRight (@($rights)").expect("logon right grant");
    let delete = script.find("& $sc delete").expect("replacement");
    let create = script.find("New-Service").expect("registration");
    let record = script.find("New-ItemProperty -LiteralPath $key -Name $grantValue").expect("grant record");
    assert!(rights < managed && managed < prompt && prompt < grant && grant < delete && delete < create && create < record);
    assert!(
        script.contains("if ($grantedNow -and -not (Get-OwnService))"),
        "a failed install revokes a fresh grant"
    );
    assert!(script.contains("-Credential $credential"));
    assert!(!script.contains("password="), "no password reaches sc.exe arguments");
    assert!(encodes(&script, r"EXIA\jason"));
    assert!(encodes(&script, "S-1-5-21-1-2-3-1001"));
    assert!(script.contains("'~1001,S-1-1-0,S-1-5-32-545' -replace '~','S-1-5-21-1-2-3-'"));
    assert!(encodes(&script, &registration().binary_path_name().expect("service command line")));
    assert!(encodes(&script, &registration().security_descriptor()));
    assert!(encodes(&script, MANAGED_MARKER));
}
#[test]
fn test_install_script_registration_runs() {
    let new = registration().binary_path_name().expect("service command line");
    let desktop = "$env:SSH_CONNECTION = ''; function Get-Credential { 'credential' }; function New-ItemProperty { Note 'record' }; \
        function New-Service($BinaryPathName, $Credential) { Note ('new ' + $BinaryPathName) }; function Start-Service { Note 'start' };";
    let script = registration().install_script().expect("install script");
    let first = service_run(&format!("{desktop} $global:existing = $false; {script}"), "Stopped", &[]);
    assert_eq!(first, (Some(0), format!("grant|new {new}|record|start")));
    let replaced = service_run(&format!("{desktop} $global:owner = 'EXIA\\other'; {script}"), "Stopped", &[]);
    assert_eq!(replaced, (Some(0), format!("grant|stop|delete|new {new}|record|start")));
}
#[test]
fn test_install_script_repoints_own_service_before_prompting() {
    let script = registration().install_script().expect("install script");
    let managed = script.find("Test-Managed $existing").expect("managed check");
    let owned = script.find("if ($existing -and $owner -eq $account)").expect("owner check");
    let change = script
        .find("-MethodName Change -Arguments @{ PathName = $binPath; StartMode = 'Automatic' }")
        .expect("path change");
    let start = script.find("& $sc start $name").expect("start");
    let fallback = script.find("if ($started -ne $logonFailed)").expect("logon fallback");
    let restore = script.find("-Arguments @{ PathName = $priorPath }").expect("path restore");
    let prompt = script.find("$credential = Get-Credential").expect("credential prompt");
    let remote = script.find("if ($remote) { Fail $exits.NeedsDesktop").expect("SSH refusal");
    assert!(managed < owned && owned < change && change < start && start < fallback && fallback < restore && restore < remote && remote < prompt);
}
#[test]
fn test_launcher_fits_windows_command_line_limit() {
    let groups = (0..150).map(|rid| format!("S-1-5-21-1-2-3-{}", 100_000 + rid)).chain(account().groups);
    let account = ServiceAccount {
        groups: groups.collect(),
        ..account()
    };
    let script = Registration { account, ..registration() }.install_script().expect("install script");
    let encoded = launcher(&script, r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe");
    assert!(
        encoded.encode_utf16().count() < 30_000,
        "launcher is {} UTF-16 units",
        encoded.encode_utf16().count()
    );
}
#[test]
fn test_launcher_returns_the_elevated_exit_code() {
    let start = "function Start-Process($FilePath, $Verb, $ArgumentList) { Write-Output \"$FilePath $Verb $ArgumentList\" | Out-Host; [pscustomobject]@{ ExitCode = 7 } };";
    let output = powershell(&format!("{start} {}", launcher("exit 7", r"C:\Power Shell.exe"))).expect("launcher run");
    let expected = format!(r"C:\Power Shell.exe RunAs -NoLogo -NoProfile -EncodedCommand {}", encoded("exit 7"));
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), expected);
    assert_eq!(output.status.code(), Some(7));
}
#[test]
fn test_literal_round_trips_quotes_and_unicode() {
    assert_eq!(literal("a'b"), "(-join [char[]]@(97,39,98))");
    assert_eq!(literal("\u{2019}"), "(-join [char[]]@(8217))");
}
#[test]
fn test_logon_right_grant_keeps_existing_holders() {
    let (read, applied) = logon_right_run(
        "SeServiceLogonRight = *S-1-5-80-0,jason",
        "$r = @(Get-LogonRight); $r.Count; Set-LogonRight ($r + '*S-1-5-21-9')",
    );
    assert_eq!(read, "2");
    assert!(applied.starts_with("[Unicode]\r\nUnicode=yes"), "template header: {applied:?}");
    assert!(
        applied.ends_with("SeServiceLogonRight = *S-1-5-80-0,jason,*S-1-5-21-9"),
        "applied: {applied:?}"
    );
}
#[test]
fn test_logon_right_holders_match_sid_and_name_forms() {
    let (holders, _) = logon_right_run(
        "SeServiceLogonRight = *S-1-5-80-0,jason",
        "(Get-Holder @(Get-LogonRight) @('S-1-5-21-9', 'EXIA\\jason', 'jason')) -join ','; (Get-Holder @(Get-LogonRight) @('S-1-5-21-7')).Count",
    );
    assert_eq!(holders, "jason\r\n0");
}
#[test]
fn test_logon_right_read_handles_single_and_missing_holders() {
    let (single, _) = logon_right_run(
        "SeServiceLogonRight = *S-1-5-80-0",
        "@(Get-LogonRight).Count; @(Get-LogonRight) -contains '*S-1-5-80-0'",
    );
    assert_eq!(single, "1\r\nTrue");
    let (missing, _) = logon_right_run("SeBatchLogonRight = *S-1-5-32-544", "@(Get-LogonRight).Count");
    assert_eq!(missing, "0");
}
#[test]
fn test_logon_right_revoke_removes_only_that_account() {
    let (_, applied) = logon_right_run(
        "SeServiceLogonRight = *S-1-5-80-0,*S-1-5-21-9,jason,Guest",
        "Revoke-LogonRight @('S-1-5-21-9', 'EXIA\\jason', 'jason')",
    );
    assert!(applied.ends_with("SeServiceLogonRight = *S-1-5-80-0,Guest"), "applied: {applied:?}");
}
#[test]
fn test_prepare_private_dir_restricts_new_directory() {
    let directory = tempfile::tempdir().expect("parent directory");
    let private = directory.path().join("daemon").join("releases");
    prepare_private_dir(&private).expect("private directory");
    let token = private.join("token");
    fs::write(&token, "value").expect("token file");
    assert!(open_owner_only(&token).is_ok(), "children inherit owner-only access");
}
#[test]
fn test_query_text_keeps_characters_outside_the_oem_code_page() {
    let text = "C:\\Users\\jos\u{e9} \u{142}\u{65e5}";
    assert_eq!(query_text(&literal(text)).expect("text").as_deref(), Some(text));
    assert_eq!(query_text("''").expect("empty text"), None);
    assert!(query_text("throw 'no'").is_err());
}
#[test]
fn test_security_descriptor_grants_selected_user_start_stop_query() {
    let descriptor = registration().security_descriptor();
    assert!(descriptor.starts_with(SERVICE_DACL));
    assert!(descriptor.contains("(A;;CCLCSWRPWPLORC;;;S-1-5-21-1-2-3-1001)"));
    assert!(descriptor.ends_with(SERVICE_SACL));
    assert!(!descriptor.contains(";;;WD)S:"), "Everyone gets no access entry");
}
#[test]
fn test_service_path_rejects_relative_quoted_and_control_paths() {
    assert!(service_path(Path::new(r"acorn.jsonc")).is_err());
    assert!(service_path(Path::new("C:\\a\"b.jsonc")).is_err());
    assert!(service_path(Path::new("C:\\a\nb.jsonc")).is_err());
    assert!(service_path(Path::new(r"C:\acorn\acorn.jsonc")).is_ok());
}
#[test]
fn test_sid_list_expands_to_ids_that_can_hold_the_right() {
    let domain = "S-1-5-21-718408382-2263925345-1474413551";
    let account = ServiceAccount {
        groups: vec!["S-1-1-0".into(), format!("{domain}-513"), "S-1-5-5-0-9".into(), "S-1-16-12288".into()],
        sid: format!("{domain}-1001"),
        ..account()
    };
    let output = powershell(&format!("@({} -split ',') -join ' '", account.sid_list())).expect("PowerShell");
    let expected = format!("{domain}-1001 S-1-1-0 {domain}-513");
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), expected);
}
#[test]
fn test_strip_verbatim_drops_drive_prefix_only() {
    assert_eq!(
        strip_verbatim(Path::new(r"\\?\C:\acorn\acorn.jsonc")),
        PathBuf::from(r"C:\acorn\acorn.jsonc")
    );
    assert_eq!(
        strip_verbatim(Path::new(r"\\?\UNC\server\share\a")),
        PathBuf::from(r"\\?\UNC\server\share\a")
    );
    assert_eq!(strip_verbatim(Path::new(r"C:\acorn")), PathBuf::from(r"C:\acorn"));
}
#[test]
fn test_uninstall_elevates_only_when_installed() {
    ELEVATED.lock().expect("elevation log").clear();
    assert!(uninstall_with(missing, elevate_ok).is_ok());
    assert!(
        ELEVATED.lock().expect("elevation log").is_empty(),
        "nothing installed means no UAC prompt"
    );
    assert!(uninstall_with(present, elevate_ok).is_ok());
    let scripts = ELEVATED.lock().expect("elevation log").clone();
    assert_eq!(scripts.len(), 1);
    let script = scripts.first().expect("elevated uninstall script");
    assert!(script.contains("Test-Managed $existing") && script.contains("& $sc delete"));
    assert!(
        script.contains("if ($granted.Count -gt 0) { Revoke-LogonRight $granted }"),
        "uninstall revokes only a recorded grant"
    );
}
#[test]
fn test_uninstall_refuses_unmanaged_service() {
    let error = uninstall_with(present, elevate_unmanaged).expect_err("unmanaged service");
    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
}
#[test]
fn test_uninstall_script_removes_a_service_that_will_not_stop() {
    assert_eq!(service_run(&uninstall_script(), "Stopped", &[]), (Some(0), "stop|delete".to_string()));
    let (code, calls) = service_run(&uninstall_script(), "StopPending", &[]);
    assert_eq!(code, Some(0));
    let stops = calls.strip_suffix("|delete").expect("delete after the stop limit");
    assert!(stops.split('|').all(|call| call == "stop"), "the stop must not block: {stops}");
}
#[test]
fn test_with_unicode_name_resolves_the_current_account() {
    let current = ServiceAccount::current().expect("current account");
    let expected = current.name.to_lowercase();
    let unknown = ServiceAccount {
        name: "unresolved".into(),
        ..current
    };
    assert_eq!(unknown.with_unicode_name().name.to_lowercase(), expected);
    assert_eq!(
        account().with_unicode_name().name,
        account().name,
        "an unknown SID keeps the name from whoami"
    );
}
