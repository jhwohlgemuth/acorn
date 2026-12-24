#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;

fn slide(title: &str, blocks: Vec<Block>) -> Slide {
    Slide {
        footer: None,
        layout: Layout::List,
        notes: Vec::new(),
        panels: Vec::from([Panel {
            area: Area::Main,
            blocks,
            heading: None,
        }]),
        subtitle: None,
        title: title.to_string(),
    }
}
fn deck(slides: Vec<Slide>) -> Deck {
    Deck {
        labels: Vec::new(),
        language: "en".to_string(),
        report: Vec::new(),
        slides,
        theme: Theme::Dark,
        title: "Deck".to_string(),
    }
}

#[test]
fn test_deck_validate_names_each_broken_rule() {
    let image = |alt: &str| {
        Block::Image(Image {
            alt: alt.to_string(),
            caption: None,
            data: ImageData::Missing("gone".to_string()),
        })
    };
    let message = |deck: Deck| deck.validate().map_err(|error| error.to_string());
    assert_eq!(message(deck(Vec::from([slide("One", Vec::from([image("A chart")]))]))), Ok(()));
    assert!(message(deck(Vec::new())).unwrap_err().contains("no slides"));
    assert!(message(deck(Vec::from([slide("One", Vec::new()), slide(" ", Vec::new())])))
        .unwrap_err()
        .contains("slide 2 has no title"));
    assert!(message(deck(Vec::from([slide("One", Vec::from([image(" ")]))])))
        .unwrap_err()
        .contains("alternative text"));
    let many = (0..=MAX_SLIDES).map(|_| slide("One", Vec::new())).collect();
    assert!(message(deck(many)).unwrap_err().contains("over the limit"));
}
#[test]
fn test_href_accepts_only_absolute_safe_addresses() {
    for safe in ["https://acorn.ornl.gov/a?b=c", "HTTP://example.com", " mailto:a@example.com "] {
        assert!(Href::parse(safe).is_some(), "{safe}");
    }
    for refused in [
        "javascript:alert(1)",
        "java\nscript:alert(1)",
        "data:text/html,x",
        "file:///etc/passwd",
        "../plan.md",
        "https:",
        "//example.com",
        "https://a b",
    ] {
        assert!(Href::parse(refused).is_none(), "{refused}");
    }
}
#[test]
fn test_raster_reads_the_type_from_the_bytes() {
    let media = |bytes: &[u8]| Raster::new(bytes.to_vec()).map(|raster| raster.media_type());
    assert_eq!(media(b"\x89PNG\r\n\x1a\nrest"), Some("image/png"));
    assert_eq!(media(b"\xff\xd8\xff\xe0"), Some("image/jpeg"));
    assert_eq!(media(b"RIFF\x00\x00\x00\x00WEBPVP8 "), Some("image/webp"));
    assert_eq!(media(b"RIFF\x00\x00\x00\x00WAVE"), None);
    assert_eq!(media(b"<svg xmlns='http://www.w3.org/2000/svg'/>"), None);
    assert_eq!(media(b"GIF89a"), None);
}
