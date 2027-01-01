use super::*;
use crate::{
    contract::profile::ProfileKind,
    tests::{at, profile::profile},
};
use std::sync::Mutex;

const DOCUMENT: &str = "# Notes\nSee 10.1234/abcd and 0000-0002-1825-0097.";
const LOOKUPS: &str = include_str!("../../assets/prompts/lookups.prompt");
const RECORD: &str = include_str!("../../../../tests/fixtures/analyzer/fair/metadata-minimal-rad.json");
const RESEARCH: &str = include_str!("../../assets/prompts/research.prompt");
/// Registries that answer every question with the same value and remember what they were asked.
#[derive(Debug)]
struct Recorded {
    asked: Mutex<Vec<Lookup>>,
    reply: Result<Value, LookupError>,
}
impl Lookups for Recorded {
    fn find(&self, lookup: Lookup) -> LookupReply<'_> {
        self.asked.lock().expect("asked").push(lookup);
        let reply = self.reply.clone();
        Box::pin(async move { reply })
    }
}
/// Read the table rows of a prompt as requests, with document 0 for every text and DataCite for every standard.
fn listed(prompt: &str) -> Vec<Value> {
    let rows = prompt.lines().filter_map(|line| line.strip_prefix("| `"));
    let calls = rows.filter_map(|row| row.split_once("` | ")).filter_map(|(name, rest)| {
        let input = rest.split_once(" | ").map(|(written, _)| written);
        let filled = input.map(|written| written.replace(": text", r#": {"document": 0}"#).replace(": standard", r#": "datacite""#));
        filled.map(|filled| json!({"name": name, "input": serde_json::from_str::<Value>(&filled).expect(name)}))
    });
    calls.collect()
}
/// A research request with a page of notes and a research activity record.
fn request() -> ChatRequest {
    let documents = [("notes", DOCUMENT), ("record", RECORD)].map(|(label, text)| json!({"label": label, "text": text}));
    let body = json!({"message": "Look.", "turns": [], "documents": documents});
    ChatRequest::parse(body.to_string().as_bytes(), &profile(ProfileKind::Research)).expect("request")
}
/// Run requests without lookups, and return what each of them gave.
async fn each<const N: usize>(calls: [Value; N]) -> [Result<Value, String>; N] {
    run(&calls).await.try_into().expect("a result for each request")
}
/// Run requests without lookups, and return what those that ran gave.
async fn run(calls: &[Value]) -> Vec<Result<Value, String>> {
    let mut record = Record::default();
    record.run(calls, &request(), None).await;
    record.entries.into_iter().map(|(_, result)| result).collect()
}

#[tokio::test]
async fn test_calls_and_results_are_bounded() {
    let mut record = Record::default();
    let call = |left: &str| json!({"name": "compare_big_o", "input": {"left": left, "right": "O(n)"}});
    let calls = [call("O(1)"), call("O(1)"), call(&"n".repeat(MAX_INPUT))];
    record.run(&calls, &request(), None).await;
    let failures = record.entries.iter().map(|(_, result)| result.is_err()).collect::<Vec<_>>();
    assert_eq!(failures, [false, true, true], "a repeated request and a long one do not run");
    assert!(record.describe(true).len() < MAX_INPUT && record.is_open());
    let more = (0..MAX_CALLS).map(|power| call(&format!("O(n^{power})"))).collect::<Vec<_>>();
    record.run(&more, &request(), None).await;
    assert_eq!(record.entries.len(), MAX_CALLS);
    assert!(!record.is_open() && record.describe(false).ends_with(TOOLS_SPENT));
    let large = Box::new(Recorded {
        asked: Mutex::default(),
        reply: Ok(json!("x".repeat(MAX_OUTPUT - 2))),
    });
    let titles = (0..MAX_CALLS).map(|index| json!({"name": "find_work", "input": {"title": format!("work {index}")}}));
    let mut full = Record::default();
    full.run(&titles.collect::<Vec<_>>(), &request(), Some(large.as_ref())).await;
    let shown = full.entries.iter().filter(|(_, result)| result.is_ok()).count();
    assert_eq!(shown, MAX_OUTPUTS / MAX_OUTPUT);
    assert_eq!(full.into_uses().len(), MAX_CALLS, "the app learns of every lookup that was sent");
}
#[tokio::test]
async fn test_conversions_report_what_they_cannot_do() {
    let convert = |content: &Value, from: &str, to: &str| {
        let input = json!({"content": content, "from": from, "to": to});
        json!({"name": "convert_metadata", "input": input})
    };
    let mut record = serde_json::from_str::<Value>(RECORD).expect("record");
    let ror = json!({"value": "https://ror.org/01qz5mb56", "scheme": "ROR"});
    let role = json!({"organization": ror, "role": "Publisher", "startDate": "2024-01-15T10:00:00Z"});
    let fields = json!({
        "pid": "https://doi.org/10.1234/abcd",
        "organizations": [{"name": "Example Press", "identifiers": [ror], "roles": [role]}],
        "typedDates": [{"dateType": "Issued", "date": "2024-06-01T00:00:00Z"}]
    });
    let meta = record.get_mut("meta").and_then(Value::as_object_mut).expect("meta");
    meta.extend(fields.as_object().cloned().expect("fields"));
    let [datacite, dublin_core, raid, same, unknown, wrong] = each([
        convert(&record, "research-activity-data", "datacite"),
        convert(&record, "research-activity-data", "dublin-core"),
        convert(&record, "research-activity-data", "raid"),
        convert(&record, "research-activity-data", "research-activity-data"),
        convert(&record, "raid", "ckan"),
        convert(&record, "datacite", "dublin-core"),
    ])
    .await;
    assert!(raid.as_ref().is_err_and(|why| why.contains("missing required field")), "{raid:?}");
    let converted = [datacite, dublin_core, same];
    for result in &converted {
        assert!(
            result
                .as_ref()
                .is_ok_and(|result| !at(result, "/metadata").is_null() && at(result, "/lost").is_array()),
            "{result:?}"
        );
    }
    assert!(unknown.as_ref().is_err_and(|why| why.contains("cannot convert")), "{unknown:?}");
    assert!(wrong.is_err(), "{wrong:?}");
    let exported = converted
        .first()
        .and_then(|result| result.as_ref().ok())
        .map(|result| at(result, "/metadata").clone());
    let onward = run(&[convert(&exported.expect("record"), "datacite", "dublin-core")]).await;
    assert!(onward.iter().all(Result::is_ok), "{onward:?}");
}
#[test]
fn test_lookups_send_only_short_words_and_real_identifiers() {
    let checked = |name: &str, field: &str, value: &str| {
        let lookup = Lookup::deserialize(json!({"name": name, "input": {field: value}})).map_err(|why| why.to_string());
        lookup.and_then(Lookup::checked)
    };
    let doi = "10.1038/nphys1170".to_string();
    assert_eq!(
        checked("find_work", "title", " a\n b "),
        Ok(Lookup::FindWork { title: "a b".to_string() })
    );
    assert_eq!(
        checked("get_citation", "doi", "https://doi.org/10.1038/nphys1170"),
        Ok(Lookup::GetCitation { doi: doi.clone() })
    );
    assert_eq!(
        checked("resolve_identifier", "identifier", &doi),
        Ok(Lookup::ResolveIdentifier { identifier: doi })
    );
    assert!(checked("find_work", "title", &"x".repeat(MAX_QUERY)).is_ok());
    let refused = [
        ("find_work", "title", "x".repeat(MAX_QUERY + 1)),
        ("find_work", "title", " ".to_string()),
        ("find_work", "url", "https://example.org".to_string()),
        ("get_citation", "doi", "https://example.org/?text=secret".to_string()),
        ("get_citation", "doi", "0000-0002-1825-0097".to_string()),
        ("resolve_identifier", "identifier", "https://example.org".to_string()),
    ];
    for (name, field, value) in refused {
        assert!(checked(name, field, &value).is_err(), "{name} {value}");
    }
}
#[tokio::test]
async fn test_lookups_stay_off_until_allowed_and_name_their_source() {
    let call = json!({"name": "find_work", "input": {"title": "Corrosion"}});
    let mut closed = Record::default();
    closed.run(core::slice::from_ref(&call), &request(), None).await;
    assert!(closed.describe(true).contains("turned off") && closed.into_uses().is_empty());
    let registries = Recorded {
        asked: Mutex::default(),
        reply: Ok(json!({"candidates": []})),
    };
    let document = json!({"name": "find_work", "input": {"title": {"document": 0}}});
    let mut open = Record::default();
    open.run(&[call, document], &request(), Some(&registries)).await;
    let sent = registries.asked.lock().expect("asked").clone();
    assert_eq!(
        sent,
        [Lookup::FindWork {
            title: "Corrosion".to_string()
        }],
        "no document is sent"
    );
    let uses = serde_json::to_value(open.into_uses()).expect("uses");
    let expected = json!([{"input": {"title": "Corrosion"}, "name": "find_work", "output": {"candidates": []}, "source": "OpenAlex"}]);
    assert_eq!(uses, expected);
    let missing = Recorded {
        asked: Mutex::default(),
        reply: Err(LookupError::Missing),
    };
    let mut unknown = Record::default();
    let resolve = json!({"name": "resolve_identifier", "input": {"identifier": "10.1234/abcd"}});
    unknown.run(&[resolve], &request(), Some(&missing)).await;
    assert!(unknown.describe(true).contains("no record"));
    assert_eq!(unknown.into_uses().first().map(|used| used.output.is_none()), Some(true));
}
#[tokio::test]
async fn test_prompts_list_every_tool_with_a_request_that_works() {
    let names = |calls: &[Value]| {
        let mut names = calls
            .iter()
            .filter_map(|call| at(call, "/name").as_str().map(ToString::to_string))
            .collect::<Vec<_>>();
        names.sort();
        names
    };
    let (tools, lookups) = (listed(RESEARCH), listed(LOOKUPS));
    assert_eq!(names(&tools), Tool::VARIANTS);
    assert_eq!(names(&lookups), Lookup::VARIANTS);
    let request = request();
    for call in &tools {
        assert!(Tool::read(call, &request).is_ok(), "{call} {:?}", Tool::read(call, &request));
    }
    for call in lookups {
        let lookup = Lookup::deserialize(&call).map_err(|why| why.to_string()).and_then(Lookup::checked);
        assert!(lookup.is_ok(), "{call} {lookup:?}");
    }
    let line = RESEARCH
        .lines()
        .find_map(|text| text.strip_prefix("- `standard` is "))
        .expect("standards");
    let standards = line
        .split('`')
        .skip(1)
        .step_by(2)
        .map(|standard| json!({"name": "describe_standard", "input": {"standard": standard}}));
    let calls = standards.collect::<Vec<_>>();
    let described = run(&calls).await;
    assert_eq!(described.len(), MAX_CALLS.min(calls.len()));
    for (call, result) in calls.iter().zip(described) {
        assert!(
            result
                .as_ref()
                .is_ok_and(|result| !at(result, "/fields").as_object().is_none_or(Map::is_empty)),
            "{call} {result:?}"
        );
    }
    let formats = RESEARCH.lines().find(|line| line.contains("`\"format\"`")).expect("formats");
    for format in formats.split('`').skip(3).step_by(2) {
        assert!(Syntax::deserialize(json!(format)).is_ok(), "{format}");
    }
}
#[test]
fn test_replies_are_told_from_requests() {
    let call = json!({"name": "find_identifiers", "input": {"text": "x"}});
    let asked = json!({ "tools": [call] }).to_string();
    for content in [asked.clone(), format!("```json\n{asked}\n```"), format!("I need this.\n{asked}")] {
        assert_eq!(Step::read(content.clone()), Step::Ask(vec![call.clone()]), "{content}");
    }
    let quoted = json!({ "text": asked, "citations": [] }).to_string();
    for content in ["Done.".to_string(), r#"{"tools": []}"#.to_string(), quoted] {
        assert_eq!(Step::read(content.clone()), Step::Reply(content));
    }
}
#[tokio::test]
async fn test_tools_answer_from_acorn() {
    let call = |name: &str, input: Value| json!({"name": name, "input": input});
    let [found, compared, validated, assessed, matched, readable, changed, unknown] = each([
        call("find_identifiers", json!({"text": {"document": 0}})),
        call("compare_big_o", json!({"left": "O(n^2)", "right": "O(n log n)"})),
        call("validate_metadata", json!({"content": "{}", "standard": "datacite"})),
        call("assess_fair", json!({"content": {"document": 1}, "standard": "research-activity-data"})),
        call("match_keywords", json!({"terms": ["not a keyword at all"]})),
        call("check_readability", json!({"text": {"document": 0}})),
        call("compare_texts", json!({"before": "one\ntwo\n", "after": "one\nthree\n"})),
        call("read_file", json!({"path": "/etc/passwd"})),
    ])
    .await;
    let value = |result: &Result<Value, String>, path: &str| at(result.as_ref().expect("result"), path).clone();
    assert_eq!(value(&found, "/identifiers").as_array().map(Vec::len), Some(2));
    assert!(compared.as_ref().is_ok_and(Value::is_object));
    assert_eq!(value(&validated, "/valid"), false);
    assert!(value(&validated, "/problems").as_array().is_some_and(|problems| !problems.is_empty()));
    assert!(value(&assessed, "/open").as_array().is_some_and(|open| !open.is_empty()));
    assert!(value(&matched, "/not a keyword at all").is_null());
    assert_eq!(readable.as_ref().ok().and_then(Value::as_object).map(Map::len), Some(7));
    assert!(value(&changed, "/diff")
        .as_str()
        .is_some_and(|diff| diff.contains("-two") && diff.contains("+three")));
    assert!(unknown.is_err());
    let absent = run(&[call("check_readability", json!({"text": {"document": 2}}))]).await;
    assert_eq!(absent, [Err("there is no document 2".to_string())]);
}
