//! Bundled synthetic OKF planning wiki, loaded by the Home sample as a standalone wiki beside the sample bucket.
use acorn_core::util::MimeType;
use acorn_web::session::SuppliedFile;
use acorn_web::util::constants::sample::{PLANNING_FILES, PLANNING_FOLDER};
use data_encoding::BASE64;

/// Sample files under [`PLANNING_FOLDER`], ready to load beside the sample bucket.
pub(crate) fn files() -> Vec<SuppliedFile> {
    PLANNING_FILES
        .iter()
        .map(|(path, content)| SuppliedFile {
            path: format!("{PLANNING_FOLDER}/{path}"),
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
        path: format!("{PLANNING_FOLDER}/{path}"),
        content: format!("data:{kind};base64,{}", BASE64.encode(bytes)).into(),
    })
    .collect()
}
