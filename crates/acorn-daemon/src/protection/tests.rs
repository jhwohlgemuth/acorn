use super::*;

const USER: &str = "S-1-5-21-1-2-3-1001";

fn descriptor(dacl: &str) -> String {
    format!("O:{USER}G:S-1-5-21-1-2-3-513D:{dacl}")
}

#[test]
fn test_conditional_entry_fails_closed() {
    let sddl = descriptor("AI(A;;FA;;;SY)(XA;;FA;;;S-1-5-21-1-2-3-1001;(@User.Project == \"x\"))");
    assert!(!SecurityDescriptor::parse(&sddl).is_owner_only(USER, ObjectKind::File));
}
#[test]
fn test_container_rejects_inherit_only_grants_to_others() {
    let sddl = descriptor("PAI(A;OICIIO;FA;;;WD)(A;OICI;FA;;;S-1-5-21-1-2-3-1001)");
    assert!(SecurityDescriptor::parse(&sddl).is_owner_only(USER, ObjectKind::File));
    assert!(!SecurityDescriptor::parse(&sddl).is_owner_only(USER, ObjectKind::Container));
    let protected = descriptor("PAI(A;OICI;FA;;;OW)(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FA;;;S-1-5-21-1-2-3-1001)");
    assert!(SecurityDescriptor::parse(&protected).is_owner_only(USER, ObjectKind::Container));
}
#[test]
fn test_deny_and_inherit_only_entries_are_allowed() {
    let sddl = descriptor("PAI(D;;FA;;;WD)(A;OICIIO;GA;;;CO)(A;;FA;;;S-1-5-21-1-2-3-1001)");
    assert!(SecurityDescriptor::parse(&sddl).is_owner_only(USER, ObjectKind::File));
}
#[test]
fn test_empty_user_matches_no_entry() {
    let sddl = descriptor("AI(A;ID;FA;;;S-1-5-21-1-2-3-1001)");
    assert!(!SecurityDescriptor::parse(&sddl).is_owner_only("", ObjectKind::File));
}
#[test]
fn test_inherited_profile_descriptor_is_owner_only() {
    let sddl = descriptor("AI(A;ID;FA;;;SY)(A;ID;FA;;;BA)(A;ID;FA;;;S-1-5-21-1-2-3-1001)");
    assert!(SecurityDescriptor::parse(&sddl).is_owner_only(USER, ObjectKind::File));
}
#[test]
fn test_local_administrator_alias_is_trusted() {
    let sddl = "O:LAG:S-1-5-21-1-2-3-513D:PAI(A;OICI;FA;;;LA)(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)";
    assert!(SecurityDescriptor::parse(sddl).is_owner_only("S-1-5-21-1-2-3-500", ObjectKind::Container));
}
#[test]
fn test_missing_or_null_dacl_fails_closed() {
    let missing = format!("O:{USER}G:S-1-5-21-1-2-3-513");
    assert!(!SecurityDescriptor::parse(&missing).is_owner_only(USER, ObjectKind::File));
    assert!(!SecurityDescriptor::parse(&descriptor("NO_ACCESS_CONTROL")).is_owner_only(USER, ObjectKind::File));
}
#[test]
fn test_other_owner_is_rejected() {
    let sddl = "O:S-1-5-21-1-2-3-1002G:S-1-5-21-1-2-3-513D:P(A;;FA;;;S-1-5-21-1-2-3-1001)";
    assert!(!SecurityDescriptor::parse(sddl).is_owner_only(USER, ObjectKind::File));
    let administrators = "O:BAG:SYD:P(A;;FA;;;S-1-5-21-1-2-3-1001)";
    assert!(SecurityDescriptor::parse(administrators).is_owner_only(USER, ObjectKind::File));
}
#[test]
fn test_parse_reads_owner_and_dacl_sections() {
    let parsed = SecurityDescriptor::parse("O:BAG:SYD:P(A;;FA;;;SY)S:AI(AU;SA;FA;;;WD)");
    assert_eq!(
        parsed,
        SecurityDescriptor {
            dacl: Some("P(A;;FA;;;SY)"),
            owner: Some("BA"),
        }
    );
}
#[test]
fn test_query_script_encodes_paths_as_character_codes() {
    let script = query_script(&["C:\\x'; Remove-Item *".encode_utf16().collect(), "D:".encode_utf16().collect()]);
    assert!(script.contains("(-join [char[]]@(67,58,92,120,39,59,32,82,101,109,111,118,101,45,73,116,101,109,32,42)),(-join [char[]]@(68,58))"));
    assert!(!script.contains("Remove-Item *"));
    assert!(!script.contains("WindowsIdentity"));
}
#[cfg(windows)]
#[test]
fn test_query_script_runs_in_constrained_language_mode() {
    let temp = tempfile::tempdir().expect("descriptor fixture");
    let path = temp.path().join("token");
    std::fs::write(&path, "sample").expect("descriptor fixture");
    let encoded = vec![std::os::windows::ffi::OsStrExt::encode_wide(path.as_os_str()).collect::<Vec<u16>>()];
    let script = format!(
        "$ExecutionContext.SessionState.LanguageMode='ConstrainedLanguage'; {}",
        query_script(&encoded)
    );
    let output = std::process::Command::new("powershell.exe")
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .expect("powershell");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.trim().starts_with("O:"), "{stdout}");
}
#[test]
fn test_shared_access_is_rejected() {
    let everyone = descriptor("AI(A;;FR;;;WD)(A;ID;FA;;;S-1-5-21-1-2-3-1001)");
    assert!(!SecurityDescriptor::parse(&everyone).is_owner_only(USER, ObjectKind::File));
    let users = descriptor("AI(A;ID;0x1200a9;;;BU)(A;ID;FA;;;S-1-5-21-1-2-3-1001)");
    assert!(!SecurityDescriptor::parse(&users).is_owner_only(USER, ObjectKind::File));
}
#[cfg(windows)]
#[test]
fn test_system_binary_requires_absolute_root() {
    use std::ffi::OsString;

    let binary = windows::system_binary(Some(OsString::from(r"C:\Windows")), r"System32\icacls.exe");
    assert_eq!(binary.expect("system binary"), r"C:\Windows\System32\icacls.exe");
    assert!(windows::system_binary(None, "x.exe").is_err());
    assert!(windows::system_binary(Some(OsString::new()), "x.exe").is_err());
    assert!(windows::system_binary(Some(OsString::from("Windows")), "x.exe").is_err());
}
#[test]
fn test_user_from_whoami_reads_last_csv_field() {
    let output = "\"host\\o'brien, jr\",\"S-1-5-21-1-2-3-1001\"\r\n";
    assert_eq!(user_from_whoami(output).as_deref(), Some("S-1-5-21-1-2-3-1001"));
    assert_eq!(user_from_whoami(""), None);
    assert_eq!(user_from_whoami("\"host\\user\",\"not a sid\""), None);
}
