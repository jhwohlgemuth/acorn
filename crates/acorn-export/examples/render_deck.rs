//! Writes one deck for every source kind and template, for the browser checks in `acorn-web/scripts/deck-smoke.mjs`.
//!
//! `cargo run -p acorn-export --features embed --example render_deck -- <directory>`
#![allow(clippy::panic)]
use acorn_export::deck::{
    ActivitySource, Content, DeckError, Drawing, ImageData, Language, Notes, PlanSource, ProjectionOptions, Raster, Request, Runtime, SourceKind,
    Template, Theme,
};
use acorn_schema::planning::{Portfolio, WorkspaceFile};
use acorn_schema::standard::rads::ResearchActivity;
use std::path::Path;
use std::{env, fs};
use strum::IntoEnumIterator;

const HOSTILE: &str = "</script><script>window.hacked=1</script><img src=\"https://example.com/x.png\" onerror=\"window.hacked=2\">";
const PLAN: &str = include_str!("fixtures/plan.md");
const EPIC: &str = include_str!("fixtures/epic.md");
/// Drawings that `acorn-web/scripts/mermaid-smoke.mjs` made from the diagrams skill's workflow map.
const MERMAID: &str = include_str!("fixtures/mermaid.svg");
const PIKCHR: &str = include_str!("fixtures/pikchr.svg");
fn draw(request: &Request) -> Option<Drawing> {
    let svg = match request.language {
        | Language::Mermaid => MERMAID,
        | Language::Pikchr => PIKCHR,
    };
    request.accept(svg, &request.target).ok()
}
fn file(path: &str, text: &str) -> WorkspaceFile {
    WorkspaceFile {
        bucket: None,
        path: format!(".wiki/{path}"),
        size: text.len() as u64,
        text: Some(text.replace("HOSTILE", HOSTILE)),
    }
}
fn hostile(activity: &ResearchActivity) -> ResearchActivity {
    let mut activity = activity.clone();
    activity.title = format!("Hostile {HOSTILE}");
    activity.subtitle = Some(HOSTILE.to_string());
    activity.contact.url = "javascript:alert(1)".to_string();
    if let Some(sections) = activity.sections.as_mut() {
        sections.mission = HOSTILE.repeat(9);
        sections.approach = (0..9).map(|index| format!("{index} {}", HOSTILE.repeat(3))).collect();
    }
    activity
}
/// Every section in Japanese, whose letters are twice as wide as Latin ones.
fn wide(activity: &ResearchActivity) -> ResearchActivity {
    let text = |count: usize| "\u{7814}\u{7a76}\u{6d3b}\u{52d5}\u{306e}\u{6982}\u{8981}\u{3002}".repeat(count);
    let mut activity = activity.clone();
    activity.title = text(6);
    activity.subtitle = Some(text(4));
    if let Some(sections) = activity.sections.as_mut() {
        sections.mission = text(50);
        sections.challenge = text(50);
        sections.approach = (0..9).map(|_| text(12)).collect();
        sections.impact = (0..5).map(|_| text(9)).collect();
    }
    activity
}
fn write(folder: &Path, name: &str, content: &Content, template: &Template, theme: Theme, notes: Notes) -> Result<(), String> {
    let rendered: Result<_, DeckError> = template
        .arrange(content)
        .and_then(|deck| deck.to_reveal(&Runtime::embedded(), theme, notes));
    let path = folder.join(format!("{name}-{}-{theme}.html", template.id));
    rendered
        .map_err(|error| error.to_string())
        .and_then(|deck| fs::write(path, deck.html).map_err(|error| error.to_string()))
}
fn main() -> Result<(), String> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/data/highlight/hecate");
    let folder = arguments.first().cloned().unwrap_or_else(|| "target/decks".to_string());
    let folder = Path::new(&folder);
    let activity: ResearchActivity = fs::read_to_string(root.join("index.json"))
        .map_err(|error| error.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
        .unwrap_or_else(|error| panic!("the fixture loads: {error}"));
    let image = fs::read(root.join("00.png")).ok().and_then(Raster::new);
    let image = image.map_or_else(|| ImageData::Missing("it is not an image".to_string()), ImageData::Raster);
    let source = ActivitySource::new(&activity, "hecate/index.json").with_image(image);
    let evil = hostile(&activity);
    let evil = ActivitySource::new(&evil, HOSTILE);
    let japanese = wide(&activity);
    let japanese = ActivitySource::new(&japanese, "japanese/index.json");
    let options = ProjectionOptions::default();
    let portfolio = Portfolio::new(&[file("plan.md", PLAN), file("epic.md", EPIC)]);
    let plans = portfolio.plans.iter().map(|plan| {
        let source = PlanSource {
            diagrams: &[],
            plan,
            portfolio: &portfolio,
        };
        Content::planning(&source, &options)
    });
    let drafts: Result<Vec<_>, DeckError> = [
        Content::activities(core::slice::from_ref(&source), &options),
        Content::activities(core::slice::from_ref(&evil), &options),
        Content::activities(core::slice::from_ref(&japanese), &options),
        Content::activities(&[source, evil], &options),
    ]
    .into_iter()
    .chain(plans)
    .collect();
    let written = drafts.map_err(|error| error.to_string()).and_then(|drafts| {
        let contents: Vec<Content> = drafts
            .into_iter()
            .map(|draft| {
                let drawings: Vec<Drawing> = draft.requests().into_iter().filter_map(draw).collect();
                draft.finish(&drawings)
            })
            .collect();
        fs::create_dir_all(folder).map_err(|error| error.to_string()).and_then(|()| {
            contents.iter().enumerate().try_for_each(|(index, content)| {
                let name = match (content.kind, index) {
                    | (SourceKind::Project, 1) => "hostile".to_string(),
                    | (SourceKind::Project, 2) => "japanese".to_string(),
                    | (kind, _) => kind.to_string(),
                };
                Template::for_source(content.kind)
                    .iter()
                    .try_for_each(|template| Theme::iter().try_for_each(|theme| write(folder, &name, content, template, theme, Notes::Include)))
            })
        })
    });
    written
}
