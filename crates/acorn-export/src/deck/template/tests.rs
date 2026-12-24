#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;
use crate::deck::{Section, Style};
use proptest::prelude::*;

fn content(kind: SourceKind, sections: Vec<Section>) -> Content {
    Content {
        kind,
        labels: Vec::new(),
        members: Vec::new(),
        overview: Group {
            notes: Vec::new(),
            origin: "a.json".to_string(),
            sections,
            subtitle: None,
            title: "Source".to_string(),
        },
        report: Vec::new(),
    }
}
fn section(key: Key, parts: Vec<Block>) -> Section {
    Section {
        heading: key.to_string(),
        key,
        parts,
    }
}
fn bullets(texts: &[String]) -> Block {
    Block::List(texts.iter().map(Item::bullet).collect())
}
/// Letters and digits only, so joins between pieces do not matter.
fn letters(text: &str) -> String {
    text.chars().filter(|letter| letter.is_alphanumeric()).collect()
}
fn shown(deck: &Deck) -> String {
    let blocks = deck.slides.iter().flat_map(|slide| &slide.panels).flat_map(|panel| &panel.blocks);
    letters(&blocks.map(Block::text).collect::<String>())
}
fn template(json: &str) -> Result<Template, String> {
    Template::parse(json).map_err(|error| error.to_string())
}

proptest! {
    #[test]
    fn test_template_keeps_every_character(texts in proptest::collection::vec("[a-z0-9 ]{1,900}", 1..14), limit in 1_usize..9) {
        let texts: Vec<String> = texts.into_iter().map(|text| format!("x{text}")).collect();
        let paragraph = Block::Paragraph(Run::plain(texts.join(" ")));
        let styled = Block::Quote(texts.iter().map(|text| Run { style: Style::Strong, text: text.clone(), href: None }).collect());
        let table = Block::Table { header: Vec::new(), rows: texts.iter().map(|text| vec![Run::plain(text.clone())]).collect() };
        let parts = vec![bullets(&texts), paragraph, styled, table, Block::Code(texts.join("\n"))];
        let expected = letters(&parts.iter().map(Block::text).collect::<String>());
        let rule = |overflow: &str| format!(r#"{{"version":1,"id":"t","title":"T","description":"d","sources":["project"],"slides":[{{"layout":"list","overflow":"{overflow}","panels":[{{"content":"approach","limit":{limit}}}]}}]}}"#);
        let source = content(SourceKind::Project, vec![section(Key::Approach, parts)]);
        let continued = Template::parse(&rule("continue")).unwrap().arrange(&source).unwrap();
        prop_assert_eq!(shown(&continued), expected.clone());
        let noted = Template::parse(&rule("notes")).unwrap().arrange(&source).unwrap();
        prop_assert_eq!(noted.slides.len(), 1);
        let rest: String = noted.slides[0].notes.iter().filter_map(|note| note.strip_prefix("approach: ")).collect();
        prop_assert_eq!(shown(&noted) + &letters(&rest), expected);
    }
}
#[test]
fn test_template_builtins_load_and_cover_every_source() {
    let ids: Vec<String> = Template::builtins().into_iter().map(|template| template.id).collect();
    assert_eq!(
        ids,
        [
            "project-brief",
            "research-highlight",
            "project-highlights",
            "portfolio-review",
            "plan-review",
            "epic-overview"
        ]
    );
    for (kind, id) in [
        (SourceKind::Project, "project-brief"),
        (SourceKind::Projects, "portfolio-review"),
        (SourceKind::Plan, "plan-review"),
        (SourceKind::Epic, "epic-overview"),
    ] {
        assert_eq!(Template::default_for(kind).map(|template| template.id).as_deref(), Some(id));
        assert_eq!(Template::for_source(kind)[0].id, id);
    }
}
#[test]
fn test_template_continues_with_numbered_titles() {
    let texts: Vec<String> = (0..7).map(|index| format!("Item {index}")).collect();
    let source = content(SourceKind::Project, vec![section(Key::Approach, vec![bullets(&texts)])]);
    let deck = Template::builtin("project-brief").unwrap().arrange(&source).unwrap();
    let titles: Vec<&str> = deck.slides.iter().map(|slide| slide.title.as_str()).collect();
    assert_eq!(titles, ["Source", "approach (1 of 2)", "approach (2 of 2)"]);
}
#[test]
fn test_template_names_valid_choices_for_a_wrong_source() {
    let source = content(SourceKind::Plan, vec![section(Key::Outcome, vec![bullets(&["Done".to_string()])])]);
    let message = Template::builtin("project-brief").unwrap().arrange(&source).unwrap_err().to_string();
    assert!(message.ends_with("use one of: plan-review"), "{message}");
    assert!(Template::builtin("nope").unwrap_err().to_string().contains("epic-overview"));
}
#[test]
fn test_template_refuses_malformed_files() {
    let with = |change: &str| {
        format!(r#"{{"version":1,"id":"t","title":"T","description":"d","sources":["project"],"slides":[{{"layout":"title"}}]{change}}}"#)
    };
    assert!(template(&with("")).is_ok());
    assert!(template(&with(r#","css":"body{}""#)).is_err());
    assert!(template(&with("").replace("\"version\":1", "\"version\":2"))
        .unwrap_err()
        .contains("version 2"));
    assert!(template(&with("").replace("\"id\":\"t\"", "\"id\":\"../t\""))
        .unwrap_err()
        .contains("`id`"));
    assert!(template(&with("").replace("\"title\"}", "\"marquee\"}")).is_err());
    assert!(template(&with("").replace("\"title\"}", "\"list\"}")).unwrap_err().contains("no panels"));
    let twice = r#""list","panels":[{"content":"impact"},{"content":"impact"}]}"#;
    assert!(template(&with("").replace("\"title\"}", twice)).unwrap_err().contains("twice"));
    let none = r#""list","panels":[{"content":"impact","limit":0}]}"#;
    assert!(template(&with("").replace("\"title\"}", none)).unwrap_err().contains("`limit`"));
    assert!(template(&with(&" ".repeat(MAX_TEMPLATE_BYTES))).unwrap_err().contains("over"));
}
#[test]
fn test_template_gives_wide_characters_two_columns() {
    assert_eq!(columns("ab\u{65e5}\u{672c}"), 6);
    assert_eq!(chunks("\u{65e5}\u{672c}\u{8a9e}", 5), ["\u{65e5}\u{672c}", "\u{8a9e}"]);
    let pages = |text: String| {
        let capacity = Capacity::new(Layout::Statement, Area::Main);
        capacity.pages(vec![Block::Paragraph(Run::plain(text))])
    };
    let wide = pages("\u{65e5}".repeat(400));
    assert_eq!(wide.len(), pages("a".repeat(800)).len());
    assert!(wide.len() > pages("a".repeat(400)).len());
    assert_eq!(wide.iter().flatten().map(Block::text).collect::<String>(), "\u{65e5}".repeat(400));
    assert_eq!(TitleSize::new(Layout::Title, &"\u{65e5}".repeat(37)), TitleSize::Long);
}
#[test]
fn test_template_reports_content_it_does_not_place() {
    let part = || vec![bullets(&["Text".to_string()])];
    let sections = vec![
        section(Key::Summary, part()),
        section(Key::Mission, part()),
        section(Key::Challenge, part()),
    ];
    let deck = Template::builtin("project-highlights")
        .unwrap()
        .arrange(&content(SourceKind::Project, sections))
        .unwrap();
    let omitted: Vec<&str> = deck.report.iter().filter_map(|entry| entry.path.as_deref()).collect();
    assert_eq!(omitted, ["challenge"]);
}
#[test]
fn test_template_supplied_may_not_replace_a_builtin() {
    let supplied = |id: &str| {
        let text = format!(r#"{{"version":1,"id":"{id}","title":"T","description":"d","sources":["project"],"slides":[{{"layout":"title"}}]}}"#);
        Template::supplied(&text).map(|template| template.id).map_err(|error| error.to_string())
    };
    assert_eq!(supplied("ours"), Ok("ours".to_string()));
    assert!(supplied("project-brief").unwrap_err().contains("another `id`"));
}
