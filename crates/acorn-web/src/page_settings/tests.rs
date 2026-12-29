use super::*;
use serde_json::json;

const SECTIONS: [PageSection; 15] = [
    PageSection::Dashboard,
    PageSection::Export,
    PageSection::Graph,
    PageSection::GraphEntities,
    PageSection::GraphRelationships,
    PageSection::PhaseTags,
    PageSection::PlanTags,
    PageSection::PlanningGraph,
    PageSection::PlanningOverview,
    PageSection::PlanningPhases,
    PageSection::PlanningSearch,
    PageSection::PortfolioTags,
    PageSection::Results(Tool::Diff),
    PageSection::Review,
    PageSection::Tool(Tool::Diff),
];

#[test]
fn test_review_tools_share_one_section() {
    let sections = [Tool::Fair, Tool::Readability, Tool::Standard].map(PageSection::from);
    assert_eq!(sections, [PageSection::Review; 3]);
    assert_eq!(PageSection::from(Tool::Diff), PageSection::Tool(Tool::Diff));
}
#[test]
fn test_saved_settings_drop_what_is_back_to_its_default() {
    let empty = SavedSettings::default();
    let saved = empty
        .clone()
        .with_value(PageSection::Graph, "sort", Some(json!("kind")))
        .with_open(PageSection::Graph, Some(true));
    assert!(saved.is_changed(PageSection::Graph) && !saved.is_changed(PageSection::GraphEntities));
    let reset = saved.with_value(PageSection::Graph, "sort", None);
    assert!(!reset.is_changed(PageSection::Graph), "an open section has nothing to reset");
    assert_eq!(reset.is_open(PageSection::Graph), Some(true), "resetting keeps the section open");
    assert_eq!(reset.with_open(PageSection::Graph, None), empty);
}
#[test]
fn test_saved_settings_forget_searches_and_keep_choices() {
    let choices = SavedSettings::default()
        .with_value(PageSection::Graph, "sort", Some(json!("kind")))
        .with_open(PageSection::PlanningSearch, Some(false));
    let saved = choices
        .clone()
        .with_value(PageSection::Graph, "query", Some(json!("private")))
        .with_value(PageSection::GraphEntities, "query", Some(json!("private")))
        .with_value(PageSection::PlanningSearch, "filters", Some(json!({"path": "private"})));
    assert_eq!(saved.without_searches(), choices);
}
#[test]
fn test_saved_settings_ignore_what_they_cannot_read() {
    for text in ["", "null", "[]", "{\"graph.diagram\":1}", "{\"graph.diagram\":{\"open\":\"yes\"}}"] {
        assert_eq!(SavedSettings::parse(text), SavedSettings::default(), "{text}");
    }
    let saved = SavedSettings::parse("{\"graph.diagram\":{\"later\":1,\"values\":{\"radius\":\"far\"}}}");
    assert_eq!(saved.value::<usize>(PageSection::Graph, "radius"), None);
    assert_eq!(saved.value::<String>(PageSection::Graph, "radius"), Some("far".into()));
}
#[test]
fn test_saved_settings_leave_out_long_values() {
    let long = json!("x".repeat(VALUE_LIMIT));
    let saved = SavedSettings::default().with_value(PageSection::Graph, "query", Some(long));
    assert_eq!(saved, SavedSettings::default());
}
#[test]
fn test_saved_settings_survive_a_round_trip() {
    let saved = SECTIONS.into_iter().fold(SavedSettings::default(), |saved, section| {
        let named = saved.with_value(section, "name", Some(json!(section.id())));
        named.with_open(section, Some(true))
    });
    let text = serde_json::to_string(&saved).expect("saved settings");
    let restored = SavedSettings::parse(&text);
    assert_eq!(restored, saved);
    assert_eq!(restored.0.len(), SECTIONS.len(), "sections have different names");
    for section in SECTIONS {
        assert_eq!(restored.value::<String>(section, "name"), Some(section.id()));
        assert_eq!(restored.is_open(section), Some(true));
    }
}
