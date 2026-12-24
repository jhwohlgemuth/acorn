# acorn-export

Portable presentation decks for ACORN. The crate turns research activities, plans and Epics into a self-contained RevealJS HTML file. It returns text, reads no files, makes no requests and gives the same bytes for the same input on every target.

The steps are separate so a host can draw diagrams between them:

1. **Project** a source into a `Draft`: `Draft::activities` or `Draft::planning`.
2. **Draw** each `Draft::requests` diagram in the host, then `Draft::finish` with the checked drawings.
3. **Arrange** the `Content` into a `Deck` with a slide `Template`.
4. **Render** the `Deck` with a `Theme` and the RevealJS `Runtime`.

```rust
use acorn_export::deck::{ActivitySource, Draft, ProjectionOptions, Template};
use acorn_schema::standard::rads::ResearchActivity;

let activity = ResearchActivity::init().title("Quiet reactors".to_string()).build();
let content = Draft::activities(&[ActivitySource::new(&activity, "index.json")], &ProjectionOptions::default())
    .map(|draft| draft.finish(&[]))
    .expect("one activity projects");
let deck = Template::builtin("project-brief")
    .and_then(|template| template.arrange(&content))
    .expect("the brief accepts one project");
assert_eq!(deck.title, "Quiet reactors");
```

Everything left out of a deck is listed in `Deck::report`. The `embed` feature adds `Runtime::embedded`, which carries the vendored RevealJS files; without it the host supplies them.
