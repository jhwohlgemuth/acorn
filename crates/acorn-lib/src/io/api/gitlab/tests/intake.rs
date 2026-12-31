use super::*;
use crate::analyzer::host::discovery::{group_artifacts, ArtifactCandidate, Candidate};
use crate::io::api::citeas;
use crate::io::api::gitlab::intake::{verified_command_author, Authorization, Report};
use crate::io::api::gitlab::{webhook, HookActor, Note, WorkItem, WorkItemUser};
use crate::test::server::TestServer;
use crate::util::constants::app::WORK_ITEM_REPORT_MARKER;
use acorn_schema::pid::{Identifier, PID};
use acorn_schema::standard::cff::{Agent, Cff, Person};
use acorn_schema::validation::Validate;
use alloc::sync::Arc;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use std::sync::Mutex;

#[derive(Clone, Default)]
struct TestState {
    publication: Arc<Mutex<Vec<serde_json::Value>>>,
    written: Arc<Mutex<Vec<serde_json::Value>>>,
    repository_url: Arc<Mutex<String>>,
}
fn note_json(identifier: u64, body: &str, author_id: u64) -> serde_json::Value {
    serde_json::json!({
        "id": identifier,
        "body": body,
        "author": {"id": author_id, "username": format!("user-{author_id}"), "bot": author_id == 99},
        "system": false,
        "confidential": false,
        "internal": false
    })
}
/// Citation file that intake generates from the given one, after checking that it is valid and reads back unchanged.
fn generated(cff: serde_json::Value) -> Cff {
    let mut content = serde_json::json!({"cff-version": "1.2.0", "title": "River Survey", "message": "Cite this", "doi": "10.1234/river-survey"});
    content.as_object_mut().unwrap().extend(cff.as_object().unwrap().clone());
    let source = serde_json::from_value::<Cff>(content).unwrap();
    let generated = ArtifactCandidate::from(source).classify(None).cff.unwrap();
    generated.validate().unwrap();
    let written = serde_norway::to_string(&generated).unwrap();
    assert_eq!(serde_norway::from_str::<Cff>(&written).unwrap(), generated);
    generated
}
fn people(cff: &Cff) -> Vec<&Person> {
    cff.authors
        .iter()
        .filter_map(|author| match author {
            | Agent::Person(person) => Some(person),
            | Agent::Entity(_) => None,
        })
        .collect()
}
fn with_citation_publication(router: Router<TestState>) -> Router<TestState> {
    router
        .route(
            "/api/v4/projects/30",
            get(|| async { Json(serde_json::json!({"id": 30, "default_branch": "main"})) }),
        )
        .route(
            "/api/v4/projects/30/repository/branches/main",
            get(|| async { Json(serde_json::json!({"name": "main", "commit": {"id": "base-sha"}})) }),
        )
        .route(
            "/api/v4/projects/30/repository/branches",
            post(
                |Json(body): Json<serde_json::Value>| async move { Json(serde_json::json!({"name": body["branch"], "commit": {"id": "base-sha"}})) },
            ),
        )
        .route(
            "/api/v4/projects/30/repository/commits",
            post(|State(state): State<TestState>, Json(body): Json<serde_json::Value>| async move {
                state.publication.lock().unwrap().push(body);
                Json(serde_json::json!({"id": "citation-commit", "web_url": "https://gitlab.example/commit"}))
            }),
        )
        .route(
            "/api/v4/projects/30/merge_requests",
            get(|| async { Json(serde_json::json!([])) }).post(|Json(body): Json<serde_json::Value>| async move {
                Json(serde_json::json!({
                    "iid": 9,
                    "source_branch": body["source_branch"],
                    "state": "opened",
                    "web_url": "https://gitlab.example/merge_requests/9"
                }))
            }),
        )
}
fn written_note(body: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": 80,
        "body": body.get("body").and_then(serde_json::Value::as_str).unwrap_or_default(),
        "author": {"id": 99, "username": "acorn-bot", "bot": true},
        "system": false,
        "confidential": false,
        "internal": false
    })
}
#[test]
fn citeas_metadata_completes_a_doi_candidate() {
    let identifier = Identifier::new("doi:10.1234/example").normalized().unwrap();
    let candidate = ArtifactCandidate {
        identifiers: vec![identifier],
        ..ArtifactCandidate::default()
    };
    let citations = citeas::Citations {
        metadata: citeas::Metadata {
            title: "Enriched result".to_string(),
            author: vec![citeas::Author {
                given: "Alice".to_string(),
                family: "Example".to_string(),
            }],
            url: "https://doi.org/10.1234/example".to_string(),
            ..citeas::Metadata::default()
        },
        ..citeas::Citations::default()
    };
    let enriched = candidate.apply_citeas(citations);
    assert_eq!(enriched.title.as_deref(), Some("Enriched result"));
    assert_eq!(enriched.authors, ["Alice Example"]);
    assert!(enriched.classify(None).cff.is_some());
}
#[test]
fn command_matching_requires_an_exact_trimmed_line() {
    assert!(webhook::check_requested(" /acorn check \n"));
    assert!(!webhook::check_requested("Please /acorn check"));
    assert!(!webhook::check_requested("/acorn check now"));
    let command = Note::WorkItem {
        identifier: 10,
        body: "/acorn check".to_string(),
        author: WorkItemUser::new(1, "user-1", false),
        system: false,
        confidential: false,
        internal: false,
    };
    assert_eq!(
        verified_command_author(core::slice::from_ref(&command), 10, &HookActor::new(30, 1, "user-1", false)),
        Some(1)
    );
    assert_eq!(verified_command_author(&[command], 10, &HookActor::new(30, 2, "user-2", false)), None);
}
#[test]
fn content_excludes_commands_and_non_human_or_later_notes() {
    let item = WorkItem {
        identifier: 10,
        iid: 7,
        project_id: 30,
        title: "Result".to_string(),
        description: "doi:10.1234/example".to_string(),
        author: WorkItemUser::new(1, "user-1", false),
        issue_type: "issue".to_string(),
        labels: vec![],
        confidential: false,
    };
    let note = |identifier, body: &str, author, system| Note::WorkItem {
        identifier,
        body: body.to_string(),
        author,
        system,
        confidential: false,
        internal: false,
    };
    let content = item.content(
        &[
            note(2, "Human context", WorkItemUser::new(2, "user-2", false), false),
            note(3, "/acorn check", WorkItemUser::new(2, "user-2", false), false),
            note(4, "Bot context", WorkItemUser::new(9, "user-9", true), false),
            note(5, "System context", WorkItemUser::new(2, "user-2", false), true),
            note(11, "Later context", WorkItemUser::new(2, "user-2", false), false),
        ],
        10,
        9,
    );
    assert!(content.contains("Human context"));
    assert!(!content.contains("/acorn check"));
    assert!(!content.contains("Bot context"));
    assert!(!content.contains("System context"));
    assert!(!content.contains("Later context"));
}
#[tokio::test]
async fn creator_issue_intake_reports_multiple_incomplete_artifacts() {
    let state = TestState::default();
    let router = with_citation_publication(
        Router::new()
            .route("/api/v4/user", get(|| async { Json(serde_json::json!({"id": 99})) }))
            .route(
                "/api/v4/projects/30/issues/7",
                get(|| async {
                    Json(serde_json::json!({
                        "id": 70,
                        "iid": 7,
                        "project_id": 30,
                        "title": "Research outputs",
                        "description": "https://example.org/first https://example.org/second",
                        "author": {"id": 1, "username": "scientist"},
                        "issue_type": "issue"
                    }))
                }),
            )
            .route(
                "/api/v4/projects/30/issues/7/notes",
                get(|| async { Json(serde_json::json!([note_json(2, "Human context", 3), note_json(10, "/acorn check", 1)])) }).post(
                    |State(state): State<TestState>, Json(body): Json<serde_json::Value>| async move {
                        state.written.lock().unwrap().push(body.clone());
                        Json(written_note(&body))
                    },
                ),
            ),
    )
    .with_state(state.clone());
    let server = TestServer::start(router).await.unwrap();
    let options = Options::with_token("outbound")
        .domain(&server.base_url)
        .identifier("30")
        .internal_identifier("7")
        .build();
    let report = Report::analyze(&options, &HookActor::new(30, 1, "user-1", false), 10).await.unwrap();
    assert_eq!(report.authorization, Authorization::Creator);
    assert_eq!(report.candidates.len(), 2);
    assert!(report.candidates.iter().all(|candidate| candidate.cff.is_none()));
    assert_eq!(state.written.lock().unwrap().len(), 1);
    server.stop().await.unwrap();
}
#[test]
fn embedded_cff_is_complete_and_identifier_only_candidate_is_excluded() {
    let content = "```cff\ncff-version: 1.2.0\ntitle: Existing result\nmessage: Cite this\nabstract: A complete software description\nkeywords: [ai, hpc]\nrepository-code: https://gitlab.com/example/project\nauthors:\n  - family-names: Example\n    given-names: Alice\ncontact:\n  - family-names: Contact\n    given-names: Casey\n    orcid: https://orcid.org/0000-0002-2057-9115\n    email: contact@example.org\ndoi: 10.1234/example\nidentifiers:\n  - type: other\n    value: hdl:10013/epic.10033\n```";
    let candidate = ArtifactCandidate::from(Cff::embedded(content).into_iter().next().unwrap());
    assert_eq!(candidate.description.as_deref(), Some("A complete software description"));
    assert_eq!(candidate.keywords, ["artificial-intelligence", "high-performance-computing"]);
    assert_eq!(candidate.websites[0].url(), Some("https://gitlab.com/example/project"));
    assert_eq!(candidate.contact.as_ref().and_then(Candidate::email), Some("contact@example.org"));
    assert!(candidate
        .identifiers
        .iter()
        .any(|identifier| identifier.kind == PID::Handle && identifier.value == "10013/epic.10033"));
    assert!(candidate.classify(None).cff.is_some());
    let identifier = Identifier::new("https://example.org/artifact").normalized().unwrap();
    let excluded = ArtifactCandidate {
        identifiers: vec![identifier],
        ..ArtifactCandidate::default()
    }
    .classify(Some("metadata unavailable".to_string()));
    assert_eq!(excluded.missing, ["Title", "Authors"]);
    assert!(excluded.cff.is_none());
}
#[tokio::test]
async fn existing_gitlab_repository_cff_completes_candidate() {
    let state = TestState::default();
    let cff = "cff-version: 1.2.0\ntitle: Repository result\nmessage: Cite this\ndate-released: 2024-03-01\nlicense: MIT\nauthors:\n  - family-names: Example\n    given-names: Alice\n    orcid: https://orcid.org/0000-0002-1825-0097\n";
    let encoded_cff = data_encoding::BASE64.encode(cff.as_bytes());
    let router = with_citation_publication(
        Router::new()
            .route("/api/v4/user", get(|| async { Json(serde_json::json!({"id": 99})) }))
            .route(
                "/api/v4/projects/30/issues/7",
                get(|State(state): State<TestState>| async move {
                    let repository_url = state.repository_url.lock().unwrap().clone();
                    Json(serde_json::json!({
                        "id": 70,
                        "iid": 7,
                        "project_id": 30,
                        "title": "Repository output",
                        "description": repository_url,
                        "author": {"id": 1, "username": "scientist"},
                        "issue_type": "issue"
                    }))
                }),
            )
            .route(
                "/api/v4/projects/group%2Fproject/repository/files/CITATION.cff",
                get(move || {
                    let encoded_cff = encoded_cff.clone();
                    async move {
                        Json(serde_json::json!({
                            "file_path": "CITATION.cff",
                            "size": cff.len(),
                            "encoding": "base64",
                            "content": encoded_cff
                        }))
                    }
                }),
            )
            .route(
                "/api/v4/projects/30/issues/7/notes",
                get(|| async { Json(serde_json::json!([note_json(10, "/acorn check", 1)])) }).post(
                    |State(state): State<TestState>, Json(body): Json<serde_json::Value>| async move {
                        state.written.lock().unwrap().push(body.clone());
                        Json(written_note(&body))
                    },
                ),
            ),
    )
    .with_state(state.clone());
    let server = TestServer::start(router).await.unwrap();
    *state.repository_url.lock().unwrap() = format!("{}/group/project", server.base_url);
    let options = Options::with_token("outbound")
        .domain(&server.base_url)
        .identifier("30")
        .internal_identifier("7")
        .build();
    let report = Report::analyze(&options, &HookActor::new(30, 1, "user-1", false), 10).await.unwrap();
    assert_eq!(report.candidates.len(), 1);
    let candidate = report.candidates.first().unwrap();
    assert_eq!(candidate.artifact.title.as_deref(), Some("Repository result"));
    assert!(candidate.cff.is_some());
    let publication = state.publication.lock().unwrap().clone();
    assert_eq!(publication.len(), 1);
    let published = serde_norway::from_str::<Cff>(publication[0]["actions"][0]["content"].as_str().unwrap()).unwrap();
    assert_eq!(published.date_released.as_deref(), Some("2024-03-01"));
    assert_eq!(published.license.unwrap().into_vec(), ["MIT"]);
    assert_eq!(
        people(candidate.cff.as_ref().unwrap())[0].orcid.as_deref(),
        Some("https://orcid.org/0000-0002-1825-0097")
    );
    assert!(publication[0]["actions"][0]["file_path"]
        .as_str()
        .is_some_and(|path| path.starts_with("citations/work-items/7/scientist-")));
    server.stop().await.unwrap();
}
#[tokio::test]
async fn maintainer_task_intake_updates_existing_report_with_embedded_cff() {
    let state = TestState::default();
    let cff = "```cff\ncff-version: 1.2.0\ntitle: Existing result\nmessage: Cite this\nauthors:\n  - family-names: Example\n    given-names: Alice\ndoi: 10.1234/example\n```";
    let notes = vec![
        note_json(2, cff, 1),
        note_json(10, "/acorn check", 2),
        note_json(80, WORK_ITEM_REPORT_MARKER, 99),
    ];
    let router = with_citation_publication(
        Router::new()
            .route("/api/v4/user", get(|| async { Json(serde_json::json!({"id": 99})) }))
            .route(
                "/api/v4/projects/30/issues/7",
                get(|| async {
                    Json(serde_json::json!({
                        "id": 70,
                        "iid": 7,
                        "project_id": 30,
                        "title": "Task result",
                        "description": "",
                        "author": {"id": 1, "username": "scientist"},
                        "issue_type": "task"
                    }))
                }),
            )
            .route(
                "/api/v4/projects/30/members/all/2",
                get(|| async { Json(serde_json::json!({"id": 2, "access_level": 40})) }),
            )
            .route(
                "/api/v4/projects/30/issues/7/notes",
                get(move || {
                    let notes = notes.clone();
                    async move { Json(notes) }
                }),
            )
            .route(
                "/api/v4/projects/30/issues/7/notes/80",
                put(|State(state): State<TestState>, Json(body): Json<serde_json::Value>| async move {
                    state.written.lock().unwrap().push(body.clone());
                    Json(written_note(&body))
                }),
            ),
    )
    .with_state(state.clone());
    let server = TestServer::start(router).await.unwrap();
    let options = Options::with_token("outbound")
        .domain(&server.base_url)
        .identifier("30")
        .internal_identifier("7")
        .build();
    let report = Report::analyze(&options, &HookActor::new(30, 2, "user-2", false), 10).await.unwrap();
    assert_eq!(report.authorization, Authorization::Maintainer);
    assert_eq!(report.candidates.len(), 1);
    assert!(report.candidates.first().unwrap().cff.is_some());
    {
        let written = state.written.lock().unwrap();
        assert_eq!(written.len(), 1);
        assert!(written
            .first()
            .unwrap()
            .get("body")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|body| body.contains("Existing result")));
    }
    server.stop().await.unwrap();
}
#[tokio::test]
async fn reporter_and_membership_lookup_failure_are_denied_safely() {
    for member_response in [
        (StatusCode::OK, serde_json::json!({"id": 2, "access_level": 20})),
        (StatusCode::INTERNAL_SERVER_ERROR, serde_json::json!({"message": "lookup failed"})),
    ] {
        let state = TestState::default();
        let router = Router::new()
            .route("/api/v4/user", get(|| async { Json(serde_json::json!({"id": 99})) }))
            .route(
                "/api/v4/projects/30/issues/7",
                get(|| async {
                    Json(serde_json::json!({
                        "id": 70,
                        "iid": 7,
                        "project_id": 30,
                        "title": "Restricted result",
                        "description": "https://example.org/private",
                        "author": {"id": 1, "username": "scientist"},
                        "issue_type": "issue"
                    }))
                }),
            )
            .route(
                "/api/v4/projects/30/members/all/2",
                get(move || {
                    let (status, body) = member_response.clone();
                    async move { (status, Json(body)) }
                }),
            )
            .route(
                "/api/v4/projects/30/issues/7/notes",
                get(|| async { Json(serde_json::json!([note_json(10, "/acorn check", 2)])) }).post(
                    |State(state): State<TestState>, Json(body): Json<serde_json::Value>| async move {
                        state.written.lock().unwrap().push(body.clone());
                        Json(written_note(&body))
                    },
                ),
            )
            .with_state(state.clone());
        let server = TestServer::start(router).await.unwrap();
        let options = Options::with_token("outbound")
            .domain(&server.base_url)
            .identifier("30")
            .internal_identifier("7")
            .build();
        let report = Report::analyze(&options, &HookActor::new(30, 2, "user-2", false), 10).await.unwrap();
        assert!(matches!(report.authorization, Authorization::Denied { .. }));
        assert!(report.candidates.is_empty());
        assert!(state
            .written
            .lock()
            .unwrap()
            .first()
            .unwrap()
            .get("body")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|body| body.contains("No repository changes were made")));
        server.stop().await.unwrap();
    }
}
#[test]
fn test_generated_cff_keeps_authors_as_stated() {
    let content = include_str!("../../../../../../../tests/fixtures/enrichment/provider.json");
    let fixture = serde_json::from_str::<serde_json::Value>(content).unwrap()["cff"].clone();
    let cff = generated(fixture);
    let people = people(&cff);
    let names = people
        .iter()
        .map(|person| [&person.given_names, &person.name_particle, &person.family_names].map(|part| part.as_deref().unwrap_or_default()))
        .collect::<Vec<_>>();
    assert_eq!(names, [["Josiah", "", "Carberry"], ["Sam", "van", "Rivers"]]);
    assert_eq!(people[0].orcid.as_deref(), Some("https://orcid.org/0000-0002-1825-0097"));
    assert_eq!(people[1].orcid, None);
    assert!(matches!(&cff.authors[2], Agent::Entity(entity) if entity.name == "River Survey Team"));
    assert_eq!(cff.date_released.as_deref(), Some("2024-03-01"));
    assert_eq!(cff.license.unwrap().into_vec(), ["MIT"]);
}
#[test]
fn test_generated_cff_keeps_licenses_and_suffixes() {
    let cff = generated(serde_json::json!({
        "license": ["Apache-2.0", "MIT"],
        "license-url": "https://example.org/license",
        "authors": [{"given-names": "Ada", "family-names": "Lake", "name-suffix": "Jr."}],
    }));
    assert_eq!(cff.license.as_ref().unwrap().to_vec(), ["Apache-2.0", "MIT"]);
    assert_eq!(cff.license_url.as_deref(), Some("https://example.org/license"));
    assert_eq!(people(&cff)[0].family_names.as_deref(), Some("Lake"));
    assert_eq!(people(&cff)[0].name_suffix.as_deref(), Some("Jr."));
}
#[test]
fn test_generated_cff_leaves_out_invalid_licenses() {
    for (license, address) in [
        (serde_json::json!("Proprietary"), "see LICENSE.txt"),
        (serde_json::json!(["MIT", "Proprietary"]), "ftp://example.org/license"),
        (serde_json::json!(" "), "https://"),
    ] {
        let cff = generated(serde_json::json!({
            "license": license,
            "license-url": address,
            "authors": [{"given-names": "Ada", "family-names": "Lake"}],
        }));
        assert_eq!((cff.license, cff.license_url), (None, None), "{license} {address}");
    }
}
#[test]
fn test_generated_cff_leaves_out_uncertain_values() {
    let cff = generated(serde_json::json!({
        "date-released": "2024-03",
        "authors": [
            {"given-names": "Sam", "family-names": "Rivers", "orcid": "https://orcid.org/0000-0002-1825-0097"},
            {"given-names": "Sam", "family-names": "Rivers"},
        ],
    }));
    assert_eq!(people(&cff).len(), 2);
    assert!(people(&cff).iter().all(|person| person.orcid.is_none()));
    assert_eq!(cff.date_released, None);
    assert_eq!(cff.license, None);
    assert_eq!(cff.license_url, None);
}
#[test]
fn test_generated_cff_takes_the_license_from_one_file() {
    let candidate = |fields: serde_json::Value| {
        let mut content = serde_json::json!({
            "cff-version": "1.2.0",
            "title": "River Survey",
            "message": "Cite this",
            "doi": "10.1234/river-survey",
            "authors": [{"given-names": "Ada", "family-names": "Lake"}],
        });
        content.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
        ArtifactCandidate::from(serde_json::from_value::<Cff>(content).unwrap())
    };
    let address = "https://example.org/custom-license";
    let licensed = || candidate(serde_json::json!({"license": "MIT"}));
    let custom = || candidate(serde_json::json!({"license-url": address}));
    let stated = |first: ArtifactCandidate, second: ArtifactCandidate| {
        let merged = group_artifacts(vec![first, second]);
        assert_eq!(merged.len(), 1);
        let cff = merged.into_iter().next().unwrap().classify(None).cff.unwrap();
        (cff.license.map(|license| license.into_vec()), cff.license_url)
    };
    assert_eq!(stated(licensed(), custom()), (Some(vec!["MIT".to_string()]), None));
    assert_eq!(stated(custom(), licensed()), (None, Some(address.to_string())));
}
#[test]
fn test_generated_cff_without_typed_evidence_has_names_only() {
    let candidate = ArtifactCandidate {
        authors: vec!["Alice Example".to_string()],
        identifiers: vec![Identifier::new("doi:10.1234/example").normalized().unwrap()],
        title: Some("Result".to_string()),
        ..ArtifactCandidate::default()
    };
    let cff = candidate.classify(None).cff.unwrap();
    let content = serde_json::to_value(&cff).unwrap();
    assert_eq!(
        content["authors"],
        serde_json::json!([{"given-names": "Alice", "family-names": "Example"}])
    );
    assert!(["date-released", "license", "license-url"]
        .iter()
        .all(|field| content.get(field).is_none()));
}
