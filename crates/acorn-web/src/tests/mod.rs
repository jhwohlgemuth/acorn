//! Browser workspace and presentation unit tests.
use crate::icon::IconName;
use crate::saved_data::StorageStatus;
use acorn_web::research_index::{CatalogSort, ResearchIndex};
use acorn_web::search::SearchPattern;
use acorn_web::session::{Selection, SuppliedFile, Workspace, WorkspaceSource};
use serde_json::json;

mod acre_buckets;
mod buckets;
mod navigation;
mod tool_examples;

/// Organizations that are known only by their ROR.
fn ror_organizations(rors: &[impl AsRef<str>]) -> serde_json::Value {
    let organization = |ror: &str| json!({"name":ror.rsplit('/').next(),"identifiers":[{"value":ror,"scheme":"ROR"}]});
    rors.iter().map(|ror| organization(ror.as_ref())).collect()
}

mod geospatial_tests {
    use super::ror_organizations;
    use crate::geospatial_page::SiteFilter;
    use acorn_web::geospatial::*;
    use acorn_web::research_index::ResearchIndex;
    use acorn_web::search::SearchPattern;
    use acorn_web::session::{Selection, SuppliedFile, Workspace};
    use acorn_web::util::constants::geospatial::SITE_LIMIT;
    use alloc::collections::{BTreeMap, BTreeSet};
    use serde_json::json;
    use std::fs::read_to_string;
    use std::time::Instant;

    fn site_workspace(records: &[(&str, bool, serde_json::Value)]) -> Workspace {
        let files = records
            .iter()
            .map(|(path, _, _)| SuppliedFile {
                path: (*path).into(),
                content: "{}".into(),
            })
            .collect();
        let mut workspace = Workspace::default().replace(Selection { files, skipped: 0 });
        for (path, valid, value) in records {
            workspace.validations.insert((*path).into(), json!({"valid":valid,"value":value}));
        }
        workspace
    }
    #[test]
    fn test_campaign_sites_parse_geo_coverage_and_skip_with_reasons() {
        let drone = json!({"subject":"DJI Matrice 350 RTK","subjectScheme":"ACORN model","valueUri":"acorn:drone/dji-matrice-350-rtk"});
        let workspace = site_workspace(&[
            (
                "campaign.json",
                true,
                json!({"title":"Survey","meta":{"keywords":[{"subject":"Ecology","subjectScheme":"Keywords"},drone,{"subject":"Other","subjectScheme":"ACORN model","valueUri":"acorn:drone/other"}],"spatial":[
                    {"id":"geo:35.9312,-84.3101","place":[{"text":"  "},{"text":" Oak Ridge test site "}]},
                    {"place":[{"text":"Place name only"}]},
                    {"id":"GEO:-90,180,12.5;crs=WGS84;u=30"},
                    {"id":"geo:91,0"},
                    {"id":"geo:0,-180.5"},
                    {"id":"geo:1e1,2"},
                    {"id":"geo:35.9"},
                    {"id":"geo:NaN,1"},
                    {"id":"geo:.5,1"},
                    {"id":"geo:35,-84;crs=nad27"},
                    {"id":"https://www.geonames.org/4646571"}
                ]}}),
            ),
            (
                "no-aircraft.json",
                true,
                json!({"title":"Plain","meta":{"keywords":[{"subjectScheme":"ACORN model","valueUri":"https://example.test/x.glb"}],"spatial":[{"id":"geo:10,20"}]}}),
            ),
            ("no-coverage.json", true, json!({"title":"Nowhere","meta":{}})),
            ("invalid.json", false, json!({"title":"Invalid","meta":{"spatial":[{"id":"geo:1,2"}]}})),
        ]);
        let found = CampaignSites::from(&workspace);
        let model = Some("acorn:drone/dji-matrice-350-rtk".to_owned());
        assert_eq!(
            found.sites,
            vec![
                Site {
                    id: "site:campaign.json#0".into(),
                    record: "campaign.json".into(),
                    title: "Survey".into(),
                    latitude: 35.9312,
                    longitude: -84.3101,
                    place: Some("Oak Ridge test site".into()),
                    model: model.clone(),
                    aircraft: Some("DJI Matrice 350 RTK".into()),
                },
                Site {
                    id: "site:campaign.json#2".into(),
                    record: "campaign.json".into(),
                    title: "Survey".into(),
                    latitude: -90.0,
                    longitude: 180.0,
                    place: None,
                    model,
                    aircraft: Some("DJI Matrice 350 RTK".into()),
                },
                Site {
                    id: "site:no-aircraft.json#0".into(),
                    record: "no-aircraft.json".into(),
                    title: "Plain".into(),
                    latitude: 10.0,
                    longitude: 20.0,
                    place: None,
                    model: None,
                    aircraft: None,
                },
            ]
        );
        let reasons = found
            .skipped
            .iter()
            .map(|skipped| (skipped.record.as_str(), skipped.coverage.as_str(), skipped.reason.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(
            reasons,
            [
                ("campaign.json", "geo:91,0", "Coordinates are out of range"),
                ("campaign.json", "geo:0,-180.5", "Coordinates are out of range"),
                ("campaign.json", "geo:1e1,2", "Malformed geo: coordinates"),
                ("campaign.json", "geo:35.9", "Malformed geo: coordinates"),
                ("campaign.json", "geo:NaN,1", "Malformed geo: coordinates"),
                ("campaign.json", "geo:.5,1", "Malformed geo: coordinates"),
                ("campaign.json", "geo:35,-84;crs=nad27", "Only WGS 84 geo: coordinates are supported"),
                ("campaign.json", "https://www.geonames.org/4646571", "Not a geo: URI"),
            ]
        );
        assert!(found.skipped.iter().all(|skipped| skipped.title == "Survey"));
    }
    #[test]
    fn test_campaign_sites_stop_at_the_site_limit() {
        let coverage = (0..SITE_LIMIT.saturating_add(2))
            .map(|index| json!({"id":format!("geo:{},{}", index % 90, index % 180)}))
            .collect::<Vec<_>>();
        let found = CampaignSites::from(&site_workspace(&[(
            "many.json",
            true,
            json!({"title":"Many","meta":{"spatial":coverage}}),
        )]));
        assert_eq!(found.sites.len(), SITE_LIMIT);
        assert_eq!(found.skipped.len(), 2);
        assert!(found.skipped.iter().all(|skipped| skipped.reason.starts_with("More than 1000 sites")));
    }
    #[test]
    fn test_campaign_sites_follow_the_organization_filters() {
        let workspace = site_workspace(&[
            (
                "alpha.json",
                true,
                json!({"title":"Alpha survey","meta":{"identifier":"project-alpha","keywords":[{"subject":"DJI Matrice 350 RTK","subjectScheme":"ACORN model","valueUri":"acorn:drone/dji-matrice-350-rtk"}],"spatial":[{"id":"geo:35.93,-84.31","place":[{"text":"Oak Ridge test site"}]}]}}),
            ),
            (
                "beta.json",
                true,
                json!({"title":"Beta transect","meta":{"identifier":"project-beta","spatial":[{"id":"geo:36,-83"},{"id":"geo:37,-82","place":[{"text":"Ridge line"}]}]}}),
            ),
        ]);
        let catalog = ResearchIndex::from(&workspace);
        let found = CampaignSites::from(&workspace);
        let everything = SearchPattern::new("", false, false).expect("empty pattern");
        let ids = |pattern: Option<&SearchPattern>, project: &str, country: &str| {
            SiteFilter { pattern, project, country }
                .sites(&found.sites, &catalog)
                .into_iter()
                .map(|site| site.id.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            ids(Some(&everything), "", ""),
            ["site:alpha.json#0", "site:beta.json#0", "site:beta.json#1"]
        );
        assert_eq!(ids(Some(&everything), "project-beta", ""), ["site:beta.json#0", "site:beta.json#1"]);
        assert_eq!(ids(Some(&everything), "missing-project", ""), Vec::<&str>::new());
        assert_eq!(ids(Some(&everything), "", "United States"), Vec::<&str>::new(), "sites have no country");
        let ridge = SearchPattern::new("ridge", false, false).expect("literal pattern");
        assert_eq!(
            ids(Some(&ridge), "", ""),
            ["site:alpha.json#0", "site:beta.json#1"],
            "place text is searched"
        );
        let aircraft = SearchPattern::new("matrice", false, false).expect("literal pattern");
        assert_eq!(ids(Some(&aircraft), "", ""), ["site:alpha.json#0"], "the aircraft label is searched");
        let record = SearchPattern::new("beta.json", false, false).expect("literal pattern");
        assert_eq!(ids(Some(&record), "project-alpha", ""), Vec::<&str>::new(), "filters combine");
        assert_eq!(
            ids(None, "", ""),
            Vec::<&str>::new(),
            "an invalid search shows no sites, as for organizations"
        );
    }
    #[test]
    fn test_large_validated_project_retains_every_ror_before_map_paging() {
        let organizations = ["000", "001", "002"]
            .into_iter()
            .map(|prefix| {
                let path = format!("{}/assets/geospatial/ror-shards/{prefix}.json", env!("CARGO_MANIFEST_DIR"));
                let source = read_to_string(path).expect("bundled ROR shard");
                serde_json::from_str::<BTreeMap<String, serde_json::Value>>(&source).expect("valid ROR shard")
            })
            .fold(BTreeMap::new(), |mut all, shard| {
                all.extend(shard);
                all
            });
        let ids = organizations.keys().take(1_201).cloned().collect::<Vec<_>>();
        assert_eq!(ids.len(), 1_201);
        let index: LocationIndex = serde_json::from_value(json!({
            "version":"fixture","date":"fixture","source":"fixture","sourceSha256":"fixture","license":"CC0-1.0",
            "organizations":organizations
        }))
        .expect("valid location fixture");
        let mut workspace = Workspace::default().replace(Selection {
            files: vec![SuppliedFile {
                path: "project.json".into(),
                content: "{}".into(),
            }],
            skipped: 0,
        });
        workspace.validations.insert(
            "project.json".into(),
            json!({"valid":true,"value":{"title":"Large project","meta":{"identifier":"large-project","organizations":ror_organizations(&ids)}}}),
        );
        let rows = markers(&workspace, &index);
        assert_eq!(rows.len(), 1_201);
        assert!(rows.iter().all(|row| row.project_ids.contains("large-project")));
        assert!(rows.iter().all(|row| row.resolved));
    }
    #[test]
    fn test_local_join_deduplicates_and_preserves_unresolved_locationless_records() {
        let mut workspace = Workspace::default().replace(Selection {
            files: vec![SuppliedFile {
                path: "sample.json".into(),
                content: "{}".into(),
            }],
            skipped: 0,
        });
        workspace.validations.insert("sample.json".into(), json!({"valid":true,"value":{"meta":{"organizations":ror_organizations(&["01qz5mb56","https://ror.org/01qz5mb56","http://ror.org/01qz5mb56","invalid","https://ror.org/04aj4c181","https://ror.org/05bnh6r87"])}}}));
        let index: LocationIndex = serde_json::from_value(json!({"version":"fixture","date":"fixture","source":"fixture","sourceSha256":"fixture","license":"CC0-1.0","organizations":{
            "https://ror.org/01qz5mb56":{"name":"Example","locations":[{"country":"US","latitude":91,"longitude":0},{"country":"US","latitude":35,"longitude":-84}]},
            "https://ror.org/04aj4c181":{"name":"Locationless","locations":[]}
        }})).unwrap();
        let rows = markers(&workspace, &index);
        assert_eq!(
            referenced_identifiers(&workspace, &BTreeSet::new()),
            rows.iter().map(|marker| marker.id.clone()).collect()
        );
        let first = rows.iter().find(|marker| marker.id.ends_with("01qz5mb56")).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(first.id, "https://ror.org/01qz5mb56");
        assert!(first.resolved);
        assert_eq!(first.references, 3);
        assert_eq!(first.location.as_ref().unwrap().latitude, 35.0);
        assert_eq!(first.activities.len(), 1);
        assert!(rows.iter().any(|marker| marker.resolved && marker.location.is_none()));
        assert!(rows.iter().any(|marker| !marker.resolved));
        assert!(markers(&Workspace::default(), &index).is_empty());
        let pins = BTreeSet::from([
            "01qz5mb56".into(),
            "http://ror.org/01qz5mb56".into(),
            "https://ror.org/04aj4c181".into(),
            "https://ror.org/05bnh6r87".into(),
            "https://ror.org/01qz5mb56xxx".into(),
            "not-a-ror".into(),
        ]);
        let standalone = markers_with_identifiers(&Workspace::default(), &index, &pins);
        assert_eq!(
            referenced_identifiers(&Workspace::default(), &pins),
            standalone.iter().map(|marker| marker.id.clone()).collect()
        );
        assert_eq!(standalone.len(), 3);
        assert!(standalone.iter().all(|marker| marker.references == 0 && marker.activities.is_empty()));
        assert_eq!(standalone.iter().filter(|marker| marker.location.is_some()).count(), 1);
        assert!(standalone.iter().any(|marker| marker.resolved && marker.location.is_none()));
        assert!(standalone.iter().any(|marker| !marker.resolved && marker.location.is_none()));
        assert_eq!(markers_with_identifiers(&workspace, &index, &pins), rows);
        assert_eq!(canonical_ror(" 01qz5mb56 "), Some("https://ror.org/01qz5mb56".into()));
        assert_eq!(canonical_ror("https://ror.org/01qz5mb56xxx"), None);
    }
    #[test]
    fn test_campaign_sites_read_single_coverage_and_subject_objects() {
        let workspace = site_workspace(&[(
            "field data/index.json",
            true,
            json!({"title":"Survey","meta":{
                "keywords":{"subject":"DJI Matrice 350 RTK","subjectScheme":"ACORN model","valueUri":"acorn:drone/dji-matrice-350-rtk"},
                "spatial":{"id":"geo:36.03,-84.16","place":[{"text":"Ridge"}]}
            }}),
        )]);
        let found = CampaignSites::from(&workspace);
        let site = found.sites.first().expect("one site");
        assert_eq!(site.id, "site:field data/index.json#0");
        assert_eq!((site.latitude, site.longitude), (36.03, -84.16));
        assert_eq!(site.model.as_deref(), Some("acorn:drone/dji-matrice-350-rtk"));
        assert_eq!(found.sites.len(), 1);
    }
    #[test]
    fn test_map_payload_bounds_place_text() {
        let long = "\u{1f3d4}".repeat(1200);
        let workspace = site_workspace(&[(
            "index.json",
            true,
            json!({"title":"Survey","meta":{"spatial":[{"id":"geo:1,2","place":[{"text":long}]}]}}),
        )]);
        let sites = CampaignSites::from(&workspace).sites;
        assert_eq!(
            sites.first().and_then(|site| site.place.as_ref()),
            Some(&long),
            "the table keeps the full text"
        );
        let payload = map_payload(&[], &[], &sites, None);
        let place = payload.pointer("/sites/0/place").and_then(|place| place.as_str()).expect("place");
        assert_eq!(place.encode_utf16().count(), 1000);
    }
    #[test]
    fn test_map_payload_carries_sites_beside_unchanged_markers() {
        let workspace = site_workspace(&[(
            "campaign.json",
            true,
            json!({"title":"Survey","meta":{"identifier":"survey","organizations":ror_organizations(&["01qz5mb56"]),"keywords":[{"subjectScheme":"ACORN model","valueUri":"acorn:drone/dji-matrice-350-rtk"}],"spatial":[{"id":"geo:35.9312,-84.3101","place":[{"text":"Oak Ridge test site"}]}]}}),
        )]);
        let index: LocationIndex = serde_json::from_value(json!({
            "version":"fixture","date":"fixture","source":"fixture","sourceSha256":"fixture","license":"CC0-1.0",
            "organizations":{"https://ror.org/01qz5mb56":{"name":"Oak Ridge National Laboratory","locations":[{"country":"United States","latitude":35.93,"longitude":-84.31}]}}
        }))
        .expect("valid location fixture");
        let rows = markers(&workspace, &index);
        let catalog = ResearchIndex::from(&workspace);
        let sites = CampaignSites::from(&workspace).sites;
        let without = map_payload(&rows, &catalog.projects, &[], None);
        let with = map_payload(&rows, &catalog.projects, &sites, None);
        assert_eq!(with.get("markers"), without.get("markers"));
        assert_eq!(without.get("sites"), Some(&json!([])));
        assert_eq!(
            with.get("sites"),
            Some(
                &json!([{"id":"site:campaign.json#0","title":"Survey","latitude":35.9312,"longitude":-84.3101,"place":"Oak Ridge test site","model":"acorn:drone/dji-matrice-350-rtk"}])
            )
        );
    }
    #[test]
    fn test_maximum_bucket_projects_and_map_payload_stay_bounded_after_restore_and_replacement() {
        let source = read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/geospatial/ror-locations.json")).expect("bundled local manifest");
        let mut manifest: serde_json::Value = serde_json::from_str(&source).expect("valid local manifest");
        let names = manifest.get("shards").and_then(serde_json::Value::as_array).expect("shard names");
        let organizations = names.iter().take(2).fold(BTreeMap::new(), |mut organizations, prefix| {
            let path = format!(
                "{}/assets/geospatial/ror-shards/{}.json",
                env!("CARGO_MANIFEST_DIR"),
                prefix.as_str().expect("prefix")
            );
            let source = read_to_string(path).expect("bundled local shard");
            let shard: BTreeMap<String, serde_json::Value> = serde_json::from_str(&source).expect("valid local shard");
            organizations.extend(shard);
            organizations
        });
        manifest.as_object_mut().expect("manifest object").insert(
            "organizations".into(),
            serde_json::to_value(organizations).expect("serialize organizations"),
        );
        let mut index: LocationIndex = serde_json::from_value(manifest).expect("valid selected index");
        let ids = index
            .organizations
            .iter()
            .filter(|(id, organization)| canonical_ror(id).is_some() && !organization.locations.is_empty())
            .take(1_000)
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>();
        assert_eq!(ids.len(), 1_000);
        index.organizations.retain(|id, _| ids.binary_search(id).is_ok());
        let files = (0..500)
            .map(|number| SuppliedFile {
                path: format!("activity-{number:03}.json"),
                content: "{}".into(),
            })
            .collect();
        let mut workspace = Workspace::default().replace(Selection { files, skipped: 0 });
        for (number, [first, second]) in ids.as_chunks::<2>().0.iter().enumerate() {
            workspace.validations.insert(
                format!("activity-{number:03}.json"),
                json!({"valid":true,"value":{
                    "title":format!("Project {number:03}"),
                    "meta":{"identifier":format!("project-{number:03}"),"organizations":ror_organizations(&[first,second])}
                }}),
            );
        }
        let started = Instant::now();
        let rows = markers(&workspace, &index);
        let catalog = ResearchIndex::from(&workspace);
        let payload = map_payload(&rows, &catalog.projects, &[], rows.first().map(|row| row.id.as_str()));
        let elapsed = started.elapsed();
        let encoded = payload.to_string();
        eprintln!(
            "DRN-03: 500 files, 500 projects, 1000 markers: join + payload {elapsed:?}; payload {} bytes",
            encoded.len()
        );
        assert_eq!(catalog.projects.len(), 500);
        assert_eq!(rows.len(), 1_000);
        assert!(rows.iter().all(|row| row.project_ids.len() == 1 && row.location.is_some()));
        assert!(
            encoded.len() < 1_000_000,
            "map payload must stay below one megabyte for this maximum bucket"
        );
        assert!(encoded.contains("\"version\":1"));
        assert!(!encoded.contains("\"activities\""), "map payload must not copy activity paths");
        let restored = serde_json::from_str::<Workspace>(&serde_json::to_string(&workspace).expect("serialize workspace"))
            .expect("deserialize workspace")
            .restored()
            .expect("bounded restored workspace");
        assert_eq!(markers(&restored, &index), rows);
        let replaced = restored.replace(Selection {
            files: vec![SuppliedFile {
                path: "new.json".into(),
                content: "{}".into(),
            }],
            skipped: 0,
        });
        assert!(markers(&replaced, &index).is_empty());
        assert!(ResearchIndex::from(&replaced).projects.is_empty());
    }
    #[test]
    fn test_project_memberships_share_organizations_without_duplicate_locations() {
        let files = [
            "alpha/first.json",
            "alpha/second.json",
            "beta/index.json",
            "gamma/no-id.json",
            "invalid.json",
        ]
        .into_iter()
        .map(|path| SuppliedFile {
            path: path.into(),
            content: "{}".into(),
        })
        .collect();
        let mut workspace = Workspace::default().replace(Selection { files, skipped: 0 });
        workspace.validations.insert(
            "alpha/first.json".into(),
            json!({"valid":true,"value":{"title":"Alpha","meta":{"identifier":"project-alpha","organizations":ror_organizations(&["01qz5mb56","04aj4c181"])}}}),
        );
        workspace.validations.insert(
            "alpha/second.json".into(),
            json!({"valid":true,"value":{"title":"Alpha part two","meta":{"identifier":"project-alpha","organizations":ror_organizations(&["01qz5mb56"])}}}),
        );
        workspace.validations.insert(
            "beta/index.json".into(),
            json!({"valid":true,"value":{"title":"Beta","meta":{"identifier":"project-beta","organizations":ror_organizations(&["01qz5mb56"])}}}),
        );
        workspace.validations.insert(
            "gamma/no-id.json".into(),
            json!({"valid":true,"value":{"title":"Gamma","meta":{"organizations":ror_organizations(&["05bnh6r87"])}}}),
        );
        workspace.validations.insert(
            "invalid.json".into(),
            json!({"valid":false,"value":{"meta":{"organizations":ror_organizations(&["01qz5mb56"])}}}),
        );
        let index: LocationIndex = serde_json::from_value(
            json!({"version":"fixture","date":"fixture","source":"fixture","sourceSha256":"fixture","license":"CC0-1.0","organizations":{
                "https://ror.org/01qz5mb56":{"name":"Shared","locations":[{"country":"US","latitude":35,"longitude":-84}]},
                "https://ror.org/04aj4c181":{"name":"Locationless","locations":[]}
            }}),
        )
        .expect("valid location fixture");
        let rows = markers(&workspace, &index);
        let shared = rows.iter().find(|marker| marker.id.ends_with("01qz5mb56")).expect("shared organization");
        let locationless = rows
            .iter()
            .find(|marker| marker.id.ends_with("04aj4c181"))
            .expect("locationless organization");
        let unresolved = rows
            .iter()
            .find(|marker| marker.id.ends_with("05bnh6r87"))
            .expect("unresolved organization");
        assert_eq!(rows.len(), 3);
        assert_eq!(shared.references, 3);
        assert_eq!(shared.activities.len(), 3);
        assert_eq!(shared.project_ids, BTreeSet::from(["project-alpha".into(), "project-beta".into()]));
        assert_eq!(locationless.project_ids, BTreeSet::from(["project-alpha".into()]));
        assert!(locationless.location.is_none());
        assert_eq!(unresolved.project_ids, BTreeSet::from(["gamma/no-id.json".into()]));
        assert!(!unresolved.resolved);
    }
}
mod media_tests {
    use acorn_web::media::{DroneModel, DroneRenders};
    use acorn_web::session::{Selection, SuppliedFile, Workspace};
    use data_encoding::BASE64;
    use serde_json::{json, Value};

    const RECORD: &str = "flight/index.json";
    fn drone_manifest() -> Value {
        let image =
            |view: &str, path: String, size: u32| json!({"view":view,"path":path,"sha256":"a".repeat(64),"bytes":5,"width":size,"height":size});
        let images = |name: &str, front: &str| {
            json!([
                image("small", format!("drones/previews/{name}-small.png.bin"), 220),
                image("small-top", format!("drones/previews/{name}-small-top.png.bin"), 220),
                image("front", front.to_string(), 760),
                image("top", format!("drones/previews/{name}-top.png.bin"), 760)
            ])
        };
        json!({"version":1,"models":[
            {"id":"drone/alpha","label":"Alpha","path":"drones/alpha.glb","pedestal":true,"images":images("alpha", "drones/previews/alpha-front.png.bin")},
            {"id":"drone/bravo","label":"Bravo","path":"drones/bravo.glb","pedestal":true,"images":images("bravo", "drones/previews/bravo-front.png.bin")},
            {"id":"drone/partial","label":"Partial","path":"drones/partial.glb","pedestal":true,"images":[image("small", "drones/previews/partial-small.png.bin".to_string(), 220)]},
            {"id":"drone/unsafe","label":"Unsafe","path":"drones/unsafe.glb","pedestal":true,"images":images("unsafe", "../secrets.png.bin")}
        ]})
    }
    fn drone_workspace(record: &str, extra: &[(&str, &str)]) -> Workspace {
        let files = core::iter::once((RECORD, record))
            .chain(extra.iter().copied())
            .map(|(path, content)| SuppliedFile {
                path: path.into(),
                content: content.into(),
            })
            .collect();
        let mut workspace = Workspace::default().replace(Selection { files, skipped: 0 });
        let value = serde_json::from_str::<Value>(record).expect("record JSON");
        workspace.validations.insert(RECORD.into(), json!({"valid":true,"value":value}));
        workspace
    }
    fn png() -> String {
        format!(
            "data:image/png;base64,{}",
            BASE64.encode(include_bytes!("../../assets/models/previews/drone-dji-matrice-350-rtk-small.png"))
        )
    }
    fn alpha() -> DroneModel {
        DroneRenders::from_manifest(&drone_manifest())
            .expect("manifest")
            .models
            .into_iter()
            .next()
            .expect("alpha")
    }
    fn record_media(workspace: &Workspace) -> Vec<Value> {
        let content = workspace
            .files
            .iter()
            .find(|file| file.path == RECORD)
            .map(|file| file.content.to_string())
            .unwrap_or_default();
        let value = serde_json::from_str::<Value>(&content).expect("edited record JSON");
        value.pointer("/meta/media").and_then(Value::as_array).cloned().unwrap_or_default()
    }

    #[test]
    fn test_absolute_media_reference_uses_loaded_file() {
        let workspace = Workspace {
            files: vec![SuppliedFile {
                path: "gold/banner.png".into(),
                content: "data:image/png;base64,cover".into(),
            }],
            ..Workspace::default()
        };
        let value =
            json!({"meta":{"media":[{"caption":"Banner","contentUrl":"https://raw.githubusercontent.com/example/bucket/main/gold/banner.png"}]}});
        let slides = workspace.slides("gold/index.json", &value);
        assert_eq!(slides.first().map(|slide| slide.src()), Some("data:image/png;base64,cover"));
    }
    #[test]
    fn test_absolute_svg_reference_resolves_loaded_path() {
        let workspace = Workspace {
            files: vec![SuppliedFile {
                path: "gold/banner.svg".into(),
                content: "<svg/>".into(),
            }],
            ..Workspace::default()
        };
        let value = json!({"meta":{"media":[{"caption":"Gold project banner","contentUrl":"https://raw.githubusercontent.com/jhwohlgemuth/bucket/main/gold/banner.svg"}]}});
        let slides = workspace.slides("gold/index.json", &value);
        assert_eq!(slides.first().map(|slide| slide.src()), Some("data:image/svg+xml;base64,PHN2Zy8+"));
    }
    #[test]
    fn test_drone_model_names_validated_drone_records() {
        let drone = r#"{"title":"Flight","meta":{"keywords":[{"subject":"Ecology","subjectScheme":"Keywords"},{"subject":"Alpha","subjectScheme":"ACORN model","valueUri":"acorn:drone/alpha"}]}}"#;
        assert_eq!(drone_workspace(drone, &[]).drone_models(RECORD), ["drone/alpha"]);
        let mut invalid = drone_workspace(drone, &[]);
        invalid.validations.insert(
            RECORD.into(),
            json!({"valid":false,"value":serde_json::from_str::<Value>(drone).expect("JSON")}),
        );
        assert_eq!(invalid.drone_models(RECORD), Vec::<String>::new(), "an invalid record offers no picker");
        let keyword = r#"{"title":"Flight","meta":{"keywords":[{"subject":"Alpha","subjectScheme":"Keywords","valueUri":"acorn:drone/alpha"}]}}"#;
        assert_eq!(drone_workspace(keyword, &[]).drone_models(RECORD), Vec::<String>::new());
        let malformed = r#"{"title":"Flight","meta":{"keywords":[{"subject":"Alpha","subjectScheme":"ACORN model","valueUri":"acorn:Drone/X"}]}}"#;
        assert_eq!(drone_workspace(malformed, &[]).drone_models(RECORD), Vec::<String>::new());
        assert_eq!(drone_workspace(drone, &[]).drone_models("missing/index.json"), Vec::<String>::new());
    }
    #[test]
    fn test_drone_renders_keep_complete_safe_models_with_the_own_aircraft_first() {
        let renders = DroneRenders::from_manifest(&drone_manifest()).expect("manifest");
        let ids = |own: &[&str]| {
            renders
                .ordered(&own.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>())
                .into_iter()
                .map(|model| model.id.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&[]), ["drone/alpha", "drone/bravo"], "partial and unsafe entries are left out");
        assert_eq!(ids(&["drone/bravo"]), ["drone/bravo", "drone/alpha"]);
        assert_eq!(ids(&["drone/missing"]), ["drone/alpha", "drone/bravo"]);
        assert!(DroneRenders::from_manifest(&json!({"version":2,"models":[]})).is_err());
        assert!(DroneRenders::from_manifest(&json!(null)).is_err());
        let model = alpha();
        assert_eq!(model.file_name("front"), "acorn-render-alpha-front.png");
        let thumbnail = |view: &str| model.thumbnail(view).map(|image| image.path.clone()).unwrap_or_default();
        assert_eq!(thumbnail("front"), "drones/previews/alpha-small.png.bin");
        assert_eq!(thumbnail("top"), "drones/previews/alpha-small-top.png.bin");
        assert_eq!(model.caption("top"), "Illustrative render of the Alpha, top view");
        let long = DroneModel {
            label: "L".repeat(200),
            ..model
        };
        assert_eq!(long.caption("front").chars().count(), 100);
    }
    #[test]
    fn test_drone_models_list_every_aircraft_once_in_record_order() {
        let fleet = r#"{"title":"Flight","meta":{"keywords":[{"subjectScheme":"ACORN model","valueUri":"acorn:drone/bravo"},{"subjectScheme":"ACORN model","valueUri":"acorn:drone/alpha"},{"subjectScheme":"ACORN model","valueUri":"acorn:drone/bravo"}]}}"#;
        let own = drone_workspace(fleet, &[]).drone_models(RECORD);
        assert_eq!(own, ["drone/bravo", "drone/alpha"]);
        let renders = DroneRenders::from_manifest(&drone_manifest()).expect("manifest");
        assert_eq!(
            renders.ordered(&own).into_iter().map(|model| model.id.as_str()).collect::<Vec<_>>(),
            ["drone/bravo", "drone/alpha"]
        );
    }
    #[test]
    fn test_with_drone_renders_stores_several_drones_and_replaces_them_together() {
        let workspace = drone_workspace("{\"title\":\"Flight\"}", &[("flight/00.svg", "<svg/>")]);
        let models = DroneRenders::from_manifest(&drone_manifest()).expect("manifest").models;
        let fleet = models.into_iter().map(|model| (model, png())).collect::<Vec<_>>();
        let urls = |workspace: &Workspace| {
            record_media(workspace)
                .iter()
                .filter_map(|item| item.get("contentUrl").and_then(Value::as_str).map(str::to_owned))
                .collect::<Vec<_>>()
        };
        let both = workspace.with_drone_renders(RECORD, "front", &fleet).expect("both stored");
        assert_eq!(urls(&both), ["acorn-render-alpha-front.png", "acorn-render-bravo-front.png", "00.svg"]);
        let one = both.with_drone_renders(RECORD, "front", &[(alpha(), png())]).expect("one kept");
        assert_eq!(urls(&one), ["acorn-render-alpha-front.png", "00.svg"]);
        let paths = one.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>();
        assert_eq!(paths, ["flight/00.svg", "flight/acorn-render-alpha-front.png", RECORD]);
        assert!(
            workspace.with_drone_renders(RECORD, "front", &[]).is_err(),
            "at least one drone is needed"
        );
    }
    #[test]
    fn test_with_drone_render_keeps_folder_images_visible() {
        let record = "{\n  \"title\": \"Flight\"\n}\n";
        let workspace = drone_workspace(record, &[("flight/00.svg", "<svg/>")]);
        let next = workspace.with_drone_renders(RECORD, "top", &[(alpha(), png())]).expect("render stored");
        assert_eq!(
            record_media(&next),
            [
                json!({"caption":"Illustrative render of the Alpha, top view","contentUrl":"acorn-render-alpha-top.png","height":760,"width":760}),
                json!({"caption":"00.svg","contentUrl":"00.svg"})
            ]
        );
        let content = next
            .files
            .iter()
            .find(|file| file.path == RECORD)
            .map(|file| serde_json::from_str::<Value>(&file.content).expect("JSON"))
            .expect("record");
        let captions = next
            .slides(RECORD, &content)
            .iter()
            .map(|slide| slide.caption().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(captions, ["Illustrative render of the Alpha, top view", "00.svg"]);
    }
    #[test]
    fn test_with_drone_render_keeps_a_render_another_record_uses() {
        let record = "{\n  \"title\": \"Flight\"\n}\n";
        let shared = "flight/acorn-render-alpha-front.png";
        let workspace = drone_workspace(record, &[("flight/other.json", record)]);
        let both = workspace
            .with_drone_renders(RECORD, "front", &[(alpha(), png())])
            .and_then(|next| next.with_drone_renders("flight/other.json", "front", &[(alpha(), png())]))
            .expect("render stored for both records");
        let has = |workspace: &Workspace| workspace.files.iter().any(|file| file.path == shared);
        let one = both
            .with_drone_renders(RECORD, "top", &[(alpha(), png())])
            .expect("first record switched");
        assert!(has(&one), "the other record still shows the front render");
        let none = one
            .with_drone_renders("flight/other.json", "top", &[(alpha(), png())])
            .expect("second record switched");
        assert!(!has(&none), "the last record to leave the render removes it");
    }
    #[test]
    fn test_with_drone_render_puts_the_render_first_and_replaces_an_earlier_choice() {
        let record = "{\n  \"title\": \"Flight\",\n  \"meta\": {\n    \"media\": [{\"caption\": \"Template art\", \"contentUrl\": \"00.svg\"}]\n  },\n  \"zeta\": 1\n}\n";
        let workspace = drone_workspace(record, &[("flight/00.svg", "<svg/>")]);
        let front = workspace.with_drone_renders(RECORD, "front", &[(alpha(), png())]).expect("render stored");
        let media = record_media(&front);
        assert_eq!(
            media.first(),
            Some(
                &json!({"caption":"Illustrative render of the Alpha, front view","contentUrl":"acorn-render-alpha-front.png","height":760,"width":760})
            )
        );
        assert_eq!(media.get(1).and_then(|item| item.get("contentUrl")), Some(&json!("00.svg")));
        assert_eq!(media.len(), 2);
        let content = front
            .files
            .iter()
            .find(|file| file.path == RECORD)
            .map(|file| file.content.to_string())
            .unwrap_or_default();
        assert!(
            content.starts_with("{\n  \"title\": \"Flight\",\n  \"meta\": {"),
            "the rest of the record keeps its formatting: {content}"
        );
        assert!(content.find("\"zeta\"") > content.find("\"media\""), "key order is kept");
        assert!(front
            .files
            .iter()
            .any(|file| file.path == "flight/acorn-render-alpha-front.png" && *file.content == *png()));
        assert!(!front.validations.contains_key(RECORD), "the edited record must be validated again");
        let top = front
            .with_drone_renders(RECORD, "top", &[(alpha(), png())])
            .expect("second render stored");
        let paths = top.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>();
        assert_eq!(paths, ["flight/00.svg", "flight/acorn-render-alpha-top.png", RECORD]);
        let media = record_media(&top);
        assert_eq!(
            media
                .iter()
                .filter_map(|item| item.get("contentUrl").and_then(Value::as_str))
                .collect::<Vec<_>>(),
            ["acorn-render-alpha-top.png", "00.svg"]
        );
    }
    #[test]
    fn test_with_drone_render_edits_only_the_media_of_a_yaml_record() {
        let path = "flight/index.yaml";
        let before = "# Our record\nmeta:\n  status: active # kept\n  media:\n  - caption: Ours\n    contentUrl: ours.png\n\n  # People\n  keywords:\n  - river\ntitle: Flight\n";
        let added = |content: &str| {
            let chosen = drone_workspace("{}", &[(path, content)]).with_drone_renders(path, "front", &[(alpha(), png())]);
            let next = chosen.expect("a YAML record takes a render");
            let text = next.files.iter().find(|file| file.path == path).map(|file| file.content.to_string());
            text.expect("record")
        };
        let after = added(before);
        let (head, tail) = after.split_once("  media:\n").expect("media stays in place");
        assert_eq!(head, "# Our record\nmeta:\n  status: active # kept\n");
        assert!(tail.ends_with("\n\n  # People\n  keywords:\n  - river\ntitle: Flight\n"), "{after}");
        let urls = |text: &str| {
            let record = acorn_web::session::document(path, text).expect("YAML");
            let media = record.pointer("/meta/media").and_then(Value::as_array).cloned().unwrap_or_default();
            media
                .iter()
                .map(|item| item["contentUrl"].as_str().unwrap_or_default().to_owned())
                .collect::<Vec<_>>()
        };
        let render = alpha().file_name("front");
        assert_eq!(urls(&after), [render.clone(), "ours.png".into()]);
        assert_eq!(added(&after), after, "choosing again replaces the render");
        assert_eq!(added(&before.replace('\n', "\r\n")), after.replace('\n', "\r\n"), "line endings stay");
        for other in [
            "title: Flight\n",
            "meta:\n    status: active\ntitle: Flight\n",
            "meta: {status: active}\ntitle: Flight\n",
        ] {
            let text = added(other);
            assert_eq!(urls(&text), core::slice::from_ref(&render), "{text}");
            let title = acorn_web::session::document(path, &text).and_then(|record| record.get("title").cloned());
            assert_eq!(title, Some(json!("Flight")));
        }
    }
    #[test]
    fn test_with_drone_render_refuses_and_leaves_the_workspace_unchanged() {
        let record = "{\"title\":\"Flight\"}";
        let workspace = drone_workspace(record, &[]);
        assert!(workspace
            .with_drone_renders(RECORD, "front", &[(alpha(), "data:image/svg+xml;base64,PHN2Zy8+".into())])
            .is_err());
        assert!(workspace.with_drone_renders(RECORD, "rear", &[(alpha(), png())]).is_err());
        assert!(workspace.with_drone_renders("missing/index.json", "front", &[(alpha(), png())]).is_err());
        let other = drone_workspace(record, &[("flight/index.md", "# Flight\n"), ("flight/list.yaml", "- Flight\n")]);
        for path in ["flight/index.md", "flight/list.yaml"] {
            let refused = other.with_drone_renders(path, "front", &[(alpha(), png())]);
            assert!(refused.is_err(), "only JSON and YAML records are edited: {path}");
        }
    }
    #[test]
    fn test_project_slides_keep_explicit_missing_references() {
        let workspace = Workspace {
            files: vec![SuppliedFile {
                path: "with-image/cover.png".into(),
                content: "data:image/png;base64,cover".into(),
            }],
            validations: [
                (
                    "missing/index.json".into(),
                    json!({"value":{"meta":{"media":[{"contentUrl":"missing.png","caption":"Missing cover"}]}}}),
                ),
                ("with-image/index.json".into(), json!({"value":{}})),
            ]
            .into(),
            ..Workspace::default()
        };
        let paths = vec!["missing/index.json".into(), "with-image/index.json".into()];
        let slides = workspace.project_slides(&paths);
        assert_eq!(slides.len(), 2);
        assert_eq!(slides.first().map(|slide| slide.caption()), Some("Missing cover"));
        assert_eq!(slides.get(1).map(|slide| slide.caption()), Some("cover.png"));
    }
    #[test]
    fn test_project_slides_skip_implicit_missing_images() {
        let workspace = Workspace {
            files: vec![SuppliedFile {
                path: "with-image/cover.png".into(),
                content: "data:image/png;base64,cover".into(),
            }],
            validations: [
                ("without-image/index.json".into(), json!({"value":{}})),
                ("with-image/index.json".into(), json!({"value":{}})),
            ]
            .into(),
            ..Workspace::default()
        };
        let paths = vec!["without-image/index.json".into(), "with-image/index.json".into()];
        let slides = workspace.project_slides(&paths);
        assert_eq!(slides.len(), 1);
        assert_eq!(slides.first().map(|slide| slide.caption()), Some("cover.png"));
    }
    #[test]
    fn test_project_slides_use_one_fallback_when_empty() {
        let workspace = Workspace {
            validations: [
                ("first/index.json".into(), json!({"value":{}})),
                ("second/index.json".into(), json!({"value":{}})),
            ]
            .into(),
            ..Workspace::default()
        };
        let paths = vec!["first/index.json".into(), "second/index.json".into()];
        let slides = workspace.project_slides(&paths);
        assert_eq!(slides.len(), 1);
        assert_eq!(slides.first().map(|slide| slide.caption()), Some("No image available"));
    }
    #[test]
    fn test_video_media_does_not_hide_sibling_image_or_create_missing_slide() {
        let workspace = Workspace {
            files: vec![SuppliedFile {
                path: "project/cover.png".into(),
                content: "data:image/png;base64,cover".into(),
            }],
            ..Workspace::default()
        };
        let value = json!({"meta":{"media":[{"contentUrl":"https://example.org/movie.mp4?poster=cover.png","description":"Field recording"}]}});
        let images = workspace.slides("project/index.json", &value);
        assert_eq!(images.len(), 1);
        assert_eq!(images.first().map(|slide| slide.caption()), Some("cover.png"));
        assert_eq!(images.first().map(|slide| slide.src()), Some("data:image/png;base64,cover"));
        let fallback = Workspace::default().slides("project/index.json", &value);
        assert_eq!(fallback.first().map(|slide| slide.caption()), Some("No image available"));
    }
    #[test]
    fn test_with_field_sets_one_field_and_keeps_the_rest_of_the_text() {
        let edited = |path: &str, content: &str| {
            let file = SuppliedFile {
                path: path.into(),
                content: content.into(),
            };
            file.with_field("aspect", &json!({"maturity": 4}))
        };
        let added = edited("a.jsonc", "{\n  // Kept\n  \"title\": \"One\"\n}\n").expect("edited record");
        assert!(added.contains("// Kept") && added.contains("\"title\": \"One\""), "{added}");
        assert_eq!(added.matches("aspect").count(), 1);
        let replaced = edited("a.json", r#"{"aspect": {"maturity": 1}, "title": "One"}"#).expect("edited record");
        assert_eq!(
            serde_json::from_str::<Value>(&replaced).expect("record JSON"),
            json!({"aspect": {"maturity": 4}, "title": "One"})
        );
        assert_eq!(edited("a.json", "[1]"), None);
        assert_eq!(edited("a.md", "{}"), None);
    }
}
mod research_graph_tests {
    use crate::research_graph::{
        analysis_request, analysis_view, diagram, entity_href, keywords, metric_spectrum, pid_href, points, project, visible,
    };
    use acorn_core::graph_analysis::GraphMetrics;
    use acorn_schema::standard::rads::graph::{GraphEdge, GraphEdgeKind, GraphNode, GraphNodeKind, ResearchGraph};
    use acorn_web::util::constants::graph::{DIAGRAM_EDGE_LIMIT, DIAGRAM_NODE_LIMIT};
    use acorn_web::{
        search::SearchPattern,
        session::{SuppliedFile, Workspace},
    };
    use alloc::collections::BTreeMap;
    use serde_json::json;

    #[test]
    fn test_entity_links_require_a_supported_identifier() {
        assert_eq!(pid_href("10.1234/example"), Some("https://doi.org/10.1234/example".into()));
        assert_eq!(pid_href("javascript:alert(1)"), None);
    }
    #[test]
    fn test_focus_radius_follows_the_selected_relationship_type() {
        let nodes = ["a", "b", "c"]
            .into_iter()
            .map(|id| GraphNode {
                id: id.into(),
                kind: GraphNodeKind::Activity,
                label: id.into(),
                source: "sample".into(),
                path: "sample.json".into(),
            })
            .collect();
        let edges = [("a", "b", GraphEdgeKind::RelatesTo), ("b", "c", GraphEdgeKind::Credits)]
            .into_iter()
            .enumerate()
            .map(|(index, (source, target, kind))| GraphEdge {
                id: index.to_string(),
                kind,
                source: source.into(),
                target: target.into(),
                path: "sample.json".into(),
                field: "related".into(),
                relation_type: None,
            })
            .collect();
        let graph = ResearchGraph { nodes, edges };
        let pattern = SearchPattern::new("", false, false);
        assert_eq!(visible(&graph, &BTreeMap::new(), &pattern, "", "", Some("a"), 2).0.len(), 3);
        assert_eq!(visible(&graph, &BTreeMap::new(), &pattern, "", "relatesTo", Some("a"), 2).0.len(), 2);
    }
    #[test]
    fn test_graph_analysis_deduplicates_links_and_measures_bridge_nodes() {
        let nodes = ["a", "b", "c", "d"]
            .into_iter()
            .map(|id| GraphNode {
                id: id.into(),
                kind: GraphNodeKind::Activity,
                label: id.into(),
                source: "sample".into(),
                path: "sample.json".into(),
            })
            .collect();
        let edges = [("a", "b"), ("b", "c"), ("c", "a"), ("c", "d"), ("b", "a"), ("a", "a")]
            .into_iter()
            .enumerate()
            .map(|(index, (source, target))| GraphEdge {
                id: index.to_string(),
                kind: GraphEdgeKind::RelatesTo,
                source: source.into(),
                target: target.into(),
                path: "sample.json".into(),
                field: "related".into(),
                relation_type: None,
            })
            .collect();
        let graph = ResearchGraph { nodes, edges };
        let request = analysis_request(&graph);
        assert_eq!(request.nodes, 4);
        assert_eq!(request.edges.first(), Some(&(0, 1)));
        let analysis = analysis_view(&graph, request.analyze().expect("graph analysis"))
            .expect("analysis for this graph")
            .metrics;
        let a = analysis.get("a").expect("metrics for node a");
        let c = analysis.get("c").expect("metrics for node c");
        let d = analysis.get("d").expect("metrics for node d");
        assert!((a.clustering - 1.0).abs() < 1e-12);
        assert!((c.clustering - 1.0 / 3.0).abs() < 1e-12);
        assert_eq!(d.clustering, 0.0);
        assert!((a.degree - 2.0 / 3.0).abs() < 1e-12);
        assert_eq!(c.degree, 1.0);
        assert!((a.closeness - 0.75).abs() < 1e-12);
        assert_eq!(c.closeness, 1.0);
        assert_eq!(a.betweenness, 0.0);
        assert!((c.betweenness - 2.0 / 3.0).abs() < 1e-12);
        let smallest = metric_spectrum(&analysis, d.degree, |metrics| metrics.degree);
        let middle = metric_spectrum(&analysis, a.degree, |metrics| metrics.degree);
        let largest = metric_spectrum(&analysis, c.degree, |metrics| metrics.degree);
        assert!((smallest.min - 1.0 / 3.0).abs() < 1e-12);
        assert_eq!(largest.max, 1.0);
        assert_eq!(smallest.position, 0.0);
        assert!((middle.position - 50.0).abs() < 1e-12);
        assert_eq!(largest.position, 100.0);
        assert_eq!((smallest.edge(), middle.edge(), largest.edge()), ("min", "inside", "max"));
        let equal = BTreeMap::from([
            (
                "one".into(),
                GraphMetrics {
                    degree: 0.5,
                    ..GraphMetrics::default()
                },
            ),
            (
                "two".into(),
                GraphMetrics {
                    degree: 0.5,
                    ..GraphMetrics::default()
                },
            ),
        ]);
        let equal_spectrum = metric_spectrum(&equal, 0.5, |metrics| metrics.degree);
        assert_eq!((equal_spectrum.min, equal_spectrum.max, equal_spectrum.position), (0.5, 0.5, 50.0));
        assert_eq!(equal_spectrum.edge(), "inside", "equal scores mark the middle, not an end");
    }
    #[test]
    fn test_graph_diagram_respects_budget() {
        let nodes = (0..DIAGRAM_NODE_LIMIT)
            .map(|index| GraphNode {
                id: index.to_string(),
                kind: GraphNodeKind::Activity,
                label: index.to_string(),
                source: "sample".into(),
                path: "sample.json".into(),
            })
            .collect();
        let mut graph = ResearchGraph { nodes, edges: Vec::new() };
        assert!(analysis_view(&graph, analysis_request(&graph).analyze().expect("graph analysis")).is_ok());
        graph.nodes.push(GraphNode {
            id: "extra".into(),
            kind: GraphNodeKind::Activity,
            label: "extra".into(),
            source: "sample".into(),
            path: "sample.json".into(),
        });
        let (shown, links) = diagram(&graph.nodes.iter().collect::<Vec<_>>(), &[], Some("extra"));
        assert_eq!(shown.len(), DIAGRAM_NODE_LIMIT);
        assert!(shown.iter().any(|node| node.id == "extra"));
        assert!(links.is_empty());
        graph.nodes.pop();
        graph.edges = vec![
            GraphEdge {
                id: "edge".into(),
                kind: GraphEdgeKind::RelatesTo,
                source: "0".into(),
                target: "1".into(),
                path: "sample.json".into(),
                field: "related".into(),
                relation_type: None,
            };
            DIAGRAM_EDGE_LIMIT + 1
        ];
        let (shown, links) = diagram(&graph.nodes.iter().collect::<Vec<_>>(), &graph.edges.iter().collect::<Vec<_>>(), None);
        assert_eq!(links.len(), DIAGRAM_EDGE_LIMIT);
        assert!(links
            .iter()
            .all(|edge| shown.iter().any(|node| node.id == edge.source) && shown.iter().any(|node| node.id == edge.target)));
    }
    #[test]
    fn test_graph_diagram_seeds_widen_with_size() {
        let node = |index: usize| GraphNode {
            id: format!("n{index:04}"),
            kind: GraphNodeKind::Activity,
            label: index.to_string(),
            source: "sample".into(),
            path: "sample.json".into(),
        };
        let small: Vec<_> = (0..80).map(node).collect();
        let large: Vec<_> = (0..DIAGRAM_NODE_LIMIT).map(node).collect();
        let radius = |nodes: &[GraphNode]| {
            let seeds = points(&nodes.iter().collect::<Vec<_>>());
            assert_eq!(seeds.len(), nodes.len());
            seeds.values().map(|(x, y)| (x - 400.0).hypot(y - 400.0)).fold(0.0_f64, f64::max)
        };
        assert!((radius(&small) - 145.0).abs() < 1e-9, "small diagrams keep their original rings");
        let large_radius = radius(&large);
        let spacing = core::f64::consts::TAU * large_radius / DIAGRAM_NODE_LIMIT as f64;
        assert!(large_radius > 145.0 && spacing > 2.0, "large diagrams spread seeds over a wider ring");
    }
    #[test]
    fn test_graph_parameters_measure_reachable_paths() {
        let nodes = ["a", "b", "c", "d", "e"]
            .into_iter()
            .map(|id| GraphNode {
                id: id.into(),
                kind: GraphNodeKind::Activity,
                label: id.into(),
                source: "sample".into(),
                path: "sample.json".into(),
            })
            .collect();
        let edges = [("a", "b"), ("b", "c"), ("c", "d")]
            .into_iter()
            .enumerate()
            .map(|(index, (source, target))| GraphEdge {
                id: index.to_string(),
                kind: GraphEdgeKind::RelatesTo,
                source: source.into(),
                target: target.into(),
                path: "sample.json".into(),
                field: "related".into(),
                relation_type: None,
            })
            .collect();
        let graph = ResearchGraph { nodes, edges };
        let parameters = analysis_request(&graph).analyze().expect("graph analysis").parameters;
        assert_eq!(parameters.diameter, 3);
        assert_eq!(parameters.components, 2);
        assert!((parameters.average_shortest_path - 5.0 / 3.0).abs() < 1e-12);
        assert_eq!(parameters.average_clustering, 0.0);
        assert!((parameters.density - 0.3).abs() < 1e-12);
        let pattern = SearchPattern::new("", false, false);
        assert_eq!(visible(&graph, &BTreeMap::new(), &pattern, "", "", Some("a"), 3).0.len(), 4);
    }
    #[test]
    fn test_invalid_and_deleted_workspace_has_no_graph() {
        let workspace = Workspace {
            files: vec![SuppliedFile {
                path: "bad.json".into(),
                content: "{}".into(),
            }],
            validations: [("bad.json".into(), json!({"valid":false,"value":{}}))].into(),
            ..Workspace::default()
        };
        assert!(project(&workspace).expect("workspace graph projection").nodes.is_empty());
        assert!(project(&Workspace::default()).expect("empty workspace graph projection").nodes.is_empty());
    }
    #[test]
    fn test_validated_sample_projects_and_filters() {
        let sample = include_str!("../../assets/examples/publications.json");
        let mut value = serde_json::from_str::<serde_json::Value>(sample).expect("valid sample JSON");
        *value.pointer_mut("/meta/keywords").expect("sample keywords") = json!(["distinct-graph-keyword"]);
        let workspace = Workspace {
            files: vec![SuppliedFile {
                path: "publications.json".into(),
                content: sample.into(),
            }],
            validations: [("publications.json".into(), json!({"valid":true,"value":value}))].into(),
            ..Workspace::default()
        };
        let graph = project(&workspace).expect("workspace graph projection");
        let keyword_map = keywords(&workspace);
        assert!(graph.nodes.iter().any(|node| node.kind.as_ref() == "activity"));
        assert!(!graph.edges.is_empty());
        assert!(graph.nodes.len() <= DIAGRAM_NODE_LIMIT);
        let missing = SearchPattern::new("missing entity", false, false);
        let (nodes, edges) = visible(&graph, &keyword_map, &missing, "", "", None, 1);
        assert!(nodes.is_empty());
        assert!(edges.is_empty());
        let keyword = SearchPattern::new("distinct-graph-keyword", false, false);
        let (keyword_nodes, _) = visible(&graph, &keyword_map, &keyword, "", "", None, 1);
        assert_eq!(keyword_nodes.len(), 1);
        assert_eq!(keyword_nodes.first().map(|node| node.kind), Some(GraphNodeKind::Activity));
        let regex = SearchPattern::new("^distinct-graph-keyword$", true, false);
        assert_eq!(visible(&graph, &keyword_map, &regex, "", "", None, 1).0.len(), 1);
        let case_sensitive = SearchPattern::new("DISTINCT-GRAPH-KEYWORD", false, true);
        assert!(visible(&graph, &keyword_map, &case_sensitive, "", "", None, 1).0.is_empty());
        let invalid = SearchPattern::new("[", true, false);
        assert!(visible(&graph, &keyword_map, &invalid, "", "", None, 1).0.is_empty());
        let activity = graph
            .nodes
            .iter()
            .find(|node| node.kind.as_ref() == "activity")
            .expect("sample activity node");
        let project_node = graph
            .nodes
            .iter()
            .find(|node| node.kind == GraphNodeKind::Project)
            .expect("sample project node");
        assert!(entity_href(activity, &graph).is_some());
        assert_eq!(entity_href(project_node, &graph), None);
        let all = SearchPattern::new("", false, false);
        let (nearby, _) = visible(&graph, &keyword_map, &all, "", "", Some(&activity.id), 1);
        let (extended, _) = visible(&graph, &keyword_map, &all, "", "", Some(&activity.id), 2);
        assert!(extended.len() > nearby.len());
    }
}
mod search_tests {
    use acorn_web::search::{SearchOptions, SearchPattern};

    #[test]
    fn test_invalid_regex_reports_error() {
        assert!(SearchPattern::new("[", true, false).is_err());
    }
    #[test]
    fn test_literal_and_regex_case_modes() {
        let literal = SearchPattern::new("Gold banner", false, false).expect("literal query");
        assert!(literal.matches_terms("Gold project banner"));
        assert!(!literal.matches("Gold project banner"));
        let sensitive = SearchPattern::new("Gold", false, true).expect("literal query");
        assert!(!sensitive.matches("gold"));
        let regex = SearchPattern::new("Gold.*banner", true, true).expect("regex query");
        assert!(regex.matches("Gold project banner"));
        assert!(!regex.matches("gold project banner"));
    }
    #[test]
    fn test_options_combine_case_regex_and_whole_word() {
        let options = |case_sensitive, regex| SearchOptions {
            case_sensitive,
            regex,
            whole_word: true,
        };
        let literal = SearchPattern::with_options("gold", options(false, false)).expect("literal query");
        assert!(literal.matches("Gold banner"));
        assert!(literal.matches("old-gold"));
        assert!(!literal.matches("golden banner"));
        assert!(!literal.matches("gold_banner"));
        assert!(literal.matches_terms("banner of GOLD"));
        let sensitive = SearchPattern::with_options("Gold", options(true, false)).expect("literal query");
        assert!(!sensitive.matches("gold banner"));
        let regex = SearchPattern::with_options("Gold|Silver", options(true, true)).expect("regex query");
        assert!(regex.matches("Silver banner"));
        assert!(!regex.matches("Goldilocks"));
        assert!(!regex.matches("silver banner"));
        let everything = SearchPattern::with_options("", options(false, true)).expect("empty regex");
        assert!(everything.matches(""));
    }
}
mod session_tests {
    use acorn_web::session::*;
    use acorn_web::util::constants::session::{FILE_COUNT, FILE_LIMIT, TOTAL_LIMIT};
    use alloc::sync::Arc;
    use data_encoding::BASE64;
    use serde_json::{json, Value};

    fn file(path: &str, content: &str) -> SuppliedFile {
        SuppliedFile {
            path: path.into(),
            content: content.into(),
        }
    }

    #[test]
    fn test_activity_files_keep_yaml_records_that_were_validated() {
        let workspace = Workspace {
            validations: [("a/index.yaml".to_owned(), json!({"valid": true, "stale": true}))].into(),
            ..Workspace::default().replace(Selection {
                files: vec![
                    file("a/index.yaml", "title: Kept"),
                    file("b/index.yaml", "title: Never validated"),
                    file("c/index.json", "{}"),
                    file("c/notes.md", "# Notes"),
                    file("d/index.jsonc", "{}"),
                    file("d/settings.jsonc", "{}"),
                ],
                skipped: 0,
            })
        };
        let paths = workspace.activity_files().into_iter().map(|file| file.path).collect::<Vec<_>>();
        assert_eq!(paths, ["a/index.yaml", "c/index.json", "d/index.jsonc"]);
    }
    #[test]
    fn test_activity_json_converts_jsonc_and_yaml_and_keeps_other_text() {
        let commented = file("a/index.jsonc", "{\n  // Name\n  \"title\": \"Project\",\n}").activity_json();
        assert_eq!(commented.as_deref(), Some(r#"{"title":"Project"}"#));
        assert_eq!(file("a/index.jsonc", "{").activity_json(), None, "broken JSONC has no JSON");
        let converted = file("a/index.yaml", "title: Project").activity_json();
        assert_eq!(converted.as_deref(), Some(r#"{"title":"Project"}"#));
        assert_eq!(file("a/index.yaml", "title: [").activity_json(), None, "broken YAML has no JSON");
        assert_eq!(
            file("a/index.json", "{").activity_json().as_deref(),
            Some("{"),
            "JSON keeps its own errors"
        );
    }
    #[test]
    fn test_asset_references_count_their_bytes_and_must_match_the_file_kind() {
        let id = "0123456789abcdef0123456789abcdef";
        let png = file("cover.png", &format!("workspace-asset:image/png;2048;{id}"));
        let misnamed = file("cover.jpg", &format!("workspace-asset:image/png;10;{id}"));
        let pdf = file(".wiki/plan/_assets/brief.pdf", &format!("workspace-asset:application/pdf;4096;{id}"));
        assert_eq!(png.asset(), Some(("image/png", 2048)));
        assert_eq!(png.stored_size(), Some(2048));
        assert_eq!(misnamed.stored_size(), Some(10), "a reference declares the sniffed raster type");
        assert_eq!(pdf.stored_size(), Some(4096));
        let rejected = [
            file("cover.png", &format!("workspace-asset:application/pdf;10;{id}")),
            file("brief.pdf", &format!("workspace-asset:image/png;10;{id}")),
            file("cover.png", "workspace-asset:image/png;10;not-a-hash"),
            file("cover.png", &format!("workspace-asset:image/png;10;{}", id.to_uppercase())),
            file("cover.png", &format!("workspace-asset:image/png;{};{id}", 16 * 1024 * 1024 + 1)),
            file("cover.png", &format!("workspace-asset:image/png;10;{id};extra")),
        ];
        assert!(
            rejected.iter().all(|file| file.stored_size().is_none()),
            "malformed or mismatched references are rejected"
        );
        let workspace = Workspace::default().replace(Selection {
            files: vec![png.clone(), file("a.json", "{}")],
            skipped: 0,
        });
        assert_eq!(workspace.files.len(), 2);
        assert_eq!(workspace.bytes(), 2048 + 2, "a reference counts the bytes it stands for");
        assert_eq!(file("a.json", "{}").size(), 2);
        let text = format!("workspace-asset:image/png;{};{id}", usize::MAX);
        assert_eq!(
            file("notes.txt", &text).size(),
            text.len(),
            "text that looks like a reference counts as text"
        );
        let oversized = Workspace {
            files: vec![file("a.png", &text), file("b.png", &text)],
            ..Workspace::default()
        };
        assert_eq!(oversized.bytes(), usize::MAX, "declared sizes saturate instead of wrapping");
    }
    #[test]
    fn test_copy_path_keeps_a_project_in_portfolio() {
        assert_eq!(file("a/index.yml", "").copy_path("reviewed-copy"), "reviewed-copy/index.yaml");
        assert_eq!(file("a/rad.json", "").copy_path("reviewed-copy"), "reviewed-copy.json");
    }
    #[test]
    fn test_current_drafts_are_those_of_unchanged_files() {
        let workspace = Workspace::default().replace(Selection {
            files: vec![file("a.json", "{}"), file("b.json", "[]")],
            skipped: 0,
        });
        let draft = |path: &str, original: &str| (path.to_owned(), (original.to_owned(), "edited".to_owned()));
        let drafts = [draft("a.json", "{}"), draft("b.json", "{}"), draft("gone.json", "{}")].into();
        assert_eq!(workspace.current_drafts(&drafts), [draft("a.json", "{}")].into());
    }
    #[test]
    fn test_document_parses_yaml_by_path_and_json_otherwise() {
        assert_eq!(
            document(
                "a/index.yaml",
                "title: Project
"
            ),
            Some(json!({"title": "Project"}))
        );
        assert_eq!(
            document(
                "a/index.yml",
                "title: Project
"
            ),
            Some(json!({"title": "Project"}))
        );
        assert_eq!(document("a/index.json", "{\"title\":\"Project\"}"), Some(json!({"title": "Project"})));
        assert_eq!(document("a/index.jsonld", "{\"title\":\"Project\"}"), Some(json!({"title": "Project"})));
        assert_eq!(
            document(
                "a/index.json",
                "title: Project
"
            ),
            None
        );
        assert_eq!(
            document(
                "a/index.yaml",
                "title: [unclosed
"
            ),
            None
        );
    }
    #[test]
    fn test_failed_selection_preserves_content_and_validation() {
        let original = Workspace::default().replace(Selection {
            files: vec![file("ok.json", "{}")],
            skipped: 0,
        });
        let next = original.replace(Selection {
            files: vec![file("../bad.json", "bad")],
            skipped: 2,
        });
        assert_eq!(next.files, original.files);
        assert_eq!(next.selected, original.selected);
        assert_eq!(next.skipped, 3);
    }
    #[test]
    fn test_format_workspace_extensions_survive_restore() {
        let files = [
            "CITATION.cff",
            "record.jsonc",
            "record.jsonld",
            "record.rdf",
            "record.toml",
            "record.ttl",
            "record.zonf",
        ]
        .into_iter()
        .map(|path| file(path, "metadata"))
        .collect();
        let workspace = Workspace::default().replace(Selection { files, skipped: 0 });
        assert_eq!(workspace.files.len(), 7);
        assert_eq!(workspace.skipped, 0);
        assert_eq!(workspace.clone().restored(), Some(workspace));
        assert!(!valid_path("record.ron"));
    }
    #[test]
    fn test_identifier_labels_deduplicate_values_across_fields_and_activities() {
        let files = [file("a.json", "{}"), file("b.json", "{}")];
        let values = [
            json!({"meta":{"pid":"https://doi.org/10.1234/a","contributors":[{"identifiers":[{"value":"https://orcid.org/0000-0000-0000-0001","scheme":"ORCID"},{"value":"https://isni.org/isni/000000012146438X","schemeUri":"https://isni.org"}]}],"organizations":[{"identifiers":[{"value":"https://ror.org/01qz5mb56","scheme":"ROR"}]}]}}),
            json!({"meta":{"pid":"10.1234/b","raid":"https://raid.org.au/10.25917/example","contributors":[{"identifiers":[{"value":"https://orcid.org/0000-0000-0000-0001","scheme":"orcid"}]}],"organizations":[{"identifiers":[{"value":"https://ror.org/01qz5mb56"}]}]}}),
        ];
        let records = files.iter().zip(values.iter()).collect::<Vec<_>>();
        let counts = distribution(identifier_labels(&records));
        assert_eq!(
            counts,
            [("DOI", 2), ("ISNI", 1), ("ORCID", 1), ("RAiD", 1), ("ROR", 1)]
                .into_iter()
                .map(|(label, count)| (label.to_owned(), count))
                .collect()
        );
        assert_eq!(counts.values().sum::<usize>(), identifiers(&records).len());
        let first_record = records.iter().take(1).copied().collect::<Vec<_>>();
        assert_eq!(distribution(identifier_labels(&first_record)).get("DOI"), Some(&1));
    }
    #[test]
    fn test_images_require_canonical_raster_bytes_and_do_not_seed_text_tools() {
        let bytes = b"\x89PNG\r\n\x1a\nfixture";
        let image = format!("data:image/png;base64,{}", BASE64.encode(bytes));
        let jpeg = format!("data:image/jpeg;base64,{}", BASE64.encode(b"\xff\xd8\xfffixture"));
        let webp = format!("data:image/webp;base64,{}", BASE64.encode(b"RIFFxxxxWEBPfixture"));
        let workspace = Workspace::default().replace(Selection {
            files: vec![
                file("a/cover.png", &image),
                file("a/detail.jpeg", &jpeg),
                file("a/diagram.svg", "<svg xmlns='http://www.w3.org/2000/svg'/>"),
                file("a/chart.webp", &webp),
                file("a/index.json", "{}"),
                file("a/misnamed.jpg", &image),
                file("a/mislabeled.png", &format!("data:image/jpeg;base64,{}", BASE64.encode(bytes))),
                file("a/invalid.webp", "data:image/webp;base64,not-base64"),
            ],
            skipped: 0,
        });
        assert_eq!(workspace.files.len(), 6);
        assert!(workspace.files.iter().any(|file| file.path == "a/misnamed.jpg"));
        assert_eq!(workspace.skipped, 2);
        assert_eq!(workspace.selected.as_deref(), Some("a/index.json"));
        assert_eq!(workspace.content(), "{}");
        assert_eq!(workspace.clone().restored(), Some(workspace));
        let only_image = Workspace::default().replace(Selection {
            files: vec![file("cover.png", &image), file("diagram.svg", "<svg/>")],
            skipped: 0,
        });
        assert!(only_image.selected.is_none());
        assert!(only_image.content().is_empty());
        assert!(valid_path("a/cover.webp"));
    }
    #[test]
    fn test_limits_sorting_duplicates_and_traversal() {
        let workspace = Workspace::default().replace(Selection {
            files: vec![
                file("b/x.json", "{}"),
                file("a.txt", "text"),
                file("a.txt", "text"),
                file("/bad.json", ""),
                file("huge.txt", &"é".repeat(FILE_LIMIT)),
            ],
            skipped: 0,
        });
        assert_eq!(
            workspace.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(),
            ["a.txt", "b/x.json"]
        );
        assert_eq!(workspace.skipped, 3);
        assert_eq!(workspace.bytes(), 6);
        for path in ["../x.json", "a/../x.json", "a//b.json", "C:/x.json", "a\\b.json", "x.exe", "\n.json"] {
            assert!(!valid_path(path), "{path}");
        }
        assert!(!valid_path(&format!("{}x.json", "a/".repeat(20))));
        assert!(valid_path("a/é.JSON"));
        let many = Workspace::default().replace(Selection {
            files: (0..FILE_COUNT + 10).map(|i| file(&format!("{i:05}.txt"), "x")).collect(),
            skipped: 0,
        });
        assert_eq!(many.files.len(), FILE_COUNT);
        assert_eq!(many.skipped, 10);
        let large = Workspace::default().replace(Selection {
            files: (0..=TOTAL_LIMIT / FILE_LIMIT)
                .map(|i| file(&format!("{i:03}.txt"), &"x".repeat(FILE_LIMIT)))
                .collect(),
            skipped: 0,
        });
        assert_eq!(large.bytes(), TOTAL_LIMIT);
        assert_eq!(large.skipped, 1);
    }
    #[test]
    fn test_persisted_workspace_rechecks_bounds_and_keeps_state() {
        let mut saved = Workspace::default().replace(Selection {
            files: vec![file("a.json", "{}")],
            skipped: 0,
        });
        saved.source = Some(WorkspaceSource {
            kind: "gitlab".into(),
            host: "code.ornl.gov".into(),
            project: "group/repo".into(),
            path: String::new(),
            revision: "a".repeat(40),
        });
        saved
            .validations
            .insert("a.json".into(), json!({"valid":true,"value":{"title":"forged"}}));
        let restored = saved.clone().restored().expect("valid saved workspace");
        assert_eq!(restored.files, saved.files);
        assert_eq!(restored.validations, saved.validations);
        assert_eq!(restored.source, saved.source);
        saved.files.first_mut().expect("saved file exists").path = "../a.json".into();
        assert!(saved.restored().is_none());
    }
    #[test]
    fn test_portfolio_uses_only_validated_records_and_deduplicates_entities() {
        let mut workspace = Workspace::default().replace(Selection {
            files: vec![file("a.json", "{}"), file("b.json", "{}"), file("invalid.json", "{}")],
            skipped: 0,
        });
        let value = json!({"title":"A","@type":"Project","meta":{"status":"active","pid":"https://doi.org/10.1234/x","organizations":[{"name":"Example","identifiers":[{"value":"https://ror.org/01qz5mb56"}]}]}});
        for name in ["a.json", "b.json"] {
            workspace.validations.insert(name.into(), json!({"valid":true,"value":value}));
        }
        workspace.validations.insert("invalid.json".into(), json!({"valid":false,"value":value}));
        let records = workspace.activities();
        assert_eq!(records.len(), 2);
        assert_eq!(entities(&records, "organizations").len(), 1);
        assert_eq!(identifiers(&records).len(), 2);
        assert_eq!(
            distribution(records.iter().map(|(_, value)| activity_type(value))).get("Project"),
            Some(&2)
        );
        let replaced = workspace.replace(Selection {
            files: vec![file("new.json", "{}")],
            skipped: 0,
        });
        assert!(replaced.activities().is_empty());
        assert_eq!(replaced.selected.as_deref(), Some("new.json"));
    }
    #[test]
    fn test_portfolio_lists_only_index_files() {
        let listed = ["project/index.json", "yaml/index.yaml"];
        let other = [
            "converted.json",
            "project/.wiki/features/intake/_assets/baseline.json",
            "project/.wiki/features/intake/_assets/demo/index.json",
            "project/index.backup.json",
            "project/reindex.json",
        ];
        let paths = || listed.into_iter().chain(other);
        let workspace = Workspace {
            validations: paths()
                .map(|path| (path.to_owned(), json!({"valid": true, "value": {"title": path}})))
                .collect(),
            ..Workspace::default().replace(Selection {
                files: paths().map(|path| file(path, "{}")).collect(),
                skipped: 0,
            })
        };
        let portfolio = workspace.portfolio().into_iter().map(|(file, _)| file.path.as_str()).collect::<Vec<_>>();
        assert_eq!(portfolio, listed);
        assert_eq!(workspace.activities().len(), 7, "the other records stay usable elsewhere");
    }
    #[test]
    fn test_stale_validation_lists_edited_activity_until_revalidated() {
        let original = r#"{"title":"Before"}"#;
        let workspace = Workspace {
            validations: [
                ("a.json".to_owned(), json!({"valid": true, "value": {"title": "Before"}})),
                ("b.json".to_owned(), json!({"valid": false})),
            ]
            .into(),
            ..Workspace::default().replace(Selection {
                files: vec![file("a.json", original), file("b.json", "{}"), file("c.json", "{}")],
                skipped: 0,
            })
        };
        assert_eq!(workspace.activities().len(), 1);
        assert!(workspace.unvalidated_activities().is_empty());
        let validated = |workspace: &Workspace| ["a.json", "b.json", "c.json"].map(|path| workspace.is_validated(path));
        assert_eq!(
            validated(&workspace),
            [true, true, false],
            "an invalid file has been validated, an unchecked one has not"
        );
        let edited = Workspace {
            files: vec![file("a.json", r#"{"title":"After"}"#), file("b.json", "{}"), file("c.json", "{}")],
            ..workspace.clone()
        }
        .with_stale_validation("a.json")
        .with_stale_validation("b.json");
        assert!(edited.activities().is_empty());
        assert_eq!(validated(&edited), [false; 3], "an edit needs validating again");
        let unvalidated = edited.unvalidated_activities();
        assert_eq!(unvalidated.len(), 1);
        assert_eq!(
            unvalidated.first().map(|(file, value)| (file.path.as_str(), value["title"].clone())),
            Some(("a.json", json!("After")))
        );
        let broken = Workspace {
            files: vec![file("a.json", "{"), file("b.json", "{}"), file("c.json", "{}")],
            ..edited.clone()
        };
        assert_eq!(
            broken.unvalidated_activities().first().map(|(_, value)| value["title"].clone()),
            Some(json!("Before"))
        );
        let revalidated = edited.with_validation("a.json", r#"{"title":"After"}"#, json!({"valid": true}));
        assert_eq!(revalidated.activities().len(), 1);
        assert!(revalidated.unvalidated_activities().is_empty());
        assert_eq!(validated(&revalidated), [true, false, false]);
    }
    #[test]
    fn test_storage_update_sends_only_what_changed_and_skips_no_op_saves() {
        let workspace = Workspace::default().replace(Selection {
            files: vec![file("a.json", "{}"), file("b.json", "[]")],
            skipped: 0,
        });
        let full = workspace.storage_update(&StorageBaseline::default()).unwrap();
        assert_eq!(full.pointer("/paths"), Some(&json!(["a.json", "b.json"])));
        assert_eq!(full.pointer("/changed").and_then(Value::as_array).map(Vec::len), Some(2));
        assert_eq!(full.pointer("/workspace/files"), None, "metadata never carries files");
        assert_eq!(full.pointer("/workspace/selected"), Some(&json!("a.json")));
        let saved = StorageBaseline::from(&workspace);
        assert_eq!(workspace.storage_update(&saved), None, "an unchanged workspace persists nothing");
        let selected = Workspace {
            selected: Some("b.json".into()),
            ..workspace.clone()
        };
        let metadata_only = selected.storage_update(&saved).unwrap();
        assert_eq!(metadata_only.pointer("/changed"), Some(&json!([])));
        assert_eq!(metadata_only.pointer("/paths"), None, "an unchanged file set sends no paths");
        assert_eq!(metadata_only.pointer("/workspace/selected"), Some(&json!("b.json")));
        assert_eq!(full.pointer("/workspace/validations"), Some(&json!({})), "a first save sends validations");
        assert_eq!(
            metadata_only.pointer("/workspace/validations"),
            None,
            "a selection change leaves stored validations alone"
        );
        let checked = selected.with_validation("a.json", "{}", json!({"valid": true}));
        assert_eq!(
            checked.storage_update(&saved).unwrap().pointer("/workspace/validations/a.json/valid"),
            Some(&json!(true)),
            "changed validations are sent"
        );
        let edited = workspace.with_file(file("b.json", "[]")).unwrap();
        let content_only = edited.storage_update(&saved).unwrap();
        assert_eq!(
            content_only.pointer("/changed"),
            Some(&json!([{"path": "b.json", "content": "[]"}])),
            "new content is sent even when its text is equal"
        );
        assert_eq!(content_only.pointer("/workspace"), None, "unchanged metadata is not sent");
        let removed = Workspace {
            files: workspace.files.iter().take(1).cloned().collect(),
            ..workspace.clone()
        }
        .storage_update(&saved)
        .unwrap();
        assert_eq!(removed.pointer("/paths"), Some(&json!(["a.json"])));
        assert_eq!(removed.pointer("/changed"), Some(&json!([])));
        assert_eq!(removed.pointer("/workspace"), None);
    }
    #[test]
    fn test_with_file_adds_or_replaces_in_path_order_within_limits() {
        let workspace = Workspace {
            validations: [
                ("a.json".to_owned(), json!({"valid": true})),
                ("c.json".to_owned(), json!({"valid": true})),
            ]
            .into(),
            ..Workspace::default().replace(Selection {
                files: vec![file("a.json", "{}"), file("c.json", "{}")],
                skipped: 1,
            })
        };
        let added = workspace.with_file(file("b.datacite.json", "{\"b\":1}")).expect("added file");
        assert_eq!(
            added.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(),
            ["a.json", "b.datacite.json", "c.json"]
        );
        assert_eq!(added.selected.as_deref(), Some("a.json"));
        assert_eq!(added.skipped, 1);
        assert_eq!(added.validations.len(), 2);
        let replaced = added.with_file(file("c.json", "{\"c\":2}")).expect("replaced file");
        assert_eq!(replaced.files.len(), 3);
        assert_eq!(replaced.files.last(), Some(&file("c.json", "{\"c\":2}")));
        assert!(replaced.validations.contains_key("a.json"));
        assert!(!replaced.validations.contains_key("c.json"));
        assert!(workspace.with_file(file("../escape.json", "{}")).is_err());
        assert!(workspace.with_file(file("large.json", &"x".repeat(FILE_LIMIT + 1))).is_err());
    }
    #[test]
    fn test_with_stored_changes_keeps_unchanged_content_and_rejects_invalid_changes() {
        let workspace = Workspace::default().replace(Selection {
            files: vec![file("a.json", "{}"), file("b.json", "[]"), file("c.json", "1")],
            skipped: 0,
        });
        let metadata = Workspace {
            selected: Some("d.json".into()),
            ..Workspace::default()
        };
        let changes = StoredChanges {
            changed: vec![file("d.json", "2"), file("b.json", "[1]")],
            removed: vec!["c.json".into()],
            workspace: metadata.clone(),
        };
        let next = workspace.with_stored_changes(changes).unwrap();
        assert_eq!(
            next.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(),
            ["a.json", "b.json", "d.json"]
        );
        assert!(
            next.files
                .first()
                .zip(workspace.files.first())
                .is_some_and(|(left, right)| Arc::ptr_eq(&left.content, &right.content)),
            "unchanged files keep their shared content"
        );
        assert_eq!(next.files.get(1).map(|file| &*file.content), Some("[1]"));
        assert_eq!(next.selected.as_deref(), Some("d.json"), "metadata comes from the save");
        let unsafe_path = StoredChanges {
            changed: vec![file("../d.json", "2")],
            removed: Vec::new(),
            workspace: Workspace::default(),
        };
        assert_eq!(workspace.with_stored_changes(unsafe_path), None);
        let missing_selection = StoredChanges {
            changed: Vec::new(),
            removed: vec!["a.json".into()],
            workspace: Workspace {
                selected: Some("a.json".into()),
                ..Workspace::default()
            },
        };
        assert_eq!(
            workspace.with_stored_changes(missing_selection),
            None,
            "a selection must name a remaining file"
        );
        let with_files = StoredChanges {
            changed: Vec::new(),
            removed: Vec::new(),
            workspace: workspace.clone(),
        };
        assert_eq!(workspace.with_stored_changes(with_files), None, "metadata never carries files");
    }
    #[test]
    fn test_with_validation_adds_parsed_value_only_for_matching_content() {
        let workspace = Workspace::default().replace(Selection {
            files: vec![file("a.json", r#"{"title":"Review"}"#)],
            skipped: 0,
        });
        let validated = workspace.with_validation("a.json", r#"{"title":"Review"}"#, json!({"valid": true, "value": null}));
        assert_eq!(
            validated.validations.get("a.json"),
            Some(&json!({"valid": true, "value": {"title": "Review"}}))
        );
        assert_eq!(validated.activities().len(), 1);
        let failed = workspace.with_validation("a.json", r#"{"title":"Review"}"#, json!({"valid": false}));
        assert_eq!(failed.validations.get("a.json"), Some(&json!({"valid": false})));
        assert!(failed.activities().is_empty());
        assert_eq!(workspace.with_validation("a.json", "draft", json!({"valid": true})), workspace);
        assert_eq!(
            workspace.with_validation("missing.json", r#"{"title":"Review"}"#, json!({"valid": true})),
            workspace
        );
    }
}
mod template_tests {
    use acorn_core::util::MimeType;
    use acorn_schema::standard::rads::ResearchActivity;
    use acorn_schema::Validate;
    #[cfg(target_arch = "wasm32")]
    use acorn_web::operations::{self, Request, Tool};
    use acorn_web::research_index::ResearchIndex;
    use acorn_web::session::{Selection, SuppliedFile, Workspace, WorkspaceBucket};
    use acorn_web::templates::*;
    use alloc::collections::BTreeMap;
    use serde_json::json;

    fn bucket_workspace() -> Workspace {
        let source = json!({"kind": "github", "host": "api.github.com", "project": "acorn-test/bucket", "path": "", "revision": "a".repeat(40)});
        let bucket: WorkspaceBucket = serde_json::from_value(json!({"source": source, "reference": "main"})).expect("bucket");
        Workspace {
            files: vec![SuppliedFile {
                path: "bucket-1/index.json".into(),
                content: "{}".into(),
            }],
            buckets: BTreeMap::from([("bucket-1".to_owned(), bucket)]),
            selected: Some("bucket-1/index.json".into()),
            validations: BTreeMap::from([("bucket-1/index.json".to_owned(), json!({"valid": true}))]),
            ..Workspace::default()
        }
    }

    #[test]
    fn test_template_copies_are_projects_of_their_own() {
        let parse = |file: &SuppliedFile| serde_json::from_str::<serde_json::Value>(&file.activity_json().expect("record parses")).expect("JSON");
        for template in TEMPLATES.iter() {
            for format in [MimeType::Json, MimeType::Yaml] {
                let mut workspace = Workspace::default();
                for _ in 0..3 {
                    let folder = template.free_folder(&workspace);
                    let records = template.records(&format, &folder);
                    let checked = records
                        .iter()
                        .map(|file| (file.path.clone(), json!({"valid": true, "value": parse(file)})));
                    workspace = template.add_to(&workspace, &format, &folder, checked.collect()).expect("a copy fits");
                }
                let index = ResearchIndex::from(&workspace);
                assert_eq!(index.projects.len(), 3 * template.files_for(&format).len(), "{} {format}", template.id);
                for (original, copy) in template
                    .files_for(&format)
                    .iter()
                    .zip(template.records(&format, &format!("{}-2", template.id)))
                {
                    let named = |file: &SuppliedFile| parse(file).pointer("/meta/identifier").and_then(|name| name.as_str().map(str::to_owned));
                    assert_eq!(named(&copy), named(original).map(|name| format!("{name}-2")), "{} {format}", template.id);
                    assert_eq!(copy.content.replace("-2", ""), original.content.replace("-2", ""), "nothing else changes");
                }
            }
        }
        let sites = find("multi-site-campaign")
            .expect("bundled template")
            .records(&MimeType::Json, "multi-site-campaign-2");
        assert!(
            sites.iter().any(|site| site.content.contains(r#""value": "second-site-2""#)),
            "records of a copy refer to each other"
        );
    }
    #[test]
    fn test_template_joins_loaded_sources_as_named_folder() {
        let template = find("single-activity").expect("bundled template");
        let before = bucket_workspace();
        let checked = BTreeMap::from([("single-activity/index.json".to_owned(), json!({"valid": true}))]);
        let first = template
            .add_to(&before, &MimeType::Json, "single-activity", checked)
            .expect("template fits");
        assert_eq!(first.buckets, before.buckets, "loaded buckets stay");
        assert!(first.validations.contains_key("bucket-1/index.json"), "loaded results stay");
        assert_eq!(first.selected.as_deref(), Some("single-activity/index.json"));
        assert_eq!(first.source_name("single-activity"), template.title);
        assert!(
            template.add_to(&first, &MimeType::Json, "single-activity", BTreeMap::new()).is_err(),
            "a taken folder is refused"
        );
        let folder = template.free_folder(&first);
        let checked = BTreeMap::from([("single-activity-2/index.json".to_owned(), json!({"valid": true}))]);
        let second = template.add_to(&first, &MimeType::Json, &folder, checked).expect("a second copy fits");
        assert_eq!(second.selected.as_deref(), Some("single-activity-2/index.json"));
        assert!(second.validations.contains_key("single-activity-2/index.json"));
        assert_ne!(second.source_name("single-activity-2"), template.title, "copies have distinct names");
        assert_eq!(
            second.without_folder("single-activity-2").without_folder("single-activity").buckets,
            before.buckets
        );
    }
    #[test]
    fn test_template_keeps_every_file_in_its_own_folder() {
        for template in TEMPLATES.iter() {
            for format in [MimeType::Json, MimeType::Yaml] {
                let added = template
                    .add_to(&Workspace::default(), &format, &template.id, BTreeMap::new())
                    .expect("template fits");
                let expected = template.project_files(&format).into_iter().map(|file| file.path).collect::<Vec<_>>();
                assert_eq!(added.files.len(), expected.len(), "{} {format}", template.id);
                assert!(added.files.iter().all(|file| expected.contains(&file.path)), "{} {format}", template.id);
            }
        }
    }
    #[test]
    fn test_template_projects_fit_workspace_and_validate() {
        assert_eq!(TEMPLATES.len(), 19, "all bundled templates must load");
        for template in TEMPLATES.iter() {
            assert!(!template.images.is_empty(), "{} includes the shared placeholder", template.id);
            assert!(
                template.images.iter().all(|image| image.path.ends_with("/00.svg")),
                "{} image path",
                template.id
            );
            assert_eq!(template.files.len(), template.yaml_files.len(), "{} format variants", template.id);
            for (json, yaml) in template.files.iter().zip(&template.yaml_files) {
                let json_value: serde_json::Value = serde_json::from_str(&json.content).expect("JSON template must parse");
                let yaml_value: serde_json::Value = serde_norway::from_str(&yaml.content).expect("YAML template must parse");
                assert_eq!(json_value, yaml_value, "{} format variants must match", template.id);
                let deserialized = serde_json::from_value::<ResearchActivity>(yaml_value);
                assert!(deserialized.is_ok(), "{} must deserialize: {deserialized:?}", yaml.path);
                let activity = deserialized.expect("template activity");
                assert!(
                    activity.validate().is_ok(),
                    "{} must validate: {:?}",
                    yaml.path,
                    activity.validate().err()
                );
            }
            for format in [MimeType::Json, MimeType::Yaml] {
                let files = template.files_for(&format);
                let loaded = Workspace::default().replace(Selection {
                    files: files.to_vec(),
                    skipped: 0,
                });
                assert_eq!(loaded.files.len(), files.len(), "{} {format} files", template.id);
                assert_eq!(loaded.skipped, 0, "{} {format} skipped files", template.id);
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test::wasm_bindgen_test]
    fn test_template_projects_pass_browser_validation() {
        for template in TEMPLATES.iter() {
            for file in template.files_for(&MimeType::Json) {
                let request = Request {
                    input: file.content.to_string(),
                    ..Request::default()
                };
                let result = operations::run(Tool::Activity, &request).expect("template operation");
                assert_eq!(result["valid"], true, "{}: {}", file.path, result);
            }
            for file in template.files_for(&MimeType::Yaml) {
                let request = Request {
                    input: file.content.to_string(),
                    format: MimeType::Yaml.file_type(),
                    ..Request::default()
                };
                let result = operations::run(Tool::Standard, &request).expect("YAML template operation");
                assert_eq!(result["valid"], true, "{}: {}", file.path, result);
            }
        }
    }
}
mod ui_tests {
    use crate::ui::{
        default_request_for, editor_source_file, metadata_standard_choices, saved_editor_workspace, settings_for_file, standard_for_format_file,
        Route,
    };
    use acorn_web::operations::{acre_example_request, Request, Tool};
    use acorn_web::session::{SuppliedFile, Workspace};
    use core::str::FromStr;

    #[test]
    fn test_conversion_without_a_standard_keeps_both_sides_and_their_formats_in_step() {
        let request = Request {
            format: "markdown".into(),
            output_format: "yaml".into(),
            target: "raid".into(),
            ..default_request_for(Tool::Crosswalk)
        };
        let sides = |request: &Request| [&request.standard, &request.format, &request.target, &request.output_format].map(String::clone);
        let any = request.clone().with_source_standard("any".into());
        assert_eq!(sides(&any), ["any", "auto", "any", "yaml"]);
        assert_eq!(sides(&request.clone().with_target_standard("any".into())), sides(&any));
        assert_eq!(
            sides(&any.clone().with_target_standard("datacite".into())),
            ["auto", "auto", "datacite", "yaml"]
        );
        assert_eq!(sides(&any.clone().with_source_standard("raid".into())), ["raid", "auto", "auto", "yaml"]);
        assert_eq!(
            sides(&request.with_source_standard("datacite".into())),
            ["datacite", "markdown", "raid", "yaml"]
        );
        let loaded = |path| settings_for_file(Some(path), Tool::Crosswalk, any.clone()).format;
        assert_eq!([loaded("data.toml"), loaded("notes.md")], ["toml", "auto"]);
    }
    #[test]
    fn test_format_file_selection_chooses_standard_for_specific_syntaxes() {
        for (path, expected) in [
            ("CITATION.cff", "citation-file-format"),
            ("record.jsonld", "dublin-core"),
            ("record.rdf", "dublin-core"),
            ("record.ttl", "dublin-core"),
        ] {
            assert_eq!(standard_for_format_file(Tool::Format, Some(path), "research-activity-data"), expected);
        }
        assert_eq!(
            standard_for_format_file(Tool::Format, Some("record.json"), "research-activity-data"),
            "research-activity-data"
        );
        assert_eq!(
            standard_for_format_file(Tool::Format, None, "research-activity-data"),
            "research-activity-data"
        );
        assert_eq!(
            standard_for_format_file(Tool::Standard, Some("record.ttl"), "research-activity-data"),
            "research-activity-data"
        );
        for path in [
            ".acorn.json",
            "nested/.acorn.jsonc",
            r"C:\research\.acorn.yaml",
            ".acorn.yml",
            ".ACORN.TOML",
        ] {
            assert_eq!(
                standard_for_format_file(Tool::Standard, Some(path), "research-activity-data"),
                "application-configuration-research-enablement",
                "{path}"
            );
            assert_eq!(
                standard_for_format_file(Tool::Format, Some(path), "research-activity-data"),
                "application-configuration-research-enablement",
                "{path}"
            );
        }
        let review = metadata_standard_choices(true);
        let fair = metadata_standard_choices(false);
        assert_eq!(review.len(), 13);
        assert_eq!(fair.len(), 12);
        let acre = review
            .iter()
            .position(|(value, short, _)| value == "application-configuration-research-enablement" && short == "ACRE");
        let rads = review.iter().position(|(value, _, _)| value == "research-activity-data");
        assert_eq!(acre.map(|index| index + 1), rads);
        assert!(fair.iter().all(|(value, _, _)| value != "application-configuration-research-enablement"));
        let example = acre_example_request();
        assert_eq!(example.standard, "application-configuration-research-enablement");
        assert_eq!(example.format, "json");
        assert!(example.input.contains("\"schemaVersion\": \"2.0.0\""));
    }
    #[test]
    fn test_format_request_reset_keeps_strict_vocabulary_policy() {
        assert_eq!(default_request_for(Tool::Format).fuzzy, "strict");
        assert_eq!(default_request_for(Tool::Standard).fuzzy, "off");
    }
    #[test]
    fn test_review_save_replaces_loaded_source_and_invalidates_its_validation() {
        let source = SuppliedFile {
            path: "a.json".into(),
            content: "original A".into(),
        };
        let other = SuppliedFile {
            path: "b.json".into(),
            content: "original B".into(),
        };
        let workspace = Workspace {
            files: vec![source.clone(), other.clone()],
            validations: [(source.path.clone(), serde_json::json!({"valid": true}))].into(),
            selected: Some(other.path.clone()),
            ..Workspace::default()
        };
        assert!(saved_editor_workspace(&workspace, Some(&source), "", 100).is_none());
        assert!(saved_editor_workspace(&workspace, Some(&source), "   ", 100).is_none());
        assert!(saved_editor_workspace(&workspace, None, "edited A", 100).is_none());
        assert!(saved_editor_workspace(&workspace, Some(&source), "original A", 100).is_none());
        assert!(saved_editor_workspace(&workspace, Some(&source), "edited A", 3).is_none());
        let (saved, active) = saved_editor_workspace(&workspace, Some(&source), "edited A", 100).expect("edited loaded source can be saved");
        assert_eq!(active.path, source.path);
        assert_eq!(&*active.content, "edited A");
        assert_eq!(saved.files.first().map(|file| &*file.content), Some("edited A"));
        assert_eq!(saved.files.get(1), Some(&other));
        assert_eq!(saved.selected.as_deref(), Some("b.json"));
        assert_eq!(saved.validations.get("a.json"), Some(&serde_json::json!({"valid": true, "stale": true})));
        assert_eq!(workspace.files.first(), Some(&source));
        assert!(saved_editor_workspace(&saved, Some(&source), "another edit", 100).is_none());
    }
    #[test]
    fn test_review_tools_read_the_same_settings_from_a_file() {
        for (path, format, standard) in [
            ("activity.yaml", "yaml", "research-activity-data"),
            ("activity.json", "json", "research-activity-data"),
            (".acorn.toml", "toml", "application-configuration-research-enablement"),
        ] {
            for tool in [Tool::Standard, Tool::Fair, Tool::Readability] {
                let settings = settings_for_file(Some(path), tool, default_request_for(tool));
                assert_eq!(
                    (settings.format.as_str(), settings.standard.as_str()),
                    (format, standard),
                    "{path} in {tool}"
                );
            }
        }
        let inspected = settings_for_file(Some("activity.yaml"), Tool::Inspect, default_request_for(Tool::Inspect));
        assert_eq!(inspected, default_request_for(Tool::Inspect));
    }
    #[test]
    fn test_route_catches_only_addresses_no_other_route_matches() {
        assert_eq!(Route::from_str("/").ok(), Some(Route::Home {}));
        assert!(matches!(Route::from_str("/graph?gsel=a"), Ok(Route::Graph { .. })));
        assert!(matches!(Route::from_str("/planning?ptab=plans"), Ok(Route::Planning { .. })));
        for page in ["big-o", "home", "metadata", "portfolio", "portfolo", "review#fair", "settings/", "skill"] {
            assert!(matches!(Route::from_str(&format!("/{page}")), Ok(Route::Page { .. })), "/{page}");
        }
        for address in ["/graph/a", "/no/such/page", "/planning/a/b", "/portfolio/a%20b"] {
            let route = Route::from_str(address).ok();
            assert!(matches!(route, Some(Route::NotFound { .. })), "{address}");
            assert_eq!(route.map(|route| route.to_string()).as_deref(), Some(address));
        }
    }
    #[test]
    fn test_save_source_follows_editor_input_across_workspace_selection_changes() {
        let source = SuppliedFile {
            path: "a.json".into(),
            content: "original A".into(),
        };
        let other = SuppliedFile {
            path: "b.json".into(),
            content: "original B".into(),
        };
        let mut workspace = Workspace {
            files: vec![source.clone(), other],
            selected: Some("b.json".into()),
            ..Workspace::default()
        };
        assert_eq!(
            editor_source_file(&workspace, Some(&source)).as_ref().map(|file| file.path.as_str()),
            Some("a.json")
        );
        workspace.files.get_mut(0).expect("source file in fixture").content = "newer A".into();
        assert!(editor_source_file(&workspace, Some(&source)).is_none());
    }
    #[test]
    fn test_supports_format_acre_pairs() {
        for format in ["json", "jsonc", "toml", "yaml"] {
            let request = Request {
                input: "{}".into(),
                format: format.into(),
                standard: "application-configuration-research-enablement".into(),
                ..Request::default()
            };
            assert!(request.validate(Tool::Format).is_ok(), "{format}");
        }
        let rejected = Request {
            input: "{}".into(),
            format: "markdown".into(),
            standard: "application-configuration-research-enablement".into(),
            ..Request::default()
        };
        assert!(rejected.validate(Tool::Format).is_err());
    }
}
mod label;
mod planning;
mod saved_data;
mod software;
mod tabs;
mod url_intent_tests {
    use crate::url_intent::*;

    fn entry(code: &[&str], template: &[&str], url: &[&str]) -> UrlEntry {
        UrlEntry {
            href: "https://example.org/acorn/review#fair".into(),
            parameters: Parameters {
                code: code.iter().map(ToString::to_string).collect(),
                template: template.iter().map(ToString::to_string).collect(),
                url: url.iter().map(ToString::to_string).collect(),
            },
            malformed: false,
        }
    }

    #[test]
    fn test_url_intent_accepts_one_value() {
        assert_eq!(entry(&["é + ?"], &[], &[]).intent(), Intent::Code("é + ?".into()));
        assert_eq!(entry(&[], &["single-activity"], &[]).intent(), Intent::Template("single-activity".into()));
        assert_eq!(
            entry(&[], &[], &["https://example.org/a.json"]).intent(),
            Intent::Url("https://example.org/a.json".into())
        );
    }
    #[test]
    fn test_url_intent_rejects_conflicts_and_bad_encoding() {
        assert!(matches!(entry(&["a", "b"], &[], &[]).intent(), Intent::Invalid(_)));
        assert!(matches!(entry(&["a"], &["single-activity"], &[]).intent(), Intent::Invalid(_)));
        assert!(matches!(entry(&[""], &[], &[]).intent(), Intent::Invalid(_)));
        assert!(matches!(entry(&[], &[], &["http://example.org/a.json"]).intent(), Intent::Invalid(_)));
        let mut malformed = entry(&["a"], &[], &[]);
        malformed.malformed = true;
        assert!(matches!(malformed.intent(), Intent::Invalid(_)));
    }
    #[test]
    fn test_url_intent_rejects_long_links() {
        let mut too_long = entry(&["a"], &[], &[]);
        too_long.href = "a".repeat(8 * 1024 + 1);
        assert!(matches!(too_long.intent(), Intent::Invalid(_)));
    }
}
mod workspace;
mod workspace_tests {
    use crate::workspace::{listed_tags, matches_tags};
    use acorn_web::search::SearchPattern;
    use alloc::collections::{BTreeMap, BTreeSet};

    fn counts() -> BTreeMap<String, usize> {
        [("climate", 3), ("energy", 1), ("fusion", 3), ("grid", 2)]
            .into_iter()
            .map(|(tag, count)| (tag.to_owned(), count))
            .collect()
    }
    fn names(tags: &[(String, usize)]) -> Vec<&str> {
        tags.iter().map(|(tag, _)| tag.as_str()).collect()
    }

    #[test]
    fn test_listed_tags_count_order_breaks_ties_by_name_and_reverses() {
        let selected = BTreeSet::new();
        assert_eq!(
            names(&listed_tags(&counts(), &selected, "all", "count", true, None)),
            ["climate", "fusion", "grid", "energy"]
        );
        assert_eq!(
            names(&listed_tags(&counts(), &selected, "all", "count", false, None)),
            ["energy", "grid", "fusion", "climate"]
        );
    }
    #[test]
    fn test_listed_tags_filters_by_pattern_after_selection_state() {
        let selected = BTreeSet::from(["energy".to_owned(), "grid".to_owned()]);
        let pattern = SearchPattern::new("r", false, false).expect("plain pattern");
        assert_eq!(
            names(&listed_tags(&counts(), &selected, "all", "name", false, Some(&pattern))),
            ["energy", "grid"]
        );
        assert_eq!(
            names(&listed_tags(&counts(), &selected, "unselected", "name", false, Some(&pattern))),
            Vec::<&str>::new()
        );
    }
    #[test]
    fn test_listed_tags_name_order_and_selection_filters() {
        let selected = BTreeSet::from(["grid".to_owned(), "climate".to_owned()]);
        assert_eq!(
            names(&listed_tags(&counts(), &selected, "all", "name", false, None)),
            ["climate", "energy", "fusion", "grid"]
        );
        assert_eq!(
            names(&listed_tags(&counts(), &selected, "all", "name", true, None)),
            ["grid", "fusion", "energy", "climate"]
        );
        assert_eq!(
            names(&listed_tags(&counts(), &selected, "selected", "name", false, None)),
            ["climate", "grid"]
        );
        assert_eq!(
            names(&listed_tags(&counts(), &selected, "unselected", "name", false, None)),
            ["energy", "fusion"]
        );
    }
    #[test]
    fn test_matches_tags_and_requires_every_selected_tag() {
        let keywords = BTreeSet::from(["climate", "grid"]);
        assert!(matches_tags(&keywords, &BTreeSet::from(["climate".to_owned(), "grid".to_owned()]), true));
        assert!(!matches_tags(
            &keywords,
            &BTreeSet::from(["climate".to_owned(), "fusion".to_owned()]),
            true
        ));
    }
    #[test]
    fn test_matches_tags_empty_selection_matches_everything() {
        assert!(matches_tags(&BTreeSet::new(), &BTreeSet::new(), false));
        assert!(matches_tags(&BTreeSet::from(["grid"]), &BTreeSet::new(), true));
    }
    #[test]
    fn test_matches_tags_or_accepts_any_selected_tag() {
        let keywords = BTreeSet::from(["climate", "grid"]);
        assert!(matches_tags(
            &keywords,
            &BTreeSet::from(["climate".to_owned(), "fusion".to_owned()]),
            false
        ));
        assert!(!matches_tags(
            &keywords,
            &BTreeSet::from(["energy".to_owned(), "fusion".to_owned()]),
            false
        ));
    }
}

#[test]
fn test_icon_name_parses_existing_names() {
    assert_eq!("bot".parse::<IconName>(), Ok(IconName::Bot));
    assert!(!IconName::Bot.legacy_artwork().is_empty());
    assert_eq!("filecheck".parse::<IconName>(), Ok(IconName::FileCheck));
    for (name, icon, symbol) in [
        ("chevron-down", IconName::ChevronDown, "expand_more"),
        ("chevron-up", IconName::ChevronUp, "expand_less"),
        ("docs", IconName::Docs, "menu_book"),
        ("plus", IconName::Plus, "add"),
    ] {
        assert_eq!(name.parse::<IconName>(), Ok(icon));
        assert!(!icon.legacy_artwork().is_empty());
        assert_eq!(icon.uswds_symbol(), Some(symbol));
    }
    assert_eq!("folder-open".parse::<IconName>(), Ok(IconName::FolderOpen));
    assert_eq!("font-big".parse::<IconName>(), Ok(IconName::FontBig));
    assert_eq!("planning".parse::<IconName>(), Ok(IconName::Planning));
    assert_eq!("sort-title".parse::<IconName>(), Ok(IconName::SortTitle));
    assert_eq!("x".parse::<IconName>(), Ok(IconName::X));
    for (name, icon) in [
        ("bars", IconName::Bars),
        ("donut", IconName::Donut),
        ("size", IconName::Size),
        ("table", IconName::Table),
    ] {
        assert_eq!(name.parse::<IconName>(), Ok(icon));
        assert!(!icon.legacy_artwork().is_empty());
    }
    assert!("missing".parse::<IconName>().is_err());
    assert!(!IconName::FileCheck.legacy_artwork().is_empty());
    assert_eq!(IconName::FileCheck.uswds_symbol(), Some("verified"));
    assert_eq!(IconName::Planning.uswds_symbol(), Some("topic"));
    for (name, symbol) in [("delete", "delete"), ("edit", "edit"), ("input", "login"), ("output", "logout")] {
        let icon = name.parse::<IconName>().unwrap();
        assert!(!icon.legacy_artwork().is_empty());
        assert_eq!(icon.uswds_symbol(), Some(symbol));
    }
}
#[test]
fn test_index_ignores_invalid_and_replaced_records() {
    let files = ["a.json", "b.json", "invalid.json"]
        .into_iter()
        .map(|path| SuppliedFile {
            path: path.into(),
            content: "{}".into(),
        })
        .collect();
    let mut workspace = Workspace::default().replace(Selection { files, skipped: 0 });
    let value = json!({"title":"A project","meta":{"identifier":"project-one","organizations":[{"name":"Example"}],"keywords":["visualization","geospatial"]}});
    for path in ["a.json", "b.json"] {
        workspace.validations.insert(path.into(), json!({"valid":true,"value":value}));
    }
    workspace.validations.insert("invalid.json".into(), json!({"valid":false,"value":value}));
    let index = ResearchIndex::from(&workspace);
    assert_eq!(index.activities.len(), 2);
    assert_eq!(index.projects.len(), 1);
    assert_eq!(index.projects.first().expect("one project").paths, ["a.json", "b.json"]);
    assert_eq!(index.projects.first().expect("one project").keywords, ["geospatial", "visualization"]);
    let replaced = workspace.replace(Selection {
        files: vec![SuppliedFile {
            path: "new.json".into(),
            content: "{}".into(),
        }],
        skipped: 0,
    });
    assert!(ResearchIndex::from(&replaced).activities.is_empty());
}
#[test]
fn test_index_normalizes_pid_relations() {
    let mut workspace = Workspace::default().replace(Selection {
        files: ["a.json", "b.json"]
            .into_iter()
            .map(|path| SuppliedFile {
                path: path.into(),
                content: "{}".into(),
            })
            .collect(),
        skipped: 0,
    });
    workspace.validations.insert(
        "a.json".into(),
        json!({"valid":true,"value":{"title":"Alpha","meta":{"identifier":"alpha","pid":"10.1000/alpha","related":["https://doi.org/10.1000/EXAMPLE"]}}}),
    );
    workspace.validations.insert(
        "b.json".into(),
        json!({"valid":true,"value":{"title":"Beta","meta":{"identifier":"beta","pid":"10.1000/example"}}}),
    );
    let index = ResearchIndex::from(workspace);
    assert_eq!(
        index.related("a.json").iter().map(|activity| activity.path.as_str()).collect::<Vec<_>>(),
        ["b.json"]
    );
    assert!(index.related("b.json").is_empty());
}
#[test]
fn test_index_parses_ror_fields_as_type_detection_would() {
    use acorn_schema::pid::Identifier;
    use alloc::collections::BTreeSet;
    let shard = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/geospatial/ror-shards/000.json")).expect("ROR shard");
    let shard: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&shard).expect("ROR shard JSON");
    let rors = shard
        .keys()
        .take(300)
        .flat_map(|id| {
            let bare = id.trim_start_matches("https://ror.org/").to_owned();
            [
                bare.clone(),
                format!("https://ror.org/{bare}"),
                format!("http://ror.org/{bare}"),
                format!(" {bare}. "),
            ]
        })
        .collect::<Vec<_>>();
    let dois = ["10.1000/Example", "https://doi.org/10.1000/other", "doi:10.5072/acorn"];
    let orcids = ["0000-0002-1825-0097", "https://orcid.org/0000-0001-5109-3700"];
    let mut workspace = Workspace::default().replace(Selection {
        files: vec![SuppliedFile {
            path: "typed.json".into(),
            content: "{}".into(),
        }],
        skipped: 0,
    });
    workspace.validations.insert(
        "typed.json".into(),
        json!({"valid":true,"value":{"title":"Typed","meta":{"identifier":"typed","pid":dois,"organizations":ror_organizations(&rors),"contributors":[{"name":"Sample Person","identifiers":orcids.map(|value| json!({"value":value}))}]}}}),
    );
    let detected = rors
        .iter()
        .map(String::as_str)
        .chain(dois)
        .chain(orcids)
        .map(|value| {
            Identifier::new(value)
                .normalized()
                .map_or_else(|| value.trim().to_lowercase(), |identifier| identifier.identity_key())
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let index = ResearchIndex::from(&workspace);
    assert_eq!(index.activities.first().expect("one activity").identifiers, detected);
}
#[test]
fn test_index_search_and_identity_survive_restore() {
    let mut workspace = Workspace::default().replace(Selection {
        files: ["a.json", "b.json"]
            .into_iter()
            .map(|path| SuppliedFile {
                path: path.into(),
                content: "{}".into(),
            })
            .collect(),
        skipped: 0,
    });
    workspace.validations.insert(
        "a.json".into(),
        json!({"valid":true,"value":{"title":"Climate data","meta":{"identifier":"climate","contributors":[{"name":"Ada"}]}}}),
    );
    workspace.validations.insert(
        "b.json".into(),
        json!({"valid":true,"value":{"title":"Data methods","meta":{"identifier":"methods","organizations":[{"name":"Climate Lab"}]}}}),
    );
    let index = ResearchIndex::from(&workspace);
    assert_eq!(
        index.search("climate", CatalogSort::Relevance).first().expect("matching activity").path,
        "a.json"
    );
    assert_eq!(index.search("climate", CatalogSort::Alphabetical).len(), 2);
    assert_eq!(
        index.search("ada", CatalogSort::Alphabetical).first().expect("matching activity").path,
        "a.json"
    );
    let restored = serde_json::from_str::<Workspace>(&serde_json::to_string(&workspace).unwrap())
        .unwrap()
        .restored()
        .unwrap();
    assert_eq!(index, ResearchIndex::from(&restored));
    assert_eq!(index, ResearchIndex::from(restored));
}
#[test]
fn test_index_search_respects_regex_and_case() {
    let mut workspace = Workspace::default().replace(Selection {
        files: vec![SuppliedFile {
            path: "gold/index.json".into(),
            content: "{}".into(),
        }],
        skipped: 0,
    });
    workspace.validations.insert(
        "gold/index.json".into(),
        json!({"valid":true,"value":{"title":"Gold project banner","meta":{"identifier":"gold"}}}),
    );
    let index = ResearchIndex::from(&workspace);
    let regex = SearchPattern::new("Gold.*banner", true, true).expect("valid regex");
    assert_eq!(index.search_with(&regex, CatalogSort::Alphabetical).len(), 1);
    let sensitive = SearchPattern::new("GOLD", false, true).expect("literal query");
    assert!(index.search_with(&sensitive, CatalogSort::Alphabetical).is_empty());
    let insensitive = SearchPattern::new("GOLD", false, false).expect("literal query");
    assert_eq!(index.search_with(&insensitive, CatalogSort::Alphabetical).len(), 1);
}
#[test]
fn test_maximum_workspace_projects_are_deterministic() {
    let files = (0..500)
        .map(|index| SuppliedFile {
            path: format!("activity-{index:03}.json"),
            content: "{}".into(),
        })
        .collect();
    let mut workspace = Workspace::default().replace(Selection { files, skipped: 0 });
    for file in &workspace.files {
        workspace.validations.insert(
            file.path.clone(),
            json!({"valid":true,"value":{"title":"Shared title","meta":{"identifier":"shared-project"}}}),
        );
    }
    let index = ResearchIndex::from(&workspace);
    assert_eq!(index.activities.len(), 500);
    assert_eq!(index.projects.len(), 1);
    assert_eq!(index.projects.first().expect("one project").paths.len(), 500);
    assert_eq!(index.search("shared", CatalogSort::Relevance).len(), 500);
    assert_eq!(
        index.search("shared", CatalogSort::Relevance).first().expect("matching activity").path,
        "activity-000.json"
    );
}
#[test]
fn test_related_activities_and_source_links() {
    let mut workspace = Workspace::default().replace(Selection {
        files: ["a.json", "b.json", "c.json"]
            .into_iter()
            .map(|path| SuppliedFile {
                path: path.into(),
                content: "{}".into(),
            })
            .collect(),
        skipped: 0,
    });
    workspace.validations.insert("a.json".into(), json!({"valid":true,"value":{"title":"Alpha","meta":{"identifier":"alpha","organizations":[{"name":"Lab"}],"pid":"https://doi.org/10.1000/example","related":[{"identifier":{"value":"gamma"},"relationType":"Related"},{"identifier":{"value":"beta"},"relationType":"Related","category":"sponsors"}]}}}));
    workspace.validations.insert(
        "b.json".into(),
        json!({"valid":true,"value":{"title":"Beta","meta":{"identifier":"beta","organizations":[{"name":"Lab"}],"pid":"10.1000/example"}}}),
    );
    workspace.validations.insert(
        "c.json".into(),
        json!({"valid":true,"value":{"title":"Gamma","meta":{"identifier":"gamma"}}}),
    );
    let index = ResearchIndex::from(&workspace);
    assert_eq!(
        index.related("a.json").iter().map(|activity| activity.path.as_str()).collect::<Vec<_>>(),
        ["c.json"]
    );
    assert!(index.related("b.json").is_empty());
    let source = WorkspaceSource {
        kind: "gitlab".into(),
        host: "gitlab.com".into(),
        project: "team/project".into(),
        path: String::new(),
        revision: "a".repeat(40),
    };
    assert!(source.link("a.json").unwrap().ends_with(&format!("/{}/a.json", source.revision)));
    assert!(source.link("data/field notes.json").unwrap().ends_with("/data/field%20notes.json"));
    assert!(source.link("data/field#notes?.json").unwrap().ends_with("/data/field%23notes%3F.json"));
    assert!(source.link("../outside.json").is_none());
    assert!(WorkspaceSource {
        host: "evil/path".into(),
        ..source
    }
    .link("a.json")
    .is_none());
}
#[test]
fn test_shared_research_index_reuses_until_content_changes() {
    let files = vec![SuppliedFile {
        path: "a.json".into(),
        content: "{}".into(),
    }];
    let mut workspace = Workspace::default().replace(Selection { files, skipped: 0 });
    workspace
        .validations
        .insert("a.json".into(), json!({"valid":true,"value":{"title":"A project"}}));
    let shared = crate::SharedResearchIndex::default();
    let first = shared.of(&workspace);
    assert_eq!(first.activities.len(), 1);
    assert!(
        alloc::rc::Rc::ptr_eq(&first, &shared.of(&workspace)),
        "unchanged content reuses the built index"
    );
    let emptied = Workspace {
        validations: alloc::collections::BTreeMap::new(),
        ..workspace.clone()
    };
    let rebuilt = shared.of(&emptied);
    assert!(!alloc::rc::Rc::ptr_eq(&first, &rebuilt), "changed content builds the index again");
    assert!(rebuilt.activities.is_empty());
}
#[test]
fn test_storage_estimates_retain_large_values_and_missing_state() {
    let status = StorageStatus::from(
        &json!({"bytes":1024,"failed":false,"persistent":true,"usage":6_u64 * 1024 * 1024 * 1024,"quota":300_u64 * 1024 * 1024 * 1024}),
    );
    assert_eq!(
        status,
        StorageStatus {
            bytes: 1024,
            failed: false,
            persistent: Some(true),
            quota: Some(300_u64 * 1024 * 1024 * 1024),
            usage: Some(6_u64 * 1024 * 1024 * 1024),
        }
    );
    let unknown = StorageStatus::from(&json!({}));
    assert_eq!(unknown, StorageStatus::default());
    assert_eq!(unknown.protection(), None, "a browser that cannot say makes no promise");
}
