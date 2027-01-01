use super::*;
use core::cell::Cell;
use serde_json::json;

const DOCUMENTED: &str = include_str!("../../../acorn-web/STORAGE.md");

/// Text of a settings file with `groups` in it.
fn file(groups: &Value) -> String {
    let mut root = json!({ "format": SETTINGS_FILE_FORMAT, "version": SETTINGS_FILE_VERSION });
    if let (Some(root), Some(groups)) = (root.as_object_mut(), groups.as_object()) {
        root.extend(groups.clone());
    }
    root.to_string()
}
/// Paths, codes and messages that validating `file` reports.
fn found(file: &SettingsFile) -> Vec<(String, String, String)> {
    let issues = file.validate().err().unwrap_or_default().into_issues().into_iter();
    issues
        .map(|issue| (issue.path, issue.error.code, issue.error.message.unwrap_or_default()))
        .collect()
}
/// Check `raw` as the text stored under `key`.
fn check(key: &str, raw: &str) -> Result<(), StorageProblem> {
    let stored = STORED_VALUES.iter().find(|stored| stored.key == key);
    stored.map_or(Err(StorageProblem::Unknown), |stored| stored.check(raw))
}

#[test]
fn test_problems_name_each_unusable_value_once() {
    let stored = BTreeMap::from([
        ("acorn.v1.appearance.theme", "neon"),
        ("acorn.v1.state.sidebar.closed", "true"),
        ("acorn.v1.view.later", "{}"),
        ("acorn.workspace.v1", "{"),
        ("other-app", "{"),
    ]);
    let found = problems(stored.keys().map(ToString::to_string), |key| stored.get(key).map(ToString::to_string));
    let expected = [
        ("acorn.v1.appearance.theme".to_owned(), StorageProblem::Unreadable),
        ("acorn.v1.view.later".to_owned(), StorageProblem::Unknown),
    ];
    assert_eq!(found, expected);
}
#[test]
fn test_problems_never_read_workspace_data() {
    let keys = ["acorn.v1.workspace.changed", "acorn.v1.workspace.fallback"];
    let was_read = Cell::new(false);
    let found = problems(keys.iter().map(ToString::to_string), |_| {
        was_read.set(true);
        None
    });
    assert!(!was_read.get());
    assert_eq!(found, []);
}
#[test]
fn test_settings_file_leaves_out_searches() {
    let read = SettingsFile::read(&file(&json!({ "settings": { "pages": {
        "graph.diagram": { "values": { "query": "private", "sort": "kind" } },
        "planning.search": { "values": { "filters": { "path": "private" } } },
    } } })));
    let text = SettingsFile::new(&read.values()).to_text();
    assert_eq!(read.validate(), Ok(()));
    assert!(text.contains("\"sort\": \"kind\"") && !text.contains("private"), "{text}");
}
#[test]
fn test_settings_file_names_every_value_it_rejects() {
    let read = SettingsFile::read(&file(&json!({
        "appearance": { "theme": "neon" },
        "layout": { "dashboard": { "schema": 99 }, "tabs": { "code": 1 } },
        "settings": {
            "loader": { "skippedFolders": "x".repeat(LOADER_LIMIT) },
            "pages": { "graph.diagram": { "values": { "sort": "x".repeat(VALUE_LIMIT) } } },
            "portfolio": { "sort": "later" },
        },
        "state": { "sidebar.closed": "yes", "tour.completed": true },
    })));
    let found = found(&read);
    let paths = found.iter().map(|(path, _, _)| path.as_str()).collect::<Vec<_>>();
    let expected = [
        "appearance.theme",
        "layout.dashboard",
        "layout.tabs",
        "settings.loader",
        "settings.pages",
        "settings.portfolio",
        "state.sidebar.closed",
    ];
    assert_eq!(paths, expected);
    assert!(found.iter().all(|(_, code, _)| code == "settings-value"));
    assert_eq!(
        found.first().map(|(_, _, message)| message.as_str()),
        Some("ACORN cannot use the value of “theme” under “appearance” in this file, because it is not one that this version reads.")
    );
    assert!(found.iter().any(|(_, _, message)| message.contains("longer than ACORN reads")));
    assert_eq!(read.values(), BTreeMap::from([("acorn.v1.state.tour.completed", "true".to_owned())]));
}
#[test]
fn test_settings_file_names_values_it_does_not_know() {
    let read = SettingsFile::read(&file(&json!({
        "appearance": { "theme": "dark", "later": 1 },
        "bookmarks": { "planning": [], "portfolio": [] },
        "later": true,
        "notes": { "oakley": [] },
        "state": { "debug-log.open": true },
    })));
    let expected = [
        "appearance.later",
        "bookmarks.planning",
        "bookmarks.portfolio",
        "later",
        "notes.oakley",
        "state.debug-log.open",
    ];
    assert_eq!(read.validate(), Ok(()));
    assert_eq!(read.unknown(), expected);
    assert_eq!(read.values(), BTreeMap::from([("acorn.v1.appearance.theme", "dark".to_owned())]));
}
#[test]
fn test_settings_file_rejects_other_files() {
    let rejected = |text: &str| {
        let read = SettingsFile::read(text);
        assert_eq!((read.unknown(), read.values()), (Vec::new(), BTreeMap::new()), "{text}");
        let issues = found(&read).into_iter().map(|(path, code, _)| (path, code));
        issues.collect::<Vec<_>>()
    };
    let expected = |code: &str| [(String::new(), code.to_owned())];
    [
        "",
        "[]",
        "{}",
        "{\"later\":true}",
        "{\"version\":1}",
        "{\"format\":\"acorn.settings\"}",
        "{\"format\":\"acorn.settings\",\"version\":0}",
    ]
    .into_iter()
    .for_each(|text| assert_eq!(rejected(text), expected("settings-format"), "{text}"));
    let newer = "{\"format\":\"acorn.settings\",\"version\":2,\"appearance\":{\"theme\":\"neon\"}}";
    assert_eq!(rejected(newer), expected("settings-version"));
    let long = format!("{}{}", file(&json!({ "later": true })), " ".repeat(SETTINGS_FILE_LIMIT));
    assert_eq!(rejected(&long), expected("settings-size"));
}
#[test]
fn test_settings_file_restores_what_it_saved() {
    let values = BTreeMap::from([
        ("acorn.v1.appearance.theme", "retro".to_owned()),
        ("acorn.v1.settings.loader", "{\"skippedFolders\":\"dist, target\"}".to_owned()),
        (
            "acorn.v1.settings.pages",
            "{\"graph.diagram\":{\"open\":true,\"values\":{\"sort\":\"kind\"}}}".to_owned(),
        ),
        ("acorn.v1.state.sidebar.closed", "true".to_owned()),
    ]);
    let saved = SettingsFile::new(&values);
    let read = SettingsFile::read(&saved.to_text());
    assert_eq!(read, saved);
    assert_eq!(read.validate(), Ok(()));
    assert_eq!(read.values(), values);
}
#[test]
fn test_stored_values_accept_what_the_workspace_saves() {
    let graph = json!({
        "version": 3, "signature": "a", "key": "b",
        "camera": { "x": -12.5, "y": 0, "size": 800 },
        "nodes": [{ "id": "plan", "x": 1, "y": 2.5 }],
    });
    let view = json!({ "mode": "3d", "longitude": -84.3, "latitude": 35.9, "height": 1200.5, "heading": 0, "pitch": -90, "roll": 0 });
    let cases = [
        ("acorn.v1.appearance.theme", "system".to_owned()),
        (
            "acorn.v1.bookmarks.planning",
            "[{\"phase\":\"A-01\",\"plan\":\"a\"},{\"plan\":\"b\"}]".to_owned(),
        ),
        ("acorn.v1.bookmarks.portfolio", "[{\"activity\":\"a/index.json\"}]".to_owned()),
        ("acorn.v1.history.bucket", "{\"repositories\":[\"a\"],\"refs\":[]}".to_owned()),
        (
            "acorn.v1.layout.dashboard",
            "{\"schema\":2,\"pages\":{\"portfolio\":{\"tiles\":[]}}}".to_owned(),
        ),
        ("acorn.v1.layout.tabs", "{\"planning\":\"graph\"}".to_owned()),
        (
            "acorn.v1.notes.oakley",
            "[{\"id\":1,\"saved\":\"2026-12-30\",\"text\":\"Prefers short answers\"}]".to_owned(),
        ),
        (
            "acorn.v1.settings.pages",
            "{\"planning.search\":{\"values\":{\"query\":\"carbon\"}}}".to_owned(),
        ),
        ("acorn.v1.settings.portfolio", "{\"sort\":\"title\",\"tagMatchAll\":\"true\"}".to_owned()),
        ("acorn.v1.state.debug-log.open", "false".to_owned()),
        ("acorn.v1.state.settings-sections.open", "{\"appearance\":true}".to_owned()),
        ("acorn.v1.view.globe", json!({ "layer": "terrain", "view": view }).to_string()),
        ("acorn.v1.view.globe", "{\"layer\":\"terrain\"}".to_owned()),
        ("acorn.v1.view.graph", graph.to_string()),
        ("acorn.v1.view.planning-graph", graph.to_string()),
        ("acorn.v1.workspace.changed", "any notice".to_owned()),
    ];
    cases.iter().for_each(|(key, raw)| assert_eq!(check(key, raw), Ok(()), "{key}: {raw}"));
}
#[test]
fn test_stored_values_are_the_documented_local_storage_keys() {
    let local = DOCUMENTED.split("## Session storage").next().unwrap_or_default();
    let keys = local
        .lines()
        .filter_map(|line| line.strip_prefix("| `").and_then(|line| line.split_once('`')).map(|(key, _)| key))
        .filter(|key| key.starts_with(keys::PREFIX));
    assert_eq!(
        keys.collect::<Vec<_>>(),
        STORED_VALUES.iter().map(|stored| stored.key).collect::<Vec<_>>()
    );
}
#[test]
fn test_stored_values_match_the_browser_scripts() {
    let effects = include_str!("../../../acorn-web/assets/effects.js");
    let choices = STORED_VALUES.iter().filter_map(|stored| match stored.shape {
        | Shape::Choice(choices) => Some((stored.key, choices)),
        | _ => None,
    });
    choices
        .filter(|(key, _)| !key.contains(".oakley"))
        .for_each(|(key, choices)| assert!(effects.contains(&format!("{choices:?}")), "{key}"));
    assert!(effects.contains(&format!("raw.length <= {TEXT_LIMIT}")));
    let dashboard = include_str!("../../../acorn-web/assets/dashboard-layout.js");
    assert!(dashboard.contains(&format!("const limit = {DASHBOARD_LIMIT};")));
    let graph = include_str!("../../../acorn-web/assets/graph.js");
    assert!(graph.contains(&format!("raw.length > {GRAPH_LIMIT}")));
}
#[test]
fn test_stored_values_reject_what_the_workspace_cannot_use() {
    let camera = |size: u32| json!({ "version": 3, "camera": { "x": 0, "y": 0, "size": size }, "nodes": [] }).to_string();
    let cases = [
        ("acorn.v1.appearance.theme", "\"dark\"".to_owned(), StorageProblem::Unreadable),
        (
            "acorn.v1.bookmarks.planning",
            "[{\"phase\":\"A-01\"}]".to_owned(),
            StorageProblem::Unreadable,
        ),
        ("acorn.v1.bookmarks.portfolio", " ".repeat(BOOKMARKS_LIMIT + 1), StorageProblem::TooLong),
        ("acorn.v1.history.bucket", "{\"refs\":[1]}".to_owned(), StorageProblem::Unreadable),
        ("acorn.v1.layout.dashboard", "{\"schema\":2}".to_owned(), StorageProblem::Unreadable),
        ("acorn.v1.layout.tabs", "[]".to_owned(), StorageProblem::Unreadable),
        (
            "acorn.v1.notes.oakley",
            "[{\"id\":1,\"saved\":\"2026-12-30\",\"text\":\" \"}]".to_owned(),
            StorageProblem::Unreadable,
        ),
        ("acorn.v1.notes.oakley", " ".repeat(NOTES_LIMIT + 1), StorageProblem::TooLong),
        ("acorn.v1.settings.pages", "{\"graph.diagram\":1}".to_owned(), StorageProblem::Unreadable),
        (
            "acorn.v1.settings.portfolio",
            "{\"sort\":\"later\"}".to_owned(),
            StorageProblem::Unreadable,
        ),
        ("acorn.v1.state.sidebar.closed", "yes".to_owned(), StorageProblem::NotJson),
        ("acorn.v1.state.tour.completed", "1".to_owned(), StorageProblem::Unreadable),
        (
            "acorn.v1.view.globe",
            "{\"view\":{\"mode\":\"4d\"}}".to_owned(),
            StorageProblem::Unreadable,
        ),
        ("acorn.v1.view.graph", camera(10), StorageProblem::Unreadable),
        ("acorn.v1.view.graph", " ".repeat(GRAPH_LIMIT + 1), StorageProblem::TooLong),
    ];
    cases
        .iter()
        .for_each(|(key, raw, problem)| assert_eq!(check(key, raw), Err(*problem), "{key}"));
    assert_eq!(check("acorn.v1.view.graph", &camera(800)), Ok(()));
}
