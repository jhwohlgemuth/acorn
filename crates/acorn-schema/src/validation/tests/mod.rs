use super::{report_of, rules, IntoValidationReport, Validate, ValidationError, ValidationReport};
use crate::OneOrMany;
use acorn_core::prelude::alloc::{Box, String, ToString, Vec};
use acorn_core::util::SemanticVersion;
use alloc::collections::BTreeMap;
use alloc::vec;
use core::future;
use core::ops::RangeInclusive;
use serde::Serialize;

const UNIT: RangeInclusive<f64> = 0.0..=1.0;
#[derive(Serialize, Validate)]
struct AlternativeRules {
    #[validate(or(url, email))]
    value: String,
    #[validate(each(or(url, email)))]
    values: Vec<String>,
    #[validate(or(url, email, code = "destination", message = "provide a URL or email"))]
    overridden: String,
}
#[derive(Clone, Serialize, Validate)]
struct AsyncChild {
    #[validate(async(function = "not_bad_async"))]
    value: String,
}
#[derive(Serialize, Validate)]
struct AsyncEachModel<'a> {
    #[validate(each(async(function = "not_bad_async")))]
    values: Vec<String>,
    #[validate(each(async(function = "not_bad_async")))]
    array: [String; 2],
    #[validate(each(async(function = "not_bad_async")))]
    slice: &'a [String],
    #[validate(each(async(function = "not_bad_async")))]
    one_or_many: OneOrMany<String>,
    #[validate(each(async(function = "not_bad_async")))]
    map: BTreeMap<String, String>,
    #[validate(each(async(function = "not_bad_async")))]
    optional: Option<Vec<String>>,
}
#[derive(Serialize, Validate)]
struct AsyncParent {
    #[validate(nested)]
    children: Vec<AsyncChild>,
    #[validate(nested)]
    array: [AsyncChild; 1],
    #[validate(nested)]
    boxed: Box<AsyncChild>,
}
#[derive(Serialize, Validate)]
struct BigORules {
    #[validate(bigo)]
    bound: String,
    #[validate(each(bigo(code = "complexity", message = "invalid bound")))]
    bounds: Vec<String>,
}
#[derive(Serialize, Validate)]
struct Child {
    #[validate(email)]
    email: String,
}
#[derive(Serialize, Validate)]
struct DateOnlyRules {
    #[validate(date_only)]
    date: String,
}
#[derive(Serialize, Validate)]
struct DoiModel {
    #[validate(doi)]
    doi: String,
}
#[derive(Serialize, Validate)]
struct EachModel {
    #[validate(length(min = 1), each(custom(function = "not_bad")))]
    values: Vec<String>,
    #[validate(each(url))]
    optional: Option<Vec<String>>,
    #[validate(each(email))]
    array: [String; 2],
    #[validate(each(custom(function = "not_bad")))]
    one_or_many: OneOrMany<String>,
}
#[derive(Serialize, Validate)]
struct FirstClassRules {
    #[validate(date)]
    date: String,
    #[validate(phone)]
    phone: String,
    #[validate(commit)]
    commit: String,
    #[validate(country)]
    country: String,
    #[validate(digest)]
    digest: String,
    #[validate(latitude)]
    latitude: f64,
    #[validate(longitude)]
    longitude: f64,
    #[validate(state)]
    state: String,
    #[validate(kebabcase)]
    kebab: String,
    #[validate(camelCase)]
    camel: String,
    #[validate(snake_case)]
    snake: String,
    #[validate(year)]
    year: i32,
    #[validate(unix_epoch)]
    unix_epoch: usize,
}
#[derive(Serialize, Validate)]
struct FlatAlternativeRules {
    #[validate(or(url, email, not(nonempty)))]
    value: String,
}
#[derive(Serialize, Validate)]
struct JsonRules {
    #[validate(json)]
    value: String,
    #[validate(json)]
    optional: Option<String>,
}
#[derive(Serialize, Validate)]
struct LengthRules {
    #[validate(length(max = 4, unit = "bytes"))]
    bytes: String,
    #[validate(length(max = 4), each(length(max = 4)))]
    characters: Vec<String>,
    #[validate(length(max = 10, unit = "json"))]
    json: Vec<String>,
}
struct ManualAsyncValidation;
struct ManualValidation;
#[derive(Serialize, Validate)]
#[validate(
    async(function = "schema_async", skip_on_field_errors = false),
    schema(function = "schema_sync", skip_on_field_errors = false)
)]
struct MixedAsyncModel {
    #[validate(
        custom(function = "not_bad"),
        async(function = "not_bad_async", code = "overridden", message = "overridden message"),
        length(min = 4)
    )]
    value: String,
    #[validate(async(function = "not_bad_async"))]
    optional: Option<String>,
}
#[derive(Serialize, Validate)]
struct MultipleFailures {
    #[validate(length(min = 10), email)]
    value: String,
}
#[derive(Serialize, Validate)]
struct NegatedRules {
    #[validate(not(url))]
    url: String,
    #[validate(not(email))]
    email: String,
    #[validate(not(length(min = 3)))]
    short: String,
    #[validate(not(url))]
    optional: Option<String>,
    #[validate(not(custom(function = "not_bad"), code = "forbidden", message = "must be bad"))]
    custom: String,
    #[validate(each(not(url)))]
    values: Vec<String>,
}
#[derive(Serialize, Validate)]
struct NestedAlternativeRules {
    #[validate(or(url, or(email, not(nonempty))))]
    value: String,
}
#[derive(Serialize, Validate)]
struct NewRules {
    #[validate(timestamp)]
    timestamp: String,
    #[validate(timestamp)]
    optional_timestamp: Option<String>,
    #[validate(nonempty(code = "text", message = "text is required"))]
    optional: Option<String>,
    #[validate(each(timestamp))]
    timestamps: Vec<String>,
    #[validate(each(nonempty))]
    labels: Vec<String>,
    #[validate(uuid)]
    uuid: String,
}
#[derive(Serialize, Validate)]
struct NumericZonRules {
    #[validate(numeric)]
    numeric: String,
    #[validate(zon)]
    zon: String,
}
#[derive(Serialize, Validate)]
struct OptionalRules<'a> {
    #[validate(optional(version))]
    version: String,
    #[validate(optional(version(code = "release", message = "provide a release version")))]
    overridden: String,
    #[validate(optional(or(url, email)))]
    destination: String,
    #[validate(optional(not(url)))]
    local: String,
    #[validate(optional(version))]
    maybe_version: Option<String>,
    #[validate(optional(version))]
    borrowed: &'a str,
}
#[derive(Serialize, Validate)]
struct Parent {
    #[validate(nested)]
    children: Vec<Child>,
}
#[derive(Serialize, Validate)]
#[validate(schema(
    function = "check_qualified",
    context = "self.minimum",
    if = "self.enabled",
    code = "qualified",
    skip_on_field_errors = false,
))]
struct Qualified {
    enabled: bool,
    minimum: u32,
    #[validate(range(min = 1))]
    score: u8,
}
#[derive(Serialize, Validate)]
struct RangeRules {
    #[validate(range(exclusive_min = 0.0, exclusive_max = 1.0))]
    between: f64,
    #[validate(each(range(max = 3)))]
    each: Vec<u8>,
    #[validate(range(min = "self.each.len()", max = 9, message = "Count every item"))]
    count: usize,
    #[validate(range(exclusive_min = 0))]
    positive: Option<i64>,
    #[validate(range(within = "UNIT"))]
    within: f64,
}
#[derive(Serialize, Validate)]
#[serde(rename_all = "camelCase")]
struct RenamedFields {
    #[validate(nonempty)]
    first_name: String,
    #[serde(rename = "@type")]
    #[validate(nonempty)]
    r#type: String,
    #[serde(rename(serialize = "outputName", deserialize = "inputName"))]
    #[validate(nonempty)]
    explicit_name: String,
    #[validate(nested)]
    nested_fields: RenamedNestedFields,
}
#[derive(Serialize, Validate)]
#[serde(rename_all(serialize = "kebab-case", deserialize = "SCREAMING_SNAKE_CASE"))]
struct RenamedNestedFields {
    #[validate(nonempty)]
    final_name: String,
}
#[derive(Serialize, Validate)]
#[validate(async(function = "skipped_schema_async"))]
struct SkippedAsyncSchema {
    #[validate(length(min = 4))]
    value: String,
}
#[derive(Serialize, Validate)]
struct UniqueRules {
    #[validate(unique(key = "|pair| pair.0"))]
    by_key: Vec<(u8, Option<String>)>,
    #[validate(unique(key = "pair_name", some, code = "twice"))]
    by_optional_key: Vec<(u8, Option<String>)>,
    #[validate(unique)]
    labels: Option<Vec<String>>,
}
#[derive(Serialize, Validate)]
struct UriRules {
    #[validate(uri)]
    uri: String,
    #[validate(each(uri))]
    uris: Vec<String>,
}
#[derive(Serialize, Validate)]
struct UrnRules {
    #[validate(urn)]
    urn: String,
    #[validate(each(urn))]
    urns: Vec<String>,
}
impl Validate for ManualAsyncValidation {
    fn validate(&self) -> Result<(), ValidationReport> {
        Ok(())
    }
    fn validate_async(&self) -> impl future::Future<Output = Result<(), ValidationReport>> + '_ {
        future::ready(Err(ValidationReport::from_error("", ValidationError::new("manual_async"))))
    }
}
impl Validate for ManualValidation {
    fn validate(&self) -> Result<(), ValidationReport> {
        Err(ValidationReport::from_error("", ValidationError::new("manual_sync")))
    }
}
fn check_qualified(value: &Qualified, minimum: &u32) -> Result<(), ValidationReport> {
    if (value.score as u32) < *minimum {
        Err(ValidationError::new("score")
            .with_message("Below configured minimum")
            .into_report("score"))
    } else {
        Ok(())
    }
}
fn not_bad(value: &str) -> Result<(), ValidationError> {
    match value {
        | "bad" => Err(ValidationError::new("custom_code").with_message("custom message")),
        | _ => Ok(()),
    }
}
async fn not_bad_async(value: &str) -> Result<(), ValidationError> {
    match value {
        | "bad" => Err(ValidationError::new("async_custom").with_message("async custom message")),
        | _ => Ok(()),
    }
}
fn pair_name(pair: &(u8, Option<String>)) -> Option<&str> {
    pair.1.as_deref()
}
async fn schema_async(_: &MixedAsyncModel, _: &()) -> Result<(), ValidationReport> {
    Err(ValidationError::new("schema_async").into_report(""))
}
fn schema_sync(_: &MixedAsyncModel, _: &()) -> Result<(), ValidationReport> {
    Err(ValidationError::new("schema_sync").into_report(""))
}
async fn skipped_schema_async(_: &SkippedAsyncSchema, _: &()) -> Result<(), ValidationReport> {
    Err(ValidationError::new("should_be_skipped").into_report(""))
}

#[test]
fn test_angle_rule_allows_one_turn_in_either_direction() {
    for value in ["-360", "0", "12.5", "360"] {
        assert!(rules::angle(value).is_ok(), "{value}");
    }
    for value in ["-360.1", "361", "NaN", "inf", "north"] {
        assert_eq!(rules::angle(value).expect_err(value).code, "angle");
    }
}
#[tokio::test]
async fn test_async_each_supports_all_collection_shapes_and_every_index() {
    let slice = ["bad".to_string(), "ok".to_string()];
    let model = AsyncEachModel {
        values: vec!["bad".to_string(), "ok".to_string(), "bad".to_string()],
        array: ["ok".to_string(), "bad".to_string()],
        slice: &slice,
        one_or_many: OneOrMany::Many(vec!["bad".to_string(), "bad".to_string()]),
        map: BTreeMap::from([("first".to_string(), "bad".to_string()), ("second".to_string(), "ok".to_string())]),
        optional: Some(vec!["ok".to_string(), "bad".to_string()]),
    };
    assert!(model.validate().is_ok(), "sync validation must skip async rules");
    let report = model.validate_async().await.expect_err("async each rules should fail");
    let paths = report.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>();
    assert_eq!(
        paths,
        [
            "values[0]",
            "values[2]",
            "array[1]",
            "slice[0]",
            "one_or_many[0]",
            "one_or_many[1]",
            "map[0]",
            "optional[1]"
        ]
    );
}
#[tokio::test]
async fn test_async_schema_validation_skips_after_field_errors_by_default() {
    let report = SkippedAsyncSchema { value: "bad".to_string() }
        .validate_async()
        .await
        .expect_err("field validation should fail");
    let codes = report.iter().map(|issue| issue.error.code.as_str()).collect::<Vec<_>>();
    assert_eq!(codes, ["length"]);
}
#[tokio::test]
async fn test_async_validation_preserves_mixed_declaration_order_and_overrides() {
    let model = MixedAsyncModel {
        value: "bad".to_string(),
        optional: None,
    };
    let sync_codes = model
        .validate()
        .expect_err("synchronous rules should fail")
        .into_issues()
        .into_iter()
        .map(|issue| issue.error.code)
        .collect::<Vec<_>>();
    assert_eq!(sync_codes, ["custom_code", "length", "schema_sync"]);
    let report = model.validate_async().await.expect_err("the complete validation pass should fail");
    let codes = report.iter().map(|issue| issue.error.code.as_str()).collect::<Vec<_>>();
    assert_eq!(codes, ["custom_code", "overridden", "length", "schema_async", "schema_sync"]);
    let async_issue = report.iter().nth(1).expect("expected async issue");
    assert_eq!(async_issue.error.message.as_deref(), Some("overridden message"));
    assert_eq!(async_issue.error.params.get("value").and_then(|value| value.as_str()), Some("bad"));
}
#[tokio::test]
async fn test_async_validation_propagates_through_nested_and_blanket_implementations() {
    let child = || AsyncChild { value: "bad".to_string() };
    let parent = AsyncParent {
        children: vec![child()],
        array: [child()],
        boxed: Box::new(child()),
    };
    let paths = parent
        .validate_async()
        .await
        .expect_err("nested async rules should fail")
        .into_issues()
        .into_iter()
        .map(|issue| issue.path)
        .collect::<Vec<_>>();
    assert_eq!(paths, ["children[0].value", "array[0].value", "boxed.value"]);
    let nested = vec![vec![child()]];
    let paths = nested
        .validate_async()
        .await
        .expect_err("blanket async validation should recurse")
        .into_issues()
        .into_iter()
        .map(|issue| issue.path)
        .collect::<Vec<_>>();
    assert_eq!(paths, ["[0][0].value"]);
}
#[test]
fn test_bigo_builtin_rule_preserves_function_diagnostics() {
    for (notation, message, offset) in [
        ("O(log_1(n))", "Invalid Big-O expression: expected expression at byte 6", 6),
        ("O(log_2n(n))", "Invalid Big-O expression: expected expression at byte 6", 6),
        (
            "O(polylog(n-m))",
            "Invalid Big-O expression: unexpected token in Big-O expression at byte 11",
            11,
        ),
        (
            "O(W_out(n,m))",
            "Invalid Big-O expression: unexpected token in Big-O expression at byte 9",
            9,
        ),
        (
            "O(log_a(n-m))",
            "Invalid Big-O expression: unexpected token in Big-O expression at byte 9",
            9,
        ),
        ("O(W_out(n", "Invalid Big-O expression: unexpected end of Big-O expression at byte 9", 9),
    ] {
        let error = rules::bigo(notation).expect_err("invalid function notation");
        assert_eq!(error.code.as_str(), "bigo", "{notation}");
        assert_eq!(error.message.as_deref(), Some(message), "{notation}");
        assert_eq!(error.params.get("offset").and_then(serde_json::Value::as_u64), Some(offset), "{notation}");
    }
}
#[test]
fn test_bigo_builtin_rule_reports_parser_location_and_overrides() {
    let valid = BigORules {
        bound: "O(n^2)".to_string(),
        bounds: vec!["O(P^(1/2)+W_out(P))".to_string()],
    };
    assert!(valid.validate().is_ok());
    let report = BigORules {
        bound: "O(n^0)".to_string(),
        bounds: vec!["O(n)".to_string(), "O(n - m)".to_string()],
    }
    .validate()
    .expect_err("invalid notation");
    let issues = report.iter().collect::<Vec<_>>();
    assert_eq!(issues.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>(), ["bound", "bounds[1]"]);
    assert_eq!(
        issues.iter().map(|issue| issue.error.code.as_str()).collect::<Vec<_>>(),
        ["bigo", "complexity"]
    );
    assert_eq!(
        issues
            .first()
            .and_then(|issue| issue.error.params.get("offset"))
            .and_then(serde_json::Value::as_u64),
        Some(4)
    );
    assert_eq!(issues.get(1).and_then(|issue| issue.error.message.as_deref()), Some("invalid bound"));
}
#[test]
fn test_builtin_validators_are_listed_in_the_trait_documentation() {
    let source = include_str!("../mod.rs");
    let module = source
        .split_once("pub mod rules {")
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map(|(text, _)| text)
        .expect("rules module");
    let documentation = source
        .split_once("/// # Built-in validators")
        .and_then(|(_, rest)| rest.split_once("pub trait Validate"))
        .map(|(text, _)| text)
        .expect("trait documentation");
    let names = module
        .lines()
        .filter_map(|line| line.strip_prefix("    pub fn "))
        .filter_map(|line| line.split(['(', '<']).next())
        // These are no attributes.
        .filter(|name| !["parse_timestamp", "rrid"].contains(name))
        .chain(["digest"]);
    let unlisted = names
        .filter(|name| !documentation.contains(&format!("(rules::{name}) |")))
        .collect::<Vec<_>>();
    assert!(unlisted.is_empty(), "Missing from the documentation of Validate: {unlisted:?}");
}
#[test]
fn test_date_only_rule_checks_calendar_and_year_range() {
    for value in ["1950-01-01", "2024-02-29", "2029-12-31"] {
        assert!(rules::date_only(value).is_ok(), "expected valid calendar date: {value}");
        assert!(
            DateOnlyRules { date: value.to_string() }.validate().is_ok(),
            "expected built-in rule to accept: {value}"
        );
    }
    for value in [
        "1949-12-31",
        "2026-02-29",
        "2026-04-31",
        "2026-13-01",
        "2026-1-2",
        "2026-10-27T00:00:00Z",
        "2030-01-01",
        "garbage",
    ] {
        assert!(rules::date_only(value).is_err(), "expected invalid calendar date: {value}");
        let report = DateOnlyRules { date: value.to_string() }
            .validate()
            .expect_err("built-in date-only rule should reject invalid input");
        assert_eq!(report.iter().next().map(|issue| issue.error.code.as_str()), Some("date_only"));
    }
}
#[test]
fn test_each_reports_every_index_in_rule_order() {
    let model = EachModel {
        values: vec!["bad".to_string(), "ok".to_string(), "bad".to_string()],
        optional: Some(vec!["invalid".to_string(), "https://example.org".to_string(), "also invalid".to_string()]),
        array: ["valid@example.org".to_string(), "invalid".to_string()],
        one_or_many: OneOrMany::Many(vec!["bad".to_string(), "bad".to_string()]),
    };
    let report = model.validate().expect_err("each rules should fail");
    let paths = report.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>();
    assert_eq!(
        paths,
        [
            "values[0]",
            "values[2]",
            "optional[0]",
            "optional[2]",
            "array[1]",
            "one_or_many[0]",
            "one_or_many[1]"
        ]
    );
    let first = report.iter().next().expect("expected first issue");
    assert_eq!(first.error.code, "custom_code");
    assert_eq!(first.error.message.as_deref(), Some("custom message"));
    assert_eq!(first.error.params.get("value").and_then(|value| value.as_str()), Some("bad"));
}
#[test]
fn test_empty_and_absent_each_collections_pass() {
    let model = EachModel {
        values: vec!["ok".to_string()],
        optional: None,
        array: ["first@example.org".to_string(), "second@example.org".to_string()],
        one_or_many: OneOrMany::Many(Vec::new()),
    };
    assert!(model.validate().is_ok());
}
#[test]
fn test_exact_versions_accept_only_canonical_abbreviated_forms() {
    ["0", "1", "1.2", "1.2.3", "4294967295.4294967295.4294967295"]
        .into_iter()
        .for_each(|value| assert!(SemanticVersion::parse_exact(value).is_ok(), "expected valid version {value}"));
    [
        "",
        ".",
        "1.",
        ".1",
        "1..2",
        "1.2.3.4",
        "+1",
        "-1",
        "01",
        "1.02",
        "v1.2.3",
        "version 1.2.3",
        "1.2.3-alpha",
        "1.2.3+build",
        "4294967296",
        " 1.2.3 ",
    ]
    .into_iter()
    .for_each(|value| assert!(SemanticVersion::parse_exact(value).is_err(), "expected invalid version {value}"));
}
#[test]
fn test_first_class_scalar_rules_use_builtin_validation() {
    let valid = FirstClassRules {
        date: "2025-01-01".to_string(),
        phone: "+1 865-576-7658".to_string(),
        commit: "0123456789abcdef".to_string(),
        country: "US".to_string(),
        digest: "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string(),
        latitude: 35.9,
        longitude: -84.3,
        state: "TN".to_string(),
        kebab: "acorn-validation".to_string(),
        camel: "acornValidation".to_string(),
        snake: "acorn_validation".to_string(),
        year: 2025,
        unix_epoch: 1_759_017_645,
    };
    assert!(valid.validate().is_ok());
    let invalid = FirstClassRules {
        date: "1949-01-01".to_string(),
        phone: "not a phone".to_string(),
        commit: "xyz".to_string(),
        country: "XX".to_string(),
        digest: "sha256:ABCDEF".to_string(),
        latitude: 91.0,
        longitude: -181.0,
        state: "Tennessee".to_string(),
        kebab: "not_kebab".to_string(),
        camel: "not-camel".to_string(),
        snake: "not-snake".to_string(),
        year: 3000,
        unix_epoch: 42,
    };
    let report = invalid.validate().expect_err("all first-class rules should fail");
    let codes = report.iter().map(|issue| issue.error.code.as_str()).collect::<Vec<_>>();
    #[cfg(feature = "std")]
    assert_eq!(
        codes,
        [
            "date",
            "phone",
            "commit",
            "country",
            "digest",
            "latitude",
            "longitude",
            "state",
            "kebabcase",
            "camelcase",
            "snake_case",
            "year",
            "epoch"
        ]
    );
    #[cfg(not(feature = "std"))]
    assert_eq!(
        codes,
        [
            "date",
            "phone",
            "commit",
            "country",
            "digest",
            "latitude",
            "longitude",
            "state",
            "kebabcase",
            "camelcase",
            "snake_case",
            "epoch"
        ]
    );
}
#[test]
fn test_json_rule_validates_direct_and_optional_values() {
    let valid = JsonRules {
        value: r#"{"name":"ACORN"}"#.to_string(),
        optional: None,
    };
    assert!(valid.validate().is_ok());
    let report = JsonRules {
        value: "{".to_string(),
        optional: Some("not JSON".to_string()),
    }
    .validate()
    .expect_err("malformed JSON should fail");
    assert_eq!(report.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>(), ["value", "optional"]);
    assert!(report.iter().all(|issue| issue.error.code == "json"));
}
#[test]
fn test_length_rule_counts_characters_items_or_bytes() {
    let sized = |text: &str, labels: &[&str]| LengthRules {
        bytes: text.to_string(),
        characters: labels.iter().map(ToString::to_string).collect(),
        json: labels.iter().map(ToString::to_string).collect(),
    };
    assert_eq!(sized("four", &["žluť"]).validate(), Ok(()), "Four characters are six bytes");
    let paths = |rules: LengthRules| {
        let issues = report_of(rules.validate()).into_issues().into_iter();
        issues
            .map(|issue| {
                assert_eq!(issue.error.code, "length");
                issue.path
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(paths(sized("žluť", &["a"])), ["bytes"]);
    assert_eq!(paths(sized("", &["žluťé"])), ["characters[0]", "json"]);
    assert_eq!(paths(sized("", &["", "", "", "", ""])), ["characters", "json"]);
}
#[test]
fn test_lossy_version_extraction_remains_available() {
    assert_eq!(SemanticVersion::from("tool v1.2.3 (build 9)"), SemanticVersion::from((1, 2, 3)));
}
#[tokio::test]
async fn test_manual_validate_implementations_use_default_and_custom_async_futures() {
    let default = ManualValidation
        .validate_async()
        .await
        .expect_err("default async validation should call validate");
    assert_eq!(default.iter().next().map(|issue| issue.error.code.as_str()), Some("manual_sync"));
    let overridden = ManualAsyncValidation
        .validate_async()
        .await
        .expect_err("manual async override should run");
    assert_eq!(overridden.iter().next().map(|issue| issue.error.code.as_str()), Some("manual_async"));
}
#[test]
fn test_multiple_failures_on_one_field_follow_rule_order() {
    let report = MultipleFailures { value: "bad".to_string() }
        .validate()
        .expect_err("both field rules should fail");
    let mut issues = report.iter();
    let first = issues.next().expect("expected the length issue");
    assert_eq!(first.path, "value");
    assert_eq!(first.error.code, "length");
    let second = issues.next().expect("expected the email issue");
    assert_eq!(second.path, "value");
    assert_eq!(second.error.code, "email");
    assert!(issues.next().is_none());
}
#[test]
fn test_nested_collection_paths_are_indexed() {
    let parent = Parent {
        children: vec![
            Child {
                email: "valid@example.org".to_string(),
            },
            Child {
                email: "invalid".to_string(),
            },
            Child {
                email: "also-invalid".to_string(),
            },
        ],
    };
    let report = parent.validate().expect_err("nested children should fail");
    let paths = report.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>();
    assert_eq!(paths, ["children[1].email", "children[2].email"]);
}
#[test]
fn test_nested_or_is_equivalent_to_a_flat_or_and_allows_not() {
    ["https://example.org", "research@example.org", "", "plain text"]
        .into_iter()
        .for_each(|value| {
            let flat = FlatAlternativeRules { value: value.to_string() }.validate();
            let nested = NestedAlternativeRules { value: value.to_string() }.validate();
            assert_eq!(flat, nested);
        });
}
#[test]
fn test_not_composes_scalar_rules_and_reports_values_at_stable_paths() {
    let valid = NegatedRules {
        url: "not a URL".to_string(),
        email: "not an email".to_string(),
        short: "ab".to_string(),
        optional: None,
        custom: "bad".to_string(),
        values: vec!["plain text".to_string()],
    };
    assert!(valid.validate().is_ok());
    let report = NegatedRules {
        url: "https://example.org".to_string(),
        email: "valid@example.org".to_string(),
        short: "long".to_string(),
        optional: Some("https://example.org/optional".to_string()),
        custom: "good".to_string(),
        values: vec!["plain text".to_string(), "https://example.org/item".to_string()],
    }
    .validate()
    .expect_err("values satisfying negated rules should fail");
    let issues = report.iter().collect::<Vec<_>>();
    assert_eq!(
        issues.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>(),
        ["url", "email", "short", "optional", "custom", "values[1]"]
    );
    assert_eq!(
        issues.iter().map(|issue| issue.error.code.as_str()).collect::<Vec<_>>(),
        ["not", "not", "not", "not", "forbidden", "not"]
    );
    assert_eq!(
        issues
            .iter()
            .find(|issue| issue.path == "custom")
            .and_then(|issue| issue.error.message.as_deref()),
        Some("must be bad")
    );
    assert_eq!(
        issues
            .iter()
            .find(|issue| issue.path == "values[1]")
            .and_then(|issue| issue.error.params.get("value"))
            .and_then(|value| value.as_str()),
        Some("https://example.org/item")
    );
}
#[test]
fn test_numeric_and_zon_rules_use_builtin_validation() {
    assert!(NumericZonRules {
        numeric: "1.25e-3".to_string(),
        zon: "line\nbreak".to_string(),
    }
    .validate()
    .is_ok());
    let report = NumericZonRules {
        numeric: "12x".to_string(),
        zon: "invalid\u{0000}".to_string(),
    }
    .validate()
    .expect_err("invalid numeric and ZON strings should fail");
    assert_eq!(
        report.iter().map(|issue| issue.error.code.as_str()).collect::<Vec<_>>(),
        ["numeric", "zon"]
    );
}
#[test]
fn test_optional_skips_empty_strings_and_preserves_nested_rule_errors() {
    let empty = OptionalRules {
        version: String::new(),
        overridden: String::new(),
        destination: String::new(),
        local: String::new(),
        maybe_version: Some(String::new()),
        borrowed: "",
    };
    assert!(empty.validate().is_ok());
    let absent = OptionalRules {
        maybe_version: None,
        ..empty
    };
    assert!(absent.validate().is_ok());
    let report = OptionalRules {
        version: "v1".to_string(),
        overridden: "v2".to_string(),
        destination: "invalid".to_string(),
        local: "https://example.org".to_string(),
        maybe_version: Some("v3".to_string()),
        borrowed: "v4",
    }
    .validate()
    .expect_err("non-empty invalid values should run their nested rules");
    let issues = report.iter().collect::<Vec<_>>();
    assert_eq!(
        issues.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>(),
        ["version", "overridden", "destination", "local", "maybe_version", "borrowed"]
    );
    assert_eq!(
        issues.iter().map(|issue| issue.error.code.as_str()).collect::<Vec<_>>(),
        ["version", "release", "or", "not", "version", "version"]
    );
    assert_eq!(
        issues
            .iter()
            .find(|issue| issue.path == "overridden")
            .and_then(|issue| issue.error.message.as_deref()),
        Some("provide a release version")
    );
    assert_eq!(
        issues
            .iter()
            .find(|issue| issue.path == "version")
            .and_then(|issue| issue.error.params.get("value"))
            .and_then(|value| value.as_str()),
        Some("v1")
    );
}
#[test]
fn test_or_passes_any_alternative_and_reports_one_structured_failure() {
    ["https://example.org", "research@example.org"].into_iter().for_each(|value| {
        let model = AlternativeRules {
            value: value.to_string(),
            values: vec![value.to_string()],
            overridden: value.to_string(),
        };
        assert!(model.validate().is_ok());
    });
    let report = AlternativeRules {
        value: "plain text".to_string(),
        values: vec![
            "https://example.org".to_string(),
            "plain text".to_string(),
            "research@example.org".to_string(),
        ],
        overridden: "plain text".to_string(),
    }
    .validate()
    .expect_err("values matching no alternative should fail");
    let issues = report.iter().collect::<Vec<_>>();
    assert_eq!(
        issues.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>(),
        ["value", "values[1]", "overridden"]
    );
    assert_eq!(
        issues.iter().map(|issue| issue.error.code.as_str()).collect::<Vec<_>>(),
        ["or", "or", "destination"]
    );
    assert_eq!(
        issues
            .iter()
            .find(|issue| issue.path == "value")
            .and_then(|issue| issue.error.message.as_deref()),
        Some("value matches none of the given rules")
    );
    assert_eq!(
        issues
            .iter()
            .find(|issue| issue.path == "overridden")
            .and_then(|issue| issue.error.message.as_deref()),
        Some("provide a URL or email")
    );
    assert_eq!(
        issues
            .iter()
            .find(|issue| issue.path == "values[1]")
            .and_then(|issue| issue.error.params.get("value"))
            .and_then(|value| value.as_str()),
        Some("plain text")
    );
}
#[test]
fn test_parse_timestamp_returns_the_validated_instant() {
    assert_eq!(
        super::rules::parse_timestamp("2026-08-29T12:30:00-04:00").map(|timestamp| timestamp.to_string()),
        Ok("2026-08-29T16:30:00Z".to_string())
    );
    assert!(super::rules::parse_timestamp("2026-08-29").is_err());
}
#[test]
fn test_pid_rules_delegate_to_canonical_validation() {
    assert!(DoiModel {
        doi: "https://doi.org/10.1000/182".to_string()
    }
    .validate()
    .is_ok());
    let report = DoiModel {
        doi: "10/not-a-doi".to_string(),
    }
    .validate()
    .expect_err("malformed DOI should fail");
    assert_eq!(report.iter().next().map(|issue| issue.path.as_str()), Some("doi"));
    assert!(rules::rrid("RRID:SCR_003512").is_ok());
    assert!(rules::rrid("SCR_003512").is_err());
}
#[test]
fn test_range_rule_supports_open_closed_and_named_ranges() {
    let rules = |between: f64, each: &[u8], positive: Option<i64>, within: f64| RangeRules {
        between,
        count: 2,
        each: each.to_vec(),
        positive,
        within,
    };
    assert_eq!(rules(0.5, &[0, 3], Some(1), 1.0).validate(), Ok(()));
    assert_eq!(rules(0.5, &[], None, 0.0).validate(), Ok(()));
    let report = rules(1.0, &[4, 3, 2], Some(0), 1.5).validate().expect_err("out of range");
    let messages = report.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(
        messages,
        [
            "between: Provide a value greater than 0 and less than 1",
            "each[0]: Provide a value at most 3",
            "count: Count every item",
            "positive: Provide a value greater than 0",
            "within: Provide a value from 0 through 1",
        ]
    );
    let limits = report
        .iter()
        .next()
        .map(|issue| issue.error.params.keys().map(String::as_str).collect::<Vec<_>>());
    assert_eq!(limits, Some(vec!["exclusive_max", "exclusive_min", "value"]));
    assert!(rules(f64::NAN, &[], None, f64::NAN).validate().is_err_and(|report| report.len() == 2));
}
#[test]
fn test_report_display_and_serialization_are_deterministic() {
    let parent = Parent {
        children: vec![Child {
            email: "invalid".to_string(),
        }],
    };
    let report = parent.validate().expect_err("nested child should fail");
    assert_eq!(report.to_string(), "children[0].email: email");
    assert_eq!(
        serde_json::to_string(&report).expect("report should serialize"),
        r#"[{"path":"children[0].email","error":{"code":"email","message":null,"params":{"value":"invalid"}}}]"#
    );
}
#[test]
fn test_report_primitives_compose_immutably() {
    let report = ValidationReport::from_error("a", ValidationError::new("code_a"))
        .merge("prefix", report_of(Err(ValidationError::new("code_b").into_report("b"))));
    let mut issues = report.into_issues().into_iter();
    let first = issues.next().expect("first issue present");
    assert_eq!(first.path, "a");
    assert_eq!(first.error.code, "code_a");
    let second = issues.next().expect("second issue present");
    assert_eq!(second.path, "prefix.b");
    assert_eq!(second.error.code, "code_b");
    assert!(issues.next().is_none(), "exactly two issues expected");
    assert!(report_of(Ok(())).is_empty());
    assert_eq!(ValidationError::new("solo").into_report("field").len(), 1);
}
#[test]
fn test_schema_rule_forwards_context_override_and_guard() {
    let disabled = Qualified {
        enabled: false,
        minimum: 5,
        score: 3,
    };
    assert!(disabled.validate().is_ok(), "guard must skip the whole-value check");
    let active = Qualified {
        enabled: true,
        minimum: 5,
        score: 3,
    };
    let report = active.validate().expect_err("configured minimum not met");
    let issues = report.into_issues();
    assert_eq!(issues.len(), 1, "only the schema issue should surface");
    let issue = issues.first().expect("exactly one issue");
    assert_eq!(issue.path, "score");
    assert_eq!(issue.error.code, "qualified", "code override must remap every issue");
    assert_eq!(issue.error.message.as_deref(), Some("Below configured minimum"));
}
#[test]
fn test_timestamp_and_nonempty_cover_direct_optional_and_each_values() {
    let valid = NewRules {
        timestamp: "2026-08-29T12:30:00-04:00".to_string(),
        optional_timestamp: None,
        optional: None,
        timestamps: vec!["2026-08-29T16:30:00Z".to_string()],
        labels: vec!["ACORN".to_string(), "\u{2003}research".to_string()],
        uuid: "123e4567-e89b-12d3-a456-426614174000".to_string(),
    };
    assert!(valid.validate().is_ok());
    let report = NewRules {
        timestamp: "2026-08-29T12:30:00[America/New_York]".to_string(),
        optional_timestamp: Some("2026-08-29".to_string()),
        optional: Some(" \u{2003}\n".to_string()),
        timestamps: vec!["2026-08-29T16:30:00Z".to_string(), "2026-08-29T12:30:00".to_string()],
        labels: vec!["valid".to_string(), "\t".to_string()],
        uuid: "not-a-uuid".to_string(),
    }
    .validate()
    .expect_err("invalid timestamps and whitespace-only text should fail");
    let issues = report.iter().collect::<Vec<_>>();
    assert_eq!(
        issues.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>(),
        ["timestamp", "optional_timestamp", "optional", "timestamps[1]", "labels[1]", "uuid"]
    );
    assert_eq!(
        issues.iter().map(|issue| issue.error.code.as_str()).collect::<Vec<_>>(),
        ["timestamp", "timestamp", "text", "timestamp", "nonempty", "uuid"]
    );
    assert_eq!(
        issues
            .iter()
            .find(|issue| issue.path == "optional")
            .and_then(|issue| issue.error.message.as_deref()),
        Some("text is required")
    );
}
#[test]
fn test_timestamp_requires_a_complete_valid_instant_with_an_explicit_offset() {
    ["2026-08-29T12:30:00Z", "2026-08-29T12:30:00+00:00", "2024-02-29T23:59:59.123-04:00"]
        .into_iter()
        .for_each(|value| assert!(super::rules::timestamp(value).is_ok(), "expected valid timestamp {value}"));
    [
        "2026-08-29",
        "2026-08-29T12:30:00",
        "2026-08-29T12:30:00+0000",
        "2026-08-29T12:30:00Z[UTC]",
        "2026-02-29T12:30:00Z",
        "2026-08-29/2026-08-30",
    ]
    .into_iter()
    .for_each(|value| assert!(super::rules::timestamp(value).is_err(), "expected invalid timestamp {value}"));
}
#[test]
fn test_unique_rule_compares_items_or_their_keys() {
    let pairs = |items: &[(u8, Option<&str>)]| items.iter().map(|(id, name)| (*id, name.map(ToString::to_string))).collect::<Vec<_>>();
    let rules = |labels: &[&str], items: &[(u8, Option<&str>)]| UniqueRules {
        by_key: pairs(items),
        by_optional_key: pairs(items),
        labels: Some(labels.iter().map(ToString::to_string).collect()),
    };
    assert_eq!(rules(&["a", "b"], &[(1, None), (2, None), (3, Some("x"))]).validate(), Ok(()));
    let report = rules(&["a", "b", "a"], &[(1, Some("x")), (1, Some("x"))])
        .validate()
        .expect_err("repeated items");
    let found = report
        .iter()
        .map(|issue| {
            (
                issue.path.as_str(),
                issue.error.code.as_str(),
                issue.error.params.get("position").cloned(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        found,
        [
            ("by_key", "unique", Some(2.into())),
            ("by_optional_key", "twice", Some(2.into())),
            ("labels", "unique", Some(3.into())),
        ]
    );
}
#[test]
fn test_uri_rule_requires_http_or_https_authority() {
    let valid = UriRules {
        uri: "https://example.org/evidence".to_string(),
        uris: vec!["http://example.org/report".to_string()],
    };
    assert!(valid.validate().is_ok());
    let report = UriRules {
        uri: "urn:example:evidence".to_string(),
        uris: vec!["https:///missing-authority".to_string(), "relative/path".to_string()],
    }
    .validate()
    .expect_err("URI validation should require HTTP(S) and a non-empty authority");
    assert_eq!(
        report.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>(),
        ["uri", "uris[0]", "uris[1]"]
    );
    assert!(report.iter().all(|issue| issue.error.code == "uri"));
}
#[test]
fn test_urn_rule_requires_generic_rfc_8141_syntax() {
    let valid = UrnRules {
        urn: "urn:nbn:de:bvb:19-146642".to_string(),
        urns: vec!["URN:ACORN:graph:node:activity:6162?+resolver?=query#fragment".to_string()],
    };
    assert!(valid.validate().is_ok());
    let report = UrnRules {
        urn: "https://example.org/research".to_string(),
        urns: vec!["urn:-invalid:value".to_string(), "urn:example:%ZZ".to_string()],
    }
    .validate()
    .expect_err("URN validation should require generic RFC 8141 syntax");
    assert_eq!(
        report.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>(),
        ["urn", "urns[0]", "urns[1]"]
    );
    assert!(report.iter().all(|issue| issue.error.code == "URN"));
}
#[tokio::test]
async fn test_validation_paths_use_serialized_names_in_sync_and_async_reports() {
    let value = RenamedFields {
        first_name: "".into(),
        r#type: "".into(),
        explicit_name: "".into(),
        nested_fields: RenamedNestedFields { final_name: "".into() },
    };
    for report in [value.validate().unwrap_err(), value.validate_async().await.unwrap_err()] {
        let paths = report.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>();
        assert_eq!(paths, ["firstName", "@type", "outputName", "nestedFields.final-name"]);
    }
}
mod custom;
