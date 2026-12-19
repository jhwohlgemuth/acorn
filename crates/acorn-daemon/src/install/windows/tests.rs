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
fn encodes(script: &str, text: &str) -> bool {
    script.contains(&literal(text))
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
    let functions = prelude().split("try {").next().expect("prelude functions").to_string();
    let script = format!(
        "{functions} $secedit = {}; $header = {}; {body}",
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
fn elevate_ok(script: &str) -> io::Result<i32> {
    ELEVATED.lock().expect("elevation log").push(script.to_string());
    Ok(0)
}
fn elevate_unmanaged(_script: &str) -> io::Result<i32> {
    Ok(EXIT_UNMANAGED)
}
fn missing() -> io::Result<bool> {
    Ok(false)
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
fn test_elevated_outcomes_map_to_errors() {
    assert!(elevated_outcome(0, "install").is_ok());
    let kind = |code| elevated_outcome(code, "install").expect_err("failure").kind();
    assert_eq!(kind(EXIT_NO_LOGON_RIGHT), ErrorKind::PermissionDenied);
    assert_eq!(kind(EXIT_UNMANAGED), ErrorKind::AlreadyExists);
    assert_eq!(kind(EXIT_CREDENTIAL_CANCELLED), ErrorKind::Interrupted);
    assert_eq!(kind(EXIT_DELETE_PENDING), ErrorKind::Other);
    assert_eq!(kind(EXIT_FAILED), ErrorKind::Other);
    assert_eq!(kind(EXIT_START_FAILED), ErrorKind::Other);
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
        script.contains("if ($grantedNow -and -not (Get-CimInstance"),
        "a failed install revokes a fresh grant"
    );
    assert!(script.contains("-Credential $credential"));
    assert!(!script.contains("password="), "no password reaches sc.exe arguments");
    assert!(encodes(&script, r"EXIA\jason"));
    assert!(encodes(&script, "S-1-5-21-1-2-3-1001"));
    assert!(encodes(&script, "S-1-5-32-545"));
    assert!(encodes(&script, &registration().binary_path_name().expect("service command line")));
    assert!(encodes(&script, &registration().security_descriptor()));
    assert!(encodes(&script, MANAGED_MARKER));
}
#[test]
fn test_launcher_fits_windows_command_line_limit() {
    let script = registration().install_script().expect("install script");
    let encoded = launcher(&script, r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe");
    assert!(
        encoded.encode_utf16().count() < 30_000,
        "launcher is {} UTF-16 units",
        encoded.encode_utf16().count()
    );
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
        "(Get-Holders @(Get-LogonRight) @('S-1-5-21-9', 'EXIA\\jason', 'jason')) -join ','; (Get-Holders @(Get-LogonRight) @('S-1-5-21-7')).Count",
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
