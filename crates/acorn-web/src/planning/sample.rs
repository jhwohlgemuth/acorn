//! Bundled synthetic OKF planning wiki offered by the empty Planning Overview.
use acorn_web::session::{SuppliedFile, Workspace};

const FILES: [(&str, &str); 7] = [
    (
        ".wiki/accessibility-review.md",
        include_str!("../../assets/examples/planning/.wiki/accessibility-review.md"),
    ),
    (
        ".wiki/catalog-search.md",
        include_str!("../../assets/examples/planning/.wiki/catalog-search.md"),
    ),
    (
        ".wiki/field-notebook.md",
        include_str!("../../assets/examples/planning/.wiki/field-notebook.md"),
    ),
    (".wiki/index.md", include_str!("../../assets/examples/planning/.wiki/index.md")),
    (
        ".wiki/release-coordination.md",
        include_str!("../../assets/examples/planning/.wiki/release-coordination.md"),
    ),
    (
        ".wiki/sensor-archive/index.md",
        include_str!("../../assets/examples/planning/.wiki/sensor-archive/index.md"),
    ),
    (
        ".wiki/sensor-archive/retention.md",
        include_str!("../../assets/examples/planning/.wiki/sensor-archive/retention.md"),
    ),
];
/// Top-level workspace folder that holds the sample, so it stays a standalone wiki beside any loaded project.
pub(crate) const FOLDER: &str = "okf-sample-planning";
/// Sample files relative to [`FOLDER`].
pub(crate) fn files() -> Vec<SuppliedFile> {
    FILES
        .iter()
        .map(|(path, content)| SuppliedFile {
            path: (*path).into(),
            content: (*content).into(),
        })
        .collect()
}
/// Whether every unmodified sample file is loaded under [`FOLDER`].
pub(crate) fn is_loaded(workspace: &Workspace) -> bool {
    FILES.iter().all(|(path, content)| {
        let full = format!("{FOLDER}/{path}");
        workspace.files.iter().any(|file| file.path == full && &*file.content == *content)
    })
}
/// Add the sample beside every loaded source; nothing loaded is replaced.
pub(crate) fn load(workspace: &Workspace) -> Result<Workspace, String> {
    workspace.with_folder(FOLDER, files())
}
/// Remove the sample folder and nothing else.
pub(crate) fn remove(workspace: &Workspace) -> Workspace {
    workspace.without_folder(FOLDER)
}
