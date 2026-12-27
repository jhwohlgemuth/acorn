use super::*;

const DRAWINGS: [Drawing; 3] = [ACORN, LEAF, ORNL_LOGO];
/// Width and height from the header of a PNG file.
fn size(image: &Raster) -> [u32; 2] {
    [16, 20].map(|start| {
        let number = image.bytes().get(start..).and_then(|bytes| bytes.first_chunk()).unwrap();
        u32::from_be_bytes(*number)
    })
}

#[test]
fn test_color_is_written_as_six_hexadecimal_digits() {
    assert_eq!(format!("{}", Color::new(0x00, 0x0A, 0xFF)), "#000AFF");
    assert_eq!(format!("{}", Color::WHITE), "#FFFFFF");
}
#[test]
fn test_drawings_have_one_color_and_one_label() {
    for drawing in DRAWINGS {
        let svg = drawing.as_svg();
        let fills = svg.matches("fill=\"").count();
        assert!(fills > 0, "{}", drawing.alt());
        assert_eq!(svg.matches(&format!("fill=\"{}\"", drawing.fill)).count(), fills, "{}", drawing.alt());
        assert_eq!(svg.matches(&format!("aria-label=\"{}\"", drawing.alt())).count(), 1, "{}", drawing.alt());
        assert_eq!(svg.matches(&format!("<title>{}</title>", drawing.alt())).count(), 1, "{}", drawing.alt());
        assert!(svg.contains("role=\"img\"") && !svg.contains("<style"), "{}", drawing.alt());
    }
}
#[test]
fn test_images_match_their_file_type() {
    for (logo, pixels) in [(DOE_LOGO, [1350, 387]), (DOE_LOGO_SMALL, [335, 96])] {
        assert_eq!(logo.mime(), MimeType::Png);
        assert!(logo.bytes().starts_with(b"\x89PNG\r\n\x1a\n"));
        assert_eq!(size(&logo), pixels);
        assert_eq!(logo.alt(), "U.S. Department of Energy");
    }
    for drawing in DRAWINGS {
        assert_eq!(format!("{}", drawing.mime()), "image/svg+xml");
        assert_eq!(drawing.bytes(), drawing.as_svg().as_bytes());
    }
}
#[test]
fn test_to_svg_changes_only_the_color_and_label() {
    for drawing in DRAWINGS {
        let svg = drawing.to_svg(Color::new(0x12, 0x34, 0x56), "Label");
        let restored = svg
            .replace("#123456", drawing.fill)
            .replace("aria-label=\"Label\"", &format!("aria-label=\"{}\"", drawing.alt()))
            .replace("<title>Label</title>", &format!("<title>{}</title>", drawing.alt()));
        assert!(!svg.contains(drawing.fill) && !svg.contains(drawing.alt()));
        assert_eq!(restored, drawing.as_svg());
    }
}
#[test]
fn test_to_svg_escapes_the_label() {
    let svg = LEAF.to_svg(Color::WHITE, "\"/><script>&");
    assert_eq!(svg.matches("&quot;/&gt;&lt;script&gt;&amp;").count(), 2);
    assert!(!svg.contains("<script>"));
}
