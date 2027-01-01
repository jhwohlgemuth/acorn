use super::{Focus, Scene};
use crate::assistant::notes::Notes;
use acorn_schema::standard::zon;
use acorn_web::session::{SuppliedFile, Workspace};
use alloc::collections::BTreeMap;
use serde_json::{json, Value};

const PLAN: &str = "---\ntype: Plan\ntitle: Solar plan\nstatus: ready\nexecution: phased\nphase_budget_hours: 5\n---\n\n# Goal\n\nSupports the [solar project](../research/solar/index.json).\n";
/// A research activity that involves the organization with the ROR identifier `ror`.
fn activity(path: &str, title: &str, ror: &str) -> (SuppliedFile, Value) {
    let minimal = include_str!("../../../../../tests/fixtures/analyzer/fair/metadata-minimal-rad.json");
    let content = minimal
        .replace("minimal-valid-rad", &title.to_lowercase())
        .replace("Minimal Valid RAD", title)
        .replace("\"draft\": true,", &format!("\"draft\": true, \"organizations\": [{{\"name\": \"Laboratory\", \"identifiers\": [{{\"value\": \"https://ror.org/{ror}\", \"scheme\": \"ROR\"}}]}}],"));
    let value = serde_json::from_str(&content).unwrap();
    (file(path, &content), value)
}
fn describe(workspace: &Workspace, focus: Focus, page: &str, budget: usize) -> (String, Value) {
    let drafts = BTreeMap::from([(
        "lab/research/solar/index.json".to_owned(),
        ("saved".to_owned(), "changed by hand".to_owned()),
    )]);
    let (notes, _) = Notes::default().added("Prefers short answers", "2026-12-30".into()).unwrap();
    let scene = Scene {
        drafts: &drafts,
        focus,
        notes: &notes,
        page,
        sent: None,
        workspace,
    };
    let text = scene.describe(budget);
    let value = zon::decode::<Value>(&text).unwrap();
    (text, value)
}
fn file(path: &str, content: &str) -> SuppliedFile {
    SuppliedFile {
        content: content.into(),
        path: path.into(),
    }
}
fn loaded() -> Workspace {
    let activities = [
        activity("lab/research/solar/index.json", "Solar", "01qz5mb56"),
        activity("lab/research/tides/index.json", "Tides", "05gvnxz63"),
        activity("lab/research/wind/index.json", "Wind", "01qz5mb56"),
    ];
    let valid = |(file, value): &(SuppliedFile, Value)| (file.path.clone(), json!({"valid": true, "value": value, "diagnostics": []}));
    let validations = activities.iter().map(valid).collect();
    let others = [file("lab/.wiki/solar-plan.md", PLAN), file("lab/research/solar/photo.png", "PNG")];
    Workspace {
        files: activities.into_iter().map(|(file, _)| file).chain(others).collect(),
        validations,
        ..Workspace::default()
    }
}
fn open(path: &str) -> Focus {
    Focus::Files(path.into(), vec![path.into()])
}
fn paths<'a>(value: &'a Value, field: &str) -> Vec<&'a str> {
    let entries = value.get(field).and_then(Value::as_object);
    entries.into_iter().flat_map(|entries| entries.keys().map(String::as_str)).collect()
}

#[test]
fn test_context_keeps_the_newest_notes_when_all_do_not_fit() {
    let notes = (0..50).fold(Notes::default(), |saved, number| {
        let text = format!("{number}: {}", "語".repeat(1_900));
        saved.added(&text, "2026-12-30".into()).map(|(next, _)| next).unwrap()
    });
    let workspace = loaded();
    let scene = Scene {
        drafts: &BTreeMap::new(),
        focus: open("lab/research/solar/index.json"),
        notes: &notes,
        page: "review",
        sent: None,
        workspace: &workspace,
    };
    let text = scene.describe(64 * 1024);
    let value = zon::decode::<Value>(&text).unwrap();
    let kept = value.get("your_notes").and_then(Value::as_array).cloned().unwrap_or_default();
    assert!((1..50).contains(&kept.len()), "{} notes", kept.len());
    assert_eq!(kept.last().and_then(|note| note.get("id")), Some(&json!(50)));
    assert_eq!(paths(&value, "focus"), ["lab/research/solar/index.json"]);
    let note = value.get("completeness").and_then(Value::as_str).unwrap_or_default();
    assert!(
        note.ends_with(&format!(" {} of your oldest notes are left out.", 50 - kept.len())),
        "{note}"
    );
}
#[test]
fn test_context_names_what_does_not_fit() {
    let (text, value) = describe(&loaded(), Focus::Nothing, "portfolio", 1_900);
    assert!(text.len() <= 1_900, "{} bytes", text.len());
    let named = value.get("other_files").and_then(Value::as_array).map(Vec::len).unwrap_or_default();
    assert!(named > 1, "{text}");
    let note = value.get("completeness").and_then(Value::as_str).unwrap_or_default();
    assert!(note.contains("read_file"), "{note}");
}
#[test]
fn test_context_of_a_file_has_the_draft_the_notes_and_what_shares_an_entity() {
    let path = "lab/research/solar/index.json";
    let (_, value) = describe(&loaded(), open(path), "review", 64 * 1024);
    assert_eq!(paths(&value, "focus"), [path]);
    assert_eq!(
        value.pointer("/unsaved_changes/lab~1research~1solar~1index.json/text"),
        Some(&json!("changed by hand"))
    );
    assert_eq!(value.pointer("/your_notes/0/text"), Some(&json!("Prefers short answers")));
    let related = paths(&value, "related");
    assert!(related.contains(&"lab/research/wind/index.json"), "{related:?}");
    assert!(related.contains(&"lab/.wiki/solar-plan.md"), "{related:?}");
    assert!(!related.contains(&"lab/research/tides/index.json"), "{related:?}");
    assert_eq!(
        paths(&value, "data"),
        Vec::<&str>::new(),
        "a page about one file does not send the others"
    );
}
#[test]
fn test_context_of_a_file_sent_with_the_request_does_not_repeat_it() {
    let workspace = loaded();
    let path = "lab/research/wind/index.json";
    let scene = Scene {
        drafts: &BTreeMap::new(),
        focus: open(path),
        notes: &Notes::default(),
        page: "review",
        sent: Some(path),
        workspace: &workspace,
    };
    let value = zon::decode::<Value>(&scene.describe(64 * 1024)).unwrap();
    assert!(value.pointer("/focus/lab~1research~1wind~1index.json/note").is_some());
    assert_eq!(value.pointer("/focus/lab~1research~1wind~1index.json/activity"), None);
}
#[test]
fn test_context_of_a_portfolio_page_has_every_text_file_once() {
    let (_, value) = describe(&loaded(), Focus::Nothing, "portfolio", 256 * 1024);
    let mut sent = paths(&value, "data");
    sent.sort_unstable();
    let expected = [
        "lab/.wiki/solar-plan.md",
        "lab/research/solar/index.json",
        "lab/research/tides/index.json",
        "lab/research/wind/index.json",
    ];
    assert_eq!(sent, expected);
    assert_eq!(value.get("other_files"), Some(&json!(["lab/research/solar/photo.png"])));
}
