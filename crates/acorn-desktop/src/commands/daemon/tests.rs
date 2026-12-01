use super::*;

#[test]
fn test_appimage_install_is_refused_before_selection_or_execution() {
    let request = Request {
        action: Action::Install,
        consent: true,
    };
    assert!(validate_bundle_request(&request, Some(OsStr::new("/tmp/.mount_ACORN/usr")))
        .unwrap_err()
        .contains("AppImage"));
    assert!(validate_bundle_request(&request, Some(OsStr::new("/opt/ACORN.AppImage"))).is_err());
    assert!(validate_bundle_request(&Request { consent: false, ..request }, Some(OsStr::new("/opt/ACORN.AppImage"))).is_err());
}
#[test]
fn test_durable_install_and_other_appimage_actions_keep_validation() {
    assert!(validate_bundle_request(
        &Request {
            action: Action::Install,
            consent: true
        },
        None
    )
    .is_ok());
    for action in [
        Action::Capabilities,
        Action::Restart,
        Action::Start,
        Action::Status,
        Action::Stop,
        Action::Uninstall,
    ] {
        let request = Request { action, consent: true };
        assert!(validate_bundle_request(&request, Some(OsStr::new("/opt/ACORN.AppImage"))).is_ok());
        let unconfirmed = Request { consent: false, ..request };
        assert_eq!(
            validate_bundle_request(&unconfirmed, Some(OsStr::new("/opt/ACORN.AppImage"))),
            unconfirmed.validate()
        );
    }
}
