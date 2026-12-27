#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;
use alloc::collections::{BTreeMap, BTreeSet};

const SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"20\"><text>A &amp; B</text></svg>";
fn plan(path: &str) -> Owner {
    Owner::Plan {
        root: "docs/.wiki".to_string(),
        path: path.to_string(),
    }
}
fn request(source: &str) -> Request {
    Request::new(Language::Pikchr, source, "Flow", "flow-1", plan("a.md"))
}

#[test]
fn test_diagram_accept_keeps_drawings_from_both_renderers() {
    let drawings = [
        (Language::Mermaid, include_str!("../../../examples/fixtures/mermaid.svg")),
        (Language::Pikchr, include_str!("../../../examples/fixtures/pikchr.svg")),
    ];
    for (language, svg) in drawings {
        let request = Request::new(language, "source", "Flow", "flow-1", plan("a.md"));
        assert!(
            request.accept(svg, "x.svg").is_ok(),
            "{language}: {:?}",
            request.accept(svg, "x.svg").err()
        );
    }
}
#[test]
fn test_diagram_accept_marks_the_source_hash() {
    let drawing = request("box").accept(&format!("<?xml version=\"1.0\"?>\n{SVG}"), "x.svg").unwrap();
    assert!(drawing.svg().starts_with(&format!("<svg {DRAWING_MARKER}=\"{}\"", drawing.hash())));
    assert_eq!(request("box").accept(drawing.svg(), "x.svg").unwrap(), drawing);
    assert!(request("circle")
        .accept(drawing.svg(), "x.svg")
        .unwrap_err()
        .contains("different diagram"));
}
#[test]
fn test_diagram_accept_reads_the_marker_only_from_the_root() {
    let svg = SVG.replace("A &amp; B", &format!("{DRAWING_MARKER} hash"));
    let drawing = request("box").accept(&svg, "x.svg").unwrap();
    assert_eq!(marker(drawing.svg()), Some(drawing.hash()));
}
#[test]
fn test_diagram_accept_refuses_anything_that_runs_or_loads() {
    let wrap = |inner: &str| format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"20\">{inner}</svg>");
    let hostile = [
        wrap("<script>alert(1)</script>"),
        wrap("<g onclick=\"alert(1)\"/>"),
        wrap("<image href=\"https://example.com/a.png\"/>"),
        wrap("<image href=\"data:image/svg+xml;base64,PHN2Zy8+\"/>"),
        wrap("<image href=\"data:image/png;base64,iVBORw0KGgo=\" onload=\"alert(1)\"/>"),
        wrap("<image href=\"data:image/png;base64,iVBORw0KGgo=\" style=\"fill:url(https://example.com/a)\"/>"),
        wrap("<use href=\"data:image/png;base64,iVBORw0KGgo=\"/>"),
        wrap("<a href=\"javascript:alert(1)\"><text>x</text></a>"),
        wrap("<use xlink:href=\"https://example.com/a.svg#b\" xmlns:xlink=\"http://www.w3.org/1999/xlink\"/>"),
        wrap("<style>@import 'https://example.com/a.css';</style>"),
        wrap("<STYLE>@import 'https://example.com/a.css';</STYLE>"),
        wrap("<style>&#64;import 'https://example.com/a.css';</style>"),
        wrap("<style>&#x40;import 'https://example.com/a.css';</style>"),
        wrap("<style>@im<!-- -->port 'https://example.com/a.css';</style>"),
        wrap("<style>@im<![CDATA[port]]> 'https://example.com/a.css';</style>"),
        wrap("<style>@im<g/>port 'https://example.com/a.css';</style>"),
        wrap("<style>&commat;import 'https://example.com/a.css';</style>"),
        wrap("<rect style=\"fill:url(https://example.com/a)\"/>"),
        wrap("<rect style=\"fill:u\\72l(https://example.com/a)\"/>"),
        wrap("<animate attributeName=\"href\" to=\"javascript:alert(1)\"/>"),
        wrap("<iframe src=\"#a\"/>"),
        wrap("<g>"),
        "<svg xmlns=\"http://www.w3.org/2000/svg\"/>".to_string(),
        "<svg width=\"0\" height=\"4\"/>".to_string(),
        "<!DOCTYPE svg><html/>".to_string(),
        String::new(),
        wrap(&"x".repeat(MAX_DRAWING_BYTES)),
    ];
    for svg in hostile {
        assert!(
            request("box").accept(&svg, "x.svg").is_err(),
            "{}",
            svg.chars().take(200).collect::<String>()
        );
    }
    let internal = wrap("<style>.a&gt;.b{marker-end:url(#arrow)}</style><use href=\"#a\"/><rect fill=\"url('#b')\"/>");
    assert!(request("box").accept(&internal, "x.svg").is_ok());
    let embedded = wrap("<image width=\"4\" href=\"data:image/png;base64,iVBORw0KGgo=\"/>");
    assert!(request("box").accept(&embedded, "x.svg").is_ok());
}
#[test]
fn test_diagram_list_in_appends_once_and_keeps_the_record() {
    let request = Request::new(
        Language::Pikchr,
        "box",
        "How it \"flows\"",
        "flow-1",
        Owner::Project("a/index.json".to_string()),
    );
    let drawing = request.accept(SVG, &request.target).unwrap();
    let record = "{\n  // kept\n  \"meta\": {\n    \"media\": [\n      { \"caption\": \"Lead\", \"contentUrl\": \"00.png\" }\n    ]\n  },\n  \"title\": \"T\"\n}\n";
    let listed = request.list_in(record, &drawing).unwrap().unwrap();
    let kept = listed.find("00.png").zip(listed.find("acorn-diagram-flow-1.svg"));
    assert!(kept.is_some_and(|(lead, added)| lead < added), "{listed}");
    assert!(listed.contains("// kept") && listed.contains("How it \\\"flows\\\""), "{listed}");
    assert_eq!(request.list_in(&listed, &drawing).unwrap(), None);
    let created = request.list_in("{\"meta\": {}}", &drawing).unwrap().unwrap();
    assert!(created.contains("\"media\"") && created.contains("acorn-diagram-flow-1.svg"), "{created}");
    assert!(request.list_in("{\"meta\": {\"media\": {}}}", &drawing).is_err());
    assert!(request.list_in("title: T", &drawing).is_err());
}
#[test]
fn test_diagram_resolve_reuses_replaces_or_renames() {
    let request = request("box");
    let saved = |entries: &[(&str, String)]| {
        let files: BTreeMap<String, String> = entries.iter().map(|(path, text)| ((*path).to_string(), text.clone())).collect();
        request.resolve(|path| files.get(path).cloned())
    };
    let first = "docs/.wiki/_assets/diagrams/a/flow-1.svg";
    let second = "docs/.wiki/_assets/diagrams/a/flow-1-2.svg";
    let current = request.accept(SVG, first).unwrap();
    let stale = Request::new(Language::Pikchr, "old", "Flow", "flow-1", plan("a.md"))
        .accept(SVG, first)
        .unwrap();
    assert_eq!(saved(&[]), SavedFile::New(first.to_string()));
    assert_eq!(saved(&[(first, current.svg().to_string())]), SavedFile::Current(current));
    assert_eq!(saved(&[(first, stale.svg().to_string())]), SavedFile::Stale(first.to_string()));
    assert_eq!(saved(&[(first, SVG.to_string())]), SavedFile::New(second.to_string()));
    assert_eq!(
        saved(&[(first, SVG.to_string()), (second, stale.svg().to_string())]),
        SavedFile::Stale(second.to_string())
    );
}
#[test]
fn test_diagram_scripts_are_the_releases_in_the_hash() {
    let [mermaid, pikchr, step] = DRAWING_SCRIPTS;
    let module = HEXLOWER.encode(Sha256::digest(PIKCHR_MODULE).as_slice());
    let named = |language: Language| language.renderer().split([' ', ';']).nth(1).unwrap();
    assert!(mermaid.contains(&format!("\"{}\"", named(Language::Mermaid))));
    assert!(module.starts_with(named(Language::Pikchr)), "{module}");
    assert!(pikchr.contains("initPikchrModule"));
    assert!(step.contains("function diagramRenderer("));
}
#[test]
fn test_diagram_sources_are_named_by_heading_and_position() {
    let body = "```pikchr\nbox\n```\n\n## Next step!\n\n```mermaid\nflowchart LR\n```\n\n```pikchr\nbox\n```\n\n```mermaid\nother\n```\n";
    let sources = Sources::new([("Design", body)], &plan("deep/index.md"));
    let targets = |language, source: &str| sources.request(language, source).map(|request| request.target);
    assert_eq!(
        targets(Language::Pikchr, "box\n").as_deref(),
        Some("docs/.wiki/deep/_assets/diagrams/design-1.svg")
    );
    assert_eq!(
        targets(Language::Mermaid, "flowchart LR\n").as_deref(),
        Some("docs/.wiki/deep/_assets/diagrams/next-step-1.svg")
    );
    assert_eq!(
        targets(Language::Mermaid, "other\n").as_deref(),
        Some("docs/.wiki/deep/_assets/diagrams/next-step-2.svg")
    );
    assert_eq!(targets(Language::Mermaid, "box\n"), None);
}
#[test]
fn test_diagram_targets_follow_their_owner() {
    assert_eq!(plan("features/a.md").target("x-1"), "docs/.wiki/_assets/diagrams/features/a/x-1.svg");
    assert_eq!(
        plan("features/a/index.md").target("x-1"),
        "docs/.wiki/features/a/_assets/diagrams/x-1.svg"
    );
    assert_eq!(
        Owner::Project("project/lab/index.json".to_string()).target("x-1"),
        "project/lab/acorn-diagram-x-1.svg"
    );
    let named = |record: &str| Owner::Project(record.to_string()).target("x-1");
    assert_eq!(named("index.json"), "acorn-diagram-x-1.svg");
    assert_eq!(named("lab/a.json"), "lab/acorn-diagram-a--x-1.svg");
    let records = [
        "lab/a b.json",
        "lab/a-b.json",
        "lab/A-b.json",
        "lab/a-b.yaml",
        "lab/\u{6f22}.json",
        "lab/\u{5b57}.json",
    ];
    let targets: BTreeSet<String> = records.iter().map(|record| named(record)).collect();
    assert_eq!(targets.len(), records.len(), "{targets:?}");
    for target in targets.iter().map(String::as_str).chain(["acorn-diagram-x-1-2.svg"]) {
        let image = ImageObject::init().caption("x".to_string()).content_url(target.to_string()).build();
        assert!(image.is_saved_drawing(), "{target}");
    }
}
