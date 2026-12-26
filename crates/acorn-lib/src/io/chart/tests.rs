use super::ChartOptions;
use acorn_schema::standard::rads::aspect::{AspectAttribute, AspectFramework, Autonomy, Motivity, SoftwarePortability};
use acorn_schema::TechnologyReadinessLevel;
fn render_svg(aspect: Option<&AspectFramework>, options: ChartOptions) -> Option<String> {
    options
        .render(aspect)
        .expect("SVG chart rendering should succeed")
        .map(|svg| String::from_utf8(svg).expect("SVG chart should be UTF-8"))
}
fn show_text() -> ChartOptions {
    ChartOptions::init().show_labels(true).show_scores(true).build()
}
#[test]
fn test_rose_chart_omits_empty_aspect() {
    assert!(render_svg(None, ChartOptions::default()).is_none());
    assert!(render_svg(Some(&AspectFramework::default()), ChartOptions::default()).is_none());
    assert!(ChartOptions::init()
        .file_type("png")
        .build()
        .render(None)
        .expect("empty chart rendering should succeed")
        .is_none());
}
#[test]
fn test_rose_chart_renders_png() {
    let aspect = AspectFramework::init().motivity(Motivity::Adaptive).build();
    let png = ChartOptions::init()
        .file_type("png")
        .build()
        .render(Some(&aspect))
        .expect("chart rendering should succeed")
        .expect("one ASPECT value should produce PNG bytes");
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
}
#[test]
fn test_rose_svg_draws_the_same_quarters_as_slides() {
    let aspect = AspectFramework::init()
        .autonomy(Autonomy::MachinePrimary)
        .motivity(Motivity::Adaptive)
        .portability(SoftwarePortability::Containerized)
        .maturity(TechnologyReadinessLevel::Operational)
        .build();
    let svg = render_svg(Some(&aspect), show_text()).expect("complete ASPECT values should produce a chart");
    ["Autonomy", "Motivity", "Portability", "Maturity", "3/5", "5/5", "2/5", "4/5"]
        .iter()
        .for_each(|value| assert!(svg.contains(value)));
    for (attribute, tenths) in [
        (AspectAttribute::Autonomy, 30),
        (AspectAttribute::Motivity, 50),
        (AspectAttribute::Portability, 20),
        (AspectAttribute::Maturity, 40),
    ] {
        let quarter = format!("<path d=\"{}\" fill=\"{}\"/>", attribute.quarter(tenths).unwrap(), attribute.color());
        assert!(svg.contains(&quarter), "{attribute} looks as it does on slides: {svg}");
    }
    assert!(svg.contains(r#"viewBox="-150 -150 300 300""#));
    assert_eq!(svg.matches("class=\"score\"").count(), 4);
    assert_eq!(svg.matches(r##"<circle r="120" fill="#e4e5e4"/>"##).count(), 1);
    assert_eq!(svg.matches("<path").count(), 4, "no lines divide the quarters");
}
#[test]
fn test_rose_svg_draws_nothing_for_zero() {
    let aspect = AspectFramework::init().autonomy(Autonomy::Manual).build();
    let svg = render_svg(Some(&aspect), ChartOptions::default()).expect("zero ASPECT value should produce a chart");
    assert!(svg.contains(r#"viewBox="-120 -120 240 240""#));
    assert!(svg.contains("<circle"), "level 0 has a chart");
    assert_eq!(svg.matches("<path").count(), 0, "its quarter is empty");
    assert!(!svg.contains("class=\"label\""));
    assert!(!svg.contains("class=\"score\""));
    let scored = render_svg(Some(&aspect), show_text()).expect("zero ASPECT value should produce a chart");
    assert!(scored.contains(">0/5</text>"), "a score tells level 0 from one that is not stated");
    assert_eq!(scored.matches(">N/A</text>").count(), 3);
}
#[test]
fn test_rose_svg_hides_labels_and_scores_independently() {
    let aspect = AspectFramework::init().motivity(Motivity::Reactive).build();
    let default = render_svg(Some(&aspect), ChartOptions::default()).expect("one ASPECT value should produce a chart");
    assert!(!default.contains("class=\"label\""));
    assert!(!default.contains("class=\"score\""));
    let no_labels = render_svg(Some(&aspect), ChartOptions::init().show_scores(true).build()).expect("one ASPECT value should produce a chart");
    assert!(!no_labels.contains("class=\"label\""));
    assert!(no_labels.contains("class=\"score\""));
    let no_scores = render_svg(Some(&aspect), ChartOptions::init().show_labels(true).build()).expect("one ASPECT value should produce a chart");
    assert!(no_scores.contains("class=\"label\""));
    assert!(!no_scores.contains("class=\"score\""));
    assert!(!no_scores.contains(">N/A</text>"));
}
#[test]
fn test_rose_svg_preserves_missing_attributes() {
    let aspect = AspectFramework::init().motivity(Motivity::Reactive).build();
    let svg = render_svg(Some(&aspect), show_text()).expect("one ASPECT value should produce a chart");
    assert_eq!(svg.matches(">N/A</text>").count(), 3);
    assert!(svg.contains(">4/5</text>"));
}
