use super::*;
use serde_json::json;

#[test]
fn test_context_identity_rejects_insecure_transport_and_binds_endpoint() {
    let first = json!([{"Endpoints":{"docker":{"Host":"ssh://fixture-a","SkipTLSVerify":false}},"TLSMaterial":{}}]);
    let second = json!([{"Endpoints":{"docker":{"Host":"ssh://fixture-b","SkipTLSVerify":false}},"TLSMaterial":{}}]);
    assert_ne!(
        Target::from_context("fixture", &first).unwrap().identity,
        Target::from_context("fixture", &second).unwrap().identity
    );
    for host in ["tcp://fixture:2375", "ssh://user:secret@fixture", "https://fixture"] {
        assert!(Target::from_context("fixture", &json!([{"Endpoints":{"docker":{"Host":host}}}])).is_err());
    }
    assert!(Target::from_context("fixture",&json!([{"Endpoints":{"docker":{"Host":"tcp://fixture:2376","SkipTLSVerify":false}},"TLSMaterial":{"docker":["ca.pem","cert.pem","key.pem"]}}])).is_ok());
}
