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
    use acorn_schema::codec::DocumentCodec;
    use acorn_schema::pid::{PersistentIdentifierParse, ORCID, PID, ROR};
    use acorn_schema::standard::crosswalk::{CrosswalkError, RaidExportOptions};
    use acorn_schema::standard::rads::aspect::{Availability, Data};
    use acorn_schema::standard::rads::{ResearchActivity, RightsAccess, TypedIdentifier};
    use acorn_schema::vocabulary::{VocabularyFuzzyMode, VocabularyKind};
    use acorn_schema::{OneOrMany, Validate};
    use acorn_web::session::Selection;
    use alloc::collections::{BTreeMap, BTreeSet};
    use strum::IntoEnumIterator;

    /// Project folder, licenses, access and identifiers of a sample record.
    type Variety = (&'static str, &'static [&'static str], Option<RightsAccess>, &'static [PID]);

    /// Hardware that each record requires: its kind, architecture and GPU backend, with a question mark when it is optional.
    const COMPUTE: [(&str, &[&str]); 14] = [
        ("amaterasu-mirror-garden", &["CPU X86_64"]),
        ("bamboo-shoots-after-rain", &["CPU"]),
        ("chang-e-moon-ledger", &["CPU AArch64"]),
        ("inari-foxfire-trails", &["CPU", "GPU WebGpu?"]),
        ("jade-hare-observatory", &["CPU X86_64", "GPU Ampere Cuda"]),
        ("jade-river-crossing", &["CPU X86_64"]),
        ("kaguya-bamboo-signal", &["CPU AArch64", "GPU Orin Cuda"]),
        ("kitsune-lantern-atlas", &["GPU AppleM3 Metal"]),
        ("moonlit-bamboo-grove", &["CPU X86_64", "GPU Cdna2 RoCm"]),
        ("nuwa-stone-bridges", &["CPU X86_64", "GPU Xe2 Sycl?"]),
        ("seven-rivers-one-sea", &["CPU X86_64"]),
        ("susanoo-storm-loom", &["CPU Grace", "GPU Blackwell Cuda"]),
        ("thousand-mile-wayfinder", &[]),
        ("torii-wind-compass", &["CPU RiscV"]),
    ];
    /// Languages, libraries and tools that each record names.
    const TECHNOLOGY: [(&str, &[&str]); 14] = [
        ("amaterasu-mirror-garden", &["geotiff", "matplotlib", "python"]),
        ("bamboo-shoots-after-rain", &["r"]),
        ("chang-e-moon-ledger", &["latex", "r", "sqlite"]),
        ("inari-foxfire-trails", &["rust", "typescript", "wasm"]),
        ("jade-hare-observatory", &["cuda", "jupyter", "python", "pytorch"]),
        ("jade-river-crossing", &["fortran", "hdf5", "open mpi", "slurm"]),
        ("kaguya-bamboo-signal", &["cuda", "docker", "numpy", "python"]),
        ("kitsune-lantern-atlas", &["css", "react", "typescript"]),
        ("moonlit-bamboo-grove", &["apptainer", "c++", "hdf5", "kokkos", "slurm"]),
        ("nuwa-stone-bridges", &["julia", "jupyter"]),
        ("seven-rivers-one-sea", &["gdal", "parquet", "postgis", "python", "slurm"]),
        ("susanoo-storm-loom", &["cuda", "kubernetes", "python", "pytorch"]),
        ("thousand-mile-wayfinder", &["java", "postgis", "postgresql"]),
        ("torii-wind-compass", &["rust", "sqlite"]),
    ];
    /// Licenses, access and identifiers besides the DOI, ROR and ORCID that each record shows.
    const VARIETY: [Variety; 14] = [
        ("amaterasu-mirror-garden", &["BSD-3-Clause"], Some(RightsAccess::Open), &[]),
        ("bamboo-shoots-after-rain", &["CC0-1.0"], Some(RightsAccess::Open), &[PID::ISNI]),
        ("chang-e-moon-ledger", &["CC-BY-SA-4.0"], Some(RightsAccess::Open), &[PID::ARK]),
        (
            "inari-foxfire-trails",
            &["CC-BY-4.0", "Apache-2.0"],
            Some(RightsAccess::Open),
            &[PID::SWHID],
        ),
        ("jade-hare-observatory", &["CC-BY-NC-4.0"], Some(RightsAccess::Open), &[PID::RAID]),
        (
            "jade-river-crossing",
            &["CC-BY-4.0", "LicenseRef-Example-Commercial"],
            Some(RightsAccess::Embargoed),
            &[PID::RAID],
        ),
        ("kaguya-bamboo-signal", &["MIT OR Apache-2.0"], Some(RightsAccess::Open), &[PID::Handle]),
        ("kitsune-lantern-atlas", &["MIT"], Some(RightsAccess::Open), &[PID::URN]),
        ("moonlit-bamboo-grove", &["ODbL-1.0"], Some(RightsAccess::Open), &[PID::Arxiv]),
        ("nuwa-stone-bridges", &["GPL-3.0-or-later"], Some(RightsAccess::Open), &[PID::RRID]),
        ("seven-rivers-one-sea", &["CC-BY-NC-ND-4.0"], Some(RightsAccess::Open), &[PID::ISBN]),
        ("susanoo-storm-loom", &["LicenseRef-Example-Data-Use-Agreement"], None, &[PID::Handle]),
        ("thousand-mile-wayfinder", &["LicenseRef-Example-Proprietary"], None, &[PID::Patent]),
        ("torii-wind-compass", &["BUSL-1.1"], Some(RightsAccess::Open), &[PID::DOI]),
    ];

    /// Records of the bucket by project folder, whichever format each one uses.
    fn records() -> BTreeMap<&'static str, ResearchActivity> {
        let records = FILES.iter().filter(|(path, _)| !path.starts_with(".wiki/") && path.contains("/index."));
        records
            .map(|(path, content)| {
                let folder = path.split('/').next().expect("project folder");
                let record = ResearchActivity::decode(content, &MimeType::from(*path));
                assert!(record.is_ok(), "{path}: {:?}", record.err());
                (folder, record.expect("research activity"))
            })
            .collect()
    }

    #[test]
    fn test_sample_dates_use_both_names() {
        assert!(records().values().all(|record| record.meta.typed_dates.is_some()));
        let full = FILES
            .iter()
            .filter(|(path, content)| path.contains("/index.") && content.contains("typedDates"));
        let full = full.map(|(path, _)| *path).collect::<Vec<_>>();
        assert_eq!(full, ["jade-hare-observatory/index.json", "susanoo-storm-loom/index.md"]);
    }
    #[test]
    fn test_sample_exports_to_datacite_and_raid() {
        let inferred = RaidExportOptions {
            allow_infer: true,
            inference_date: Some("2026-06-01".into()),
            identifier: None,
        };
        for (name, record) in records() {
            let access = record
                .meta
                .rights
                .iter()
                .flat_map(OneOrMany::iter)
                .find_map(|rights| rights.access.clone());
            let datacite = record.to_datacite_project();
            assert!(datacite.is_ok(), "{name}: {:?}", datacite.err());
            let raid = record.to_raid(&inferred);
            assert!(raid.is_ok(), "{name}: {:?}", raid.err());
            let strict = record.to_raid(&RaidExportOptions::default()).err();
            match access {
                | Some(RightsAccess::Embargoed) => assert!(strict.is_none(), "{name}: {strict:?}"),
                | Some(RightsAccess::Open) => {}
                | None => {
                    let asks = matches!(&strict, Some(CrosswalkError::MissingRequiredField(field)) if field == "meta.rights[access]");
                    assert!(asks, "{name}: {strict:?}");
                }
            }
        }
    }
    #[test]
    fn test_sample_has_fourteen_projects_with_multiple_identifiers() {
        let records = records();
        assert_eq!(records.len(), 14);
        assert_eq!(FILES.iter().filter(|(path, _)| path.ends_with("/index.json")).count(), 11);
        assert!(ORCID::is_valid("0000-0000-0000-0001"));
        let mut rors = BTreeSet::new();
        for (name, record) in &records {
            assert_eq!(record.meta.identifier, *name);
            assert_eq!(record.meta.dois().first(), Some(&format!("10.5072/acorn-sample-{name}")));
            let people = record.meta.contributors.iter().flat_map(OneOrMany::iter);
            let is_placeholder = |value: &str| value == "https://orcid.org/0000-0000-0000-0001";
            assert!(people
                .flat_map(|person| &person.identifiers)
                .any(|identifier| is_placeholder(&identifier.value)));
            let organizations = record.meta.organizations.iter().flat_map(OneOrMany::iter);
            let listed = organizations
                .filter_map(|organization| organization.ror())
                .map(|ror| ROR::format(&ror.value));
            let listed = listed.collect::<Vec<_>>();
            assert_eq!(listed.len(), 1, "one ROR in {name}");
            assert!(rors.insert(listed.concat()), "unique ROR in {name}");
            assert!(record.validate().is_ok(), "{name}: {:?}", record.validate());
        }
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
    #[test]
    fn test_sample_shows_varied_compute_requirements() {
        let records = records();
        for (name, expected) in COMPUTE {
            let requirements = records.get(name).expect("sample record").meta.requirements();
            let shown = requirements.iter().map(|resource| {
                let written = serde_json::to_value(resource).expect("serialize resource");
                let (kind, fields) = written.as_object().and_then(|entry| entry.iter().next()).expect("kind of hardware");
                let details = ["architecture", "backend"].into_iter().filter_map(|name| fields[name].as_str());
                let is_optional = fields["required"] == false;
                let words = [kind.as_str()].into_iter().chain(details).collect::<Vec<_>>();
                format!("{}{}", words.join(" "), if is_optional { "?" } else { "" })
            });
            assert_eq!(shown.collect::<Vec<_>>(), expected, "{name}");
        }
    }
    #[test]
    fn test_sample_shows_varied_rights_and_identifiers() {
        let records = records();
        let mut kinds = BTreeSet::from(["DOI", "ORCID", "ROR"].map(String::from));
        for (name, licenses, access, extra) in VARIETY {
            let record = records.get(name).expect("sample record");
            let rights = record.meta.rights.iter().flat_map(OneOrMany::iter).collect::<Vec<_>>();
            let listed = rights.iter().filter_map(|rights| rights.rights_identifier.as_deref()).collect::<Vec<_>>();
            assert_eq!(listed, licenses, "{name}");
            assert_eq!(rights.iter().find_map(|rights| rights.access.clone()), access, "{name}");
            let data = record
                .aspect
                .iter()
                .flat_map(|aspect| aspect.data.iter().flatten())
                .filter_map(|data| match data {
                    | Data::Real(details) | Data::Synthetic(details) => Some(details),
                    #[allow(unreachable_patterns)]
                    | _ => None,
                });
            let data = data.collect::<Vec<_>>();
            let used = data.iter().filter_map(|details| details.license.as_deref()).collect::<BTreeSet<_>>();
            assert_eq!(used, licenses.iter().copied().collect(), "{name}: data licenses");
            let is_open = data
                .iter()
                .all(|details| matches!(details.availability, Some(Availability::Unrestricted)));
            assert_eq!(is_open, access == Some(RightsAccess::Open), "{name}: data availability");
            let own = record.meta.identifiers().into_iter().skip(1).map(|(_, identifier, _)| identifier.kind);
            let raid = record.meta.raid.iter().map(|_| PID::RAID);
            let related = record.meta.related.iter().flat_map(OneOrMany::iter).map(|related| &related.identifier);
            let people = record
                .meta
                .contributors
                .iter()
                .flat_map(OneOrMany::iter)
                .flat_map(|person| &person.identifiers);
            let people = people.map(|agent| {
                TypedIdentifier::init()
                    .value(agent.value.as_str())
                    .maybe_scheme(agent.scheme.clone())
                    .build()
            });
            let named = related.cloned().chain(people).filter_map(|identifier| identifier.recognize(None));
            let named = named.map(|identifier| identifier.kind).filter(|kind| !kind.is_orcid());
            let shown = own.chain(raid).chain(named).collect::<Vec<_>>();
            assert_eq!(shown, extra, "{name}: identifiers");
            kinds.extend(shown.iter().map(|kind| kind.label().to_owned()));
        }
        let supported = PID::iter().filter(PID::supports_discovery).map(|kind| kind.label().to_owned());
        assert_eq!(kinds, supported.collect());
    }
    #[test]
    fn test_sample_shows_varied_technology_from_the_vocabulary() {
        let records = records();
        for (name, expected) in TECHNOLOGY {
            let named = &records.get(name).expect("sample record").meta.technology;
            assert_eq!(named, expected, "{name}");
            let accepted = VocabularyKind::Technology.resolve(named.clone(), VocabularyFuzzyMode::Off);
            assert_eq!(&accepted, named, "{name}: vocabulary spelling");
        }
    }
}
