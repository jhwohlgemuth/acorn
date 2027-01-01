use super::*;
use crate::{AcreConfiguration, DaemonAssistantConfiguration, DaemonRestartPolicy};
use acorn_core::util::MimeType;
use serde_json::{json, Value};

/// Settings shared with the assistant service: `paths` lists the failing fields, or is null when the document must not parse.
const SETTINGS: &str = include_str!("../../tests/fixtures/assistant/settings.json");
fn paths(report: Result<(), ValidationReport>) -> Vec<String> {
    report
        .err()
        .unwrap_or_default()
        .into_issues()
        .into_iter()
        .map(|issue| issue.path)
        .collect()
}
fn provider(model: &str) -> AssistantProvider {
    AssistantProvider::Fixture {
        model: Some(model.to_string()),
    }
}

#[test]
fn test_agent_displays_its_product_name_and_keeps_a_lowercase_one() {
    let agents = [
        AssistantAgent::Claude,
        AssistantAgent::Codex,
        AssistantAgent::Copilot,
        AssistantAgent::OpenCode,
    ];
    let names = agents.map(|agent| (agent.to_string(), <&str>::from(agent)));
    let expected = [
        ("Claude", "claude"),
        ("Codex", "codex"),
        ("GitHub Copilot", "copilot"),
        ("OpenCode", "opencode"),
    ];
    assert_eq!(names, expected.map(|(name, id)| (name.to_string(), id)));
    assert!(names
        .iter()
        .all(|(_, id)| id.parse::<AssistantAgent>().is_ok_and(|agent| <&str>::from(agent) == *id)));
}
#[test]
fn test_agent_label_names_the_agent_and_its_model() {
    let provider = |value: Value| -> AssistantProvider { serde_json::from_value(value).expect("provider") };
    let chosen = provider(json!({"type": "acp", "agent": "opencode", "model": "local/m"}));
    assert_eq!((chosen.label().as_ref(), chosen.model().as_ref()), ("OpenCode (local/m)", "local/m"));
    assert_eq!(provider(json!({"type": "acp", "agent": "codex"})).label(), "Codex");
    let codex = |model: usize| provider(json!({"type": "acp", "agent": "codex", "model": "m".repeat(model)}));
    assert!(codex(MAX_MODEL - "Codex ()".len()).validate().is_ok());
    assert_eq!(paths(codex(MAX_MODEL).validate()), ["model"], "The browser accepts only bounded names");
}
#[test]
fn test_assistant_accepts_every_document_syntax() {
    let documents = [
        (
            MimeType::Json,
            r#"{"assistant":{"origins":["https://example.org"],"access":{"env":"${ACCESS}"}},"daemon":{"assistant":{"enabled":true}}}"#,
        ),
        (
            MimeType::Jsonc,
            "{\n  // Oakley\n  \"assistant\": {\"origins\": [\"https://example.org\"], \"access\": {\"env\": \"${ACCESS}\"}},\n  \"daemon\": {\"assistant\": {\"enabled\": true}}\n}",
        ),
        (
            MimeType::Toml,
            "[assistant]\norigins = [\"https://example.org\"]\naccess = { env = \"${ACCESS}\" }\n[daemon.assistant]\nenabled = true\n",
        ),
        (
            MimeType::Yaml,
            "assistant:\n  origins: [\"https://example.org\"]\n  access:\n    env: ${ACCESS}\ndaemon:\n  assistant:\n    enabled: true\n",
        ),
    ];
    let parsed = documents.map(|(format, content)| AcreConfiguration::parse(content, format).expect("document parses"));
    parsed.iter().for_each(|document| {
        assert!(document.validate().is_ok());
        assert_eq!(document.assistant, parsed[0].assistant);
        assert_eq!(
            document.daemon.as_ref().and_then(|daemon| daemon.assistant),
            Some(DaemonAssistantConfiguration {
                enabled: true,
                restart: DaemonRestartPolicy::OnFailure,
            })
        );
    });
}
#[test]
fn test_assistant_defaults_match_the_contract() {
    let assistant: AssistantConfiguration = serde_json::from_value(json!({})).expect("defaults");
    assert_eq!(assistant, AssistantConfiguration::default());
    assert!(assistant.validate().is_ok());
    assert_eq!(assistant.bind, "127.0.0.1:8787");
    assert_eq!(assistant.origins, ["https://acorn.ornl.gov"]);
    assert_eq!(assistant.provider.model(), "llama3.1:8b");
    assert!(
        matches!(&assistant.provider, AssistantProvider::OpenaiCompatible { base_url, key: None, .. } if base_url == "http://127.0.0.1:11434/v1")
    );
    let fixture: AssistantProvider = serde_json::from_value(json!({"type": "fixture"})).expect("fixture");
    assert_eq!(fixture.model(), "fixture-1");
    assert_eq!(
        serde_json::to_value(assistant.limits).expect("limits"),
        json!({"accessRate": 30, "deadlineMs": 60000, "maxSessions": 256, "sessionRate": 20, "sessionSeconds": 1800})
    );
}
#[test]
fn test_assistant_length_limits_count_characters() {
    assert!(provider(&"é".repeat(MAX_MODEL)).validate().is_ok());
    assert_eq!(paths(provider(&"é".repeat(MAX_MODEL + 1)).validate()), ["model"]);
    let assistant = |length: usize| AssistantConfiguration {
        privacy_notice: Some("é".repeat(length)),
        ..AssistantConfiguration::default()
    };
    assert!(assistant(MAX_PRIVACY_NOTICE).validate().is_ok());
    assert_eq!(paths(assistant(MAX_PRIVACY_NOTICE + 1).validate()), ["privacyNotice"]);
}
#[test]
fn test_assistant_settings_table() {
    let rows: Vec<Value> = serde_json::from_str(SETTINGS).expect("settings table");
    assert!(rows.len() > 30);
    rows.iter().for_each(|row| {
        let name = row["name"].as_str().expect("row name");
        let content = json!({"assistant": row["assistant"]}).to_string();
        let parsed = AcreConfiguration::parse(&content, MimeType::Json);
        let expected = row["paths"].as_array().map(|paths| {
            paths
                .iter()
                .filter_map(Value::as_str)
                .map(|path| format!("assistant.{path}"))
                .collect::<Vec<_>>()
        });
        let echoed = parsed.as_ref().is_err_and(|why| why.message().contains("literal-secret-value"));
        let actual = parsed.ok().map(|document| {
            let mut actual = paths(document.validate());
            actual.sort();
            actual
        });
        assert!(!echoed, "{name} echoes a secret");
        assert_eq!(actual, expected, "{name}");
    });
}
#[test]
fn test_daemon_assistant_needs_no_assistant_section() {
    [
        r#"{"daemon":{"assistant":{"enabled":true}}}"#,
        r#"{"daemon":{"assistant":{"restart":"never"}}}"#,
    ]
    .into_iter()
    .map(|content| AcreConfiguration::parse(content, MimeType::Json).expect("parses"))
    .for_each(|document| assert!(document.validate().is_ok()));
    assert!(AcreConfiguration::parse(r#"{"daemon":{"assistant":{"restart":"always"}}}"#, MimeType::Json).is_err());
}
#[test]
fn test_model_default_applies_only_to_the_default_base_url() {
    let model = |url: &str| -> AssistantProvider { serde_json::from_value(json!({"type": "openai-compatible", "baseUrl": url})).expect("provider") };
    assert_eq!(model("http://127.0.0.1:11434/v1/").model(), DEFAULT_MODEL);
    ["http://127.0.0.1:1234/v1", "https://models.example.org/v1"]
        .into_iter()
        .for_each(|url| assert_eq!(paths(model(url).validate()), ["model"]));
}
#[test]
fn test_privacy_notice_defaults_to_the_provider_host() {
    let statement = |provider: Value| {
        let assistant: AssistantConfiguration = serde_json::from_value(json!({"provider": provider})).expect("settings");
        assistant.privacy_notice().into_owned()
    };
    let service = |url: &str| statement(json!({"type": "openai-compatible", "baseUrl": url, "model": "m"}));
    assert_eq!(statement(json!({"type": "fixture"})), FIXTURE_PRIVACY_NOTICE);
    assert!(statement(json!({"type": "acp", "agent": "claude"})).starts_with("Messages go to Claude on the computer that runs"));
    assert_eq!(
        service("http://localhost:1234/v1"),
        "Messages go to the model server at localhost:1234, on the computer that runs the assistant service."
    );
    assert_eq!(
        service("https://models.example.org/v1"),
        "Messages go to models.example.org, whose operator decides how long to keep them."
    );
    assert!(!service("https://user:literal-secret-value@example.org/v1").contains("literal-secret-value"));
    let stated: AssistantConfiguration = serde_json::from_value(json!({"privacyNotice": "Kept for a day."})).expect("settings");
    assert_eq!(stated.privacy_notice(), "Kept for a day.");
}
#[test]
fn test_profiles_are_bounded_in_number_name_and_title() {
    let profile = || AssistantProfile::new(AssistantProfileKind::General);
    let configured = |profiles: BTreeMap<String, AssistantProfile>| AssistantConfiguration {
        profiles,
        ..AssistantConfiguration::default()
    };
    let numbered = |count: usize| configured((0..count).map(|index| (format!("p{index}"), profile())).collect());
    assert!(numbered(MAX_PROFILES).validate().is_ok());
    assert_eq!(paths(numbered(MAX_PROFILES + 1).validate()), ["profiles"]);
    let named = |length: usize| configured(BTreeMap::from([("a".repeat(length), profile())]));
    assert!(named(MAX_PROFILE_NAME).validate().is_ok());
    assert_eq!(
        paths(named(MAX_PROFILE_NAME + 1).validate()),
        [format!("profiles.{}", "a".repeat(MAX_PROFILE_NAME + 1))]
    );
    let titled = |length: usize| AssistantProfile {
        title: Some("é".repeat(length)),
        ..profile()
    };
    assert!(titled(MAX_PROFILE_TITLE).validate().is_ok());
    assert_eq!(paths(titled(MAX_PROFILE_TITLE + 1).validate()), ["title"]);
    let read: AssistantProfile = serde_json::from_value(json!({"use": "general"})).expect("profile");
    assert_eq!(read, profile(), "A profile that names only its use has the default limits");
    assert!(!serde_json::to_string(&AssistantConfiguration::default())
        .expect("settings")
        .contains("profiles"));
}
#[test]
fn test_schema_describes_both_sections() {
    let schema = serde_json::to_string(&schemars::schema_for!(AcreConfiguration)).expect("schema");
    [
        "AssistantConfiguration",
        "DaemonAssistantConfiguration",
        "privacyNotice",
        "openai-compatible",
        "baseUrl",
    ]
    .into_iter()
    .for_each(|name| assert!(schema.contains(name), "missing {name}"));
}
