use super::*;
use serde_json::json;

fn lookup(replies: Value) -> Lookup {
    serde_json::from_value::<Replies>(replies).expect("replies").into()
}

#[test]
fn test_citations_become_plain_text_in_known_styles() {
    let found = lookup(
        json!({"handle": null, "citeas": {"status": 200, "body": {"title": "Findings", "citations": [
            {"style_shortname": "apa", "citation": "Doe, J. &amp; Roe, R. (2018). <i>PeerJ</i>, <b>6</b>."},
            {"style_shortname": "modern-language-association-with-url", "citation": " Web. <https://doi.org/10.1234/a>"},
            {"style_shortname": "someone-elses-style", "citation": "Doe"},
            {"style_shortname": "nature", "citation": " "}
        ]}}}),
    );
    let citations = vec![
        Citation {
            style: CitationStyle::Apa,
            text: "Doe, J. & Roe, R. (2018). PeerJ, 6.".into(),
        },
        Citation {
            style: CitationStyle::Mla,
            text: "Web. <https://doi.org/10.1234/a>".into(),
        },
    ];
    assert_eq!(found.citations, Some(Answer::Found(citations)));
    assert_eq!(found.target, None);
}
#[test]
fn test_placeholder_citations_are_not_offered() {
    let filler = json!([{"style_shortname": "apa", "citation": "(n.d.). Retrieved from http://doi.org/10.5072/a"}]);
    let reply = |status: u16, title: &str| {
        lookup(json!({"handle": null, "citeas": {"status": status, "body": {"title": title, "citations": filler}}})).citations
    };
    assert_eq!(reply(200, ""), Some(Answer::Missing));
    assert_eq!(reply(500, "Findings"), Some(Answer::Failed));
    assert!(matches!(reply(200, "Findings"), Some(Answer::Found(_))));
}
#[test]
fn test_resolver_answers_are_told_apart() {
    let reply = |status: u16, body: Value| lookup(json!({"citeas": null, "handle": {"status": status, "body": body}}));
    let address = |value: &str| json!({"values": [{"type": "EMAIL", "data": {"value": "a@example.org"}}, {"type": "URL", "data": {"value": value}}]});
    let found = reply(200, address("https://peerj.com/articles/4375"));
    assert_eq!(found.target, Some(Answer::Found("https://peerj.com/articles/4375".into())));
    assert!(found.resolves());
    assert_eq!(
        reply(200, address("javascript:alert(1)")).target,
        Some(Answer::Missing),
        "only web addresses become links"
    );
    assert_eq!(reply(404, json!({"responseCode": 100})).target, Some(Answer::Missing));
    assert_eq!(reply(0, Value::Null).target, Some(Answer::Failed));
    assert!(!reply(0, Value::Null).resolves());
}
#[test]
fn test_services_depend_on_the_identifier_type() {
    let services = |value: &str| Services::of(&Identifier::new(value).normalized().expect("identifier"));
    let doi = services("doi:10.7717/peerj.4375").expect("DOI services");
    assert_eq!((doi.cite.as_deref(), doi.resolver), (Some("10.7717/peerj.4375"), Some("https://doi.org")));
    let arxiv = services("arXiv:2301.00001").expect("arXiv services");
    assert_eq!((arxiv.cite.as_deref(), arxiv.resolver), (Some("https://arxiv.org/abs/2301.00001"), None));
    assert_eq!(services("https://ror.org/01qz5mb56"), None);
}
