use scraper::{Html, Selector};

#[test]
fn test_scrape_feature_parses_selects_text_and_attributes_in_document_order() {
    let document = Html::parse_document(
        r#"<!doctype html><title>ACORN</title><main><p data-kind="first">One <em>leaf</em></p><p data-kind="second">Two</p></main>"#,
    );
    let selector = Selector::parse("main > p[data-kind]").expect("fixture selector should compile");
    let matches: Vec<(Option<&str>, String)> = document
        .select(&selector)
        .map(|element| (element.value().attr("data-kind"), element.text().collect()))
        .collect();
    assert_eq!(matches, [(Some("first"), "One leaf".to_string()), (Some("second"), "Two".to_string())]);
}
