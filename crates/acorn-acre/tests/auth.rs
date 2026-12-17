//! Integration tests for portable ACRE authorization profiles and SharePoint sources.
#![allow(clippy::expect_used)]
use acorn_acre::{AuthCache, AuthCloud, AuthConfiguration, AuthFlow, AuthProvider, SharePointSource, SourceProvider};
use acorn_schema::validation::Validate;

fn configuration(json: &str) -> AuthConfiguration {
    serde_json::from_str(json).expect("auth configuration")
}
fn profile(cloud: &str) -> String {
    format!(
        r#"{{"provider":"entra","tenantId":"00000000-0000-0000-0000-000000000001","clientId":"00000000-0000-0000-0000-000000000002","cloud":"{cloud}","resources":{{"graph":{{"audience":"https://graph.microsoft.com","scopes":["Files.Read"]}}}},"defaultResource":"graph"}}"#
    )
}
fn source() -> SharePointSource {
    SharePointSource {
        drive_id: None,
        host: "example.sharepoint.com".to_string(),
        id: "combined".to_string(),
        item_id: None,
        item_path: "logbook.jsonl".to_string(),
        library_path: "/Sponsor Highlights".to_string(),
        profile: "zeta".to_string(),
        provider: SourceProvider::Sharepoint,
        resource: "graph".to_string(),
        scopes: Some(vec!["Files.Read".to_string()]),
        site_id: None,
        site_path: "/sites/Example".to_string(),
    }
}

#[test]
fn test_auth_configuration_preserves_profile_declaration_order() {
    let auth = configuration(&format!(
        r#"{{"profiles":{{"zeta":{},"alpha":{}}},"sources":[]}}"#,
        profile("public"),
        profile("public")
    ));
    assert_eq!(auth.profile(None).map(|(name, _)| name), Some("zeta"));
    assert_eq!(auth.profile(Some("alpha")).map(|(name, _)| name), Some("alpha"));
    assert!(auth.profile(Some("missing")).is_none());
    let reparsed = configuration(&serde_json::to_string(&auth).expect("serialize"));
    assert_eq!(reparsed.profile(None).map(|(name, _)| name), Some("zeta"));
}
#[test]
fn test_auth_profile_defaults_flow_and_cache() {
    let auth = configuration(&format!(r#"{{"profiles":{{"zeta":{}}},"sources":[]}}"#, profile("gccHigh")));
    let (_, selected) = auth.profile(None).expect("profile");
    assert_eq!(selected.cloud, AuthCloud::GccHigh);
    assert_eq!(selected.flow, AuthFlow::Browser);
    assert_eq!(selected.cache, AuthCache::Preferred);
    assert_eq!(selected.provider, AuthProvider::Entra);
    assert!(auth.validate().is_err(), "public Graph audience must not validate for GCC High");
}
#[test]
fn test_auth_rejects_duplicate_names_unknown_fields_and_widened_scopes() {
    let duplicate = format!(
        r#"{{"profiles":{{"zeta":{},"zeta":{}}},"sources":[]}}"#,
        profile("public"),
        profile("public")
    );
    assert!(serde_json::from_str::<AuthConfiguration>(&duplicate).is_err());
    let unknown = format!(r#"{{"profiles":{{"zeta":{}}},"sources":[],"token":"secret"}}"#, profile("public"));
    assert!(serde_json::from_str::<AuthConfiguration>(&unknown).is_err());
    let mut auth = configuration(&format!(r#"{{"profiles":{{"zeta":{}}},"sources":[]}}"#, profile("public")));
    let mut widened = source();
    widened.scopes = Some(vec!["Sites.Read.All".to_string()]);
    auth.sources.push(widened);
    assert!(auth.validate().is_err());
}
#[test]
fn test_auth_source_matches_one_canonical_document() {
    let mut auth = configuration(&format!(r#"{{"profiles":{{"zeta":{}}},"sources":[]}}"#, profile("public")));
    auth.sources.push(source());
    auth.validate().expect("source policy");
    let matched = auth
        .source("https://example.sharepoint.com/sites/Example/Sponsor%20Highlights/logbook.jsonl")
        .expect("configured document");
    assert_eq!(matched.id, "combined");
    assert!(auth
        .source("https://example.sharepoint.com/sites/Example/Sponsor%20Highlights/logbook.jsonl?download=1")
        .is_err());
    let mut duplicate = source();
    duplicate.id = "second".to_string();
    auth.sources.push(duplicate);
    assert!(auth.validate().is_err());
}
#[test]
fn test_auth_validation_rejects_bad_ids_and_incomplete_pins() {
    let mut body = profile("public");
    body = body.replacen("00000000-0000-0000-0000-000000000001", "not-a-tenant", 1);
    let auth = configuration(&format!(r#"{{"profiles":{{"zeta":{body}}},"sources":[]}}"#));
    assert!(auth.validate().is_err());
    let mut auth = configuration(&format!(r#"{{"profiles":{{"zeta":{}}},"sources":[]}}"#, profile("public")));
    let mut pinned = source();
    pinned.site_id = Some("site-id".to_string());
    auth.sources.push(pinned);
    assert!(auth.validate().is_err());
}
