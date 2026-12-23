//! Bundled fictional research bucket with an NSSD-style directory layout, its planning wiki, and a standalone sample wiki.
use acorn_core::util::MimeType;
use acorn_web::session::{SuppliedFile, Workspace};
use data_encoding::BASE64;

const FILES: [(&str, &str); 49] = [
    (".gitlab-ci.yml", include_str!("../assets/examples/bucket/.gitlab-ci.yml")),
    (".wiki/bamboo-growth.md", include_str!("../assets/examples/bucket/.wiki/bamboo-growth.md")),
    (
        ".wiki/illustration-set/_assets/diagram.svg",
        include_str!("../assets/examples/bucket/.wiki/illustration-set/_assets/diagram.svg"),
    ),
    (
        ".wiki/illustration-set/_assets/map.pikchr",
        include_str!("../assets/examples/bucket/.wiki/illustration-set/_assets/map.pikchr"),
    ),
    (
        ".wiki/illustration-set/_assets/sites.csv",
        include_str!("../assets/examples/bucket/.wiki/illustration-set/_assets/sites.csv"),
    ),
    (
        ".wiki/illustration-set/index.md",
        include_str!("../assets/examples/bucket/.wiki/illustration-set/index.md"),
    ),
    (".wiki/index.md", include_str!("../assets/examples/bucket/.wiki/index.md")),
    (".wiki/lunar-ledger.md", include_str!("../assets/examples/bucket/.wiki/lunar-ledger.md")),
    (
        ".wiki/portfolio-refresh.md",
        include_str!("../assets/examples/bucket/.wiki/portfolio-refresh.md"),
    ),
    (".wiki/route-atlas.md", include_str!("../assets/examples/bucket/.wiki/route-atlas.md")),
    (
        "amaterasu-mirror-garden/00.svg",
        include_str!("../assets/examples/bucket/amaterasu-mirror-garden/00.svg"),
    ),
    (
        "amaterasu-mirror-garden/01.svg",
        include_str!("../assets/examples/bucket/amaterasu-mirror-garden/01.svg"),
    ),
    (
        "amaterasu-mirror-garden/index.json",
        include_str!("../assets/examples/bucket/amaterasu-mirror-garden/index.json"),
    ),
    (
        "bamboo-shoots-after-rain/00.svg",
        include_str!("../assets/examples/bucket/bamboo-shoots-after-rain/00.svg"),
    ),
    (
        "bamboo-shoots-after-rain/index.md",
        include_str!("../assets/examples/bucket/bamboo-shoots-after-rain/index.md"),
    ),
    (
        "chang-e-moon-ledger/00.svg",
        include_str!("../assets/examples/bucket/chang-e-moon-ledger/00.svg"),
    ),
    (
        "chang-e-moon-ledger/01.svg",
        include_str!("../assets/examples/bucket/chang-e-moon-ledger/01.svg"),
    ),
    (
        "chang-e-moon-ledger/index.json",
        include_str!("../assets/examples/bucket/chang-e-moon-ledger/index.json"),
    ),
    (
        "dragon-gate-sketches/0.svg",
        include_str!("../assets/examples/bucket/dragon-gate-sketches/0.svg"),
    ),
    (
        "dragon-gate-sketches/1.svg",
        include_str!("../assets/examples/bucket/dragon-gate-sketches/1.svg"),
    ),
    (
        "dragon-gate-sketches/2.svg",
        include_str!("../assets/examples/bucket/dragon-gate-sketches/2.svg"),
    ),
    (
        "inari-foxfire-trails/00.svg",
        include_str!("../assets/examples/bucket/inari-foxfire-trails/00.svg"),
    ),
    (
        "inari-foxfire-trails/01.svg",
        include_str!("../assets/examples/bucket/inari-foxfire-trails/01.svg"),
    ),
    (
        "inari-foxfire-trails/index.json",
        include_str!("../assets/examples/bucket/inari-foxfire-trails/index.json"),
    ),
    (
        "jade-hare-observatory/00.svg",
        include_str!("../assets/examples/bucket/jade-hare-observatory/00.svg"),
    ),
    (
        "jade-hare-observatory/01.svg",
        include_str!("../assets/examples/bucket/jade-hare-observatory/01.svg"),
    ),
    (
        "jade-hare-observatory/index.json",
        include_str!("../assets/examples/bucket/jade-hare-observatory/index.json"),
    ),
    (
        "jade-river-crossing/index.json",
        include_str!("../assets/examples/bucket/jade-river-crossing/index.json"),
    ),
    (
        "kaguya-bamboo-signal/00.svg",
        include_str!("../assets/examples/bucket/kaguya-bamboo-signal/00.svg"),
    ),
    (
        "kaguya-bamboo-signal/index.json",
        include_str!("../assets/examples/bucket/kaguya-bamboo-signal/index.json"),
    ),
    (
        "kitsune-lantern-atlas/00.svg",
        include_str!("../assets/examples/bucket/kitsune-lantern-atlas/00.svg"),
    ),
    (
        "kitsune-lantern-atlas/index.yaml",
        include_str!("../assets/examples/bucket/kitsune-lantern-atlas/index.yaml"),
    ),
    (
        "moonlit-bamboo-grove/00.svg",
        include_str!("../assets/examples/bucket/moonlit-bamboo-grove/00.svg"),
    ),
    (
        "moonlit-bamboo-grove/01.svg",
        include_str!("../assets/examples/bucket/moonlit-bamboo-grove/01.svg"),
    ),
    (
        "moonlit-bamboo-grove/index.json",
        include_str!("../assets/examples/bucket/moonlit-bamboo-grove/index.json"),
    ),
    (
        "nuwa-stone-bridges/00.svg",
        include_str!("../assets/examples/bucket/nuwa-stone-bridges/00.svg"),
    ),
    (
        "nuwa-stone-bridges/01.svg",
        include_str!("../assets/examples/bucket/nuwa-stone-bridges/01.svg"),
    ),
    (
        "nuwa-stone-bridges/index.json",
        include_str!("../assets/examples/bucket/nuwa-stone-bridges/index.json"),
    ),
    ("README.md", include_str!("../assets/examples/bucket/README.md")),
    (
        "seven-rivers-one-sea/00.svg",
        include_str!("../assets/examples/bucket/seven-rivers-one-sea/00.svg"),
    ),
    (
        "seven-rivers-one-sea/01.svg",
        include_str!("../assets/examples/bucket/seven-rivers-one-sea/01.svg"),
    ),
    (
        "seven-rivers-one-sea/index.json",
        include_str!("../assets/examples/bucket/seven-rivers-one-sea/index.json"),
    ),
    (
        "susanoo-storm-loom/00.svg",
        include_str!("../assets/examples/bucket/susanoo-storm-loom/00.svg"),
    ),
    (
        "susanoo-storm-loom/01.svg",
        include_str!("../assets/examples/bucket/susanoo-storm-loom/01.svg"),
    ),
    (
        "susanoo-storm-loom/index.md",
        include_str!("../assets/examples/bucket/susanoo-storm-loom/index.md"),
    ),
    (
        "thousand-mile-wayfinder/00.svg",
        include_str!("../assets/examples/bucket/thousand-mile-wayfinder/00.svg"),
    ),
    (
        "thousand-mile-wayfinder/index.json",
        include_str!("../assets/examples/bucket/thousand-mile-wayfinder/index.json"),
    ),
    (
        "torii-wind-compass/00.svg",
        include_str!("../assets/examples/bucket/torii-wind-compass/00.svg"),
    ),
    (
        "torii-wind-compass/index.json",
        include_str!("../assets/examples/bucket/torii-wind-compass/index.json"),
    ),
];

/// Top-level workspace folder of the sample, which makes it one local source that can be removed on its own.
pub(crate) const FOLDER: &str = "acorn-sample";
/// Name the sample source starts with.
const NAME: &str = "Sample data";
/// `workspace` with the sample added as a local source named [`NAME`], keeping every other source.
///
/// Fails when the sample is already loaded or the combined workspace would exceed its limits.
pub(crate) fn add_to(workspace: &Workspace) -> Result<Workspace, String> {
    workspace.with_folder(FOLDER, files()).map(|next| next.with_default_name(FOLDER, NAME))
}
/// Sample bucket files relative to [`FOLDER`], including its project-attached `.wiki`, followed by the standalone planning wiki.
pub(crate) fn files() -> Vec<SuppliedFile> {
    FILES
        .iter()
        .map(|(path, content)| SuppliedFile {
            path: (*path).into(),
            content: (*content).into(),
        })
        .chain(wiki_media())
        .chain(crate::planning::sample::files())
        .collect()
}
fn wiki_media() -> Vec<SuppliedFile> {
    [
        (
            ".wiki/illustration-set/_assets/figure.png",
            MimeType::Png,
            include_bytes!("../assets/examples/bucket/.wiki/illustration-set/_assets/figure.png").as_slice(),
        ),
        (
            ".wiki/illustration-set/_assets/plate.jpg",
            MimeType::Jpeg,
            include_bytes!("../assets/examples/bucket/.wiki/illustration-set/_assets/plate.jpg").as_slice(),
        ),
        (
            ".wiki/illustration-set/_assets/sheet.pdf",
            MimeType::Pdf,
            include_bytes!("../assets/examples/bucket/.wiki/illustration-set/_assets/sheet.pdf").as_slice(),
        ),
        (
            ".wiki/illustration-set/_assets/thumb.webp",
            MimeType::Webp,
            include_bytes!("../assets/examples/bucket/.wiki/illustration-set/_assets/thumb.webp").as_slice(),
        ),
    ]
    .into_iter()
    .map(|(path, kind, bytes)| SuppliedFile {
        path: path.into(),
        content: format!("data:{kind};base64,{}", BASE64.encode(bytes)).into(),
    })
    .collect()
}
/// Whether the workspace holds the Home sample, alone or beside other sources.
pub(crate) fn is_loaded(workspace: &Workspace) -> bool {
    workspace.has_source(FOLDER)
}
#[cfg(test)]
mod tests {
    use super::*;
    use acorn_schema::pid::{PersistentIdentifierParse, ORCID, ROR};
    use acorn_schema::standard::rads::ResearchActivity;
    use acorn_schema::Validate;
    use acorn_web::session::Selection;
    use alloc::collections::BTreeSet;

    #[test]
    fn test_sample_has_fourteen_projects_with_multiple_identifiers() {
        let records = FILES
            .iter()
            .filter(|(path, _)| !path.starts_with(".wiki/"))
            .filter(|(path, _)| path.ends_with("/index.json") || path.ends_with("/index.yaml") || path.ends_with("/index.md"))
            .collect::<Vec<_>>();
        assert_eq!(records.len(), 14);
        assert_eq!(records.iter().filter(|(path, _)| path.ends_with("/index.json")).count(), 11);
        assert!(ORCID::is_valid("0000-0000-0000-0001"));
        let mut rors = BTreeSet::new();
        for (path, content) in records {
            let slug = path.split('/').next().expect("project folder");
            assert!(content.contains(&format!("10.5072/acorn-sample-{slug}")), "missing DOI in {path}");
            assert!(content.contains("0000-0000-0000-0001"), "missing ORCID in {path}");
            let project_rors = ROR::find_all(content).into_iter().map(|ror| ror.to_string()).collect::<Vec<_>>();
            assert_eq!(project_rors.len(), 2, "two valid ROR fields in {path}");
            let first_ror = project_rors.first().expect("first ROR");
            let second_ror = project_rors.get(1).expect("second ROR");
            assert_eq!(first_ror, second_ror, "matching ROR fields in {path}");
            assert!(rors.insert(first_ror.clone()), "unique ROR in {path}");
            if path.ends_with(".json") {
                let value: serde_json::Value = serde_json::from_str(content).expect("valid JSON sample");
                assert_eq!(
                    value.pointer("/meta/identifier").and_then(serde_json::Value::as_str),
                    Some(slug),
                    "project identity in {path}"
                );
                let activity: ResearchActivity = serde_json::from_str(content).expect("RAD sample must deserialize");
                assert!(activity.validate().is_ok(), "RAD sample must validate: {path}");
            }
        }
        assert_eq!(rors.len(), 14);
    }
    #[test]
    fn test_sample_images_support_multiple_slides_and_one_missing_example() {
        let mut multiple_images = 0;
        let mut missing_images = 0;
        for (path, content) in FILES.iter().filter(|(path, _)| path.ends_with("/index.json")) {
            let value: serde_json::Value = serde_json::from_str(content).expect("valid JSON sample");
            let media = value
                .pointer("/meta/media")
                .and_then(serde_json::Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let folder = path.split('/').next().expect("project folder");
            multiple_images += usize::from(media.len() > 1);
            missing_images += usize::from(media.is_empty());
            for image in media {
                let url = image.get("contentUrl").and_then(serde_json::Value::as_str).expect("image URL");
                let image_path = format!("{folder}/{url}");
                assert!(FILES.iter().any(|(file, _)| file == &image_path), "missing sample image: {image_path}");
            }
        }
        assert!(multiple_images >= 7, "expected carousels on most Portfolio projects");
        assert_eq!(missing_images, 1, "keep one project without an image");
    }
    #[test]
    fn test_sample_is_a_local_source_removed_without_touching_others() {
        let own = Workspace::default().replace(Selection {
            files: vec![SuppliedFile {
                path: "project/other.json".into(),
                content: "{}".into(),
            }],
            skipped: 0,
        });
        assert!(!is_loaded(&own));
        let loaded = add_to(&own).expect("add sample");
        assert!(is_loaded(&loaded));
        assert_eq!(loaded.files.len(), files().len() + 1);
        assert_eq!(loaded.selected, own.selected);
        assert_eq!(loaded.source_name(FOLDER), NAME);
        assert!(add_to(&loaded).is_err(), "the sample loads once");
        let restored = serde_json::from_str::<Workspace>(&serde_json::to_string(&loaded).expect("serialize sample"))
            .expect("deserialize sample")
            .restored()
            .expect("restore sample");
        assert!(is_loaded(&restored));
        assert_eq!(restored.without_folder(FOLDER), own);
    }
}
