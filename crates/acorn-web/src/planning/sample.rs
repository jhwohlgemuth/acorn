//! Bundled synthetic OKF planning wiki, loaded by the Home sample as a standalone wiki beside the sample bucket.
use acorn_core::util::MimeType;
use acorn_web::session::SuppliedFile;
use data_encoding::BASE64;

const FILES: [(&str, &str); 13] = [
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
        ".wiki/sensor-archive/_assets/correction.patch",
        include_str!("../../assets/examples/planning/.wiki/sensor-archive/_assets/correction.patch"),
    ),
    (
        ".wiki/sensor-archive/_assets/events.jsonl",
        include_str!("../../assets/examples/planning/.wiki/sensor-archive/_assets/events.jsonl"),
    ),
    (
        ".wiki/sensor-archive/_assets/flight-path.pikchr",
        include_str!("../../assets/examples/planning/.wiki/sensor-archive/_assets/flight-path.pikchr"),
    ),
    (
        ".wiki/sensor-archive/_assets/notes.html",
        include_str!("../../assets/examples/planning/.wiki/sensor-archive/_assets/notes.html"),
    ),
    (
        ".wiki/sensor-archive/_assets/readings.csv",
        include_str!("../../assets/examples/planning/.wiki/sensor-archive/_assets/readings.csv"),
    ),
    (
        ".wiki/sensor-archive/_assets/sketch.svg",
        include_str!("../../assets/examples/planning/.wiki/sensor-archive/_assets/sketch.svg"),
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
        .chain(media())
        .collect()
}
fn media() -> Vec<SuppliedFile> {
    [
        (
            ".wiki/sensor-archive/_assets/coverage-plot.png",
            MimeType::Png,
            include_bytes!("../../assets/examples/planning/.wiki/sensor-archive/_assets/coverage-plot.png").as_slice(),
        ),
        (
            ".wiki/sensor-archive/_assets/field-photo.jpg",
            MimeType::Jpeg,
            include_bytes!("../../assets/examples/planning/.wiki/sensor-archive/_assets/field-photo.jpg").as_slice(),
        ),
        (
            ".wiki/sensor-archive/_assets/retention-brief.pdf",
            MimeType::Pdf,
            include_bytes!("../../assets/examples/planning/.wiki/sensor-archive/_assets/retention-brief.pdf").as_slice(),
        ),
        (
            ".wiki/sensor-archive/_assets/tile.webp",
            MimeType::Webp,
            include_bytes!("../../assets/examples/planning/.wiki/sensor-archive/_assets/tile.webp").as_slice(),
        ),
    ]
    .into_iter()
    .map(|(path, kind, bytes)| SuppliedFile {
        path: format!("{FOLDER}/{path}"),
        content: format!("data:{kind};base64,{}", BASE64.encode(bytes)).into(),
    })
    .collect()
}
