use super::*;
use acorn_core::util::MimeType;
use acorn_schema::codec::DocumentCodec;

fn fixture(path: &str) -> String {
    read_to_string(fixture_path(path)).expect("read configuration fixture")
}
fn fixture_path(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/config").join(path)
}
#[test]
fn test_parse_falls_back_to_toml_when_yaml_fails() {
    let plain = ApplicationConfiguration::parse("members = \"office@example.org\"\n[[folders]]\nid = \"pilot\"\n")
        .expect("parse TOML without a table header first");
    let bracketed =
        ApplicationConfiguration::parse("[options.folders]\nroot = \"file:///srv/research/\"\n").expect("parse TOML that starts with a table header");
    assert_eq!(plain.folder("pilot").expect("folder").id, "pilot");
    assert_eq!(plain.members.as_ref().map(OneOrMany::len), Some(1));
    assert!(bracketed
        .options
        .and_then(|options| options.folders)
        .and_then(|folders| folders.root)
        .is_some());
}
#[test]
fn test_parse_reports_yaml_and_toml_errors_when_both_fail() {
    let message = ApplicationConfiguration::parse("members = [\n")
        .expect_err("invalid in every format")
        .to_string();
    assert!(message.contains("YAML error"), "unexpected error: {message}");
    assert!(message.contains("TOML error"), "unexpected error: {message}");
}
#[test]
fn test_toml_adapter_matches_equivalent_yaml_folder_fixture() {
    let yaml = ApplicationConfiguration::parse(fixture("with_folders.yaml")).expect("parse YAML folder fixture");
    let toml = ApplicationConfiguration::parse_toml(fixture("with_folders.toml")).expect("parse TOML folder fixture");
    assert_eq!(
        serde_json::to_value(&toml).expect("serialize TOML configuration"),
        serde_json::to_value(&yaml).expect("serialize YAML configuration")
    );
}
#[test]
fn test_toml_adapter_rejects_invalid_acre_values() {
    let message = ApplicationConfiguration::parse_toml("schemaVersion = 7\n")
        .expect_err("schema version must be a string")
        .to_string();
    assert!(
        message.contains("Failed to deserialize ACRE TOML configuration"),
        "unexpected error: {message}"
    );
    assert!(ApplicationConfiguration::parse_toml("members = \n")
        .expect_err("invalid TOML")
        .to_string()
        .contains("Failed to parse ACRE TOML configuration"));
}
#[test]
fn test_toml_adapter_round_trips_equivalent_json_across_acre_sections() {
    let source = fixture("ron/equivalent.json").replace(r#""daemon": { "bind": { "grpc": null, "rpc": null } },"#, "");
    let json = ApplicationConfiguration::parse(source).expect("parse equivalent JSON configuration");
    let encoded = json.to_toml().expect("encode configuration as TOML");
    let toml = ApplicationConfiguration::parse_toml(&encoded).expect("parse encoded TOML configuration");
    assert_eq!(
        serde_json::to_value(&toml).expect("serialize TOML configuration"),
        serde_json::to_value(&json).expect("serialize JSON configuration")
    );
    toml.validate().expect("TOML configuration validates");
}
#[test]
fn test_toml_configuration_reads_and_writes_by_extension() {
    let directory = std::env::temp_dir().join(format!("acorn-acre-toml-{}", std::process::id()));
    create_dir_all(&directory).expect("create configuration directory");
    let path = directory.join(".acorn.toml");
    let configuration =
        ApplicationConfiguration::parse_toml("members = \"office@example.org\"\n[[folders]]\nid = \"pilot\"\n").expect("parse TOML configuration");
    configuration.write(&path).expect("write TOML configuration");
    let reread = ApplicationConfiguration::read(&path).expect("read TOML configuration");
    let encoded = <ApplicationConfiguration as DocumentCodec>::encode(&reread, &MimeType::Toml).expect("encode through the codec");
    let decoded = <ApplicationConfiguration as DocumentCodec>::decode(&encoded, &MimeType::Toml).expect("decode through the codec");
    assert_eq!(ApplicationConfiguration::resolve_in(&None, &directory), Some(path));
    assert_eq!(
        serde_json::to_value(&decoded).expect("serialize decoded configuration"),
        serde_json::to_value(&configuration).expect("serialize original configuration")
    );
    remove_dir_all(directory).expect("remove configuration directory");
}
#[test]
fn test_toml_folder_fixture_resolves_folders_variables_and_options() {
    let configuration = ApplicationConfiguration::read(fixture_path("with_folders.toml")).expect("read TOML folder fixture");
    let power_automate = configuration.power_automate().expect("power automate options");
    configuration.validate().expect("TOML folder fixture validates");
    assert_eq!(configuration.schema_version, AcreSchemaVersion::V2_0_0);
    assert_eq!(configuration.members.as_ref().map(OneOrMany::len), Some(1));
    assert_eq!(configuration.folders().count(), 2);
    assert_eq!(configuration.folder("acorn").expect("list alias").id, "pilot");
    assert_eq!(configuration.folder("local-acorn").expect("scalar alias").id, "standalone");
    assert_eq!(
        configuration.variables.as_ref().and_then(|variables| variables.members.as_deref()),
        Some("ACORN_PILOT_MEMBERS")
    );
    assert_eq!(configuration.variable("power_automate.callback_url"), Some("POWER_AUTOMATE_CALLBACK_URL"));
    assert_eq!(
        configuration.resolve_folder("pilot").expect("root-relative default").destination,
        Destination::Local(PathBuf::from("/srv/research/pilot/index.json"))
    );
    assert_eq!(
        configuration.resolve_folder("standalone").expect("absolute override").destination,
        Destination::Local(PathBuf::from("/srv/research/standalone/index.json"))
    );
    assert_eq!(power_automate.callback_destination, "pilot-flow");
    assert_eq!(power_automate.gitlab_project, "22464");
    assert_eq!(power_automate.package, "acorn-automated-artifacts");
    assert!(power_automate.timezone.is_none());
}
#[test]
fn test_toml_writer_refuses_nulls_that_change_meaning() {
    let disabled = ApplicationConfiguration::parse(r#"{"daemon":{"bind":{"grpc":null,"rpc":"127.0.0.1:8001"}}}"#).expect("parse disabled listener");
    let message = disabled.to_toml().expect_err("disabled listener cannot be omitted").to_string();
    assert!(message.contains("daemon.bind.grpc"), "unexpected error: {message}");
    assert!(!message.contains("daemon.bind.rpc"), "unexpected error: {message}");
    let path = std::env::temp_dir().join(format!("acorn-acre-toml-refused-{}.toml", std::process::id()));
    assert!(disabled.write(&path).is_err());
    assert!(!path.exists());
}
