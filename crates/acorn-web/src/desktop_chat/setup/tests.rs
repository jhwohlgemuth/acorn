use super::{allowed_origin, Host, Install, Shell, Source};
use acorn_acre::{util::constants::DEFAULT_ORIGIN, AcreConfiguration, AssistantAgent};
use acorn_core::util::MimeType;

const ORIGIN: &str = "http://localhost:8080";

#[test]
fn test_activation_installs_a_bundle_again_and_reloads_a_source_build() {
    let bundle = Shell::Posix.activation(Install::Bundle);
    let install = "acorn daemon install --config '<path to your configuration>' --bundle '<path to the signed bundle>'";
    assert!(bundle.starts_with(&format!("{install}\nacorn daemon service-status\ncat ")));
    assert!(bundle.contains("assistant-access"));
    let source = Shell::PowerShell.activation(Install::Source);
    let [reload, status] = ["reload", "service-status"].map(|command| format!("acorn daemon {command} --config '<path to your configuration>'"));
    assert!(source.starts_with(&format!("{reload}\n{status}\nGet-Content ")));
}
#[test]
fn test_agents_are_named_in_the_command_and_the_configuration() {
    [AssistantAgent::Claude, AssistantAgent::Codex, AssistantAgent::OpenCode]
        .into_iter()
        .for_each(|agent| {
            let settings = Source::Agent(agent).settings();
            assert_eq!(
                settings.command(None),
                format!("acorn serve assistant --agent {}", agent.to_string().to_lowercase())
            );
            let document = AcreConfiguration::parse(&settings.configuration(None), MimeType::Json).expect("valid ACRE document");
            let provider = document.assistant.expect("assistant section").provider;
            assert_eq!(provider.label(), agent.to_string());
        });
}
#[test]
fn test_allowed_origin_is_named_only_for_another_page() {
    assert_eq!(allowed_origin(false, ORIGIN.into()).as_deref(), Some(ORIGIN));
    assert_eq!(allowed_origin(false, DEFAULT_ORIGIN.into()), None);
    assert_eq!(allowed_origin(true, "http://tauri.localhost".into()), None);
}
#[test]
fn test_choice_values_round_trip() {
    assert!([Host::Acornd, Host::Cli]
        .into_iter()
        .all(|host| Host::from(host.to_string().as_str()) == host));
    assert!([Install::Bundle, Install::Source]
        .into_iter()
        .all(|install| Install::from(install.to_string().as_str()) == install));
    assert!(Source::ALL.into_iter().all(|source| Source::from(source.to_string().as_str()) == source));
    assert!([Shell::Posix, Shell::PowerShell]
        .into_iter()
        .all(|shell| Shell::from(shell.to_string().as_str()) == shell));
}
#[test]
fn test_configuration_is_a_valid_document_for_acornd() {
    let content = Source::LmStudio.settings().configuration(Some(ORIGIN));
    let document = AcreConfiguration::parse(&content, MimeType::Json).expect("valid ACRE document");
    let assistant = document.assistant.expect("assistant section");
    assert_eq!(assistant.origins, [ORIGIN]);
    assert_eq!(assistant.access, None, "The service makes its own bearer");
    assert_eq!(assistant.provider.model(), "<model name>");
    assert!(document
        .daemon
        .and_then(|daemon| daemon.assistant)
        .is_some_and(|assistant| assistant.enabled));
}
#[test]
fn test_configuration_names_a_key_file_only_for_a_hosted_provider() {
    let hosted = Source::Hosted.settings().configuration(None);
    assert!(hosted.contains(r#""file": "<path to key file>""#));
    assert!(!Source::LmStudio.settings().configuration(None).contains("\"key\""));
}
#[test]
fn test_default_setup_needs_no_settings() {
    let settings = Source::Ollama.settings();
    assert_eq!(settings.command(None), "acorn serve assistant");
    let document = AcreConfiguration::parse(&settings.configuration(None), MimeType::Json).expect("valid ACRE document");
    assert_eq!(document.assistant, None);
    assert!(document
        .daemon
        .and_then(|daemon| daemon.assistant)
        .is_some_and(|assistant| assistant.enabled));
}
#[test]
fn test_other_setups_name_only_what_differs() {
    assert_eq!(
        Source::Ollama.settings().command(Some(ORIGIN)),
        "acorn serve assistant --origin 'http://localhost:8080'"
    );
    assert_eq!(
        Source::LmStudio.settings().command(None),
        "acorn serve assistant --base-url 'http://127.0.0.1:1234/v1' --model '<model name>'"
    );
    assert_eq!(
        Source::Hosted.settings().command(None),
        "acorn serve assistant --base-url '<https://api.example.com/v1>' --model '<model name>' --provider-key-file '<path to key file>'"
    );
}
