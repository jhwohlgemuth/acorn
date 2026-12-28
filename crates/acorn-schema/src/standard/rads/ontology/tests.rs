use super::*;
use crate::enrichment::Provider;
use crate::standard::rads::graph::ResearchGraph;
use crate::standard::rads::output::Award;
use crate::standard::rads::{
    ActivityContributor, ActivityEntry, AgentIdentifier, DatedAgentRole, Logbook, LogbookDiscovery, ResearchActivity, ResearchActivityMetadata,
    TypedActivityDate,
};
use crate::OneOrMany;
use acorn_core::prelude::vec;
use sophia::api::prelude::*;
use sophia::inmem::graph::FastGraph;
use sophia::turtle::parser::turtle::TurtleParser;

fn activity() -> ResearchActivity {
    ResearchActivity::init()
        .title("Sample \"title\"\nλ".to_string())
        .meta(ResearchActivityMetadata::init().identifier("sample".to_string()).build())
        .build()
}
fn record<'a>(source: &'a str, activity: &'a ResearchActivity) -> GraphRecord<'a> {
    GraphRecord {
        source,
        path: "private-folder/a.json",
        activity,
    }
}
#[test]
fn test_classification_and_resources_preserve_scope() {
    let mut input = activity();
    input.meta.infrastructure = Some(vec![Resource::Other("Accelerator".to_string())].into());
    input.meta.typed_dates = Some(OneOrMany::One(
        TypedActivityDate::init()
            .date_type(ActivityDateType::StartDate)
            .date("2026-01-02T03:04:05.123+02:00")
            .build(),
    ));
    let event = ActivityEntry::init()
        .identifier("meeting")
        .project_id("sample")
        .timestamp("2026-02-01T00:00:00Z")
        .state(LogbookState::Completed)
        .category(LogbookCategory::Research)
        .classification(ClassificationLevel::TopSecret)
        .summary("Workshop")
        .build();
    input.logbook = Some(Logbook::init().entries(vec![event.into()]).build());
    let rdf = Projection::from_records(&[record("local", &input)]).unwrap().to_turtle();
    for term in [
        "hasEventClassification",
        "TopSecretClassification",
        "requiresResource",
        "activity_startTime",
        "05.123+02:00",
    ] {
        assert!(rdf.contains(term), "missing {term}");
    }
    assert!(!rdf.contains("hasSecurityClassification"));
    assert!(!rdf.contains("usesResource"));
    assert!(!rdf.contains("hasDiscoveryEvidence"));
}
#[test]
fn test_creator_role_does_not_assign_all_outputs() {
    let mut input = activity();
    let id = AgentIdentifier::init().value("0000-0002-2057-9115").scheme("ORCID").build();
    let role = DatedAgentRole::init()
        .agent(id.clone())
        .role("Creator")
        .start_date("2025-01-01T00:00:00Z")
        .build();
    let other = AgentIdentifier::init().value("ambiguous").build();
    let ambiguous = DatedAgentRole::init().agent(other).role("Leader").build();
    let contributor = ActivityContributor::init()
        .name("Example")
        .identifiers(vec![id])
        .roles(vec![role, ambiguous])
        .build();
    input.meta.contributors = Some(OneOrMany::One(contributor));
    let graph = Projection::from_records(&[record("local", &input)]).unwrap();
    let rdf = graph.to_turtle();
    assert!(rdf.contains("CreatorRole"));
    assert!(rdf.contains("participation_startDate"));
    assert!(!rdf.contains("hasCreatorParticipation"));
    assert!(!rdf.contains("LeaderRole"));
    assert_eq!(graph.unresolved.len(), 1);
}
#[test]
fn test_discovery_evidence_preserves_provider_and_time_without_exporting_lookup_values() {
    let mut input = activity();
    let lookup = "doi:10.0000/example";
    let discovered = "2026-09-01T16:00:00Z";
    let discovery = LogbookDiscovery::init()
        .provider(Provider::Osti)
        .source(lookup)
        .discovered_at(discovered)
        .build();
    let event = ActivityEntry::init()
        .identifier("workflow-release")
        .project_id("sample")
        .timestamp("2026-09-01T15:00:00Z")
        .state(LogbookState::Completed)
        .category(LogbookCategory::Software)
        .origin(LogbookEntryOrigin::Discovered)
        .discovery(discovery)
        .summary("Released a reproducible workflow")
        .build();
    input.logbook = Some(Logbook::init().entries(vec![event.into()]).build());
    let projection = Projection::from_records(&[record("local", &input)]).unwrap();
    let rdf = projection.to_turtle();
    assert!(rdf.contains("hasDiscoveryEvidence"));
    assert!(rdf.contains("evidence_provider> \"osti\""));
    assert!(rdf.contains(discovered));
    assert!(rdf.contains("2026-09-01T15:00:00Z"));
    assert!(rdf.contains(&opaque_id("discovery", &["osti", lookup])));
    assert!(!rdf.contains(lookup));
    assert!(!rdf.contains("hasPersistentIdentifier"));
    assert!(!rdf.contains("activityDiscoveryEvidence"));
    let fields = projection.facts.values().flatten().map(|e| e.field.as_str()).collect::<BTreeSet<_>>();
    assert!(fields.contains("logbook.entries[0].discovery.source"));
    assert!(fields.contains("logbook.entries[0].discovery.discovered_at"));
}
#[test]
fn test_identifier_aliases_versions_and_ambiguity() {
    let doi = canonical(&PID::DOI, "10.1000/Example").unwrap();
    assert_eq!(Some(doi), canonical(&PID::DOI, "https://doi.org/10.1000/example"));
    assert_eq!(canonical(&PID::Unknown, "0000-0002-2057-9115"), None);
    assert_eq!(canonical(&PID::DOI, "see 10.1000/182 in a sentence"), None);
    assert_eq!(canonical(&PID::URL, "https://example.org/"), None);
    assert_eq!(declared(Some("DOI"), Some("https://orcid.org/")), PID::Unknown);
    let raid = canonical(&PID::RAID, "10.83962/fb5be317").unwrap();
    assert_ne!(raid, canonical(&PID::DOI, "10.83962/fb5be317").unwrap());
    let first = canonical(&PID::Arxiv, "arXiv:2106.09685v1").unwrap();
    assert_ne!(first, canonical(&PID::Arxiv, "arXiv:2106.09685v2").unwrap());
    let core = "swh:1:rev:0123456789abcdef0123456789abcdef01234567";
    let qualified = format!("{core};origin=https://example.org/repo");
    assert_ne!(canonical(&PID::SWHID, core).unwrap(), canonical(&PID::SWHID, &qualified).unwrap());
}
#[test]
fn test_projection_is_scoped_stable_and_parseable() {
    let mut input = activity();
    let work = ResearchOutput::init().title("Output").doi("10.1000/182").build();
    input.meta.outputs = Some(OneOrMany::One(work));
    let first = record("private-source", &input);
    let second = record("other", &input);
    let graph = Projection::from_records(&[first, second]).unwrap();
    let reversed = Projection::from_records(&[second, first]).unwrap();
    assert_eq!(graph, reversed);
    assert!(Projection::from_records(&[first, first]).is_err());
    let rdf = graph.to_turtle();
    assert_eq!(rdf.matches("hasOutputPID").count(), 2);
    assert_eq!(rdf.matches("pid_value").count(), 1);
    assert!(rdf.contains("pid_scheme> \"DOI\" ."));
    assert!(!rdf.contains("sameAs"));
    assert!(!rdf.contains("output_outputId"));
    assert!(graph.facts.values().any(|sources| sources.len() == 2));
    let parsed = TurtleParser { base: None }.parse_str(&rdf).collect_triples::<FastGraph>().unwrap();
    assert_eq!(parsed.triples().count(), graph.facts.len());
    let display = ResearchGraph::from_records(&[first]).unwrap();
    for export in [rdf, display.to_turtle()] {
        assert!(!export.contains("private-source"));
        assert!(!export.contains("private-folder"));
        assert!(!export.contains("70726976617465"));
        assert!(display.nodes.iter().all(|node| !export.contains(&node.id)));
    }
}
#[test]
fn test_projection_keeps_authorship_and_awards_local() {
    let mut input = activity();
    let award = Award::init().identifier("award-1").doi("10.1000/award").build();
    input.meta.funders = Some(OneOrMany::One(Funding::init().name("Funder").awards(vec![award]).build()));
    let agent = Contributor::init().name("Author").orcid("0000-0002-2057-9115").build();
    let one = ResearchOutput::init().title("One").creators(vec![agent.clone()]).build();
    let two = ResearchOutput::init().title("Two").contributors(vec![agent]).build();
    input.meta.outputs = Some(OneOrMany::Many(vec![one, two]));
    let projection = Projection::from_records(&[record("local", &input)]).unwrap();
    let rdf = projection.to_turtle();
    assert_eq!(rdf.matches("outputCreatedByPerson").count(), 1);
    assert_eq!(rdf.matches("outputContributor").count(), 1);
    assert!(rdf.contains("hasAwardPID"));
    assert!(!rdf.contains("award_title"));
    assert!(!rdf.contains("outputFunding"));
    assert!(!rdf.contains("creatorPID"));
    assert!(projection.unresolved.is_empty());
}
