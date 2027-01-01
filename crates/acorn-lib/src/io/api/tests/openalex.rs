use crate::io::api::openalex::{self, Options, Work};
use crate::io::api::Endpoint;
use crate::io::workflow::EnrichmentResult;
use acorn_schema::standard::rads::ResearchOutput;
use acorn_schema::validation::Validate;
use color_eyre::eyre::eyre;

fn work() -> Work {
    serde_json::from_value(serde_json::json!({
        "id": "https://openalex.org/W2741809807",
        "doi": "https://doi.org/10.1038/nature12373",
        "title": "Example work",
        "type": "article",
        "publication_date": "2024-01-31",
        "authorships": [{
            "author_position": "first",
            "is_corresponding": true,
            "author": {
                "id": "https://openalex.org/A1",
                "display_name": "Example Researcher",
                "orcid": "https://orcid.org/0000-0002-1825-0097"
            },
            "institutions": [{
                "id": "https://openalex.org/I1",
                "display_name": "Oak Ridge National Laboratory",
                "ror": "https://ror.org/01qz5mb56"
            }]
        }],
        "grants": [{
            "funder": "https://openalex.org/F1",
            "funder_display_name": "Example Funder",
            "award_id": "AWARD-1"
        }],
        "open_access": {
            "is_oa": true,
            "oa_status": "gold",
            "oa_url": "https://example.org/work"
        },
        "primary_location": {
            "landing_page_url": "https://example.org/work",
            "pdf_url": null,
            "license": "cc-by"
        },
        "best_oa_location": {
            "landing_page_url": "https://example.org/work",
            "pdf_url": "https://example.org/work.pdf",
            "license": "cc-by"
        },
        "keywords": [{"display_name": "Research data", "score": 0.8}]
    }))
    .expect("OpenAlex work fixture should deserialize")
}

#[tokio::test]
async fn test_authenticated_work_uses_bounded_header_only_transport() {
    use crate::io::api::Configuration;
    use crate::io::http::{HttpRequest, HttpResponse, HttpService};
    struct Provider;
    #[async_trait::async_trait]
    impl HttpService for Provider {
        async fn execute(&self, request: HttpRequest) -> crate::io::ApiResult<HttpResponse> {
            assert_eq!(request.headers.get("authorization").unwrap(), "Bearer fixture-openalex-key");
            assert!(!request.url.contains("api_key"));
            assert!(!request.url.contains("fixture-openalex-key"));
            assert!(request.url.starts_with("https://api.openalex.org/works/doi:"));
            assert!(!request.follow_redirects);
            assert!(!request.allow_anonymous_fallback);
            assert_eq!(request.max_response_bytes, Some(4 * 1024 * 1024));
            Ok(HttpResponse {
                body: serde_json::to_vec(&work()).unwrap(),
                headers: http::HeaderMap::new(),
                status_code: 200,
            })
        }
    }
    let mut options = Options::default().with_domain("api.openalex.org").with_identifier("10.1038/nature12373");
    options.token = "fixture-openalex-key".to_string().into();
    let result = openalex::work_with(&options, &Provider).await.unwrap();
    assert_eq!(result.title, "Example work");
}
#[tokio::test]
async fn test_search_sends_words_and_skips_incomplete_records() {
    use super::transport::Transport;
    let body = serde_json::json!({"meta": {}, "results": [work(), {"id": "https://openalex.org/W1", "title": null, "type": "article"}]});
    let transport = Transport::replying(200, body.to_string());
    let options = Options::default();
    let works = openalex::search_with(&options, "Corrosion, slowed|or: \"not\"?", 5, &transport)
        .await
        .unwrap();
    assert_eq!(works.iter().map(|work| work.title.as_str()).collect::<Vec<_>>(), ["Example work"]);
    let url = &transport.requests()[0].url;
    assert!(url.starts_with("https://api.openalex.org/works?"), "{url}");
    assert!(url.contains("filter=title.search%3ACorrosion%20slowed%20or%20not&per-page=5"), "{url}");
    assert!(openalex::search_with(&options, " ?! ", 5, &transport).await.is_err());
    assert_eq!(transport.requests().len(), 1, "a title without words sends nothing");
}
#[test]
fn test_endpoint_uses_application_configuration() {
    let endpoint = Endpoint::from_template("openalex").expect("OpenAlex endpoint should be configured");
    let resource = endpoint.resources.first().expect("OpenAlex should configure a work resource");
    assert_eq!(endpoint.domain, "api.openalex.org");
    assert_eq!(resource.name, "work");
    assert_eq!(resource.template, "{{ base }}/works/doi:{{ identifier }}{{ query }}");
}
#[test]
fn test_work_failure_preserves_previous_success() {
    let first = openalex::merge_work_result(
        EnrichmentResult {
            data: Vec::new(),
            conflicts: Vec::new(),
            decisions: Vec::new(),
            failures: Vec::new(),
            report: None,
        },
        "10.1038/nature12373".to_string(),
        Ok(work()),
    );
    let result = openalex::merge_work_result(first, "10.1000/missing".to_string(), Err(eyre!("not found")));
    assert_eq!(result.data.len(), 1);
    assert_eq!(result.failures.len(), 1);
    assert!(result.failures[0].contains("10.1000/missing"));
}
#[test]
fn test_work_maps_to_valid_structured_output() {
    let output = ResearchOutput::from(work());
    assert!(output.validate().is_ok());
    assert_eq!(output.doi.as_deref(), Some("10.1038/nature12373"));
    assert_eq!(output.contributors.as_ref().map(Vec::len), Some(1));
    assert_eq!(output.funding.as_ref().map(Vec::len), Some(1));
    assert_eq!(output.websites.as_ref().map(Vec::len), Some(2));
    assert_eq!(output.keywords, vec!["Research data".to_string()]);
}
#[test]
fn test_work_merges_missing_fields_into_existing_output() {
    let existing = ResearchOutput::init()
        .doi("10.1038/nature12373".to_string())
        .title("Existing title".to_string())
        .build();
    let result = openalex::merge_work_result(
        EnrichmentResult {
            data: vec![existing],
            conflicts: Vec::new(),
            decisions: Vec::new(),
            failures: Vec::new(),
            report: None,
        },
        "10.1038/nature12373".to_string(),
        Ok(work()),
    );
    let output = result.data.first().expect("Merged output should be retained");
    assert_eq!(output.title, "Existing title");
    assert_eq!(output.identifier.as_deref(), Some("https://openalex.org/W2741809807"));
    assert_eq!(output.contributors.as_ref().map(Vec::len), Some(1));
    assert_eq!(output.funding.as_ref().map(Vec::len), Some(1));
    assert!(result.failures.is_empty());
}
#[tokio::test]
async fn test_work_requires_doi() {
    assert!(openalex::work(&Options::default()).await.is_err());
}
