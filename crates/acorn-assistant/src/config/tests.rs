use super::*;
use serde_json::Value;
use std::fs;

const ACCESS: &str = "test-access-bearer-0123456789abcdef-XYZ";
const ORIGIN: &str = "https://example.org";
/// Settings shared with the ACRE crate: `paths` lists the failing fields, or is null when the document must not parse.
const SETTINGS: &str = include_str!("../../../acorn-acre/tests/fixtures/assistant/settings.json");
fn environment(name: &str) -> SecretSource {
    SecretSource::Environment {
        env: format!("${{{name}}}").parse().expect("reference"),
    }
}
fn file(path: &str) -> SecretSource {
    SecretSource::File { file: path.to_string() }
}
fn fixture() -> AssistantConfiguration {
    AssistantConfiguration {
        access: Some(environment("ACORN_TEST_ACCESS")),
        origins: vec![ORIGIN.to_string()],
        provider: AssistantProvider::Fixture { model: None },
        ..AssistantConfiguration::default()
    }
}
fn hosted(base_url: &str) -> AssistantConfiguration {
    AssistantConfiguration {
        privacy_notice: Some("Hosted model.".to_string()),
        provider: AssistantProvider::OpenaiCompatible {
            base_url: base_url.to_string(),
            key: Some(environment("ACORN_TEST_KEY")),
            model: Some("m".to_string()),
        },
        ..fixture()
    }
}
fn installed(agent: AssistantAgent) -> AssistantConfiguration {
    AssistantConfiguration {
        provider: AssistantProvider::Acp {
            agent,
            executable: Some("/opt/agent".to_string()),
            model: Some("m".to_string()),
        },
        ..fixture()
    }
}
fn message(configuration: &AssistantConfiguration) -> String {
    ServiceConfig::resolve(configuration).map_or_else(|why| why.to_string(), |config| format!("{config:?}"))
}
/// A service with one research profile whose instructions are in the file at `path`.
fn profiled(path: &str) -> AssistantConfiguration {
    let profile = AssistantProfile {
        deadline_ms: 300_000,
        instructions: Some(AssistantInstructions::File { file: path.to_string() }),
        ..AssistantProfile::new(AssistantProfileKind::Research)
    };
    AssistantConfiguration {
        profiles: BTreeMap::from([("papers".to_string(), profile)]),
        ..fixture()
    }
}
/// Resolve with the access bearer and provider key set.
fn resolve(configuration: &AssistantConfiguration) -> Result<ServiceConfig, ConfigError> {
    let variables = [("ACORN_TEST_ACCESS", Some(ACCESS)), ("ACORN_TEST_KEY", Some("provider-secret"))];
    temp_env::with_vars(variables, || ServiceConfig::resolve(configuration))
}

#[test]
fn test_offline_allows_only_this_computer() {
    let is_allowed = |configuration: &AssistantConfiguration| resolve(configuration).and_then(ServiceConfig::offline).is_ok();
    assert!(is_allowed(&fixture()));
    assert!(is_allowed(&hosted("http://127.0.0.1:11434/v1")));
    assert!(is_allowed(&hosted("http://localhost:1234/v1")));
    assert!(!is_allowed(&hosted("https://models.example.org/v1")));
    assert!(!is_allowed(&installed(AssistantAgent::Claude)));
}
#[test]
fn test_overrides_apply_an_agent_by_name() {
    let applied = |flags: Overrides, document: AssistantConfiguration| flags.apply(Some(document)).expect("overrides").provider;
    let named = |agent| Overrides {
        agent: Some(agent),
        ..Overrides::default()
    };
    let provider = |agent, executable: Option<&str>, model: Option<&str>| AssistantProvider::Acp {
        agent,
        executable: executable.map(str::to_string),
        model: model.map(str::to_string),
    };
    let (claude, codex) = (AssistantAgent::Claude, AssistantAgent::Codex);
    assert_eq!(
        applied(named(claude), hosted("https://models.example.org/v1")),
        provider(claude, None, None)
    );
    let configured = || installed(claude);
    assert_eq!(applied(named(claude), configured()), configured().provider);
    assert_eq!(
        applied(named(codex), configured()),
        provider(codex, None, None),
        "Another agent keeps nothing"
    );
    let refused = |flags: Overrides, document: AssistantConfiguration| flags.apply(Some(document)).expect_err("refused");
    let program = Overrides {
        executable: Some("codex-acp".to_string()),
        ..Overrides::default()
    };
    assert!(matches!(refused(program, fixture()), ConfigError::AgentFlags));
    let nameless = Overrides {
        provider: Some(ProviderKind::Acp),
        ..Overrides::default()
    };
    assert!(matches!(refused(nameless, fixture()), ConfigError::NoAgent));
    let endpoint = Overrides {
        base_url: Some("http://127.0.0.1/v1".to_string()),
        ..named(claude)
    };
    assert!(matches!(refused(endpoint, fixture()), ConfigError::EndpointFlags));
}
#[test]
fn test_overrides_apply_an_endpoint_by_base_url() {
    let flags = Overrides {
        base_url: Some("http://127.0.0.1:1234/v1".to_string()),
        model: Some("qwen3-8b".to_string()),
        ..Overrides::default()
    };
    let expected = AssistantProvider::OpenaiCompatible {
        base_url: "http://127.0.0.1:1234/v1".to_string(),
        key: None,
        model: Some("qwen3-8b".to_string()),
    };
    [installed(AssistantAgent::Claude), fixture()].into_iter().for_each(|document| {
        assert_eq!(flags.clone().apply(Some(document)).expect("overrides").provider, expected);
    });
}
#[test]
fn test_overrides_apply_to_the_defaults_without_a_document() {
    let applied = |flags: Overrides| flags.apply(None).expect("overrides");
    assert_eq!(applied(Overrides::default()), AssistantConfiguration::default());
    let chosen = applied(Overrides {
        model: Some("qwen3".to_string()),
        ..Overrides::default()
    });
    assert_eq!(chosen.provider.model(), "qwen3");
    let elsewhere = applied(Overrides {
        base_url: Some("http://127.0.0.1:1234/v1".to_string()),
        ..Overrides::default()
    });
    assert_eq!(elsewhere.provider.model(), "", "Ollama's model is not asked of another provider");
    let returned = Overrides {
        provider: Some(ProviderKind::OpenaiCompatible),
        ..Overrides::default()
    };
    assert_eq!(returned.apply(Some(fixture())).expect("overrides").provider, AssistantProvider::default());
}
#[test]
fn test_overrides_choose_profiles_by_name() {
    let named = |names: &[&str], document: AssistantConfiguration| {
        let flags = Overrides {
            profiles: names.iter().map(ToString::to_string).collect(),
            ..Overrides::default()
        };
        flags.apply(Some(document)).map(|settings| settings.profiles)
    };
    let own = AssistantProfile {
        title: Some("Own".to_string()),
        ..AssistantProfile::new(AssistantProfileKind::Research)
    };
    let configured = || {
        let mut settings = profiled("/run/papers.md");
        settings.profiles.insert("general".to_string(), own.clone());
        settings
    };
    let papers = configured().profiles.remove("papers").expect("papers");
    let research = AssistantProfile::new(AssistantProfileKind::Research);
    let expected = BTreeMap::from([("papers".to_string(), papers), ("research".to_string(), research.clone())]);
    assert_eq!(
        named(&["research", "papers", "research"], configured()).expect("profiles"),
        expected,
        "Flags replace the whole set"
    );
    let general = named(&["general"], configured()).expect("profiles");
    assert_eq!(general.get("general"), Some(&own), "A configured name comes before a built-in one");
    let general = named(&["general", "research"], fixture()).expect("profiles");
    let built_in = AssistantProfile::new(AssistantProfileKind::General);
    assert_eq!(
        general,
        BTreeMap::from([("general".to_string(), built_in), ("research".to_string(), research)])
    );
    ["papers", "General", ""].into_iter().for_each(|name| {
        let why = named(&["general", name], fixture());
        assert!(matches!(&why, Err(ConfigError::UnknownProfile(unknown)) if unknown == name), "{why:?}");
    });
}
#[test]
fn test_overrides_drop_what_belongs_to_another_endpoint() {
    let configured = || Some(hosted("https://models.example.org/v1"));
    let moved = Overrides {
        base_url: Some("http://127.0.0.1:1234/v1".to_string()),
        ..Overrides::default()
    };
    let merged = moved.clone().apply(configured()).expect("overrides");
    assert_eq!(merged.privacy_notice, None);
    assert_eq!(
        merged.provider,
        AssistantProvider::OpenaiCompatible {
            base_url: "http://127.0.0.1:1234/v1".to_string(),
            key: None,
            model: None,
        }
    );
    let stated = Overrides {
        privacy_notice: Some("Local model.".to_string()),
        key_file: Some("/run/key".to_string()),
        ..moved
    };
    let merged = stated.apply(configured()).expect("overrides");
    assert_eq!(merged.privacy_notice.as_deref(), Some("Local model."));
    assert!(matches!(merged.provider, AssistantProvider::OpenaiCompatible { key, .. } if key == Some(file("/run/key"))));
    let fixture = Overrides {
        provider: Some(ProviderKind::Fixture),
        ..Overrides::default()
    };
    let merged = fixture.apply(configured()).expect("overrides");
    assert_eq!(merged.provider, AssistantProvider::Fixture { model: None });
    assert_eq!(merged.privacy_notice, None);
}
#[test]
fn test_overrides_keep_the_document_unless_given() {
    let configured = AssistantConfiguration {
        profiles: profiled("/run/papers.md").profiles,
        ..hosted("https://models.example.org/v1")
    };
    assert_eq!(Overrides::default().apply(Some(configured.clone())).expect("overrides"), configured);
    let same = Overrides {
        access_file: Some("/run/access".to_string()),
        base_url: Some("https://models.example.org/v1".to_string()),
        bind: Some(([127, 0, 0, 1], 0).into()),
        model: Some("other".to_string()),
        origins: vec!["http://localhost:8080".to_string()],
        ..Overrides::default()
    };
    let merged = same.apply(Some(configured.clone())).expect("overrides");
    let expected = AssistantConfiguration {
        access: Some(file("/run/access")),
        bind: "127.0.0.1:0".to_string(),
        origins: vec!["http://localhost:8080".to_string()],
        provider: AssistantProvider::OpenaiCompatible {
            base_url: "https://models.example.org/v1".to_string(),
            key: Some(environment("ACORN_TEST_KEY")),
            model: Some("other".to_string()),
        },
        ..configured
    };
    assert_eq!(merged, expected);
}
#[test]
fn test_overrides_refuse_an_endpoint_for_the_fixture() {
    let flags = [
        Overrides {
            base_url: Some("http://127.0.0.1/v1".to_string()),
            provider: Some(ProviderKind::Fixture),
            ..Overrides::default()
        },
        Overrides {
            key_file: Some("/run/key".to_string()),
            ..Overrides::default()
        },
    ];
    flags
        .into_iter()
        .for_each(|flags| assert!(matches!(flags.apply(Some(fixture())), Err(ConfigError::EndpointFlags))));
}
#[test]
fn test_resolve_keeps_lookups_off_when_offline() {
    let mut settings = profiled("/run/papers.md");
    settings.profiles.values_mut().for_each(|papers| {
        papers.instructions = None;
        papers.lookups = true;
    });
    let config = resolve(&settings).expect("settings");
    assert!(config.has_lookups());
    assert!(!config.offline().expect("fixture").has_lookups());
}
#[test]
fn test_resolve_loads_profiles_with_their_instructions() {
    let directory = tempfile::tempdir().expect("directory");
    let configured = |name: &str, contents: &[u8]| {
        let path = directory.path().join(name);
        fs::write(&path, contents).expect("instruction file");
        profiled(&path.to_string_lossy())
    };
    let config = resolve(&configured("papers.md", "Prefer SI units. é".as_bytes())).expect("configuration");
    let papers = config.profiles.get("papers").expect("profile");
    assert_eq!(papers.instructions.as_ref().map(ExposeSecret::expose_secret), Some("Prefer SI units. é"));
    let described = serde_json::to_value(&papers.description).expect("description");
    let expected = serde_json::json!({
        "name": "papers", "title": "papers", "kind": "research", "lookups": false, "deadline_ms": 300_000,
        "message_bytes": 8192, "data_bytes": 65_536
    });
    assert_eq!(described, expected);
    assert!(!format!("{config:?}").contains("SI units"));
    assert!(resolve(&configured("full", &[b'a'; MAX_INSTRUCTIONS])).is_ok());
    let over = [&b"literal-text"[..], &[b'a'; MAX_INSTRUCTIONS]].concat();
    let invalid = [
        (configured("empty", b" \n"), "the file is empty"),
        (configured("over", &over), "the file is larger than 16384 bytes"),
        (configured("latin", b"literal-text \xe9"), "the file is not UTF-8 text"),
        (
            profiled(&directory.path().join("missing").to_string_lossy()),
            "the file cannot be read (entity not found)",
        ),
    ];
    invalid.iter().for_each(|(configuration, reason)| {
        let message = resolve(configuration).expect_err(reason).to_string();
        assert_eq!(message, format!("assistant.profiles.papers.instructions.file: {reason}"));
    });
}
#[test]
fn test_resolve_loads_secrets_without_showing_them() {
    let config = resolve(&hosted("http://127.0.0.1:11434/v1/")).expect("configuration");
    let upstream = config.upstream.as_ref().expect("upstream");
    assert_eq!(config.access.expose_secret(), ACCESS);
    assert_eq!(upstream.base_url, "http://127.0.0.1:11434/v1");
    assert_eq!(upstream.key.as_ref().map(ExposeSecret::expose_secret), Some("provider-secret"));
    assert_eq!(config.bind(), ([127, 0, 0, 1], 8787).into());
    let debug = format!("{config:?}");
    [ACCESS, "provider-secret"]
        .into_iter()
        .for_each(|secret| assert!(!debug.contains(secret)));
}
#[test]
fn test_resolve_reads_secret_files() {
    let directory = tempfile::tempdir().expect("directory");
    let write = |name: &str, contents: &str| {
        let path = directory.path().join(name);
        fs::write(&path, contents).expect("secret file");
        AssistantConfiguration {
            access: Some(file(&path.to_string_lossy())),
            ..fixture()
        }
    };
    let config = ServiceConfig::resolve(&write("access", &format!("  {ACCESS}\r\n"))).expect("configuration");
    assert_eq!(config.access.expose_secret(), ACCESS);
    let invalid = [
        write("empty", ""),
        write("short", "literal-secret"),
        write("spaced", "literal-secret with spaces and more characters"),
        write("long", &"literal-secret".repeat(MAX_SECRET)),
    ];
    invalid.iter().for_each(|configuration| {
        let message = message(configuration);
        assert!(message.starts_with("assistant.access: the secret must be 32-4096"), "{message}");
        assert!(!message.contains("literal-secret"));
    });
    let missing = AssistantConfiguration {
        access: Some(file(&directory.path().join("missing").to_string_lossy())),
        ..fixture()
    };
    assert!(message(&missing).starts_with("assistant.access: the secret file cannot be read"));
}
#[test]
fn test_resolve_reports_missing_secrets_by_setting() {
    let unset = [("ACORN_TEST_ACCESS", None::<&str>), ("ACORN_TEST_KEY", None)];
    temp_env::with_vars(unset, || {
        assert_eq!(message(&fixture()), "assistant.access: the environment variable is not set");
        let unnamed = AssistantConfiguration { access: None, ..fixture() };
        assert_eq!(message(&unnamed), "assistant.access: a secret file or environment variable is required");
    });
    temp_env::with_vars([("ACORN_TEST_ACCESS", Some(ACCESS)), ("ACORN_TEST_KEY", None)], || {
        assert_eq!(
            message(&hosted("https://models.example.org/v1")),
            "assistant.provider.key: the environment variable is not set"
        );
    });
}
#[test]
fn test_secret_paths_expand_the_home_directory() {
    let home = env::home_dir().expect("home directory");
    assert_eq!(expand("~/.config/acorn/key").expect("path"), home.join(".config/acorn/key"));
    assert_eq!(expand("/run/key").expect("path"), PathBuf::from("/run/key"));
    assert_eq!(expand("a/~/key").expect("path"), PathBuf::from("a/~/key"));
}
#[test]
fn test_settings_table() {
    let rows: Vec<Value> = serde_json::from_str(SETTINGS).expect("settings table");
    assert!(rows.len() > 30);
    rows.iter().for_each(|row| {
        let name = &row["name"];
        let parsed = serde_json::from_value::<AssistantConfiguration>(row["assistant"].clone());
        let expected = row["paths"].as_array().map(|paths| {
            paths
                .iter()
                .filter_map(Value::as_str)
                .map(|path| format!("assistant.{path}"))
                .collect::<Vec<_>>()
        });
        // A valid row can still name a secret this computer does not have.
        let actual = parsed.ok().map(|configuration| match ServiceConfig::resolve(&configuration) {
            | Err(ConfigError::Invalid(report)) => {
                let mut paths: Vec<String> = report.iter().map(|issue| issue.path.clone()).collect();
                paths.sort();
                paths
            }
            | Ok(_) | Err(_) => vec![],
        });
        assert_eq!(actual, expected, "{name}");
    });
}
