#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use alloc::{boxed::Box, format, string::ToString, vec, vec::Vec};
use proptest::{
    prelude::*,
    test_runner::{Config as ProptestConfig, FileFailurePersistence},
};

proptest! {
    #![proptest_config(ProptestConfig {
        cases: std::env::var("PROPTEST_CASES").ok().and_then(|value| value.parse().ok()).unwrap_or(256),
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/proptest-regressions/job-id.txt"))),
        ..ProptestConfig::default()
    })]
    #[test]
    fn test_job_id_generated_valid_values_round_trip(
        value in prop_oneof!["[a-z0-9]", "[a-z0-9][a-z0-9-]{0,62}[a-z0-9]"],
    ) {
        let identifier = JobId::new(value.clone()).expect("generated valid job identifier");
        let encoded = serde_json::to_string(&identifier).expect("serialize job identifier");
        let decoded: JobId = serde_json::from_str(&encoded).expect("deserialize job identifier");
        prop_assert_eq!(decoded.as_ref(), value);
        prop_assert_eq!(decoded, identifier);
    }
    #[test]
    fn test_job_id_generated_invalid_values_are_rejected(value in "[a-z]{1,63}") {
        for invalid in [format!("-{value}"), format!("{value}-"), format!("{value}_"), value.to_uppercase(), "a".repeat(MAX_JOB_ID_BYTES.saturating_add(1))] {
            prop_assert!(JobId::new(invalid.clone()).is_err());
            let encoded = serde_json::to_string(&invalid).expect("serialize invalid value");
            prop_assert!(serde_json::from_str::<JobId>(&encoded).is_err());
        }
    }
}
#[test]
fn test_job_id_accepts_boundaries_and_round_trips() {
    for value in ["a".to_string(), "check-project-2".to_string(), "a".repeat(MAX_JOB_ID_BYTES)] {
        let identifier = JobId::new(value.as_str()).expect("valid job identifier");
        let encoded = serde_json::to_string(&identifier).expect("serialize job identifier");
        let decoded = serde_json::from_str::<JobId>(&encoded).expect("deserialize job identifier");
        assert_eq!(decoded, identifier, "identifier {value}");
    }
}
#[test]
fn test_job_id_rejects_invalid_values() {
    let values: Vec<String> = vec![
        "".to_string(),
        "-job".to_string(),
        "job-".to_string(),
        "Job".to_string(),
        "job_name".to_string(),
        "a".repeat(MAX_JOB_ID_BYTES + 1),
    ];
    for value in values {
        assert!(JobId::new(value.as_str()).is_err(), "identifier {value}");
        let encoded = serde_json::to_string(&value).expect("serialize invalid identifier fixture");
        assert!(serde_json::from_str::<JobId>(&encoded).is_err(), "deserialized identifier {value}");
    }
}
#[test]
fn test_job_schedule_accepts_each_trigger_shape() {
    let changes: JobSchedule = serde_json::from_str(r#"{"onChange":true}"#).expect("change schedule");
    let interval: JobSchedule = serde_json::from_str(r#"{"everySeconds":60}"#).expect("interval schedule");
    let both: JobSchedule = serde_json::from_str(r#"{"onChange":true,"everySeconds":60}"#).expect("combined schedule");
    assert_eq!(changes, JobSchedule::for_changes());
    assert_eq!(interval, JobSchedule::for_interval(Seconds::new(60)).expect("positive interval"));
    assert_eq!(
        both,
        JobSchedule::for_change_and_interval(Seconds::new(60)).expect("positive combined interval")
    );
    assert_eq!(
        serde_json::to_value(both).expect("serialize combined schedule"),
        serde_json::json!({"onChange": true, "everySeconds": 60})
    );
}
#[test]
fn test_job_schedule_rejects_invalid_shapes() {
    for value in [r#"{}"#, r#"{"everySeconds":0}"#, r#"{"onChange":true,"unknown":1}"#] {
        assert!(serde_json::from_str::<JobSchedule>(value).is_err(), "schedule {value}");
    }
    assert!(JobSchedule::for_interval(Seconds::new(0)).is_err());
}
