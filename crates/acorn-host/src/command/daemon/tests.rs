use super::*;

#[test]
fn test_daemon_control_rejects_missing_consent_and_argument_like_job() {
    for operation in [
        DaemonOperation::Run {
            job: "daily".into(),
            consent: false,
        },
        DaemonOperation::Pause {
            job: "daily".into(),
            consent: false,
        },
        DaemonOperation::Resume {
            job: "daily".into(),
            consent: false,
        },
        DaemonOperation::Reload { consent: false },
        DaemonOperation::Status { job: "--host=other".into() },
    ] {
        assert!(DaemonRequest { port: 8001, operation }.validate().is_err());
    }
}
#[test]
fn test_daemon_control_rejects_unbounded_history_and_lifecycle_requests() {
    assert!(DaemonRequest {
        port: 0,
        operation: DaemonOperation::List
    }
    .validate()
    .is_err());
    assert!(DaemonRequest {
        port: 8001,
        operation: DaemonOperation::History {
            job: "daily".into(),
            limit: 101
        }
    }
    .validate()
    .is_err());
    assert!(serde_json::from_value::<DaemonRequest>(json!({"port":8001,"operation":{"action":"install","consent":true}})).is_err());
    assert!(serde_json::from_value::<DaemonRequest>(json!({"port":8001,"host":"other","operation":{"action":"list"}})).is_err());
}
