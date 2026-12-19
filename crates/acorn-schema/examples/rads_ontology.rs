//! Print asserted RADS v1 Turtle for a small, entirely local example.
use acorn_schema::enrichment::Provider;
use acorn_schema::standard::rads::graph::GraphRecord;
use acorn_schema::standard::rads::ontology::Projection;
use acorn_schema::standard::rads::output::{Award, Contributor, Funding};
use acorn_schema::standard::rads::{
    ActivityEntry, Logbook, LogbookCategory, LogbookDiscovery, LogbookEntryOrigin, LogbookState, ResearchActivity, ResearchActivityMetadata,
    ResearchOutput,
};
use acorn_schema::OneOrMany;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let creator = Contributor::init().name("Example author").orcid("0000-0002-2057-9115").build();
    let award = Award::init().identifier("grant-1").title("Example award").build();
    let funder = Funding::init()
        .name("Example organization")
        .ror("https://ror.org/01qz5mb56")
        .awards(vec![award])
        .build();
    let output = ResearchOutput::init()
        .identifier("work-1")
        .title("Example dataset")
        .creators(vec![creator])
        .doi("10.1000/182")
        .build();
    let meta = ResearchActivityMetadata::init()
        .identifier("project-one".to_string())
        .raid(OneOrMany::One("10.83962/fb5be317".to_string()))
        .funders(OneOrMany::One(funder))
        .outputs(OneOrMany::One(output))
        .build();
    let discovery = LogbookDiscovery::init()
        .provider(Provider::OpenAlex)
        .source("W1234567890")
        .discovered_at("2026-10-13T12:00:00Z")
        .build();
    let event = ActivityEntry::init()
        .identifier("publication")
        .project_id("project-one")
        .timestamp("2026-10-12T08:00:00Z")
        .category(LogbookCategory::Publication)
        .state(LogbookState::Completed)
        .origin(LogbookEntryOrigin::Discovered)
        .discovery(discovery)
        .summary("Published the dataset")
        .build();
    let logbook = Logbook::init().entries(vec![event.into()]).build();
    let activity = ResearchActivity::init()
        .title("Example project".to_string())
        .meta(meta)
        .logbook(logbook)
        .build();
    let record = GraphRecord {
        source: "local",
        path: "example.json",
        activity: &activity,
    };
    Projection::from_records(&[record])
        .map_err(io::Error::other)
        .and_then(|graph| io::stdout().write_all(graph.to_turtle().as_bytes()))
}
