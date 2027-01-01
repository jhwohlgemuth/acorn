use super::*;
use tauri::utils::config::{OnNewWindow, WindowConfig};

#[test]
fn test_consent_and_input_limits() {
    let request = AskRequest {
        agent: AskAgent::Codex,
        endpoint: None,
        needle: false,
        offline: false,
        consent: false,
        message: "Explain".into(),
        context: String::new(),
        turns: Vec::new(),
    };
    assert!(request.validate().is_err());
    let request = AskRequest { consent: true, ..request };
    assert!(request.validate().is_ok());
    assert!(AskRequest {
        message: " ".into(),
        ..request
    }
    .validate()
    .is_err());
}
#[test]
fn test_file_fetch_cancelled_before_it_starts_never_runs() {
    let state = gather::FetchState::default();
    let running = state.start(2).unwrap();
    state.cancel(1);
    assert!(state.start(1).unwrap_err().contains("cancelled"));
    assert!(!running.is_cancelled());
}
#[test]
fn test_file_fetch_cancels_only_its_own_number_and_the_fetch_it_replaces() {
    let state = gather::FetchState::default();
    let first = state.start(1).unwrap();
    let second = state.start(2).unwrap();
    assert!(first.is_cancelled());
    state.cancel(1);
    assert!(!second.is_cancelled());
    state.finish(1);
    state.cancel(2);
    assert!(second.is_cancelled());
}
#[test]
fn test_needle_preview_requires_one_offline_prompt() {
    let base = json!({"agent":"codex","needle":true,"offline":true,"consent":true,"message":"--apply is inert text","context":"","turns":[]});
    assert!(serde_json::from_value::<AskRequest>(base.clone()).unwrap().validate().is_ok());
    for (key, value) in [
        ("consent", json!(false)),
        ("offline", json!(false)),
        ("context", json!("private file")),
        ("turns", json!([{"role":"user","text":"old"}])),
    ] {
        let mut changed = base.clone();
        changed.as_object_mut().unwrap().insert(key.into(), value);
        assert!(serde_json::from_value::<AskRequest>(changed).unwrap().validate().is_err(), "{key}");
    }
}
#[test]
fn test_only_editor_chat_and_dashboard_popouts_open_and_gain_no_native_commands() {
    let configuration = serde_json::from_str::<Value>(include_str!("../../tauri.conf.json")).unwrap();
    let capability = serde_json::from_str::<Value>(include_str!("../../capabilities/main.json")).unwrap();
    let main = serde_json::from_value::<WindowConfig>(configuration.pointer("/app/windows/0").cloned().unwrap()).unwrap();
    let urls = match main.on_new_window {
        | OnNewWindow::AllowTauriWindow { urls } => urls.unwrap(),
        | _ => Vec::new(),
    };
    let allowed = |url: &str| urls.iter().any(|scope| scope.test(&url.parse().unwrap()));
    for url in [
        "tauri://localhost/review?acorn-editor=content",
        "http://tauri.localhost/review?theme=light&acorn-editor=content#review",
        "tauri://localhost/?acorn-oakley=chat",
        "http://tauri.localhost/graph?acorn-oakley=chat",
        "tauri://localhost/dashboard",
        "tauri://localhost/dashboard?source=portfolio",
        "http://tauri.localhost/dashboard",
        "http://tauri.localhost/dashboard?source=bookmarks",
    ] {
        assert!(allowed(url), "{url}");
    }
    for url in [
        "tauri://localhost/",
        "tauri://localhost/dashboard/settings",
        "tauri://localhost/dashboardXsource=portfolio",
        "tauri://localhost/settings?source=portfolio",
        "http://tauri.localhost/dashboards?source=portfolio",
        "http://tauri.localhost/portfolio",
        "http://tauri.localhost/review",
        "http://127.0.0.1:8080/dashboard",
        "https://tauri.localhost/dashboard?source=portfolio",
        "https://example.org/dashboard?source=portfolio",
        "https://example.org/http://tauri.localhost/dashboard",
        "http://tauri.localhost.example.org/dashboard?source=portfolio",
        "http://tauri.localhost@example.org/dashboard",
        "http://tauri.localhost:8080/dashboard",
        "http://127.0.0.1:8080/review?acorn-editor=content",
        "https://example.org/?acorn-editor=content",
        "https://example.org/?acorn-oakley=chat",
        "http://tauri.localhost.example.org/?acorn-oakley=chat",
        "https://example.org/http://tauri.localhost/?acorn-editor=content",
        "http://tauri.localhost.example.org/?acorn-editor=content",
        "http://tauri.localhost@example.org/?acorn-editor=content",
    ] {
        assert!(!allowed(url), "{url}");
    }
    assert_eq!(main.label, "main");
    assert_eq!(
        capability.get("windows"),
        Some(&json!(["main"])),
        "Popouts are labelled main-created-*, so an exact label grants them nothing"
    );
}
#[test]
fn test_picker_extensions_match_supported_workspace_formats() {
    let extensions = OPEN_TEXT_FORMATS.iter().flat_map(MimeType::file_extensions).collect::<Vec<_>>();
    assert_eq!(
        extensions,
        [
            "cff", "json", "jsonc", "jsonld", "json-ld", "md", "markdown", "rdf", "rdfxml", "rdf-xml", "toml", "ttl", "turtle", "txt", "yaml", "yml",
            "zonf"
        ]
    );
    for extension in extensions {
        assert!(OPEN_TEXT_FORMATS.contains(&MimeType::from(format!("selected.{extension}"))));
    }
}
#[test]
fn test_save_limits_depend_on_the_file_kind() {
    let (text, deck) = (2 * 1024 * 1024, 16 * 1024 * 1024);
    assert_eq!(refused_save("result.json", text), None);
    assert!(refused_save("result.json", text + 1).unwrap().contains("2 MiB"));
    assert_eq!(refused_save("acorn-combined.html", deck), None);
    assert!(refused_save("acorn-combined.html", deck + 1).unwrap().contains("16 MiB"));
    for name in ["", ".", "..", "a/b.html", "a\\b.html"] {
        assert!(refused_save(name, 1).is_some(), "{name}");
    }
}
#[test]
fn test_unknown_native_authority_is_rejected() {
    assert!(serde_json::from_value::<AskRequest>(
        json!({"agent":"codex","consent":true,"message":"hello","context":"","turns":[],"path":"/tmp/secret"})
    )
    .is_err());
    assert!(serde_json::from_value::<AskRequest>(json!({"agent":"shell","consent":true,"message":"hello","context":"","turns":[]})).is_err());
}
