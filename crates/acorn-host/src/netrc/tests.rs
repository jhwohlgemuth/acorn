use super::*;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_accepts_comments_quotes_and_escapes() {
    let parsed = Netrc::parse("# header\nmachine Example.org login \"a b\" password p\\ q # comment\n").expect("supported quoting");
    let credentials = parsed.credentials("example.org").expect("exact host");
    assert_eq!(credentials.login(), "a b");
    assert_eq!(credentials.password(), "p q");
}
#[test]
fn test_accepts_inline_comment_after_token() {
    let parsed = Netrc::parse("machine example.org login alice password secret# ignored token\nmachine next.org login bob password other")
        .expect("inline comment ends the line");
    assert_eq!(parsed.credentials("example.org").map(Credentials::password), Some("secret"));
    assert_eq!(parsed.credentials("next.org").map(Credentials::login), Some("bob"));
}
#[test]
fn test_exact_lookup_and_redaction() {
    let parsed = Netrc::parse("machine Example.org login alice password \"a b\\#c\"\nmachine api.example.org login bob password \"\"")
        .expect("valid netrc records");
    let credentials = parsed.credentials("EXAMPLE.ORG").expect("exact host");
    assert_eq!(credentials.login(), "alice");
    assert_eq!(credentials.password(), "a b#c");
    assert_eq!(parsed.credentials("other.example.org").map(Credentials::login), None);
    assert!(!format!("{parsed:?} {credentials:?}").contains("a b#c"));
    assert_eq!(parsed.credentials("api.example.org").map(Credentials::password), Some(""));
}
#[test]
fn test_explicit_load_and_offline_denial() {
    let directory = tempdir().expect("temporary directory");
    let path = directory.path().join("credentials");
    fs::write(&path, "machine example.org login alice password secret").expect("write fixture");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("protect fixture");
    }
    let selected = NetrcSelection::File(path);
    assert_eq!(
        load(&selected, false)
            .expect("load fixture")
            .credentials("example.org")
            .map(Credentials::login),
        Some("alice")
    );
    assert_eq!(load(&selected, true).err(), Some(NetrcError::Offline));
}
#[cfg(windows)]
#[test]
fn test_home_load_falls_back_to_windows_filename_only_when_missing() {
    let directory = tempdir().expect("temporary directory");
    fs::write(directory.path().join("_netrc"), "machine fallback.example login x password y").expect("write fixture");
    assert!(load::load_home(directory.path())
        .expect("fallback file")
        .credentials("fallback.example")
        .is_some());
    fs::write(directory.path().join(".netrc"), "machine primary.example login x password y").expect("write primary");
    let loaded = load::load_home(directory.path()).expect("primary file");
    assert!(loaded.credentials("primary.example").is_some());
    assert!(loaded.credentials("fallback.example").is_none());
}
#[test]
fn test_home_load_uses_only_selected_home() {
    let directory = tempdir().expect("temporary directory");
    let path = directory.path().join(".netrc");
    fs::write(&path, "machine home.example login home password secret").expect("write fixture");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("protect fixture");
    }
    assert!(load::load_home(directory.path())
        .expect("selected home")
        .credentials("home.example")
        .is_some());
}
#[test]
fn test_ignores_default_and_macro() {
    let parsed =
        Netrc::parse("default login ignored password secret\nmacdef init\n machine hidden login x password y\n\nmachine kept login x password y")
            .expect("supported records");
    assert!(parsed.credentials("hidden").is_none());
    assert!(parsed.credentials("unknown").is_none());
    assert!(parsed.credentials("kept").is_some());
}
#[cfg(unix)]
#[test]
fn test_loader_rejects_group_readable_file() {
    use std::os::unix::fs::PermissionsExt;
    let directory = tempdir().expect("temporary directory");
    let path = directory.path().join("insecure");
    fs::write(&path, "machine example.org login x password y").expect("write fixture");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).expect("set insecure mode");
    assert_eq!(load(&NetrcSelection::File(path), false).err(), Some(NetrcError::InsecureFile));
}
#[test]
fn test_loader_rejects_nonregular_and_invalid_bytes() {
    let directory = tempdir().expect("temporary directory");
    let directory_error = if cfg!(windows) {
        NetrcError::Unavailable
    } else {
        NetrcError::InsecureFile
    };
    assert_eq!(
        load(&NetrcSelection::File(directory.path().join("missing")), false).err(),
        Some(NetrcError::Unavailable)
    );
    assert_eq!(
        load(&NetrcSelection::File(directory.path().to_path_buf()), false).err(),
        Some(directory_error)
    );
    let path = directory.path().join("invalid");
    fs::write(&path, [0xff]).expect("write invalid fixture");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("protect fixture");
    }
    assert_eq!(load(&NetrcSelection::File(path), false).err(), Some(NetrcError::InvalidUtf8));
}
#[test]
fn test_rejects_ambiguous_and_incomplete_records() {
    assert_eq!(
        Netrc::parse("machine a login x password y machine A login z password q").err(),
        Some(NetrcError::DuplicateMachine)
    );
    assert_eq!(Netrc::parse("machine a login x").err(), Some(NetrcError::InvalidRecord));
    assert_eq!(
        Netrc::parse("machine a login x password \"unterminated").err(),
        Some(NetrcError::IncompleteToken)
    );
}
#[test]
fn test_rejects_oversize_and_invalid_fields() {
    assert_eq!(Netrc::parse(&"x".repeat(MAX_BYTES.saturating_add(1))).err(), Some(NetrcError::TooLarge));
    assert_eq!(
        Netrc::parse("machine example.org account alice password secret").err(),
        Some(NetrcError::InvalidRecord)
    );
    assert_eq!(
        Netrc::parse("machine example.org login alice password secret machine example.org login bob password other").err(),
        Some(NetrcError::DuplicateMachine)
    );
}
