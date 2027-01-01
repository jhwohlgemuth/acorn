use super::edit::{edited, own_text, rewritten, Written};
use super::files::excerpt;
use super::graph::connections;
use super::prompts::PromptName;
use super::{
    clipped, clipped_around, clipped_json, listings, Action, CapabilityName, Offer, Outcome, Refusal, RefusalReason, Step, Unsaved, OUTPUT_LIMIT,
};
use crate::assistant::display::EditView;
use acorn_schema::standard::rads::graph::{GraphEdge, GraphEdgeKind, GraphNode, GraphNodeKind, ResearchGraph};
use acorn_web::operations::Tool;
use acorn_web::util::constants::assistant::WRITTEN_LIMIT;
use alloc::collections::BTreeSet;
use serde_json::{json, Map, Value};
use strum::IntoEnumIterator;

fn action(name: &str, input: &Value) -> Action {
    Action {
        input: input.as_object().cloned().unwrap_or_default(),
        name: name.into(),
    }
}
fn step(name: &str, output: &str) -> Step {
    Step {
        input: Map::new(),
        name: name.into(),
        ok: true,
        output: output.into(),
    }
}

#[test]
fn test_action_with_an_unknown_name_or_input_is_refused() {
    let refusal = |action: Action| action.prepare().err().unwrap_or_default();
    assert_eq!(refusal(action("format_disk", &json!({}))), "There is no action named format_disk.");
    assert!(refusal(action("read_file", &json!({}))).contains("path"));
    assert!(refusal(action("read_file", &json!({"path": "a.json", "extra": 1}))).contains("extra"));
    assert_eq!(refusal(action("read_file", &json!({"path": "a.json"}))), "");
}
#[test]
fn test_aspect_input_offers_the_levels_of_the_framework() {
    let input = Offer::from(listings().find(|listing| listing.name == CapabilityName::AssessAspect).expect("listing")).input;
    let levels = input.pointer("/properties/aspect/properties").and_then(Value::as_object);
    let names = levels.map(|levels| levels.keys().cloned().collect::<BTreeSet<_>>());
    assert_eq!(
        names,
        Some(BTreeSet::from(["autonomy", "maturity", "motivity", "portability"].map(str::to_owned)))
    );
    let ready = |aspect: Value| action("assess_aspect", &json!({"path": "a.json", "aspect": aspect})).prepare().is_ok();
    assert!(ready(json!({"maturity": 4})));
    assert!(!ready(json!({"maturity": 40})));
    assert!(!ready(json!({"speed": 4})));
}
#[test]
fn test_capability_names_are_all_actions_or_webmcp_tools() {
    let tools = include_str!("../../../../acorn-wasm/web/webmcp.js");
    let own = listings().map(|listing| listing.name).collect::<BTreeSet<_>>();
    let is_tool = |name: CapabilityName| tools.contains(&format!("'{name}'")) || tools.contains(&format!("\"{name}\""));
    CapabilityName::iter().for_each(|name| assert!(own.contains(&name) != is_tool(name), "{name}"));
}
#[test]
fn test_capability_names_are_in_the_documentation() {
    let page = include_str!("../../../../../docs/src/browser/oakley-replies.md");
    listings().for_each(|listing| assert!(page.contains(&format!("`{}`", listing.name)), "{}", listing.name));
}
#[test]
fn test_clipped_json_counts_escapes() {
    assert_eq!(clipped_json("a\nb\"c", 5), "a\nb");
    assert_eq!(clipped_json("a\nb\"c", 6), "a\nb\"");
    assert_eq!(clipped_json("\u{1}é", 7), "\u{1}");
    assert_eq!(clipped_json("é", 1), "");
    let text = "\"é\n\t\\\u{1f} plain";
    assert_eq!(clipped_json(text, json!(text).to_string().len() - 2), text);
    assert_ne!(clipped_json(text, json!(text).to_string().len() - 3), text);
}
#[test]
fn test_clipped_text_around_a_match_holds_the_match() {
    let line = format!("{}Neutron{}", "é".repeat(700), "x".repeat(700));
    let around = clipped_around(&line, "neutron", 240);
    assert!(around.contains("Neutron"), "{around}");
    assert!(around.starts_with('…') && around.ends_with('…') && around.len() <= 240 + 2 * "…".len());
    assert_eq!(clipped_around("A Neutron", "neutron", 240), "A Neutron");
    let last = clipped_around(&line.replace('x', ""), "neutron", 240);
    assert!(last.ends_with("Neutron"), "{last}");
    // In lower case, this letter takes one byte more.
    let grown = clipped_around(&format!("{}neutron{}", "İ".repeat(500), "x".repeat(700)), "neutron", 40);
    assert!(grown.contains("neutron"), "{grown}");
}
#[test]
fn test_clipped_text_ends_between_characters() {
    assert_eq!(clipped("aé", 2), "a");
    assert_eq!(clipped("aé", 3), "aé");
    assert_eq!(clipped("", 5), "");
}
#[test]
fn test_connections_beyond_the_limit_are_counted() {
    let node = |id: String, kind: GraphNodeKind| GraphNode {
        label: id.clone(),
        path: String::new(),
        source: String::new(),
        id,
        kind,
    };
    let graph = |count: usize| ResearchGraph {
        nodes: (0..count)
            .map(|index| node(format!("activity {index}"), GraphNodeKind::Activity))
            .chain([node("lab".into(), GraphNodeKind::Organization)])
            .collect(),
        edges: (0..count)
            .map(|index| GraphEdge {
                field: String::new(),
                id: index.to_string(),
                kind: GraphEdgeKind::Involves,
                path: String::new(),
                relation_type: None,
                source: format!("activity {index}"),
                target: "lab".into(),
            })
            .collect(),
    };
    let found = |count: usize| {
        let graph = graph(count);
        let whole = graph.nodes.last().map(|lab| connections(&graph, lab)).unwrap_or_default();
        let listed = whole.get("connections").and_then(Value::as_array).map_or(0, Vec::len);
        let kinds = whole.get("count_by_kind").cloned().unwrap_or_default();
        (whole.get("connection_count").cloned(), whole.get("more_exist").cloned(), kinds, listed)
    };
    let kind = GraphNodeKind::Activity;
    assert_eq!(found(300), (Some(json!(300)), Some(json!(true)), json!({kind.as_ref(): 300}), 120));
    assert_eq!(found(120), (Some(json!(120)), Some(json!(false)), json!({kind.as_ref(): 120}), 120));
}
#[test]
fn test_edits_keep_the_line_endings_of_the_file() {
    let edits = [EditView {
        expected: "one\ntwo".into(),
        replacement: "1\n2\n3".into(),
    }];
    assert_eq!(edited("one\r\ntwo\r\nend\r\n", &edits).as_deref(), Some("1\r\n2\r\n3\r\nend\r\n"));
    assert_eq!(edited("one\ntwo\nend\n", &edits).as_deref(), Some("1\n2\n3\nend\n"));
    assert_eq!(edited("top\none\r\ntwo\r\n", &edits).as_deref(), Some("top\n1\r\n2\r\n3\r\n"));
    assert_eq!(edited("one\r\ntwo\r\none\r\ntwo\r\n", &edits), None, "it occurs twice");
    let longer = [EditView {
        expected: "two".into(),
        replacement: "2\n3".into(),
    }];
    assert_eq!(edited("one\r\ntwo\r\n", &longer).as_deref(), Some("one\r\n2\r\n3\r\n"));
    assert_eq!(rewritten("one\r\ntwo\r\n", "1\n2\r\n".into()), "1\r\n2\r\n");
    assert_eq!(rewritten("one\ntwo\n", "1\n2\n".into()), "1\n2\n");
}
#[test]
fn test_excerpt_names_the_lines_it_holds() {
    assert_eq!(excerpt("a\nb\nc", (2, 1), ""), "Lines 2-3 of 3:\nb\nc");
    assert_eq!(excerpt("a\nbcd", (2, 3), ", x"), "Lines 2-2 of 2 from character 3, x:\nd");
    assert_eq!(excerpt("a", (4, 1), ""), "The file has 1 lines, so there is no line 4.");
    assert_eq!(excerpt("", (1, 1), ""), "The file has 0 lines, so there is no line 1.");
    assert_eq!(excerpt("\n", (1, 1), ""), "Lines 1-1 of 1:\n");
}
#[test]
fn test_excerpts_join_to_the_whole_file() {
    let line = "é\"0123456789\\".repeat(5);
    let long = "\"x".repeat(40_000);
    let text = [vec![line.as_str(); 900], vec![long.as_str()], vec![line.as_str(); 1_300]]
        .concat()
        .join("\n");
    let number = |note: &str, name: &str| {
        let after = note.split_once(name).map(|(_, rest)| rest.trim_start());
        after.and_then(|rest| rest.split(|letter: char| !letter.is_ascii_digit()).next()?.parse::<usize>().ok())
    };
    let mut read = String::new();
    let mut next = Some((1, 1));
    while let Some(start) = next {
        let part = excerpt(&text, start, "");
        assert!(json!(part).to_string().len() < 33 * 1024, "{} bytes", part.len());
        let (_, body) = part.split_once(":\n").expect("header");
        let (kept, note) = body.rsplit_once("\n[For the next part").unwrap_or((body, ""));
        read.push_str(kept);
        next = number(note, "first_line").map(|line| (line, number(note, "first_character").unwrap_or(1)));
        read.push_str(if next.is_some_and(|(_, character)| character == 1) { "\n" } else { "" });
    }
    assert!(read == text, "{} of {} bytes read", read.len(), text.len());
}
#[test]
fn test_offers_have_unique_names_and_fit_the_service() {
    let offers = listings().map(Offer::from).collect::<Vec<_>>();
    let names = offers.iter().map(|offer| offer.name).collect::<BTreeSet<_>>();
    assert_eq!(names.len(), offers.len());
    // The page's WebMCP tools take the rest of the 48 KiB that the service accepts.
    assert!(json!(offers).to_string().len() <= 28 * 1024, "{} bytes", json!(offers).to_string().len());
    let is_object = |offer: &Offer| offer.input.get("type") == Some(&json!("object"));
    assert!(offers.iter().all(|offer| is_object(offer) && offer.description.len() <= 512));
}
#[test]
fn test_offers_without_sharing_return_no_workspace_content() {
    let names = listings()
        .filter(|listing| !listing.reads)
        .map(|listing| listing.name.to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        names,
        BTreeSet::from(["close_details", "open_page", "read_prompt", "read_skill", "set_appearance"].map(str::to_owned))
    );
}
#[test]
fn test_prompt_templates_are_the_ones_of_acorn_infer() {
    let names = PromptName::iter().map(|name| name.to_string()).collect::<Vec<_>>();
    assert_eq!(
        names,
        ["eli5", "extract-claim", "find-gaps", "suggest-fixes", "summarize", "teach", "translate"]
    );
    let is_its_own = |name: PromptName| name.source().lines().any(|line| line == format!("name: {name}"));
    assert!(PromptName::iter().all(is_its_own));
    assert!(action("read_prompt", &json!({"template": "extract-claim"})).prepare().is_ok());
    assert!(action("read_prompt", &json!({"template": "oakley"})).prepare().is_err());
}
#[test]
fn test_prompt_templates_end_with_how_to_answer_in_the_chat() {
    for name in PromptName::iter() {
        let instructions = name.instructions();
        let rules = instructions
            .strip_prefix(name.source().trim_end())
            .expect("the whole template comes first");
        assert!(rules.trim_start().starts_with("# How to answer here"), "{name}");
        assert!(rules.contains("readable Markdown in the `text`"), "{name}");
    }
}
#[test]
fn test_refused_actions_become_failed_steps_that_say_why() {
    let refused = |reason: RefusalReason| Step::from(&Refusal::new("write_file", reason));
    let large = refused(RefusalReason::TooLarge);
    assert_eq!((large.name.as_str(), large.ok), ("write_file", false));
    assert!(large.output.contains("edit_file"), "{}", large.output);
    assert_eq!(refused(RefusalReason::NotOffered).output, "The action write_file is not available.");
    assert!(refused(RefusalReason::Malformed).output.contains("input object"));
    assert!(refused(RefusalReason::TooMany).output.contains("8 actions"));
}
#[test]
fn test_site_publishes_every_page() {
    let published = serde_json::from_str::<BTreeSet<String>>(include_str!("../../../scripts/site-pages.json")).expect("page list");
    let input = Offer::from(listings().find(|listing| listing.name == CapabilityName::OpenPage).expect("listing")).input;
    let choices = input.pointer("/properties/page/oneOf").and_then(Value::as_array).expect("pages");
    let named = choices
        .iter()
        .flat_map(|choice| {
            choice
                .get("enum")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_else(|| choice.get("const").cloned().into_iter().collect())
        })
        .filter_map(|page| page.as_str().map(str::to_owned))
        .collect::<BTreeSet<_>>();
    assert!(named.len() > 20 && named.contains("settings"), "{named:?}");
    let pages = named.into_iter().chain(Tool::iter().map(|tool| tool.slug().to_owned()));
    pages.for_each(|page| assert!(published.contains(&page), "add {page} to site-pages.json"));
}
#[test]
fn test_step_cuts_a_long_output_and_says_so() {
    let long = "é".repeat(OUTPUT_LIMIT);
    let cut = Step::of(action("read_file", &json!({})), &Ok(Outcome::from(long)));
    assert!(cut.ok);
    assert!(cut
        .output
        .ends_with(&format!("[Cut: {OUTPUT_LIMIT} of {} bytes shown]", OUTPUT_LIMIT * 2)));
    let failed = Step::of(action("read_file", &json!({})), &Err("No such file".into()));
    assert_eq!((failed.ok, failed.output.as_str()), (false, "No such file"));
}
#[test]
fn test_steps_give_up_the_input_before_the_output() {
    let mut written = step("write_file", "done, with a result that is longer than the note about what was left out");
    written.input = json!({"path": "a.json", "content": "x".repeat(30_000)})
        .as_object()
        .cloned()
        .unwrap_or_default();
    let steps = vec![written.clone(); 8];
    let kept = Step::fitted(&steps, 100_000);
    assert!(json!(kept).to_string().len() <= 100_000);
    assert_eq!(kept.last(), Some(&written));
    let first = kept.first().expect("step");
    assert_eq!((first.input.get("path"), &first.output), (Some(&json!("a.json")), &written.output));
    assert!(first.input.get("content").is_some_and(|content| content.to_string().len() < 100));
    let crowded = Step::fitted(&vec![written; 40], 20_000);
    assert!(json!(crowded).to_string().len() <= 20_000);
}
#[test]
fn test_steps_keep_the_start_of_a_newest_output_that_does_not_fit() {
    let steps = [step("read_file", "old"), step("read_file", &"\"é".repeat(20_000))];
    let kept = Step::fitted(&steps, 40 * 1024);
    let size = json!(kept).to_string().len();
    assert!((39 * 1024..=40 * 1024).contains(&size), "{size} bytes");
    assert_eq!(kept.first(), steps.first());
    let newest = kept.last().map(|step| step.output.as_str()).unwrap_or_default();
    assert!(newest.starts_with("\"é\"é") && newest.ends_with(" of 60000 bytes shown]"));
}
#[test]
fn test_steps_that_do_not_fit_lose_the_oldest_outputs() {
    let steps = ["first", "second", "third"].map(|name| step(name, &"x".repeat(1_000)));
    assert_eq!(Step::fitted(&steps, 10_000), steps);
    let kept = Step::fitted(&steps, 2_500);
    let lengths = kept.iter().map(|step| step.output.len() == 1_000).collect::<Vec<_>>();
    assert_eq!(lengths, [false, true, true]);
    assert_eq!(
        kept.iter().map(|step| step.name.as_str()).collect::<Vec<_>>(),
        ["first", "second", "third"]
    );
    assert!(json!(kept).to_string().len() <= 2_500);
}
#[test]
fn test_unsaved_text_counts_only_for_the_version_it_was_made_from() {
    let draft = || Some(("saved".to_owned(), "typed".to_owned()));
    assert_eq!(Unsaved::of(draft(), "saved"), Unsaved::Current("typed".into()));
    assert_eq!(Unsaved::of(draft(), "refreshed"), Unsaved::Outdated);
    assert_eq!(Unsaved::of(None, "saved"), Unsaved::Absent);
    assert_eq!(Unsaved::of(draft(), "saved").or("saved"), "typed");
    assert_eq!(Unsaved::of(draft(), "refreshed").or("refreshed"), "refreshed");
}
#[test]
fn test_unsaved_text_of_the_person_is_kept_beneath_an_edit() {
    let own = |unsaved: Option<&str>, written: Option<&Written>| own_text(unsaved.map(str::to_owned), written);
    let written = |base: Option<&str>| Written {
        base: base.map(str::to_owned),
        text: "by Oakley".into(),
    };
    assert_eq!(own(Some("typed"), None).as_deref(), Some("typed"));
    assert_eq!(
        own(Some("typed after Oakley"), Some(&written(None))).as_deref(),
        Some("typed after Oakley")
    );
    assert_eq!(own(Some("by Oakley"), Some(&written(None))), None);
    assert_eq!(own(Some("by Oakley"), Some(&written(Some("typed")))).as_deref(), Some("typed"));
    assert_eq!(own(None, Some(&written(Some("typed")))), None);
}
#[test]
fn test_written_texts_are_known_after_undo_and_only_the_latest_are_kept() {
    let mut all = Vec::new();
    let written = |text: &str| Written {
        base: None,
        text: text.to_owned(),
    };
    ["first", "second", "first"].into_iter().for_each(|text| written(text).keep(&mut all));
    assert_eq!(
        all.iter().map(|entry| entry.text.as_str()).collect::<Vec<_>>(),
        ["second", "first"],
        "each text once"
    );
    assert!(Written::find(Some(&all), "second").is_some(), "undo brings back an earlier text");
    assert!(Written::find(Some(&all), "typed").is_none());
    assert!(Written::find(None, "first").is_none());
    (0..WRITTEN_LIMIT).for_each(|index| written(&index.to_string()).keep(&mut all));
    assert_eq!(all.len(), WRITTEN_LIMIT);
    assert!(Written::find(Some(&all), "first").is_none());
}
