#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;

fn deck(slides: Vec<Slide>) -> Deck {
    Deck {
        glossary: Glossary::default(),
        labels: Vec::new(),
        language: "en".to_string(),
        report: Vec::new(),
        slides,
        theme: Theme::Dark,
        title: "Deck".to_string(),
    }
}
fn slide(title: &str, blocks: Vec<Block>) -> Slide {
    Slide {
        below: false,
        cites: Vec::new(),
        flows: false,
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
fn test_image_data_reads_authored_svg_only_when_it_is_safe() {
    let read = |root: &str, inner: &str| ImageData::read(format!("<?xml version=\"1.0\"?>\n<svg {root}>{inner}</svg>").into_bytes());
    let drawing = |svg: &str| ImageData::Drawing(svg.to_string());
    assert_eq!(
        read("viewBox=\"0 0 640 360\"", "<path/>"),
        drawing("<svg width=\"640\" height=\"360\" viewBox=\"0 0 640 360\"><path/></svg>")
    );
    for size in [
        "width=\"210mm\" height=\"297mm\" viewBox=\"0 0 8 6\"",
        "viewBox=\"0,0,8,6\" width='100%'",
        "height=\"3\" viewBox=\"0\n0 8 6\"",
        "width=\"0\" height=\"3\" viewBox=\"0 0 8 6\"",
    ] {
        let ImageData::Drawing(svg) = read(size, "<path/>") else {
            panic!("{size}")
        };
        assert!(svg.starts_with("<svg width=\"8\" height=\"6\" viewBox=\"0"), "{svg}");
        assert_eq!((svg.matches("width=").count(), svg.matches("height=").count()), (1, 1), "{svg}");
        assert!(svg.ends_with("><path/></svg>"), "{svg}");
    }
    assert_eq!(
        read("width=\"4\" height=\"3\" viewBox=\"0 0 8 6\"", "<path/>"),
        drawing("<svg width=\"4\" height=\"3\" viewBox=\"0 0 8 6\"><path/></svg>")
    );
    let refused = [
        read("", "<path/>"),
        read("viewBox=\"0 0 0 0\"", "<path/>"),
        read("viewBox=\"0 0 8 6\"", "<script>alert(1)</script>"),
        read("viewBox=\"0 0 8 6\"", "<image href=\"https://example.com/a.png\"/>"),
        read("viewBox=\"0 0 8 6\" onload=\"alert(1)\"", "<path/>"),
        ImageData::read(b"GIF89a".to_vec()),
    ];
    refused.iter().for_each(|data| assert!(matches!(data, ImageData::Missing(_)), "{data:?}"));
    assert!(matches!(ImageData::read(b"\x89PNG\r\n\x1a\n<svg".to_vec()), ImageData::Raster(_)));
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
