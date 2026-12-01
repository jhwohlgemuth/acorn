use super::*;

#[tokio::test]
async fn test_reviewed_scope_refuses_foreign_origins_and_mutation() {
    capture("https://gitlab.example", 2048, async {
        let request = constrain(
            HttpRequest::init()
                .method(HttpMethod::Get)
                .url("https://gitlab.example/api/v4/projects/42")
                .build(),
        )
        .unwrap();
        assert!(!request.follow_redirects);
        assert!(!request.allow_anonymous_fallback);
        assert_eq!(request.max_response_bytes, Some(2048));
        for url in [
            "https://other.example/api",
            "http://gitlab.example/api",
            "https://user@gitlab.example/api",
        ] {
            assert!(constrain(HttpRequest::init().method(HttpMethod::Get).url(url).build()).is_err());
        }
        assert!(constrain(HttpRequest::init().method(HttpMethod::Post).url("https://gitlab.example/api").build()).is_err());
        Ok(())
    })
    .await
    .unwrap();
    let ordinary = constrain(HttpRequest::init().method(HttpMethod::Post).url("https://other.example/api").build()).unwrap();
    assert!(ordinary.follow_redirects);
}
