//! Writes one deck for every source kind and template, for the browser checks in `acorn-web/scripts/deck-smoke.mjs`.
//!
//! `cargo run -p acorn-export --features embed --example render_deck -- <directory>`
#![allow(clippy::panic)]
use acorn_export::deck::{
    ActivitySource, Content, DeckError, Detail, Drawing, Extension, ImageData, Language, Notes, PlanSource, Plugins, ProjectionOptions, Raster,
    Request, Runtime, SourceKind, Template, Theme,
};
use acorn_schema::planning::{Portfolio, WorkspaceFile};
use acorn_schema::standard::rads::ResearchActivity;
use std::path::Path;
use std::{env, fs};
use strum::IntoEnumIterator;

/// A template whose table and list take several slides.
const ATLAS: &str = include_str!("fixtures/atlas.json");
const EPIC: &str = include_str!("fixtures/epic.md");
/// A plugin as people add one, with styles and settings beside its script.
const EXTENSION: [(&str, &str); 4] = [
    ("clock.js", include_str!("fixtures/clock.js")),
    ("clock.css", include_str!("fixtures/clock.css")),
    ("clock.json", include_str!("fixtures/clock.json")),
    ("copycode.js", include_str!("fixtures/copycode.js")),
];
const HOSTILE: &str = "</script><script>window.hacked=1</script><img src=\"https://example.com/x.png\" onerror=\"window.hacked=2\">";
/// Drawings that `acorn-web/tests/browser/mermaid.spec.mjs` made from the diagrams skill's workflow map.
const MERMAID: &str = include_str!("fixtures/mermaid.svg");
const PIKCHR: &str = include_str!("fixtures/pikchr.svg");
const PLAN: &str = include_str!("fixtures/plan.md");
/// A template with a slide of its own.
const WRITTEN: &str = include_str!("fixtures/written.json");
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
    let options = ProjectionOptions {
        children: Detail::Include,
        ..ProjectionOptions::default()
    };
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
                    .try_for_each(|template| Theme::iter().try_for_each(|theme| write(folder, &name, content, template, theme, &Plugins::default())))
            })
        })
    });
    written
        .and_then(|()| write_plugins(folder, &activity))
        .and_then(|()| write_program(folder, &activity))
        .and_then(|()| write_long_plan(folder))
        .and_then(|()| write_atlas(folder, &activity))
}
/// The sample plan with more phases than one list has room for.
fn long_plan() -> String {
    let phase = |(index, title): (usize, &str)| {
        let number = index.saturating_add(4);
        let before = number.saturating_sub(1);
        format!("\n## MSR-0{number} \u{2014} {title}\n\n- Status: planned\n- Budget: 4 hours\n- Prerequisites: MSR-0{before}\n- Outcome: Every site can see that this part of the exchange works before the next one starts, and a failure names the site, the file and the reason.\n")
    };
    let phases = [
        "Check clocks",
        "Compare the measurements of neighboring sites and flag the ones that differ",
        "Archive results",
        "Publish a weekly summary",
        "Train operators",
        "Retire the old transfer",
    ];
    phases
        .into_iter()
        .enumerate()
        .map(phase)
        .fold(PLAN.to_string(), |plan, phase| plan + &phase)
}
/// Projects that differ in what a portfolio counts.
fn program(activity: &ResearchActivity) -> Vec<ResearchActivity> {
    let project = |(index, title, status, level, funder, keywords): (usize, &str, &str, u8, &str, [&str; 2])| {
        let mut value = serde_json::to_value(activity).unwrap_or_default();
        let (autonomy, motivity, portability) = match index {
            | 1 => ("MachinePrimary", "Adaptive", "Containerized"),
            | 2 => ("HumanPrimary", "Reactive", "AutomatedInstaller"),
            | 3 => ("MachineAssisted", "Projective", "Source"),
            | 4 => ("Manual", "Computational", "WebAssembly"),
            | _ => ("MachineOnly", "Inert", "Limited"),
        };
        let changes = [
            ("/title", title.into()),
            ("/meta/status", status.into()),
            ("/meta/keywords", keywords.as_slice().into()),
            ("/meta/funders", [funder].as_slice().into()),
            (
                "/meta/related",
                vec![format!("10.1234/acorn.{index}"), "10.1109/SCW63240.2024.00117".to_string()].into(),
            ),
            ("/aspect/autonomy", autonomy.into()),
            ("/aspect/maturity", level.into()),
            ("/aspect/motivity", motivity.into()),
            ("/aspect/portability", portability.into()),
            (
                "/sections/mission",
                format!("Funded by DOE, this HPC work extends 10.1234/acorn.{index}.").into(),
            ),
        ];
        changes
            .into_iter()
            .for_each(|(path, change): (&str, serde_json::Value)| match value.pointer_mut(path) {
                | Some(place) => *place = change,
                | None => panic!("the fixture has no {path}"),
            });
        serde_json::from_value(value).unwrap_or_else(|error| panic!("a sample project is valid: {error}"))
    };
    [
        (
            1,
            "Self-driving networks",
            "active",
            7,
            "Department of Energy",
            ["machine-learning", "networks"],
        ),
        (2, "Grid resilience", "active", 5, "Department of Energy", ["machine-learning", "energy"]),
        (
            3,
            "Digital twins of reactors",
            "active",
            5,
            "Department of Energy",
            ["simulation", "energy"],
        ),
        (
            4,
            "Climate at one kilometer",
            "completed",
            9,
            "National Science Foundation",
            ["simulation", "climate"],
        ),
        (
            5,
            "Autonomous chemistry",
            "active",
            2,
            "Laboratory Directed Research and Development",
            ["machine-learning", "chemistry"],
        ),
    ]
    .into_iter()
    .map(project)
    .collect()
}
/// A project with source code and formulas.
fn technical(activity: &ResearchActivity) -> ResearchActivity {
    let mut activity = activity.clone();
    activity.title = "Plugins".to_string();
    if let Some(sections) = activity.sections.as_mut() {
        sections.mission = "Mass and energy are one: $E = mc^2$. The grant is $5M of $10M.".to_string();
        sections.challenge = "$$\\int_0^1 x^2\\,dx = \\tfrac{1}{3}$$".to_string();
        sections.approach = vec!["```rust\n// Sum of squares\nfn sum(values: &[u64]) -> u64 {\n    values.iter().map(|value| value * 2).sum()\n}\nconst NAME: &str = \"acorn\";\n```".to_string()];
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
fn write(folder: &Path, name: &str, content: &Content, template: &Template, theme: Theme, plugins: &Plugins) -> Result<(), String> {
    let rendered: Result<_, DeckError> = template
        .arrange(content)
        .and_then(|deck| deck.to_reveal(&Runtime::embedded(), theme, Notes::Include, plugins));
    let path = folder.join(format!("{name}-{}-{theme}.html", template.id));
    rendered
        .map_err(|error| error.to_string())
        .and_then(|deck| fs::write(path, deck.html).map_err(|error| error.to_string()))
}
/// More projects than one table has room for, in every theme.
fn write_atlas(folder: &Path, activity: &ResearchActivity) -> Result<(), String> {
    let activities: Vec<ResearchActivity> = program(activity)
        .into_iter()
        .cycle()
        .take(11)
        .enumerate()
        .map(|(index, activity)| ResearchActivity {
            title: format!("{} {}", activity.title, index.saturating_add(1)),
            ..activity
        })
        .collect();
    let sources: Vec<ActivitySource<'_>> = activities
        .iter()
        .map(|activity| ActivitySource::new(activity, "atlas/index.json"))
        .collect();
    let content = Content::activities(&sources, &ProjectionOptions::default()).map(|draft| draft.finish(&[]));
    content
        .and_then(|content| Template::supplied(ATLAS).map(|template| (content, template)))
        .map_err(|error| error.to_string())
        .and_then(|(content, template)| Theme::iter().try_for_each(|theme| write(folder, "atlas", &content, &template, theme, &Plugins::default())))
}
/// A plan whose phases take several slides as a list, in every theme.
fn write_long_plan(folder: &Path) -> Result<(), String> {
    let text = long_plan();
    let portfolio = Portfolio::new(&[file("plan.md", &text)]);
    let made = portfolio.plans.iter().map(|plan| {
        let source = PlanSource {
            diagrams: &[],
            plan,
            portfolio: &portfolio,
        };
        Content::planning(&source, &ProjectionOptions::default()).map(|draft| draft.finish(&[]))
    });
    made.collect::<Result<Vec<_>, DeckError>>()
        .and_then(|contents| Template::builtin("plan-review").map(|template| (contents, template)))
        .map_err(|error| error.to_string())
        .and_then(|(contents, template)| {
            contents
                .iter()
                .try_for_each(|content| Theme::iter().try_for_each(|theme| write(folder, "long", content, &template, theme, &Plugins::default())))
        })
}
/// A portfolio with every built-in plugin, also the ones that are off unless they are asked for, in every theme.
fn write_program(folder: &Path, activity: &ResearchActivity) -> Result<(), String> {
    let activities = program(activity);
    let sources: Vec<ActivitySource<'_>> = activities
        .iter()
        .map(|activity| ActivitySource::new(activity, "program/index.json"))
        .collect();
    let content = Content::activities(&sources, &ProjectionOptions::default()).map(|draft| draft.finish(&[]));
    let plugins = Plugins::all();
    let template = Template::for_source(SourceKind::Projects)
        .into_iter()
        .find(|template| template.id == "portfolio-review");
    let made = content.map_err(|error| error.to_string());
    made.and_then(|content| {
        template
            .ok_or_else(|| "a built-in template is missing".to_string())
            .map(|template| (content, template))
    })
    .and_then(|(content, template)| Theme::iter().try_for_each(|theme| write(folder, "program", &content, &template, theme, &plugins)))
}
/// Presentations with every kind of plugin, in every theme.
fn write_plugins(folder: &Path, activity: &ResearchActivity) -> Result<(), String> {
    let activity = technical(activity);
    let source = ActivitySource::new(&activity, "plugins/index.json");
    let content = Content::activities(&[source], &ProjectionOptions::default()).map(|draft| draft.finish(&[]));
    let made = content.and_then(|content| {
        let template = Template::supplied(WRITTEN);
        template.and_then(|template| {
            Extension::supplied(&EXTENSION).map(|extension| {
                let plugins = Plugins {
                    extension,
                    ..Plugins::default()
                };
                (content, template, plugins)
            })
        })
    });
    made.map_err(|error| error.to_string())
        .and_then(|(content, template, plugins)| Theme::iter().try_for_each(|theme| write(folder, "plugins", &content, &template, theme, &plugins)))
}
