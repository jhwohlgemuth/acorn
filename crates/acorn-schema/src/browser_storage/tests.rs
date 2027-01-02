use super::*;
use alloc::collections::BTreeSet;
use core::cell::Cell;
use jsonschema::Validator;
use schemars::schema_for;

const DOCUMENTED: &str = include_str!("../../../acorn-web/STORAGE.md");
const THEME_REGISTRY: &str = include_str!("../../../acorn-web/assets/generated/themes/registry.json");

/// Check `raw` as the text stored under `key`.
fn check(key: &str, raw: &str) -> Result<(), StorageProblem> {
    let found = STORED_VALUES.iter().find(|stored| stored.key == key);
    found.map_or(Err(StorageProblem::Unknown), |stored| stored.check(raw))
}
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
/// Validator for the exported schema of local storage.
fn local_storage() -> Validator {
    jsonschema::validator_for(&schema_for!(LocalStorage).to_value()).expect("local storage schema compiles")
}
/// Sorted choices that the browser takes from its theme packages, for the keys that save one of them.
fn packaged_choices(key: &str) -> Option<Vec<String>> {
    let themes = serde_json::from_str::<Vec<Value>>(THEME_REGISTRY).expect("theme registry is a list");
    let id = |value: &Value| value["id"].as_str().map(str::to_owned);
    let choices: Option<BTreeSet<String>> = match key {
        | keys::APPEARANCE_GRID_ACCENT => {
            let accents = themes.iter().filter_map(|theme| theme["accents"].as_array());
            Some(accents.flatten().filter_map(id).collect())
        }
        // `system` is a preference that follows the computer, not a package.
        | keys::APPEARANCE_THEME => Some(themes.iter().filter_map(id).chain(["system".to_owned()]).collect()),
        | _ => None,
    };
    choices.map(|names| names.into_iter().collect())
}

#[test]
fn test_local_storage_schema_accepts_what_the_checks_accept() {
    let schema = local_storage();
    let graph = |size: f64, x: f64, version: u8| {
        let nodes = json!([{ "id": "plan", "x": x, "y": 2.5 }]);
        json!({ "version": version, "signature": "a", "camera": { "x": x, "y": 0, "size": size }, "nodes": nodes })
    };
    let globe = |mode: &str, latitude: f64, longitude: f64, height: f64, angle: f64| {
        let view = json!({
            "mode": mode, "longitude": longitude, "latitude": latitude, "height": height, "heading": angle, "pitch": angle, "roll": angle,
        });
        json!({ "layer": "terrain", "view": view })
    };
    let note = |text: &str| json!({ "id": 1, "saved": "2026-12-30", "text": text });
    let cases = [
        (keys::APPEARANCE_THEME, json!("dark"), true),
        (keys::APPEARANCE_THEME, json!("neon"), false),
        (keys::BOOKMARKS_PLANNING, json!([{ "phase": "A-01", "plan": "a" }, { "plan": "b" }]), true),
        (keys::BOOKMARKS_PLANNING, json!([{ "phase": "A-01" }]), false),
        (keys::BOOKMARKS_PLANNING, json!([{ "plan": "a", "later": 1 }]), false),
        (keys::BOOKMARKS_PORTFOLIO, json!([{ "activity": "a/index.json" }]), true),
        (keys::BOOKMARKS_PORTFOLIO, json!([{ "plan": "a" }]), false),
        (keys::HISTORY_BUCKET, json!({ "refs": ["main"] }), true),
        (keys::HISTORY_BUCKET, json!({ "refs": [1] }), false),
        (
            keys::LAYOUT_DASHBOARD,
            json!({ "schema": 2, "pages": { "portfolio": { "tiles": [] } } }),
            true,
        ),
        (keys::LAYOUT_DASHBOARD, json!({ "schema": 2, "pages": {} }), false),
        (keys::LAYOUT_DASHBOARD, json!({ "schema": 3, "pages": { "portfolio": {} } }), false),
        (keys::LAYOUT_TABS, json!({ "planning": "graph" }), true),
        (keys::LAYOUT_TABS, json!({ "planning": 1 }), false),
        (keys::NOTES_OAKLEY, json!([note("Prefers short answers")]), true),
        (keys::NOTES_OAKLEY, json!([note(&"é".repeat(NOTE_LIMIT))]), true),
        (keys::NOTES_OAKLEY, json!([note(&"é".repeat(NOTE_LIMIT + 1))]), false),
        (keys::NOTES_OAKLEY, json!([note(" ")]), false),
        (keys::NOTES_OAKLEY, Value::Array(alloc::vec![note("a"); NOTE_COUNT]), true),
        (keys::NOTES_OAKLEY, Value::Array(alloc::vec![note("a"); NOTE_COUNT + 1]), false),
        (
            keys::SETTINGS_PAGES,
            json!({ "graph.diagram": { "open": true, "values": { "sort": "kind" } } }),
            true,
        ),
        (keys::SETTINGS_PAGES, json!({ "graph.diagram": 1 }), false),
        (keys::SETTINGS_PORTFOLIO, json!({ "sort": "title", "later": "any" }), true),
        (keys::SETTINGS_PORTFOLIO, json!({ "sort": "later" }), false),
        (keys::SETTINGS_PORTFOLIO, json!({ "later": 1 }), false),
        (keys::STATE_SETTINGS_SECTIONS_OPEN, json!({ "appearance": true }), true),
        (keys::STATE_SETTINGS_SECTIONS_OPEN, json!({ "appearance": "true" }), false),
        (keys::STATE_SIDEBAR_CLOSED, json!(true), true),
        (keys::STATE_SIDEBAR_CLOSED, json!("true"), false),
        (keys::VIEW_GLOBE, json!({}), true),
        (keys::VIEW_GLOBE, globe("3d", -90.0, 180.0, 1e9, -360.0), true),
        (keys::VIEW_GLOBE, globe("4d", 0.0, 0.0, 1.0, 0.0), false),
        (keys::VIEW_GLOBE, globe("2d", 90.5, 0.0, 1.0, 0.0), false),
        (keys::VIEW_GLOBE, globe("2d", 0.0, -180.5, 1.0, 0.0), false),
        (keys::VIEW_GLOBE, globe("2d", 0.0, 0.0, 0.5, 0.0), false),
        (keys::VIEW_GLOBE, globe("2d", 0.0, 0.0, 1.0, 360.5), false),
        (keys::VIEW_GRAPH, graph(160.0, 100_000.0, 3), true),
        (keys::VIEW_GRAPH, graph(159.0, 0.0, 3), false),
        (keys::VIEW_GRAPH, graph(160.0, 100_001.0, 3), false),
        (keys::VIEW_PLANNING_GRAPH, graph(160.0, 0.0, 4), false),
        (keys::WORKSPACE_CHANGED, json!("any notice"), true),
    ];
    cases.iter().for_each(|(key, value, usable)| {
        let is_readable = STORED_VALUES.iter().any(|stored| stored.key == *key && stored.shape.is_readable(value));
        assert_eq!(
            (is_readable, schema.is_valid(&json!({ *key: value }))),
            (*usable, *usable),
            "{key}: {value}"
        );
    });
}
#[test]
fn test_local_storage_schema_names_every_key() {
    let schema = schema_for!(LocalStorage).to_value();
    let properties = schema.get("properties").and_then(Value::as_object).expect("properties");
    assert_eq!(properties.len(), STORED_VALUES.len());
    assert!(STORED_VALUES.iter().all(|stored| properties.contains_key(stored.key)));
    let validator = local_storage();
    assert!(validator.is_valid(&json!({ "acorn.workspace.v1": "{", "other-app": 1 })));
    assert!(!validator.is_valid(&json!({ "acorn.v1.view.later": {} })));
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
        .for_each(|(key, choices)| match packaged_choices(key) {
            | Some(packaged) => assert_eq!(choices.to_vec(), packaged, "{key}"),
            | None => assert!(effects.contains(&format!("{choices:?}")), "{key}"),
        });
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
