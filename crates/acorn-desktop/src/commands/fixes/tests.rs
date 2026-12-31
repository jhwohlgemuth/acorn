use super::*;
use serde_json::json;

#[test]
fn test_acp_requires_consent_and_exclusive_online_selection() {
    for agent in ["claude", "codex", "copilot", "opencode"] {
        let value = json!({"agent":agent,"content":"{}","consent":true,"offline":false});
        assert!(serde_json::from_value::<Request>(value.clone()).unwrap().validate().is_ok());
        for (key, replacement) in [("offline", json!(true)), ("consent", json!(false)), ("agent", Value::Null)] {
            let mut invalid = value.clone();
            *invalid.get_mut(key).unwrap() = replacement;
            assert!(serde_json::from_value::<Request>(invalid).unwrap().validate().is_err());
        }
        let mut ambiguous = value.clone();
        ambiguous.as_object_mut().unwrap().insert(
            "endpoint".into(),
            json!({"origin":"http://127.0.0.1:11434","model":"fixture","mode":"chat-completions","profile":"default","use_saved_credential":false}),
        );
        assert!(serde_json::from_value::<Request>(ambiguous).unwrap().validate().is_err());
    }
}
