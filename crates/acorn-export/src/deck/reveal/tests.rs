#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;
use crate::deck::{Amount, Footer, Glossary, Href, Raster};
use acorn_sdk::assets::Color;

const EVIL: &str = "</script><script>alert(1)</script><img src=x onerror=\"alert(2)\"> ' & \u{1}";
fn body(html: &str) -> &str {
    html.split_once("<body>").unwrap().1.split_once("<script>").unwrap().0
}
fn deck(blocks: Vec<Block>) -> Deck {
    Deck {
        glossary: Glossary::default(),
        labels: Vec::from([EVIL.to_string()]),
        language: "en".to_string(),
        report: Vec::new(),
        slides: Vec::from([Slide {
            below: false,
            cites: Vec::new(),
            flows: false,
            footer: Some(Footer {
                end: EVIL.to_string(),
                start: EVIL.to_string(),
            }),
            layout: Layout::Highlight,
            notes: Vec::from([EVIL.to_string()]),
            panels: Vec::from([Panel {
                area: Area::Main,
                blocks,
                heading: Some(EVIL.to_string()),
            }]),
            subtitle: Some(EVIL.to_string()),
            title: EVIL.to_string(),
        }]),
        theme: Theme::Dark,
        title: EVIL.to_string(),
    }
}
fn first_reference(deck: &Deck) -> String {
    let blocks = deck.slides.iter().flat_map(|slide| &slide.panels).flat_map(|panel| &panel.blocks);
    let mut keys = blocks.filter_map(|block| match block {
        | Block::References(references) => references.first().map(Reference::key),
        | _ => None,
    });
    keys.next().unwrap()
}
fn item(depth: u8, number: Option<u64>, text: &str) -> Item {
    Item {
        depth,
        number,
        text: Run::plain(text),
    }
}
fn runtime() -> Runtime<'static> {
    Runtime::new(RuntimeFile::iter().map(|file| (file, file.embedded()))).unwrap()
}

#[test]
fn test_preview_is_the_first_slide_without_scripts_or_notes() {
    let mut source = deck(Vec::from([Block::Paragraph(Run::plain("First"))]));
    let second = Slide {
        title: "Second".to_string(),
        ..source.slides[0].clone()
    };
    source.slides.push(second);
    let html = source.preview(Theme::Ornl);
    assert!(html.contains("First") && !html.contains("Second"));
    assert!(!html.contains("<script") && !html.contains("class=\"notes\""));
    assert!(html.contains("default-src &apos;none&apos;") && html.contains("class=\"brand\""));
    let slide = |html: &str| html.split_once("<section").unwrap().1.split_once("</section>").unwrap().0.to_string();
    let shown = source.to_reveal(&runtime(), Theme::Ornl, Notes::Omit, &Plugins::default()).unwrap().html;
    assert_eq!(
        slide(body(&shown)),
        slide(html.split_once("<body>").unwrap().1),
        "a preview shows what is exported"
    );
}
#[test]
fn test_reveal_brands_only_the_ornl_theme() {
    let render = |theme| {
        deck(Vec::new())
            .to_reveal(&runtime(), theme, Notes::Include, &Plugins::default())
            .unwrap()
            .html
    };
    let ornl = render(Theme::Ornl);
    assert_eq!(body(&ornl).matches("class=\"brand\"").count(), 1);
    for artwork in [
        "--deck-leaf: url(\"data:image/svg+xml",
        "--deck-logo-ornl: url(\"data:image/svg+xml",
        "--deck-logo-doe: url(\"data:image/png",
    ] {
        assert_eq!(ornl.matches(artwork).count(), 1, "{artwork}");
    }
    assert!(!render(Theme::Light).contains("class=\"brand\"") && !render(Theme::Light).contains("--deck-logo"));
    let leaf = BASE64.encode(LEAF.to_svg(Color::new(0x00, 0x66, 0x2C), "Oak Ridge National Laboratory leaf").as_bytes());
    assert!(ornl.contains(&leaf), "the leaf is ORNL Green on white slides");
    assert!(ornl.contains(&BASE64.encode(DOE_LOGO_SMALL.bytes())), "slides use the small logo");
}
#[test]
fn test_reveal_draws_aspect_levels_as_quarters_of_a_disc() {
    let levels = [("Autonomy", 0), ("Motivity", 5), ("Maturity", 3)];
    let chart = Chart::rose("ASPECT profile", levels.map(|(attribute, level)| Amount::average(attribute, &[level]))).unwrap();
    let row = Profile {
        cells: vec![Run::plain(EVIL)],
        chart: chart.clone(),
    };
    let header = ["Profile", "Autonomy"].map(Run::plain).to_vec();
    let facts = Block::Facts(vec![Fact::new("Maturity", "Prototype".to_string())]);
    let source = deck(vec![facts, Block::Chart(chart), Block::Profiles { header, rows: vec![row] }]);
    let files = source.runtime_files(Notes::Omit, &Plugins::default());
    assert!(!files.iter().any(|name| name.to_string() == "tablechart.js"), "a rose needs no plugin");
    let html = source.to_reveal(&runtime(), Theme::Dark, Notes::Omit, &Plugins::none()).unwrap().html;
    let shown = body(&html);
    assert!(shown.contains("aria-label=\"ASPECT profile: Autonomy: 0, Motivity: 5, Maturity: 3\""));
    assert_eq!(shown.matches("<circle r=\"120\"/>").count(), 2);
    for (attribute, tenths) in [(AspectAttribute::Motivity, 50), (AspectAttribute::Maturity, 30)] {
        let class = format!("aspect-{attribute}").to_lowercase();
        let path = format!("<path d=\"{}\" class=\"{class}\">", attribute.quarter(tenths).unwrap());
        assert_eq!(shown.matches(&path).count(), 2, "{path}");
        let color = format!("--{class}: {};", attribute.color());
        assert!(BASE_THEME_CSS.contains(&color), "slides use the shared color: {color}");
    }
    assert!(BASE_THEME_CSS.contains(&format!("--aspect-disc: {};", AspectAttribute::DISC_COLOR)));
    assert_eq!(
        shown.matches("<path d=").count(),
        4,
        "level 0 and a level that is not stated have no quarter"
    );
    assert!(shown.contains("<div class=\"aspect-maturity\"><dt>Maturity</dt>") && !shown.contains("<script>alert"));
}
#[test]
fn test_reveal_escapes_every_value() {
    let evil = || Run::plain(EVIL);
    let image = Image {
        alt: EVIL.to_string(),
        caption: Some(EVIL.to_string()),
        data: ImageData::Missing(EVIL.to_string()),
    };
    let link = Run {
        href: Href::parse("https://example.com/?a=\"><script>"),
        style: Style::Plain,
        text: EVIL.to_string(),
    };
    let blocks = Vec::from([
        Block::Code {
            language: None,
            text: EVIL.to_string(),
        },
        Block::Facts(Vec::from([Fact::new(EVIL, EVIL)])),
        Block::Image(image),
        Block::List(Vec::from([item(0, None, EVIL)])),
        Block::Paragraph(Vec::from([link])),
        Block::Quote(evil()),
        Block::Subheading(evil()),
        Block::Table {
            header: Vec::from([evil()]),
            rows: Vec::from([Vec::from([evil()])]),
        },
    ]);
    let html = deck(blocks)
        .to_reveal(&runtime(), Theme::Dark, Notes::Include, &Plugins::default())
        .unwrap()
        .html;
    assert!(!body(&html).contains("<script") && !body(&html).contains("<img"));
    assert_eq!(
        html.matches("<script>").count() - RuntimeFile::Notes.embedded().matches("<script>").count(),
        7,
        "RevealJS, notes, four plugins and the start script"
    );
    assert_eq!(body(&html).matches("&lt;/script&gt;&lt;script&gt;alert(1)").count(), 18);
    assert!(
        html.contains("data-menu-title=\"&amp;lt;/script&amp;gt;"),
        "a slide menu reads the title as HTML, and still shows it as text"
    );
}
#[test]
fn test_reveal_explains_terms_once_and_cites_references() {
    let mut work = acorn_schema::standard::rads::ResearchActivity::init().title(EVIL.to_string()).build();
    work.meta.pid = vec!["10.1234/ab".to_string().into()];
    let references = Reference::collect([&work]);
    let texts = ["An API, an API and 10.1234/AB, not 10.1234/abc".to_string()];
    let own = BTreeMap::from([("API".to_string(), EVIL.to_string())]);
    let mut source = deck(vec![Block::Paragraph(Run::plain(texts[0].clone())), Block::References(references)]);
    source.glossary = Glossary::new(&own, &texts, &texts);
    source.slides[0].cites = vec![first_reference(&source)];
    let html = source.to_reveal(&runtime(), Theme::Dark, Notes::Omit, &Plugins::default()).unwrap().html;
    let shown = body(&html);
    assert_eq!(shown.matches("class=\"term\"").count(), 1);
    assert!(
        !shown.contains("<script>alert") && shown.contains("data-def=\"&amp;lt;/script&amp;gt;"),
        "a meaning is never HTML"
    );
    let cite = "<sup class=\"cite\"><a href=\"#/reference-1\" aria-label=\"Reference 1\" data-references=\"reference-1\">[1]</a></sup>";
    assert_eq!(shown.matches(cite).count(), 2, "after the title and in the text");
    assert!(shown.contains(&format!("10.1234/AB{cite}, not 10.1234/abc")));
    assert!(shown.contains("<li id=\"reference-1\" value=\"1\"><a href=\"https://doi.org/10.1234/ab\""));
    let plain = source.to_reveal(&runtime(), Theme::Dark, Notes::Omit, &Plugins::none()).unwrap().html;
    assert!(
        !body(&plain).contains("class=\"term\"") && body(&plain).contains(cite),
        "a number stays a link without the plugin"
    );
    let again = source.slides[0].clone();
    source.slides.push(again);
    let html = source.to_reveal(&runtime(), Theme::Dark, Notes::Omit, &Plugins::default()).unwrap().html;
    let shown = body(&html);
    assert_eq!(shown.matches(cite).count(), 4, "a work that two slides list is cited once in each place");
    assert!(!shown.contains(&format!("{cite}{cite}")));
    assert_eq!(
        (shown.matches("id=\"reference-1\"").count(), shown.matches("<li value=\"1\">").count()),
        (1, 1)
    );
}
#[test]
fn test_reveal_groups_detail_with_its_topic() {
    let mut source = deck(Vec::new());
    let slide = |title: &str, below: bool| Slide {
        below,
        title: title.to_string(),
        ..source.slides[0].clone()
    };
    source.slides = Vec::from([slide("One", false), slide("Two", false), slide("Three", true), slide("Four", false)]);
    let html = source.to_reveal(&runtime(), Theme::Dark, Notes::Omit, &Plugins::default()).unwrap().html;
    let shape: Vec<&str> = ["<section class=\"stack\">", "<h1>One", "<h2>Two", "<h2>Three", "<h2>Four"].to_vec();
    let mut found: Vec<(usize, &str)> = shape.iter().map(|part| (body(&html).find(part).unwrap(), *part)).collect();
    found.sort_unstable();
    let order: Vec<&str> = found.into_iter().map(|(_, part)| part).collect();
    assert_eq!(order, [shape[1], shape[0], shape[2], shape[3], shape[4]]);
    assert_eq!(body(&html).matches("<section").count(), 5);
    assert_eq!(body(&html).matches("</section>").count(), 5);
    assert!(
        body(&html).contains("</section>\n</section>\n<section"),
        "the column ends before the next topic"
    );
}
#[test]
fn test_reveal_includes_only_the_plugins_a_deck_uses() {
    let plain = deck(vec![Block::Code {
        language: None,
        text: "a".to_string(),
    }]);
    let used = |deck: &Deck, plugins: &Plugins| deck.runtime_files(Notes::Omit, plugins);
    let base = [RuntimeFile::License, RuntimeFile::Reset, RuntimeFile::Script, RuntimeFile::Style];
    assert_eq!(used(&plain, &Plugins::none()), base);
    let names: Vec<String> = used(&plain, &Plugins::default())[4..].iter().map(ToString::to_string).collect();
    assert_eq!(
        names,
        [
            "PLUGIN-LICENSES",
            "copycode.js",
            "copycode.css",
            "zoom.js",
            "pointer.js",
            "pointer.css",
            "search.js"
        ],
        "one slide needs no list of slides, and no dots without slides below it"
    );
    let formula = Run {
        style: Style::Math,
        ..Run::plain("a < b").remove(0)
    };
    let rich = deck(vec![
        Block::Code {
            language: Some("rust".to_string()),
            text: "fn main() {}".to_string(),
        },
        Block::Markdown("- one </textarea>".to_string()),
        Block::Paragraph(vec![formula]),
    ]);
    let html = rich.to_reveal(&runtime(), Theme::Dark, Notes::Omit, &Plugins::default()).unwrap().html;
    let shown = body(&html);
    assert!(shown.contains("<code class=\"language-rust\">"));
    assert!(shown.contains("<span class=\"math\">a &lt; b</span>"));
    assert!(shown.contains("<textarea data-template>\n- one &lt;/textarea&gt;</textarea>"));
    assert!(html.contains(r#"["RevealMarkdown",RevealMarkdown],["RevealHighlight",RevealHighlight],["RevealKatex",RevealKatex],["CopyCode",CopyCode],["RevealZoom",RevealZoom]"#));
    assert!(html.contains("font-src data:;"));
    assert!(
        html.contains("Redistribution and use in source and binary forms"),
        "the licenses of bundled libraries come along"
    );
    let plain = rich.to_reveal(&runtime(), Theme::Dark, Notes::Omit, &Plugins::none()).unwrap().html;
    assert!(
        body(&plain).contains("<code>a &lt; b</code>"),
        "a formula reads as TeX without the plugin"
    );
    assert!(
        body(&plain).contains("<ul><li>one &lt;/textarea&gt;</li></ul>"),
        "Markdown shows without the plugin"
    );
    assert!(!plain.contains("font-src"));
}
#[test]
fn test_reveal_has_a_use_for_the_topic_bar_from_three_to_ten_topics() {
    let useful = |topics: usize| {
        let mut source = deck(Vec::new());
        source.slides = vec![source.slides[0].clone(); topics];
        Plugins::all().used(&source).contains(&Plugin::Simplemenu)
    };
    assert_eq!([2, 3, 10, 11].map(useful), [false, true, true, false]);
}
#[test]
fn test_reveal_is_deterministic_and_pinned() {
    let render = || {
        deck(Vec::new())
            .to_reveal(&runtime(), Theme::Uswds, Notes::Include, &Plugins::default())
            .unwrap()
    };
    assert_eq!(render(), render());
    let changed = Runtime::new([(RuntimeFile::Script, "alert(1)")]);
    assert_eq!(changed, Err(DeckError::Runtime("reveal.js".to_string())));
    let partial = Runtime::new([(RuntimeFile::Script, RuntimeFile::Script.embedded())]).unwrap();
    let missing = deck(Vec::new()).to_reveal(&partial, Theme::Dark, Notes::Omit, &Plugins::default());
    assert_eq!(missing, Err(DeckError::Runtime("LICENSE".to_string())));
    let html = render().html;
    assert!(html.contains("Permission is hereby granted, free of charge"));
    assert!(html.contains("default-src &apos;none&apos;"));
    assert!(html.contains(&SPEAKER_WINDOW.replace('\'', "&apos;")));
}
#[test]
fn test_reveal_keeps_steps_and_charts_readable_without_plugins() {
    let step = |number: usize| Step {
        detail: Run::plain("Done"),
        needs: Run::plain(EVIL),
        number,
        state: "Ready".to_string(),
        title: format!("Step {EVIL}"),
    };
    let chart = Chart::tally("Projects by status", ["Active", "Active", EVIL].map(String::from)).unwrap();
    let source = deck(vec![Block::Steps(vec![step(3), step(4)]), Block::Chart(chart)]);
    let names = |plugins: &Plugins| {
        source
            .runtime_files(Notes::Omit, plugins)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };
    assert!(names(&Plugins::default()).iter().any(|name| name == "sequence.js"));
    assert!(names(&Plugins::default()).iter().any(|name| name == "tablechart.js"));
    let html = source.to_reveal(&runtime(), Theme::Dark, Notes::Omit, &Plugins::none()).unwrap().html;
    let shown = body(&html);
    assert!(shown.contains("data-number=\"3\"") && shown.contains("<strong>Needs:</strong>"));
    assert!(shown.contains("<th scope=\"row\">Active</th><td style=\"--share: 100%\">2</td>"));
    assert!(!shown.contains("<script>alert"));
}
#[test]
fn test_reveal_joins_steps_that_show_one_at_a_time() {
    let steps = |numbers: core::ops::RangeInclusive<usize>, title: &str| {
        let step = |number: usize| Step {
            number,
            title: format!("Phase {number}"),
            ..Step::default()
        };
        let mut slide = deck(vec![Block::Steps(numbers.map(step).collect())]).slides.pop().unwrap();
        slide.below = title.contains("2 of 2");
        slide.title = title.to_string();
        slide
    };
    let mut source = deck(Vec::new());
    source.slides = vec![
        steps(1..=3, "Phases (1 of 2)"),
        steps(4..=5, "Phases (2 of 2)"),
        steps(1..=2, "Phases (2 of 2)"),
    ];
    let titles = |deck: &Deck| deck.slides.iter().map(|slide| slide.title.clone()).collect::<Vec<_>>();
    let joined = source.clone().presented(&Plugins::default());
    assert_eq!(titles(&joined), ["Phases", "Phases (2 of 2)"], "only steps that go on share a slide");
    assert_eq!(joined.slides[0].steps().map(|steps| steps.len()), Some(5));
    assert_eq!(source.clone().presented(&Plugins::none()), source, "a list keeps its slides");
    let html = |plugins: &Plugins| body(&source.to_reveal(&runtime(), Theme::Dark, Notes::Omit, plugins).unwrap().html).to_string();
    let (stepped, listed) = (html(&Plugins::default()), html(&Plugins::none()));
    assert_eq!(stepped.matches(" data-more-steps").count(), 1);
    assert!(stepped.contains("data-menu-title=\"Phases\"") && listed.contains("data-menu-title=\"Phases (1 of 2)\""));
    assert!(stepped.contains("<h2>Phases (2 of 2)</h2>"), "printed slides keep their numbers");
}
#[test]
fn test_reveal_marks_slides_whose_items_can_move_up() {
    let mut source = deck(Vec::new());
    let more = Slide {
        below: true,
        flows: true,
        ..source.slides[0].clone()
    };
    source.slides.push(more);
    let html = source.to_reveal(&runtime(), Theme::Dark, Notes::Omit, &Plugins::default()).unwrap().html;
    assert_eq!(body(&html).matches(" data-more>").count(), 1);
}
#[test]
fn test_reveal_leaves_notes_and_speaker_view_out_together() {
    let source = deck(Vec::new());
    let without = source.to_reveal(&runtime(), Theme::Dark, Notes::Omit, &Plugins::default()).unwrap();
    assert!(!without.html.contains("class=\"notes\"") && !without.html.contains("RevealNotes") && !without.html.contains(SPEAKER_WINDOW));
    assert!(without.report.iter().any(|entry| entry.message.contains("left out")));
    let with = source.to_reveal(&runtime(), Theme::Dark, Notes::Include, &Plugins::default()).unwrap();
    assert!(with.html.contains("class=\"notes\"") && with.report.iter().any(|entry| entry.code == "speaker-notes"));
}
#[test]
fn test_reveal_nests_lists_by_depth() {
    let deck = deck(Vec::new());
    let mut out = Writer::new(&deck, 0, Vec::new());
    out.list(&[
        item(1, None, "a"),
        item(0, None, "b"),
        item(1, None, "c"),
        item(2, None, "d"),
        item(0, None, "e"),
    ]);
    let expected = "<ul><li>a</li><li>b<ul><li>c<ul><li>d</li></ul></li></ul></li><li>e</li></ul>";
    assert_eq!(out.html, expected);
    let mut numbered = Writer::new(&deck, 0, Vec::new());
    numbered.list(&[item(0, Some(4), "b"), item(1, None, "c"), item(0, None, "d")]);
    assert_eq!(numbered.html, "<ol start=\"4\"><li>b<ul><li>c</li></ul></li></ol><ul><li>d</li></ul>");
}
#[test]
fn test_reveal_refuses_oversized_decks_and_names_the_image() {
    let bytes: Vec<u8> = b"\x89PNG\r\n\x1a\n"
        .iter()
        .copied()
        .chain(core::iter::repeat_n(0, MAX_DECK_BYTES))
        .collect();
    let image = Image {
        alt: "Huge chart".to_string(),
        caption: None,
        data: ImageData::Raster(Raster::new(bytes).unwrap()),
    };
    let error = deck(Vec::from([Block::Image(image)]))
        .to_reveal(&runtime(), Theme::Dark, Notes::Include, &Plugins::default())
        .unwrap_err();
    assert!(error.to_string().contains("Huge chart"), "{error}");
}
#[test]
fn test_reveal_themes_parse_by_identifier() {
    for theme in Theme::iter() {
        assert_eq!(theme.to_string().parse::<Theme>(), Ok(theme));
    }
    assert!("retro".parse::<Theme>().unwrap_err().to_string().contains("acorn-light"));
}
