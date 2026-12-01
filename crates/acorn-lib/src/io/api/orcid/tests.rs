use super::*;

#[tokio::test]
async fn test_authenticated_search_uses_configured_origin_and_bounded_bearer_transport() {
    use crate::io::http::{HttpRequest, HttpResponse, HttpService};
    struct Provider;
    #[async_trait::async_trait]
    impl HttpService for Provider {
        async fn execute(&self, request: HttpRequest) -> ApiResult<HttpResponse> {
            assert_eq!(request.headers.get("authorization").unwrap(), "Bearer fixture-orcid-token");
            assert!(request.url.starts_with("https://orcid.example/"));
            assert!(!request.url.contains("fixture-orcid-token"));
            assert!(!request.follow_redirects);
            assert!(!request.allow_anonymous_fallback);
            assert_eq!(request.max_response_bytes, Some(4 * 1024 * 1024));
            Ok(HttpResponse {
                body: br#"<expanded-search:expanded-search xmlns:expanded-search="http://www.orcid.org/ns/expanded-search" num-found="0"/>"#.to_vec(),
                headers: http::HeaderMap::new(),
                status_code: 200,
            })
        }
    }
    let mut options = Options::default().with_domain("orcid.example");
    options.token = "fixture-orcid-token".to_string().into();
    let result = search_with(&options, &Provider).await.unwrap();
    assert_eq!(result.num_found, 0);
    assert!(result.results.is_empty());
}
#[tokio::test]
async fn test_record_rejects_invalid_identifier_before_network_access() {
    let options = Options::from_env().with_identifier("invalid");
    assert!(record(&options).await.is_err());
}
