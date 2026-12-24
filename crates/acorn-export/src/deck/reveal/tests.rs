#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;
use crate::deck::{Footer, Href, Raster};

const EVIL: &str = "</script><script>alert(1)</script><img src=x onerror=\"alert(2)\"> ' & \u{1}";
fn files() -> RuntimeFiles<'static> {
    RuntimeFiles {
        license: include_str!("../../../assets/vendor/revealjs/LICENSE"),
        notes: include_str!("../../../assets/vendor/revealjs/notes.js"),
        reset: include_str!("../../../assets/vendor/revealjs/reset.css"),
        script: include_str!("../../../assets/vendor/revealjs/reveal.js"),
        style: include_str!("../../../assets/vendor/revealjs/reveal.css"),
    }
}
fn runtime() -> Runtime<'static> {
    Runtime::try_from(files()).unwrap()
}
fn deck(blocks: Vec<Block>) -> Deck {
    Deck {
        labels: Vec::from([EVIL.to_string()]),
        language: "en".to_string(),
        report: Vec::new(),
        slides: Vec::from([Slide {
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
fn body(html: &str) -> &str {
    html.split_once("<body>").unwrap().1.split_once("<script>").unwrap().0
}
fn item(depth: u8, number: Option<u64>, text: &str) -> Item {
    Item {
        depth,
        number,
        text: Run::plain(text),
    }
}

#[test]
fn test_reveal_brands_only_the_ornl_theme() {
    let render = |theme| deck(Vec::new()).to_reveal(&runtime(), theme, Notes::Include).unwrap().html;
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
    assert!(ORNL_LEAF.contains(ORNL_LEAF_FILL));
    assert_eq!(ORNL_LEAF, include_str!("../../../../acorn-cli/assets/images/logo_leaf.svg"));
    assert_eq!(ORNL_LOGO, include_str!("../../../../acorn-cli/assets/images/logo_ornl_white.svg"));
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
        Block::Code(EVIL.to_string()),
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
    let html = deck(blocks).to_reveal(&runtime(), Theme::Dark, Notes::Include).unwrap().html;
    assert!(!body(&html).contains("<script") && !body(&html).contains("<img"));
    assert_eq!(html.matches("<script>").count() - runtime().notes.matches("<script>").count(), 3);
    assert_eq!(body(&html).matches("&lt;/script&gt;&lt;script&gt;alert(1)").count(), 18);
}
#[test]
fn test_reveal_is_deterministic_and_pinned() {
    let render = || deck(Vec::new()).to_reveal(&runtime(), Theme::Uswds, Notes::Include).unwrap();
    assert_eq!(render(), render());
    let changed = RuntimeFiles {
        script: "alert(1)",
        ..files()
    };
    assert_eq!(Runtime::try_from(changed), Err(DeckError::Runtime("reveal.js".to_string())));
    let html = render().html;
    assert!(html.contains("Permission is hereby granted, free of charge"));
    assert!(html.contains("default-src &#39;none&#39;"));
    assert!(html.contains(&SPEAKER_WINDOW.replace('\'', "&#39;")));
}
#[test]
fn test_reveal_leaves_notes_and_speaker_view_out_together() {
    let source = deck(Vec::new());
    let without = source.to_reveal(&runtime(), Theme::Dark, Notes::Omit).unwrap();
    assert!(!without.html.contains("class=\"notes\"") && !without.html.contains("RevealNotes") && !without.html.contains(SPEAKER_WINDOW));
    assert!(without.report.iter().any(|entry| entry.message.contains("left out")));
    let with = source.to_reveal(&runtime(), Theme::Dark, Notes::Include).unwrap();
    assert!(with.html.contains("class=\"notes\"") && with.report.iter().any(|entry| entry.code == "speaker-notes"));
}
#[test]
fn test_reveal_nests_lists_by_depth() {
    let mut out = Writer(String::new());
    out.list(&[
        item(1, None, "a"),
        item(0, None, "b"),
        item(1, None, "c"),
        item(2, None, "d"),
        item(0, None, "e"),
    ]);
    let expected = "<ul><li>a</li><li>b<ul><li>c<ul><li>d</li></ul></li></ul></li><li>e</li></ul>";
    assert_eq!(out.0, expected);
    let mut numbered = Writer(String::new());
    numbered.list(&[item(0, Some(4), "b"), item(1, None, "c"), item(0, None, "d")]);
    assert_eq!(numbered.0, "<ol start=\"4\"><li>b<ul><li>c</li></ul></li></ol><ul><li>d</li></ul>");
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
        .to_reveal(&runtime(), Theme::Dark, Notes::Include)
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
