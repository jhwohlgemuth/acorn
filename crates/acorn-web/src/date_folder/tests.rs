use super::*;

#[test]
fn test_dated_path_keeps_folders_and_replaces_an_earlier_date() {
    for (path, expected) in [
        ("converted.yaml", "2026-12-29/converted.yaml"),
        ("project/index.yaml", "2026-12-29/project/index.yaml"),
        ("2026-12-28/project/index.yaml", "2026-12-29/project/index.yaml"),
        ("2026-12-29/index.yaml", "2026-12-29/index.yaml"),
        ("2026-12-29-2/project/index.yaml", "2026-12-29/project/index.yaml"),
    ] {
        assert_eq!(dated_path(path, "2026-12-29"), expected);
    }
}
#[test]
fn test_date_folders_are_whole_calendar_dates() {
    for folder in ["2026-12-29", "0001-01-31", "2026-12-29-2", "2026-12-29-10"] {
        assert!(is_date_folder(folder), "{folder}");
    }
    for folder in [
        "",
        "2026",
        "2026-13-01",
        "2026-00-10",
        "2026-12-32",
        "26-12-29",
        "2026-1-2",
        "2026-12-29-notes",
        "2026-12-29-",
        "2026-12-29-1",
        "2026-12-29-02",
        "2026-12-29-2-3",
        "+026-12-29",
    ] {
        assert!(!is_date_folder(folder), "{folder}");
    }
}
#[test]
fn test_free_date_folder_avoids_folders_opened_from_the_device() {
    for (device, expected) in [
        (vec![], "2026-12-29"),
        (vec!["2026-12-28", "docs"], "2026-12-29"),
        (vec!["2026-12-29"], "2026-12-29-2"),
        (vec!["2026-12-29", "2026-12-29-2"], "2026-12-29-3"),
    ] {
        assert_eq!(free_date_folder("2026-12-29", |name| device.contains(&name)), expected);
    }
}
#[test]
fn test_only_loose_files_move_into_the_date_folder() {
    let file = |path: &str| SuppliedFile {
        path: path.into(),
        content: "{}".into(),
    };
    let selection = Selection {
        files: ["index.json", ".wiki/plan.md", "project/index.json"].map(file).into(),
        skipped: 2,
    };
    let dated = selection.dated("2026-12-29");
    assert_eq!(
        dated.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(),
        ["2026-12-29/index.json", ".wiki/plan.md", "project/index.json"]
    );
    assert_eq!(dated.skipped, 2);
}
