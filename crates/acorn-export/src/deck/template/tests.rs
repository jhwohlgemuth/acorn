#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;
use crate::deck::{Amount, Chart, Profile, Section, Style};
use proptest::prelude::*;

fn bullets(texts: &[String]) -> Block {
    Block::List(texts.iter().map(Item::bullet).collect())
}
fn content(kind: SourceKind, sections: Vec<Section>) -> Content {
    Content {
        kind,
        labels: Vec::new(),
        members: Vec::new(),
        overview: Group {
            cites: Vec::new(),
            notes: Vec::new(),
            origin: "a.json".to_string(),
            sections,
            subtitle: None,
            title: "Source".to_string(),
        },
        report: Vec::new(),
    }
}
/// Letters and digits only, so joins between pieces do not matter.
fn letters(text: &str) -> String {
    text.chars().filter(|letter| letter.is_alphanumeric()).collect()
}
fn section(key: Key, parts: Vec<Block>) -> Section {
    Section {
        heading: key.to_string(),
        key,
        parts,
    }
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
        let parts = vec![bullets(&texts), paragraph, styled, table, Block::Code { language: None, text: texts.join("\n") }];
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
    let texts: Vec<String> = (0..20).map(|index| format!("Item {index}")).collect();
    let source = content(SourceKind::Project, vec![section(Key::Approach, vec![bullets(&texts)])]);
    let deck = Template::builtin("project-brief").unwrap().arrange(&source).unwrap();
    let titles: Vec<&str> = deck.slides.iter().map(|slide| slide.title.as_str()).collect();
    assert_eq!(titles, ["Source", "approach (1 of 2)", "approach (2 of 2)"]);
}
#[test]
fn test_template_divides_only_whole_items_that_can_move_between_slides() {
    let flows = |blocks: Vec<Block>, limit: &str| {
        let rule = format!(
            r#"{{"version":1,"id":"t","title":"T","description":"d","sources":["project"],"slides":[{{"layout":"list","panels":[{{"content":"approach"{limit}}}]}}]}}"#
        );
        let source = content(SourceKind::Project, vec![section(Key::Approach, blocks)]);
        let deck = Template::parse(&rule).unwrap().arrange(&source).unwrap();
        deck.slides.iter().map(|slide| slide.flows).collect::<Vec<_>>()
    };
    let texts = |count: usize| (0..count).map(|index| format!("Item {index}")).collect::<Vec<_>>();
    let nested = |depth: u8| Item {
        depth,
        ..Item::bullet("Item")
    };
    let table = Block::Table {
        header: Vec::new(),
        rows: texts(30).into_iter().map(|text| vec![Run::plain(text)]).collect(),
    };
    assert_eq!(flows(vec![bullets(&texts(20))], ""), [false, true]);
    assert!(flows(vec![table], "").iter().skip(1).all(|flows| *flows));
    assert_eq!(
        flows(vec![bullets(&texts(4))], r#","limit":2"#),
        [false, false],
        "a limit holds on every screen"
    );
    let mixed = vec![Block::Paragraph(Run::plain("Text")), bullets(&texts(20))];
    let deep = vec![Block::List((0..20).map(|index| nested(u8::from(index % 2 == 1))).collect())];
    let long = vec![bullets(&[texts(400).join(" ")])];
    for blocks in [mixed, deep, long] {
        let found = flows(blocks, "");
        assert!(found.len() > 1 && !found.contains(&true), "{found:?}");
    }
}
#[test]
fn test_template_fits_seven_aspect_profiles_on_a_slide() {
    let profile = |index: usize| {
        let levels = ["1 Machine-assisted", "3 Computational", "5 WebAssembly", "4 Demonstration"];
        let name = format!("Project {index} of the Atlas");
        Profile {
            cells: [name.as_str()].into_iter().chain(levels).map(Run::plain).collect(),
            chart: Chart::rose("Profile", [Amount::average("Autonomy", &[1])]).unwrap(),
        }
    };
    let header = ["Profile", "Project", "Autonomy", "Motivity", "Portability", "Maturity"]
        .map(Run::plain)
        .to_vec();
    let counts = |projects: usize| {
        let rows = (1..=projects).map(profile).collect();
        let table = Block::Profiles {
            header: header.clone(),
            rows,
        };
        let source = content(SourceKind::Projects, vec![section(Key::AspectProjects, vec![table])]);
        let deck = Template::builtin("portfolio-review").unwrap().arrange(&source).unwrap();
        let blocks = deck.slides.iter().flat_map(|slide| &slide.panels).flat_map(|panel| &panel.blocks);
        let rows = |block: &Block| match block {
            | Block::Profiles { rows, .. } => Some(rows.len()),
            | _ => None,
        };
        blocks.filter_map(rows).collect::<Vec<_>>()
    };
    assert_eq!([counts(7), counts(11)], [vec![7], vec![7, 4]]);
    assert_eq!([counts(8), counts(15)], [vec![8], vec![8, 7]], "smaller type saves a slide with one row");
}
#[test]
fn test_template_gives_wide_characters_two_columns() {
    assert_eq!(columns("ab\u{65e5}\u{672c}"), 6);
    assert_eq!(chunks("\u{65e5}\u{672c}\u{8a9e}", 5), ["\u{65e5}\u{672c}", "\u{8a9e}"]);
    let pages = |text: String| {
        let capacity = Capacity::new(Layout::Statement, Area::Main, Span::Full);
        capacity.pages(vec![Block::Paragraph(Run::plain(text))])
    };
    let wide = pages("\u{65e5}".repeat(400));
    assert_eq!(wide.len(), pages("a".repeat(800)).len());
    assert!(wide.len() > pages("a".repeat(400)).len());
    assert_eq!(wide.iter().flatten().map(Block::text).collect::<String>(), "\u{65e5}".repeat(400));
    assert_eq!((wrapped("", 10), wrapped("aaaa bbbb cccc", 9), wrapped(&"a".repeat(25), 10)), (1, 2, 3));
    assert_eq!(wrapped(&format!("aa {}", "\u{65e5}".repeat(5)), 10), 2);
    let size = |letter: &str, count: usize| TitleSize::new(Layout::Title, &letter.repeat(count));
    assert_eq!(
        [size("\u{65e5}", 41), size("\u{65e5}", 42), size("a", 42)],
        [TitleSize::Full, TitleSize::Long, TitleSize::Full]
    );
}
#[test]
fn test_template_joins_headings_without_changing_acronyms_or_its_own_words() {
    let part = |text: &str| vec![bullets(&[text.to_string()])];
    let named = |key: Key, heading: &str| Section {
        heading: heading.to_string(),
        ..section(key, part(heading))
    };
    let titled = |second: &str, panel: &str| {
        let rule = format!(
            r#"{{"version":1,"id":"t","title":"T","description":"d","sources":["project"],"slides":[{{"layout":"list","panels":[{{"content":"challenge"}},{{"content":"impact"{panel}}}]}}]}}"#
        );
        let sections = vec![named(Key::Challenge, "Challenge"), named(Key::Impact, second)];
        let deck = Template::parse(&rule).unwrap().arrange(&content(SourceKind::Project, sections)).unwrap();
        deck.slides[0].title.clone()
    };
    assert_eq!(titled("Impact so far", ""), "Challenge and impact so far");
    assert_eq!(titled("DOE impact", ""), "Challenge and DOE impact");
    assert_eq!(titled("Impact", r#","heading":"Python tools""#), "Challenge and Python tools");
}
#[test]
fn test_template_joins_short_content_on_one_slide() {
    let part = |text: &str| vec![bullets(&[text.to_string()])];
    let named = |key: Key, heading: &str| Section {
        heading: heading.to_string(),
        ..section(key, part(heading))
    };
    let sections = vec![
        named(Key::Mission, "Mission"),
        named(Key::Challenge, "Challenge"),
        named(Key::Approach, "Approach"),
        named(Key::Impact, "Impact"),
        named(Key::Contact, "Contact"),
    ];
    let deck = Template::builtin("project-brief")
        .unwrap()
        .arrange(&content(SourceKind::Project, sections))
        .unwrap();
    let titles: Vec<&str> = deck.slides.iter().map(|slide| slide.title.as_str()).collect();
    assert_eq!(titles, ["Source", "Challenge and approach", "Impact", "Contact"]);
    let headings = |index: usize| {
        deck.slides[index]
            .panels
            .iter()
            .filter_map(|panel| panel.heading.as_deref())
            .collect::<Vec<_>>()
    };
    assert_eq!(headings(0), ["Mission"]);
    assert_eq!(headings(1), ["Challenge", "Approach"]);
    assert!(headings(2).is_empty());
}
#[test]
fn test_template_keeps_a_long_contents_list_with_its_title() {
    let titles: Vec<String> = (1..=11).map(|index| format!("Project {index}: Field Atlas")).collect();
    let source = content(SourceKind::Projects, vec![section(Key::Contents, vec![bullets(&titles)])]);
    let deck = Template::builtin("portfolio-review").unwrap().arrange(&source).unwrap();
    assert_eq!(deck.slides[0].panels.len(), 1, "the opening slide shows the contents");
    assert_eq!(shown(&deck), letters(&titles.concat()));
    assert_eq!(deck.slides.len(), 1);
}
#[test]
fn test_template_keeps_code_whole() {
    let code = |lines: usize| Block::Code {
        language: Some("rust".to_string()),
        text: (0..lines).map(|line| format!("line {line}")).collect::<Vec<_>>().join("\n"),
    };
    let items = |count: usize| bullets(&(0..count).map(|index| format!("Item {index}")).collect::<Vec<_>>());
    let capacity = |items: usize| Capacity {
        items,
        ..Capacity::new(Layout::List, Area::Main, Span::Full)
    };
    let heights = |pages: &[Vec<Block>]| {
        let lines = |page: &Vec<Block>| page.iter().map(|block| block.text().lines().count()).collect::<Vec<_>>();
        pages.iter().map(lines).collect::<Vec<_>>()
    };
    // Code is one item of a limit, however many lines it has.
    assert_eq!(heights(&capacity(3).pages(vec![items(2), code(3)])), [[2, 3]]);
    assert_eq!(capacity(2).pages(vec![items(2), code(3)]), [[items(2)], [code(3)]]);
    // It moves on whole when the room left is too small, and only code taller than a slide is divided, without a short end.
    assert_eq!(capacity(usize::MAX).pages(vec![items(4), code(15)]), [[items(4)], [code(15)]]);
    assert_eq!(heights(&capacity(usize::MAX).pages(vec![code(18)])), [[9], [9]]);
    assert_eq!(heights(&capacity(1).pages(vec![code(35)])), [[12], [12], [11]]);
}
#[test]
fn test_template_keeps_research_highlights_on_one_slide_while_they_fit() {
    let code = Block::Code {
        language: Some("rust".to_string()),
        text: "fn leg(a: f64, b: f64) -> f64 {\n    a.hypot(b)\n}".to_string(),
    };
    let texts: Vec<String> = (0..5).map(|index| format!("Item {index}")).collect();
    let sections = vec![
        section(Key::Achievements, vec![bullets(&texts)]),
        section(Key::Impact, vec![bullets(&texts)]),
        section(Key::Approach, vec![bullets(&texts[..2]), code.clone()]),
    ];
    let deck = Template::builtin("research-highlight")
        .unwrap()
        .arrange(&content(SourceKind::Project, sections))
        .unwrap();
    let titles: Vec<&str> = deck.slides.iter().map(|slide| slide.title.as_str()).collect();
    assert_eq!(titles, ["Source"]);
    assert_eq!(deck.slides[0].panels.last().and_then(|panel| panel.blocks.last()), Some(&code));
}
#[test]
fn test_template_leaves_room_for_formulas_everywhere() {
    let formula = |index: usize| {
        vec![Run {
            href: None,
            style: Style::Formula,
            text: format!("x_{index}"),
        }]
    };
    let plain = |index: usize| Run::plain(format!("x_{index}"));
    let slides = |block: Block| {
        let source = content(SourceKind::Project, vec![section(Key::Approach, vec![block])]);
        Template::builtin("project-brief").unwrap().arrange(&source).unwrap().slides.len()
    };
    let blocks = |text: &dyn Fn(usize) -> Vec<Run>| {
        let item = |index| Item {
            text: text(index),
            ..Item::default()
        };
        let fact = |index| Fact {
            label: "Law".to_string(),
            value: text(index),
        };
        [
            Block::List((0..6).map(item).collect()),
            Block::Facts((0..6).map(fact).collect()),
            Block::Table {
                header: Vec::new(),
                rows: (0..6).map(|index| vec![text(index)]).collect(),
            },
        ]
    };
    blocks(&plain).into_iter().zip(blocks(&formula)).for_each(|(plain, formula)| {
        assert_eq!(slides(plain), 2);
        assert_eq!(slides(formula), 3, "each formula stands on lines of its own");
    });
}
#[test]
fn test_template_marks_content_that_runs_over_a_shared_slide() {
    let long: Vec<String> = (0..20).map(|index| format!("Item {index}")).collect();
    let sections = vec![
        section(Key::Challenge, vec![bullets(&["Short".to_string()])]),
        section(Key::Approach, vec![bullets(&long)]),
    ];
    let deck = Template::builtin("project-brief")
        .unwrap()
        .arrange(&content(SourceKind::Project, sections))
        .unwrap();
    let titles: Vec<&str> = deck.slides.iter().map(|slide| slide.title.as_str()).collect();
    assert_eq!(titles, ["Source", "challenge and approach", "approach (continued)"]);
}
#[test]
fn test_template_names_a_slide_after_its_image_when_it_shows_nothing_else() {
    let image = || {
        Block::Image(crate::deck::Image {
            alt: "Drawing".to_string(),
            caption: None,
            data: crate::deck::ImageData::Missing("not loaded".to_string()),
        })
    };
    let rule = r#"{"version":1,"id":"t","title":"T","description":"d","sources":["project"],"slides":[{"layout":"image-text","panels":[{"content":"approach"},{"content":"diagrams","area":"media"}]}]}"#;
    let titles = |heading: &str| {
        let diagrams = Section {
            heading: heading.to_string(),
            ..section(Key::Diagrams, vec![image()])
        };
        let deck = Template::parse(rule)
            .unwrap()
            .arrange(&content(SourceKind::Project, vec![diagrams]))
            .unwrap();
        deck.slides.into_iter().map(|slide| slide.title).collect::<Vec<_>>()
    };
    assert_eq!(titles("Diagrams"), ["Diagrams"]);
    assert_eq!(titles(" "), ["Source"], "the project names a slide that has no heading");
}
#[test]
fn test_template_names_valid_choices_for_a_wrong_source() {
    let source = content(SourceKind::Plan, vec![section(Key::Outcome, vec![bullets(&["Done".to_string()])])]);
    let message = Template::builtin("project-brief").unwrap().arrange(&source).unwrap_err().to_string();
    assert!(message.ends_with("use one of: plan-review"), "{message}");
    assert!(Template::builtin("nope").unwrap_err().to_string().contains("epic-overview"));
}
#[test]
fn test_template_places_checked_markdown_slides() {
    let with = |rule: &str| {
        format!(r#"{{"version":1,"id":"t","title":"T","description":"d","sources":["project"],"slides":[{{"layout":"title"}},{rule}]}}"#)
    };
    let found = template(&with(r#"{"layout":"list","heading":"Agenda","markdown":"- one"}"#)).unwrap();
    let deck = found.arrange(&content(SourceKind::Project, Vec::new())).unwrap();
    let slide = deck.slides.last().unwrap();
    assert_eq!(slide.title, "Agenda");
    assert_eq!(slide.panels[0].blocks, [Block::Markdown("- one".to_string())]);
    for refused in [
        r#"{"layout":"list","markdown":"- one"}"#,
        r#"{"layout":"table","heading":"Agenda","markdown":"- one"}"#,
        r#"{"layout":"list","heading":"Agenda","markdown":"- one","repeat":"each"}"#,
        r#"{"layout":"list","heading":"Agenda","markdown":"- one","panels":[{"content":"mission"}]}"#,
        r#"{"layout":"list","heading":"Agenda","markdown":"<script>alert(1)</script>"}"#,
    ] {
        assert!(template(&with(refused)).is_err(), "{refused}");
    }
}
#[test]
fn test_template_places_detail_below_its_topic() {
    let part = |text: &str| vec![bullets(&[text.to_string()])];
    let many: Vec<String> = (0..20).map(|index| format!("Item {index}")).collect();
    let member = |title: &str, sections: Vec<Section>| Group {
        title: title.to_string(),
        ..content(SourceKind::Project, sections).overview
    };
    let whole = vec![
        section(Key::Summary, part("Mission")),
        section(Key::Challenge, part("Problem")),
        section(Key::Achievements, vec![bullets(&many)]),
    ];
    let source = Content {
        members: vec![member("Whole", whole), member("Bare", vec![section(Key::Challenge, part("Problem"))])],
        ..content(SourceKind::Projects, vec![section(Key::Contact, part("Contact"))])
    };
    let deck = Template::builtin("portfolio-review").unwrap().arrange(&source).unwrap();
    let topics: Vec<Vec<&str>> = deck
        .topics()
        .map(|slides| slides.iter().map(|slide| slide.title.as_str()).collect())
        .collect();
    assert_eq!(
        topics,
        [
            vec!["Source"],
            vec!["Whole", "challenge", "achievements (1 of 2)", "achievements (2 of 2)"],
            vec!["challenge"],
            vec!["contact"]
        ]
    );
    let named: Vec<Option<&str>> = deck.slides.iter().map(|slide| slide.subtitle.as_deref()).collect();
    assert_eq!(named, [None, None, Some("Whole"), Some("Whole"), None, Some("Bare"), None]);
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
fn test_template_reports_content_whose_stand_in_is_absent() {
    let json = r#"{"version":1,"id":"a","title":"A","description":"A","sources":["plan"],"slides":[{"layout":"list","panels":[{"content":"progression"},{"content":"hours-chart"},{"content":"outcome"}]}]}"#;
    let part = || vec![bullets(&["Text".to_string()])];
    let omitted = |keys: &[Key]| {
        let sections = keys.iter().map(|key| section(*key, part())).collect();
        let content = template(json).unwrap().select(content(SourceKind::Plan, sections));
        content.report.into_iter().filter_map(|entry| entry.path).collect::<Vec<_>>()
    };
    assert_eq!(omitted(&[Key::Outcome, Key::Phases, Key::NextPhase]), ["phases", "next-phase"]);
    assert_eq!(omitted(&[Key::Progression, Key::Phases, Key::NextPhase]), Vec::<String>::new());
    assert_eq!(
        omitted(&[Key::HoursChart, Key::Children]),
        ["children"],
        "a chart leaves plans and their status out"
    );
}
#[test]
fn test_template_reports_markdown_that_runs_off_its_slide() {
    let report = |count: usize| {
        let items = (0..count).map(|index| format!("- Item {index}\\n")).collect::<String>();
        let rule = format!(
            r#"{{"version":1,"id":"t","title":"T","description":"d","sources":["project"],"slides":[{{"layout":"list","heading":"Agenda","markdown":"{items}"}}]}}"#
        );
        let deck = Template::parse(&rule)
            .unwrap()
            .arrange(&content(SourceKind::Project, Vec::new()))
            .unwrap();
        assert_eq!(deck.slides.len(), 1);
        deck.report.into_iter().map(|entry| (entry.code, entry.path)).collect::<Vec<_>>()
    };
    assert_eq!(report(5), []);
    assert_eq!(report(25), [("slide-too-long".to_string(), Some("Agenda".to_string()))]);
}
#[test]
fn test_template_shrinks_text_before_it_leaves_a_slide_almost_empty() {
    let image = || {
        Block::Image(crate::deck::Image {
            alt: "Map".to_string(),
            caption: None,
            data: crate::deck::ImageData::Missing("none".to_string()),
        })
    };
    let slides = |count: usize| {
        let texts: Vec<String> = (0..count).map(|index| format!("Item {index}")).collect();
        let source = content(SourceKind::Project, vec![section(Key::Approach, vec![bullets(&texts), image()])]);
        let rule = r#"{"version":1,"id":"t","title":"T","description":"d","sources":["project"],"slides":[{"layout":"list","panels":[{"content":"approach"}]}]}"#;
        Template::parse(rule).unwrap().arrange(&source).unwrap().slides
    };
    // One item too many for the normal type.
    let [text, _] = slides(13).try_into().unwrap();
    assert_eq!(TextSize::new(&text), TextSize::Small);
    // A second slide that is well filled keeps the normal type.
    let sizes: Vec<TextSize> = slides(20).iter().map(TextSize::new).collect();
    assert_eq!((sizes.len(), sizes[0]), (3, TextSize::Normal));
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
