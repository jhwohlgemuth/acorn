//! Bundled synthetic OKF planning wiki, loaded by the Home sample as a standalone wiki beside the sample bucket.
use acorn_web::session::SuppliedFile;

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
/// Top-level workspace folder that holds the sample, so it stays a standalone wiki beside the sample projects.
pub(crate) const FOLDER: &str = "okf-sample-planning";
/// Sample files under [`FOLDER`], ready to load beside the sample bucket.
pub(crate) fn files() -> Vec<SuppliedFile> {
    FILES
        .iter()
        .map(|(path, content)| SuppliedFile {
            path: format!("{FOLDER}/{path}"),
            content: (*content).into(),
        })
        .collect()
}
