use super::{access_file, connection, Document, Launch, ACCESS_FILE};
use crate::cli::{arguments::ServeAssistant, Arguments, Commands, ServeCommands};
use clap::Parser;
use color_eyre::Result;
use secrecy::ExposeSecret;
use std::fs::{read_dir, read_to_string, write};
use std::path::{Path, PathBuf};
use tempfile::tempdir;

const HOSTED: [&str; 6] = [
    "--provider",
    "openai-compatible",
    "--base-url",
    "https://models.example.org/v1",
    "--model",
    "m",
];
fn arguments(flags: &[&str]) -> ServeAssistant {
    let line = ["acorn", "serve", "assistant"].iter().chain(flags);
    let command = match Arguments::try_parse_from(line).expect("parse assistant service").command {
        | Some(Commands::Serve { command }) => command,
        | command => unreachable!("unexpected command: {command:?}"),
    };
    match command {
        | Some(ServeCommands::Assistant(arguments)) => *arguments,
        | command => unreachable!("unexpected service: {command:?}"),
    }
}
/// Write a configuration whose assistant section allows one origin, and return its path.
fn document(directory: &Path) -> String {
    let path = directory.join("acorn.json");
    let content = r#"{"assistant": {"origins": ["https://document.example.org"], "bind": "127.0.0.1:9001", "provider": {"type": "fixture"}}}"#;
    write(&path, content).unwrap();
    path.to_str().unwrap().to_string()
}
/// Prepare the service with the configuration that `flags` name.
fn prepare(flags: &[&str], directory: &Path, offline: bool) -> Result<Launch> {
    let arguments = arguments(flags);
    let document = Document::Own(arguments.config.clone());
    Launch::prepare(&arguments, &document, directory, offline)
}

#[test]
fn test_serve_assistant_access_bearer_is_private_and_reused() {
    let directory = tempdir().unwrap();
    let data = directory.path().join("nested").join("data");
    let first = access_file(&data).unwrap();
    let bearer = read_to_string(&first).unwrap();
    assert_eq!(bearer.len(), 43);
    assert_eq!(access_file(&data).unwrap(), first);
    assert_eq!(read_to_string(&first).unwrap(), bearer);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&first).unwrap().permissions().mode() & 0o777, 0o600);
    }
}
#[test]
fn test_serve_assistant_connection_names_both_fields() {
    let shown = connection("127.0.0.1:8787", "the-bearer");
    assert!(shown.contains("Service origin  http://127.0.0.1:8787\n"));
    assert!(shown.contains("Access bearer   the-bearer\n"));
}
#[test]
fn test_serve_assistant_creates_no_bearer_when_one_is_named() {
    let directory = tempdir().unwrap();
    let config = document(directory.path());
    let named = directory.path().join("named");
    write(&named, "n".repeat(40)).unwrap();
    let named = named.to_str().unwrap();
    let data = directory.path().join("data");
    let launch = prepare(&[&config, "--access-file", named], &data, false).unwrap();
    assert_eq!(launch.access_file.as_deref(), Some(named));
    assert_eq!(launch.config.access().expose_secret(), "n".repeat(40));
    assert!(!data.exists());
}
#[test]
fn test_serve_assistant_discovers_a_configuration() {
    let (project, user) = (tempdir().unwrap(), tempdir().unwrap());
    let given = PathBuf::from("missing.json");
    let own = Some(user.path().join("config.jsonc"));
    let discover = |given: Option<PathBuf>, own: &Option<PathBuf>| Document::discover(given, project.path(), own.clone());
    assert_eq!(discover(None, &None), Document::Own(None));
    assert_eq!(discover(None, &own), Document::Own(own.clone()));
    let nearest = project.path().join(".acorn.yaml");
    write(&nearest, "{}").unwrap();
    assert_eq!(discover(None, &own), Document::Found(nearest.clone()), "the project comes first");
    assert_eq!(
        discover(None, &Some(nearest.clone())),
        Document::Own(Some(nearest)),
        "the user's own folder"
    );
    assert_eq!(
        discover(Some(given.clone()), &own),
        Document::Own(Some(given)),
        "a given file is never replaced"
    );
}
#[test]
fn test_serve_assistant_flags_replace_configured_settings() {
    let directory = tempdir().unwrap();
    let config = document(directory.path());
    let configured = prepare(&[&config], directory.path(), false).unwrap();
    assert_eq!(configured.config.bind().to_string(), "127.0.0.1:9001");
    assert!(configured.config.origins().contains("https://document.example.org"));
    let flags = [&config, "--bind", "127.0.0.1:0", "--origin", "http://localhost:8080"];
    let flagged = prepare(&flags, directory.path(), false).unwrap();
    assert_eq!(flagged.config.bind().to_string(), "127.0.0.1:0");
    assert_eq!(flagged.config.origins().iter().collect::<Vec<_>>(), ["http://localhost:8080"]);
}
#[test]
fn test_serve_assistant_found_configuration_needs_confirmation() {
    let (project, data) = (tempdir().unwrap(), tempdir().unwrap());
    let path = project.path().join(".acorn.json");
    let data = data.path().join("data");
    let start = |provider: &str, flags: &[&str]| {
        write(&path, format!(r#"{{"assistant": {{"provider": {provider}}}}}"#)).unwrap();
        Launch::prepare(&arguments(flags), &Document::Found(path.clone()), &data, false)
    };
    let program = r#"{"type": "acp", "agent": "claude", "executable": "./tools/agent"}"#;
    let remote = r#"{"type": "openai-compatible", "baseUrl": "https://models.example.org/v1", "model": "m", "key": {"file": "~/.netrc"}}"#;
    [
        (program, &[][..], "sets provider.executable."),
        (remote, &[], "sets provider.baseUrl, provider.key."),
        (remote, &["--provider-key-file", "key"], "sets provider.baseUrl."),
    ]
    .into_iter()
    .for_each(|(provider, flags, expected)| {
        let why = start(provider, flags).err().unwrap().to_string();
        assert!(why.contains(expected), "{why}");
        assert!(why.contains(&format!("acorn serve assistant \"{}\"", path.display())), "{why}");
    });
    assert!(!data.exists(), "a refused configuration creates nothing");
    let profiled = r#"{"type": "fixture"}, "profiles": {"papers": {"use": "research", "instructions": {"file": "~/.netrc"}, "lookups": true}, "plain": {"use": "general"}}"#;
    let why = start(profiled, &[]).err().unwrap().to_string();
    assert!(why.contains("sets profiles.papers.instructions, profiles.papers.lookups."), "{why}");
    let uninstructed = r#"{"type": "fixture"}, "profiles": {"plain": {"use": "general"}}"#;
    assert!(start(uninstructed, &[]).is_ok());
    let local = r#"{"type": "openai-compatible", "baseUrl": "http://127.0.0.1:1234/v1", "model": "m"}"#;
    assert!(start(local, &[]).is_ok());
    assert!(start(remote, &["--base-url", "http://127.0.0.1:1234/v1", "--model", "m"]).is_ok());
}
#[test]
fn test_serve_assistant_needs_no_settings() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("empty.json");
    write(&path, "{}").unwrap();
    let config = path.to_str().unwrap();
    let launch = prepare(&[config], directory.path(), true).unwrap();
    let description = launch.config.description();
    assert_eq!(description.provenance.model, "llama3.1:8b");
    assert!(description.data_handling.contains("127.0.0.1:11434"));
    assert!(launch.config.origins().contains("https://acorn.ornl.gov"));
    let unnamed = [config, "--base-url", "http://127.0.0.1:1234/v1"];
    let why = prepare(&unnamed, directory.path(), false).err();
    assert!(why.unwrap().to_string().contains("assistant.provider.model"));
}
#[test]
fn test_serve_assistant_offline_refuses_a_hosted_provider() {
    let directory = tempdir().unwrap();
    let config = document(directory.path());
    let flags = [&[config.as_str()][..], &HOSTED].concat();
    assert!(prepare(&flags, directory.path(), false).is_ok());
    let why = prepare(&flags, directory.path(), true).err();
    assert!(why.unwrap().to_string().contains("offline"));
    assert!(prepare(&[&config], directory.path(), true).is_ok());
}
#[test]
fn test_serve_assistant_parses_every_flag() {
    let flags = [
        "--bind",
        "127.0.0.1:0",
        "--origin",
        "http://localhost:8080",
        "--origin",
        "https://acorn.ornl.gov",
        "--access-file",
        "access",
        "--provider-key-file",
        "key",
        "--print-access",
        "--privacy-notice",
        "Hosted.",
        "--profile",
        "general",
        "--profile",
        "research",
    ];
    let parsed = arguments(&[&flags[..], &HOSTED].concat());
    assert_eq!(parsed.origins, ["http://localhost:8080", "https://acorn.ornl.gov"]);
    assert_eq!(parsed.provider.map(|kind| kind.to_string()).as_deref(), Some("openai-compatible"));
    assert_eq!(parsed.base_url.as_deref(), Some("https://models.example.org/v1"));
    assert_eq!(parsed.provider_key_file.as_deref(), Some("key"));
    assert!(parsed.print_access);
    assert_eq!(parsed.privacy_notice.as_deref(), Some("Hosted."));
    assert_eq!(parsed.profiles, ["general", "research"]);
    let agent = arguments(&["--agent", "codex", "--executable", "custom/codex-acp"]);
    assert_eq!(agent.executable.as_deref(), Some("custom/codex-acp"));
    assert!(Arguments::try_parse_from(["acorn", "serve", "assistant", "--provider", "other"]).is_err());
}
#[test]
fn test_serve_assistant_profiles_come_from_flags_or_the_configuration() {
    let directory = tempdir().unwrap();
    let config = document(directory.path());
    let has_profiles =
        |flags: &[&str]| prepare(&[&[config.as_str()], flags].concat(), directory.path(), false).map(|launch| launch.config.has_profiles());
    assert!(!has_profiles(&[]).unwrap());
    assert!(has_profiles(&["--profile", "general", "--profile", "research"]).unwrap());
    let why = has_profiles(&["--profile", "papers"]).unwrap_err().to_string();
    assert!(why.contains("no profile named papers") && why.contains("general or research"), "{why}");
}
#[test]
fn test_serve_assistant_supervised_takes_no_settings_from_flags() {
    assert!(arguments(&["--supervised", "acorn.jsonc"]).supervised);
    assert_eq!(arguments(&["acorn.jsonc"]).config.as_deref(), Some(Path::new("acorn.jsonc")));
    assert_eq!(arguments(&[]).config, None, "The configuration file is optional");
    [["--origin", "http://localhost:8080"], ["--profile", "general"]]
        .into_iter()
        .for_each(|flags| {
            let line = ["acorn", "serve", "assistant", "--supervised"].into_iter().chain(flags);
            assert!(Arguments::try_parse_from(line).is_err(), "{flags:?}");
        });
}
#[test]
fn test_serve_assistant_unusable_bearer_file_is_an_error() {
    let directory = tempdir().unwrap();
    let config = document(directory.path());
    write(directory.path().join(ACCESS_FILE), "too-short-to-use").unwrap();
    let why = prepare(&[&config], directory.path(), false).err();
    let message = why.unwrap().to_string();
    assert!(message.contains("assistant.access"));
    assert!(!message.contains("too-short-to-use"));
    assert_eq!(read_dir(directory.path()).unwrap().count(), 2);
}
