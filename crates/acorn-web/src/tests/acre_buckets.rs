use acorn_web::acre_buckets::{BucketRequest, ConfiguredBucket, EntryKind, Provider, UnsupportedBucket};
use acorn_web::util::constants::acre_buckets::{CONFIGURATION_LIMIT, DIAGNOSTIC_LIMIT};
use serde_json::{json, Value};
use std::fs::read_to_string;
use std::path::Path;

fn buckets(buckets: Value) -> Vec<ConfiguredBucket> {
    ConfiguredBucket::read("config.json", &json!({ "buckets": buckets }).to_string()).unwrap()
}
fn detailed(provider: &str, location: &str) -> ConfiguredBucket {
    buckets(json!([{ "name": "entry", "repository": { "provider": provider, "location": location } }])).remove(0)
}
fn fixture(path: &str) -> String {
    read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}
fn reason(bucket: &ConfiguredBucket) -> Option<&str> {
    match bucket {
        | ConfiguredBucket::Unsupported(UnsupportedBucket { reason, .. }) => Some(reason),
        | ConfiguredBucket::Loadable(_) => None,
    }
}
fn refused(file_name: &str, content: &str) -> Vec<String> {
    ConfiguredBucket::read(file_name, content).unwrap_err()
}
fn sources(buckets: Value, wikis: Value) -> Vec<ConfiguredBucket> {
    ConfiguredBucket::read("config.json", &json!({ "buckets": buckets, "wikis": wikis }).to_string()).unwrap()
}

#[test]
fn test_bundled_example_loads_its_gitlab_bucket() {
    let classified = ConfiguredBucket::read(".acorn.json", &fixture("assets/examples/.acorn.json")).unwrap();
    let expected = BucketRequest {
        index: 0,
        kind: EntryKind::Bucket,
        name: Some("watershed".into()),
        project_id: Some(42),
        provider: Provider::GitLab,
        reference: String::new(),
        url: "https://gitlab.example/research/watershed".into(),
    };
    assert_eq!(classified, vec![ConfiguredBucket::Loadable(expected)]);
}
#[test]
fn test_detailed_revision_becomes_the_requested_reference() {
    let location = json!({ "scheme": "https", "uri": "https://github.com/owner/repo/tree/main/data", "revision": "v1.2.0" });
    let classified = buckets(json!([{ "repository": { "provider": "github", "location": location } }]));
    let request = classified.first().and_then(ConfiguredBucket::request).unwrap();
    assert_eq!(request.provider, Provider::GitHub);
    assert_eq!(request.reference, "v1.2.0");
    assert_eq!(request.url, "https://github.com/owner/repo/tree/main/data");
    assert_eq!(request.name, None);
}
#[test]
fn test_detailed_scheme_and_remote_git_reasons() {
    let file_scheme = json!({ "scheme": "file", "uri": "https://github.com/owner/repo" });
    let classified = buckets(json!([
        { "repository": { "provider": "github", "location": file_scheme } },
        { "repository": { "provider": "git", "location": "ssh://git@code.example/org/repo" } },
    ]));
    let reasons = classified.iter().map(reason).collect::<Vec<_>>();
    assert_eq!(
        reasons,
        vec![
            Some("Location 'https://github.com/owner/repo' declares a scheme other than https."),
            Some("Generic Git repositories are not supported; use a GitHub or GitLab repository."),
        ]
    );
}
#[test]
fn test_detailed_sources_follow_the_loader_url_rules() {
    let refused = [
        ("github", "owner/repo", "is not an HTTPS URL."),
        ("github", "http://github.com/owner/repo", "is not an HTTPS URL."),
        ("github", "https://gitlab.com/group/project", "is on the wrong host for this provider."),
        ("gitlab", "https://github.com/owner/repo", "is on the wrong host for this provider."),
        (
            "gitlab",
            "https://gitlab.example:8443/group/project",
            "has credentials, a query, a fragment or a port.",
        ),
        (
            "gitlab",
            "https://user@gitlab.example/group/project",
            "has credentials, a query, a fragment or a port.",
        ),
        (
            "github",
            "https://github.com/owner/repo?tab=readme",
            "has credentials, a query, a fragment or a port.",
        ),
        (
            "github",
            "https://github.com/owner/repo#readme",
            "has credentials, a query, a fragment or a port.",
        ),
        ("gitlab", "https://localhost/group/project", "is not on a public host."),
        ("gitlab", "https://127.0.0.1/group/project", "is not on a public host."),
        ("gitlab", "https://10.1.2.3/group/project", "is not on a public host."),
        ("gitlab", "https://172.20.0.1/group/project", "is not on a public host."),
        ("gitlab", "https://192.168.1.1/group/project", "is not on a public host."),
        ("gitlab", "https://gitlab/group/project", "is not on a public host."),
        ("gitlab", "https://[::1]/group/project", "is not on a public host."),
        (
            "gitlab",
            "https://gitlab.example/project",
            "does not name an owner or group and a project.",
        ),
        ("github", "https://github.com/owner", "does not name an owner or group and a project."),
        (
            "github",
            "https://github.com/owner/repo/issues/1",
            "is not a repository, folder (tree) or file (blob) URL.",
        ),
        (
            "gitlab",
            "https://gitlab.example/group/project/-/merge_requests/1",
            "is not a repository, folder (tree) or file (blob) URL.",
        ),
        ("github", "https://github.com/owner/repo/tree", "is missing its branch or revision."),
        ("gitlab", "https://0x7f.0.0.1/group/project", "is not on a public host."),
        ("gitlab", "https://0177.0.0.1/group/project", "is not on a public host."),
        ("gitlab", "https://127.1/group/project", "is not on a public host."),
    ];
    for (provider, location, expected) in refused {
        let bucket = detailed(provider, location);
        assert!(
            reason(&bucket).is_some_and(|reason| reason.ends_with(expected)),
            "{location}: {:?}",
            reason(&bucket)
        );
    }
    let accepted = [
        ("github", "https://github.com/owner/repo"),
        ("github", "https://www.github.com/owner/repo/blob/main/data/activity.json"),
        ("github", "https://GitHub.com:443/owner/repo/tree/main"),
        ("gitlab", "https://gitlab.example/group/subgroup/project"),
        ("gitlab", "https://gitlab.example/group/project/-/tree/main/data"),
        ("gitlab", "https://172.32.0.1/group/project"),
        ("github", "https://github.com/owner/repo?"),
        ("github", "https://github.com/owner/repo#"),
        ("gitlab", "https://@gitlab.example:/group/project"),
        ("gitlab", "https://8.8.8.8/group/project"),
    ];
    for (provider, location) in accepted {
        assert!(detailed(provider, location).request().is_some(), "{location}");
    }
}
#[test]
fn test_diagnostics_are_bounded() {
    let folders = (0..DIAGNOSTIC_LIMIT + 5)
        .map(|index| json!({ "id": format!("not a safe id {index}") }))
        .collect::<Vec<_>>();
    let diagnostics = refused("config.json", &json!({ "folders": folders }).to_string());
    assert_eq!(diagnostics.len(), DIAGNOSTIC_LIMIT);
    assert!(diagnostics.first().is_some_and(|diagnostic| diagnostic.contains("folders[0].id")));
}
#[test]
fn test_fixtures_classify_like_the_cli() {
    let cases = [
        ("with_github_buckets.json", 2, 0),
        ("with_remote_buckets.json", 3, 0),
        ("with_remote_buckets.yaml", 3, 0),
        ("with_buckets.jsonc", 0, 1),
        ("with_buckets_ornl.json", 8, 0),
        ("with_local_buckets.json", 0, 1),
        ("with_folders.json", 1, 1),
        ("with_folders.toml", 1, 1),
    ];
    for (name, loadable, unsupported) in cases {
        let classified = ConfiguredBucket::read(name, &fixture(&format!("../../tests/fixtures/config/{name}"))).unwrap();
        let requests = classified.iter().filter_map(ConfiguredBucket::request).collect::<Vec<_>>();
        assert_eq!((requests.len(), classified.len() - requests.len()), (loadable, unsupported), "{name}");
        assert!(classified.iter().enumerate().all(|(index, bucket)| match bucket {
            | ConfiguredBucket::Loadable(request) => request.index == index,
            | ConfiguredBucket::Unsupported(entry) => entry.index == index,
        }));
    }
    let github = ConfiguredBucket::read("x.json", &fixture("../../tests/fixtures/config/with_github_buckets.json")).unwrap();
    let providers = github
        .iter()
        .filter_map(ConfiguredBucket::request)
        .map(|request| (request.provider, request.project_id))
        .collect::<Vec<_>>();
    assert_eq!(providers, vec![(Provider::GitLab, Some(17410)), (Provider::GitHub, None)]);
    let local = ConfiguredBucket::read("x.jsonc", &fixture("../../tests/fixtures/config/with_buckets.jsonc")).unwrap();
    assert_eq!(
        local.first().and_then(reason),
        Some("Local paths and file: sources cannot be loaded in the browser.")
    );
}
#[test]
fn test_invalid_configurations_are_refused_before_classification() {
    let unknown = refused("config.json", r#"{"buckets": [], "unexpected": true}"#);
    assert!(!unknown.is_empty());
    let version = refused("config.json", r#"{"schemaVersion": "9.0.0"}"#);
    assert!(!version.is_empty());
    let malformed = refused("config.yaml", "buckets: [");
    assert!(!malformed.is_empty());
    let dangling = json!({ "buckets": [{ "name": "a", "source": "https://github.com/o/r" }], "folders": [{ "id": "f", "bucket": "missing" }] });
    assert!(refused("config.json", &dangling.to_string())
        .iter()
        .any(|diagnostic| diagnostic.contains("folders[0].bucket")));
    let extension = refused("config.txt", "{}");
    assert_eq!(extension.len(), 1);
    assert!(extension
        .iter()
        .all(|diagnostic| diagnostic.contains(".json, .jsonc, .ron, .toml, .yaml")));
    assert!(!refused("config.ron", "(buckets: [").is_empty());
    let oversized = format!("{{\"buckets\": [], \"members\": [\"{}\"]}}", "x".repeat(CONFIGURATION_LIMIT));
    assert!(refused("config.json", &oversized)
        .iter()
        .all(|diagnostic| diagnostic.contains("limited to 1048576 bytes")));
    assert!(ConfiguredBucket::read("CONFIG.YML", "buckets: []").unwrap().is_empty());
}
#[test]
fn test_opened_files_are_recognized_only_as_configurations_with_buckets_or_wikis() {
    let configuration = fixture("scripts/fixtures/acre-buckets.acorn.yaml");
    let recognized = ConfiguredBucket::recognize("acre-buckets.acorn.yaml", &configuration).map(|buckets| buckets.len());
    assert_eq!(recognized, Some(5));
    let wikis = r#"{"wikis": "https://github.com/owner/planning"}"#;
    assert_eq!(ConfiguredBucket::recognize(".acorn.json", wikis).map(|entries| entries.len()), Some(1));
    assert_eq!(ConfiguredBucket::recognize(".acorn.json", r#"{"schemaVersion": "2.0.0"}"#), None);
    assert_eq!(ConfiguredBucket::recognize("activity.json", r#"{"title": "A research activity"}"#), None);
    assert_eq!(ConfiguredBucket::recognize("notes.md", &configuration), None);
}
#[test]
fn test_paths_are_formatted_into_the_loaded_url() {
    let formatted = [
        (
            "gitlab",
            "https://GitLab.Example/group/./sub/../project/",
            "https://gitlab.example/group/project",
        ),
        (
            "gitlab",
            "https://gitlab.example/group/a%5Cb/project",
            "https://gitlab.example/group/a/b/project",
        ),
        (
            "gitlab",
            "https://gitlab.example/group/%2e%2e/%2e%2e/project/x",
            "https://gitlab.example/project/x",
        ),
        ("github", "https://github.com/owner/re%07po", "https://github.com/owner/repo"),
        ("github", "https://github.com/owner/my%20repo", "https://github.com/owner/my%20repo"),
    ];
    for (provider, location, expected) in formatted {
        let bucket = detailed(provider, location);
        assert_eq!(bucket.request().map(|request| request.url.as_str()), Some(expected), "{location}");
    }
}
#[test]
fn test_request_summary_counts_buckets_and_wikis() {
    let summary = |buckets: Value, wikis: Value| {
        let requests = sources(buckets, wikis)
            .iter()
            .filter_map(ConfiguredBucket::request)
            .cloned()
            .collect::<Vec<_>>();
        BucketRequest::summary(&requests)
    };
    let (first, second) = ("https://github.com/owner/first", "https://github.com/owner/second");
    assert_eq!(summary(json!([]), json!([])), "0 buckets");
    assert_eq!(summary(json!([first]), json!([])), "1 bucket");
    assert_eq!(summary(json!([]), json!([first, second])), "2 wikis");
    assert_eq!(
        summary(json!([first, "https://github.com/owner/third"]), json!([second])),
        "2 buckets and 1 wiki"
    );
}
#[test]
fn test_ron_configuration_classifies_like_its_json_twin() {
    let ron = ConfiguredBucket::read("equivalent.ron", &fixture("../../tests/fixtures/config/ron/equivalent.ron")).unwrap();
    let json = ConfiguredBucket::read("equivalent.json", &fixture("../../tests/fixtures/config/ron/equivalent.json")).unwrap();
    assert_eq!(ron, json);
    assert_eq!(
        ron.first().and_then(reason),
        Some("Local paths and file: sources cannot be loaded in the browser.")
    );
    let request = ron.get(1).and_then(ConfiguredBucket::request).unwrap();
    assert_eq!(
        (request.provider, request.project_id, request.url.as_str()),
        (Provider::GitLab, Some(42), "https://gitlab.example/research/reviewed")
    );
    assert!(ConfiguredBucket::read("CONFIG.RON", "(buckets: [])").unwrap().is_empty());
}
#[test]
fn test_source_strings_are_never_loaded_as_github_shorthand() {
    let classified = buckets(json!([
        "owner/repo",
        "file:./bucket",
        "C:\\data\\bucket",
        "https://github.com/owner/repo",
        "https://code.example/group/project"
    ]));
    let local = "Local paths and file: sources cannot be loaded in the browser.";
    assert_eq!(classified.iter().take(3).map(reason).collect::<Vec<_>>(), vec![Some(local); 3]);
    let providers = classified
        .iter()
        .filter_map(ConfiguredBucket::request)
        .map(|request| request.provider)
        .collect::<Vec<_>>();
    assert_eq!(providers, vec![Provider::GitHub, Provider::GitLab]);
}
#[test]
fn test_unsupported_providers_keep_their_location_and_name() {
    let classified = buckets(json!([
        { "name": "models", "repository": { "provider": "huggingface", "location": "https://huggingface.co/org/data" } },
        { "name": "image", "repository": { "provider": "oci", "location": "oci://registry.example/org/image" } },
        { "name": "mirror", "repository": { "provider": "git", "location": "https://git.example/org/repo.git" } },
    ]));
    let expected = [
        (
            "models",
            "https://huggingface.co/org/data",
            "Hugging Face buckets are not supported in the workspace.",
        ),
        (
            "image",
            "oci://registry.example/org/image",
            "OCI buckets are not supported in the workspace.",
        ),
        (
            "mirror",
            "https://git.example/org/repo.git",
            "Generic Git repositories are not supported; use a GitHub or GitLab repository.",
        ),
    ];
    for (index, (bucket, (name, location, reason))) in classified.iter().zip(expected).enumerate() {
        let entry = UnsupportedBucket {
            index,
            kind: EntryKind::Bucket,
            location: location.into(),
            name: Some(name.into()),
            reason: reason.into(),
        };
        assert_eq!(bucket, &ConfiguredBucket::Unsupported(entry));
    }
}
#[test]
fn test_wikis_follow_buckets_with_their_own_scope_and_positions() {
    let classified = sources(
        json!(["https://github.com/owner/repo"]),
        json!([
            "https://github.com/owner/planning",
            { "name": "roadmap", "source": "https://gitlab.example/group/project/-/tree/main/.wiki" },
            "./.wiki",
        ]),
    );
    let requests = classified.iter().filter_map(ConfiguredBucket::request).collect::<Vec<_>>();
    let found = requests
        .iter()
        .map(|request| (request.kind.scope(), request.index, request.title()))
        .collect::<Vec<_>>();
    assert_eq!(
        found,
        vec![
            ("bucket", 0, "Bucket 1".to_string()),
            ("wiki", 0, "Wiki 1".to_string()),
            ("wiki", 1, "roadmap".to_string())
        ]
    );
    assert_eq!(
        classified.last().and_then(reason),
        Some("Local paths and file: sources cannot be loaded in the browser.")
    );
}
#[test]
fn test_wikis_included_in_a_listed_bucket_are_not_loaded_twice() {
    let pinned = |revision: &str| json!({ "source": { "provider": "github", "location": { "scheme": "https", "uri": "https://github.com/owner/repo", "revision": revision } } });
    let cases = [
        (json!("https://github.com/owner/repo"), json!("https://github.com/owner/repo"), true),
        (
            json!("https://github.com/owner/repo/tree/main/data"),
            json!("https://github.com/owner/repo/tree/main/data/.wiki"),
            true,
        ),
        (
            json!("https://github.com/owner/repo/tree/main/data"),
            json!("https://github.com/owner/repo/tree/main/database"),
            false,
        ),
        (
            json!("https://github.com/owner/repo"),
            json!("https://github.com/owner/repository"),
            false,
        ),
        (json!("./repo"), json!("https://github.com/owner/repo"), false),
        (pinned("v1"), pinned("v1"), true),
        (pinned("v1"), pinned("v2"), false),
    ];
    for (bucket, wiki, included) in cases {
        let classified = sources(json!([bucket]), json!([wiki]));
        let expected = included.then_some("Already included in Bucket 1.");
        assert_eq!(classified.last().and_then(reason), expected, "{bucket} and {wiki}");
    }
}
#[test]
fn test_wikis_refuse_files_and_name_themselves() {
    let classified = sources(
        json!([]),
        json!([
            "https://github.com/owner/repo/blob/main/.wiki/index.md",
            { "source": { "provider": "oci", "location": "oci://registry.example/org/image" } },
        ]),
    );
    let reasons = classified.iter().filter_map(reason).collect::<Vec<_>>();
    assert_eq!(
        reasons,
        vec![
            "GitHub location 'https://github.com/owner/repo/blob/main/.wiki/index.md' is a file URL; a wiki needs a repository or folder URL.",
            "OCI wikis are not supported in the workspace.",
        ]
    );
}
