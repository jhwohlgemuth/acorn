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

## Design slide templates

`make deck-design` opens a loop for work on slide templates (`assets/templates`), themes (`assets/themes`) and layout code. It renders the sample decks, pictures every slide in Chromium and serves a page at `http://127.0.0.1:8790`. On each saved change it does this again, in about 7 seconds, and shows changed slides beside how they were. Each slide says how much of the screen its content reaches, and lists text that overflows, overlaps or has too little contrast. A compiler or template error appears on the page.

```bash
make deck-design                                # the sample decks in ACORN Dark
make deck-design THEME=ornl SIZE=1180x820       # another theme and screen size
make deck-design DECKS=portfolio-review THEME=all
make deck-design-once                           # one round, with a picture of each deck in target/deck-design
```

The first round is kept as the one to compare with; **Use now as before**, or `make deck-design-once KEEP=1`, starts again from the current slides. The decks come from `examples/render_deck.rs`. Run `make deck-test` before you finish: it checks every deck in three browsers.

## References, terms, steps and charts

`Block::References`, `Block::Steps` and `Block::Chart` render as a numbered list, a list of phases and a table, which the references, sequence and tablechart plugins then make interactive. A list of phases can take several slides; the sequence plugin shows them on one, so use `Deck::presented` to count or name the slides a presenter goes through. `Reference::collect` finds the works activities name with ACORN's persistent identifier functions, `Glossary::new` finds abbreviations and their meanings, and `Chart::tally` counts. Template content keys for them are `references`, `progression`, `status-chart`, `maturity-chart`, `keywords-chart`, `funders-chart` and `hours-chart`. `Chart::rose` draws an ASPECT profile without a plugin, from the shapes and colors in `acorn_schema::standard::rads::aspect::profile` that every ACORN export shares, alone in a `Block::Chart` or in each row of `Block::Profiles`; its keys are `aspect`, `aspect-chart`, `aspect-projects` and `aspect-summary`.

## Reports and features

Everything left out of a deck is listed in `Deck::report`. The `embed` feature adds `Runtime::embedded`, which carries the vendored RevealJS files, and `deck::diagram::DRAWING_SCRIPTS` and `PIKCHR_MODULE`, which draw Mermaid and Pikchr diagrams in a browser page. Without it the host supplies them.
