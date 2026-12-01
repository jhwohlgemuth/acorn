use super::*;

#[test]
fn test_service_request_rejects_paths_and_unconfirmed_mutation() {
    assert!(serde_json::from_value::<Request>(json!({"action":"install","consent":true,"config":"/tmp/arbitrary"})).is_err());
    assert!(Request {
        action: Action::Stop,
        consent: false
    }
    .validate()
    .is_err());
    assert!(serde_json::from_value::<Request>(json!({"action":"run","consent":true})).is_err());
}
#[cfg(unix)]
#[test]
fn test_untrusted_daemon_is_not_executed() {
    let (_guard, _directory, executable, _digest) = super::super::super::tests::fixture("exit 91");
    let request = Request {
        action: Action::Status,
        consent: false,
    };
    assert!(run(&executable, "wrong", &request, None, CancellationToken::new())
        .unwrap_err()
        .contains("integrity"));
}
