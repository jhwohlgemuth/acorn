use super::*;

#[test]
fn test_new_controller_has_no_process_and_stop_is_idempotent() {
    let state = ServerState::default();
    assert_eq!(state.status().unwrap().get("active"), Some(&json!(false)));
    assert_eq!(state.stop().unwrap().get("active"), Some(&json!(false)));
    assert_eq!(state.stop().unwrap().get("active"), Some(&json!(false)));
}
#[test]
fn test_request_rejects_arbitrary_bind_and_executable() {
    assert!(serde_json::from_value::<Request>(
        json!({"kind":"start","consent":true,"port":8001,"profile":"default","protocol":"rpc","bind":"0.0.0.0"})
    )
    .is_err());
    assert!(serde_json::from_value::<Request>(json!({"kind":"start","consent":true,"port":8001,"profile":"default","protocol":"shell"})).is_err());
}
