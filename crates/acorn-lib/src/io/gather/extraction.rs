//! Normalized selector requests for supplied HTML.
//!
//! Mapping syntax is `FIELD=CSS`; only the first equals sign separates the
//! field from the selector. CSS remains opaque here: the extraction adapter
//! must compile every selector before fetching or processing a document.
//! Attribute selection is a typed option, never a suffix parsed out of CSS.
//!
//! Extraction normalizes Unicode whitespace to single spaces, drops empty
//! values, and removes exact duplicate normalized values while preserving the
//! first match's document position. Scalar fields reject multiple distinct
//! values. Missing required fields remain unresolved for explicit later
//! handling; they do not turn transport or parsing failures into inference.
//!
//! With the `scrape` feature, [`Extractor`] compiles every CSS selector before
//! any document is read and extracts values from supplied HTML. Parsed DOM
//! values stay local to one synchronous [`Extractor::extract`] call.
use acorn_core::util::StringConversion;
use alloc::collections::BTreeSet;
use color_eyre::eyre::{eyre, Report};
#[cfg(feature = "scrape")]
use scraper::{Html, Selector};

/// Largest supplied HTML document, in bytes, accepted by [`Extractor::extract`].
#[cfg(feature = "scrape")]
pub const MAX_DOCUMENT_BYTES: usize = 8 * 1024 * 1024;
/// Number of distinct nonempty values accepted for a field.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cardinality {
    /// Preserve distinct values in document order.
    Many,
    /// Reject more than one distinct value instead of silently choosing one.
    One,
}
/// Text-valued RAD fields supported by deterministic extraction.
///
/// Structured entities, identifiers, and controlled vocabularies require their
/// own validated adapters and cannot be populated as arbitrary text.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Field {
    /// `sections.achievement`.
    Achievement,
    /// `sections.approach`.
    Approach,
    /// `sections.capabilities`.
    Capabilities,
    /// `sections.challenge`.
    Challenge,
    /// `sections.impact`.
    Impact,
    /// `sections.mission`.
    Mission,
    /// `subtitle`.
    Subtitle,
    /// `title`.
    Title,
}
/// Whether an empty extraction needs a later resolution step.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Requirement {
    /// An empty result is acceptable.
    Optional,
    /// Record the field as unresolved; do not invent a value.
    Required,
}
/// Which part of a selected element supplies a value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ValueSource {
    /// Read the named attribute without interpreting its value as a URL or HTML.
    Attribute(String),
    /// Read descendant text in document order.
    Text,
}
/// One compiled selector paired with the request it was compiled from.
#[cfg(feature = "scrape")]
#[derive(Clone, Debug)]
struct CompiledRequest {
    request: SelectorRequest,
    selector: Selector,
}
/// Normalized text and the first matching element that supplied it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExtractedValue {
    match_index: usize,
    text: String,
}
/// Selector requests whose CSS compiled before any document was read.
///
/// Construct with [`Extractor::compile`]; extraction then performs no I/O.
#[cfg(feature = "scrape")]
#[derive(Clone, Debug)]
pub struct Extractor {
    compiled: Vec<CompiledRequest>,
}
/// One field's values with their supplied-document origin and selector policy.
///
/// These are unvalidated candidate values, not a complete RAD record. Source
/// identity is supplied by the caller; this type does not certify a fetch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FieldValues {
    origin: String,
    request: SelectorRequest,
    values: Vec<ExtractedValue>,
}
/// Immutable validated field mapping; CSS syntax is validated by the adapter.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectorRequest {
    field: Field,
    requirement: Requirement,
    selector: String,
    source: ValueSource,
}
#[cfg(feature = "scrape")]
impl CompiledRequest {
    fn extract(&self, origin: &str, document: &Html) -> Result<FieldValues, Report> {
        let matches = document.select(&self.selector).map(|element| match &self.request.source {
            | ValueSource::Attribute(name) => element.value().attr(name).map(ToOwned::to_owned),
            | ValueSource::Text => Some(element.text().collect::<String>()),
        });
        let matches = matches.collect::<Vec<_>>();
        self.request.normalize_matches(origin, matches.iter().map(Option::as_deref))
    }
}
impl ExtractedValue {
    /// Zero-based position in the selector's document-ordered element matches.
    pub const fn match_index(&self) -> usize {
        self.match_index
    }
    /// Nonempty text with Unicode whitespace collapsed to single spaces.
    pub fn text(&self) -> &str {
        &self.text
    }
}
#[cfg(feature = "scrape")]
impl Extractor {
    /// Compile every request's CSS before any document is read.
    ///
    /// # Errors
    /// Rejects an empty request list, repeated destination fields, and any
    /// selector that is not valid CSS. Nothing is compiled partially.
    pub fn compile(requests: Vec<SelectorRequest>) -> Result<Self, Report> {
        SelectorRequest::distinct(requests).and_then(|requests| {
            requests
                .into_iter()
                .map(|request| match Selector::parse(&request.selector) {
                    | Ok(selector) => Ok(CompiledRequest { request, selector }),
                    | Err(why) => Err(eyre!("Invalid gather CSS selector for {} — {why}", request.field.path())),
                })
                .collect::<Result<Vec<_>, _>>()
                .map(|compiled| Self { compiled })
        })
    }
    /// Extract every requested field from one supplied HTML document.
    ///
    /// Results follow request order. Malformed markup is parsed with HTML's
    /// error recovery rules; text values concatenate descendant text nodes.
    ///
    /// # Errors
    /// Rejects an empty origin, a document over [`MAX_DOCUMENT_BYTES`], and
    /// multiple distinct values for a scalar field. No partial result is returned.
    pub fn extract(&self, origin: &str, html: &str) -> Result<Vec<FieldValues>, Report> {
        if html.len() > MAX_DOCUMENT_BYTES {
            Err(eyre!("Gather HTML document exceeds {MAX_DOCUMENT_BYTES} bytes"))
        } else {
            let document = Html::parse_document(html);
            self.compiled.iter().map(|compiled| compiled.extract(origin, &document)).collect()
        }
    }
    /// Return the requests in caller order.
    pub fn requests(&self) -> impl Iterator<Item = &SelectorRequest> {
        self.compiled.iter().map(|compiled| &compiled.request)
    }
}
impl core::str::FromStr for Field {
    type Err = Report;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            | "sections.achievement" => Ok(Self::Achievement),
            | "sections.approach" => Ok(Self::Approach),
            | "sections.capabilities" => Ok(Self::Capabilities),
            | "sections.challenge" => Ok(Self::Challenge),
            | "sections.impact" => Ok(Self::Impact),
            | "sections.mission" => Ok(Self::Mission),
            | "subtitle" => Ok(Self::Subtitle),
            | "title" => Ok(Self::Title),
            | _ => Err(eyre!("Unsupported gather extraction field")),
        }
    }
}
impl Field {
    /// Every supported field, in alphabetical order.
    pub const ALL: [Self; 8] = [
        Self::Achievement,
        Self::Approach,
        Self::Capabilities,
        Self::Challenge,
        Self::Impact,
        Self::Mission,
        Self::Subtitle,
        Self::Title,
    ];
    /// Return the schema's scalar or list shape.
    pub const fn cardinality(self) -> Cardinality {
        match self {
            | Self::Achievement | Self::Approach | Self::Capabilities | Self::Impact => Cardinality::Many,
            | Self::Challenge | Self::Mission | Self::Subtitle | Self::Title => Cardinality::One,
        }
    }
    /// Return the canonical RAD field path.
    pub const fn path(self) -> &'static str {
        match self {
            | Self::Achievement => "sections.achievement",
            | Self::Approach => "sections.approach",
            | Self::Capabilities => "sections.capabilities",
            | Self::Challenge => "sections.challenge",
            | Self::Impact => "sections.impact",
            | Self::Mission => "sections.mission",
            | Self::Subtitle => "subtitle",
            | Self::Title => "title",
        }
    }
}
impl FieldValues {
    /// Whether explicit later handling is needed for a missing required field.
    pub fn is_unresolved(&self) -> bool {
        self.request.requirement == Requirement::Required && self.values.is_empty()
    }
    /// Return the caller-supplied document identity.
    pub fn origin(&self) -> &str {
        &self.origin
    }
    /// Return the exact selector, field, and value policy used for these values.
    pub const fn request(&self) -> &SelectorRequest {
        &self.request
    }
    /// Return distinct values in first-occurrence document order.
    pub fn values(&self) -> &[ExtractedValue] {
        &self.values
    }
}
impl SelectorRequest {
    fn distinct(requests: Vec<Self>) -> Result<Vec<Self>, Report> {
        let unique = requests.iter().map(Self::field).collect::<BTreeSet<_>>();
        if requests.is_empty() {
            Err(eyre!("Gather extraction requires at least one selector"))
        } else if unique.len() == requests.len() {
            Ok(requests)
        } else {
            Err(eyre!("Gather selector mappings must have distinct destination fields"))
        }
    }
    /// Return the destination field.
    pub const fn field(&self) -> Field {
        self.field
    }
    /// Normalize text from document-ordered element matches without I/O.
    ///
    /// Supply `None` for a matched element whose requested attribute is absent;
    /// its position still counts for provenance. The HTML adapter owns DOM text
    /// extraction, CSS compilation, and input bounds before calling this method.
    /// Empty values are omitted and duplicates retain the first match's index.
    /// Required missing fields remain unresolved for explicit later handling.
    ///
    /// # Errors
    /// Rejects an empty origin or multiple distinct values for a scalar field.
    /// No partial result is returned on failure.
    pub fn normalize_matches<'a>(&self, origin: &str, matches: impl IntoIterator<Item = Option<&'a str>>) -> Result<FieldValues, Report> {
        if origin.trim().is_empty() {
            Err(eyre!("Gather extraction requires a document origin"))
        } else {
            let (_, values) = matches
                .into_iter()
                .enumerate()
                .fold((BTreeSet::new(), Vec::new()), |(mut seen, mut values), (match_index, value)| {
                    let text = value.unwrap_or_default().collapse_whitespace();
                    if !text.is_empty() && seen.insert(text.clone()) {
                        values.push(ExtractedValue { match_index, text });
                    }
                    (seen, values)
                });
            if self.field.cardinality() == Cardinality::One && values.len() > 1 {
                Err(eyre!("Gather scalar field {} matched multiple distinct values", self.field.path()))
            } else {
                Ok(FieldValues {
                    origin: origin.to_owned(),
                    request: self.clone(),
                    values,
                })
            }
        }
    }
    /// Parse a `FIELD=CSS` mapping, defaulting to optional descendant text.
    ///
    /// # Errors
    /// Rejects missing separators, unsupported fields, empty selectors, and NUL.
    /// The caller must additionally compile CSS before performing any I/O.
    pub fn parse(mapping: &str) -> Result<Self, Report> {
        mapping
            .split_once('=')
            .ok_or_else(|| eyre!("Expected a FIELD=CSS selector mapping"))
            .and_then(|(field, selector)| {
                let selector = selector.trim();
                field.trim().parse().and_then(|field| {
                    if selector.is_empty() || selector.contains('\0') {
                        Err(eyre!("Gather CSS selector must be nonempty and contain no NUL"))
                    } else {
                        Ok(Self {
                            field,
                            requirement: Requirement::Optional,
                            selector: selector.to_owned(),
                            source: ValueSource::Text,
                        })
                    }
                })
            })
    }
    /// Parse mappings in caller order, rejecting duplicate destination fields.
    ///
    /// Use a CSS selector list for multiple matches of one field. This avoids
    /// introducing an implicit precedence rule between separate mappings.
    ///
    /// # Errors
    /// Rejects an empty request, any invalid mapping, or a repeated field.
    pub fn parse_all(mappings: &[impl AsRef<str>]) -> Result<Vec<Self>, Report> {
        mappings
            .iter()
            .map(|mapping| Self::parse(mapping.as_ref()))
            .collect::<Result<Vec<_>, _>>()
            .and_then(Self::distinct)
    }
    /// Return the policy for an empty result.
    pub const fn requirement(&self) -> Requirement {
        self.requirement
    }
    /// Return CSS with only its surrounding whitespace removed.
    pub fn selector(&self) -> &str {
        &self.selector
    }
    /// Return the selected value source.
    pub const fn source(&self) -> &ValueSource {
        &self.source
    }
    /// Select an HTML attribute; preserve CSS independently.
    ///
    /// # Errors
    /// Rejects empty names, whitespace, controls, and HTML attribute delimiters.
    pub fn with_attribute(self, attribute: &str) -> Result<Self, Report> {
        if attribute.is_empty()
            || attribute
                .chars()
                .any(|character| character.is_whitespace() || character.is_control() || matches!(character, '"' | '\'' | '>' | '/' | '=' | '<'))
        {
            Err(eyre!("Invalid gather extraction attribute name"))
        } else {
            Ok(Self {
                source: ValueSource::Attribute(attribute.to_ascii_lowercase()),
                ..self
            })
        }
    }
    /// Set the missing-value policy without changing the mapping.
    pub fn with_requirement(self, requirement: Requirement) -> Self {
        Self { requirement, ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_attribute_and_required_options_preserve_css() {
        let request = SelectorRequest::parse("title=meta[name='citation_title']")
            .unwrap()
            .with_attribute("CONTENT")
            .unwrap()
            .with_requirement(Requirement::Required);
        assert_eq!(request.source(), &ValueSource::Attribute("content".to_owned()));
        assert_eq!(request.requirement(), Requirement::Required);
        assert_eq!(request.selector(), "meta[name='citation_title']");
        for attribute in ["", "a b", "a\nb", "a=b", "a/b", "a>b", "a<b", "a\"b", "a'b", "\0"] {
            assert!(request.clone().with_attribute(attribute).is_err(), "{attribute:?}");
        }
    }
    #[test]
    fn test_field_shapes_and_round_trip() {
        for field in Field::ALL {
            assert_eq!(field.path().parse::<Field>().unwrap(), field);
            let expected = if matches!(field, Field::Challenge | Field::Mission | Field::Subtitle | Field::Title) {
                Cardinality::One
            } else {
                Cardinality::Many
            };
            assert_eq!(field.cardinality(), expected);
        }
    }
    #[test]
    fn test_invalid_mapping_is_rejected() {
        for mapping in ["", "title", "=h1", "unknown=h1", "meta.archive=h1", "title=", "title= \n", "title=h\0"] {
            assert!(SelectorRequest::parse(mapping).is_err(), "{mapping:?}");
        }
    }
    #[test]
    fn test_mapping_preserves_css_operators_and_whitespace() {
        for selector in ["a[href='x=y']", "p:nth-child(2)", "h1, h2", "[data-name='a  b']", "#résumé", "div > p"] {
            let request = SelectorRequest::parse(&format!(" title = {selector} \n")).unwrap();
            assert_eq!(request.field(), Field::Title);
            assert_eq!(request.selector(), selector);
            assert_eq!(request.source(), &ValueSource::Text);
            assert_eq!(request.requirement(), Requirement::Optional);
        }
    }
    #[test]
    fn test_normalization_preserves_first_match_provenance() {
        let request = SelectorRequest::parse("sections.approach=li").unwrap();
        let values = request
            .normalize_matches(
                "fixture.html",
                [
                    None,
                    Some("  β\u{a0}test \n value "),
                    Some("β test value"),
                    Some(" \t"),
                    Some("Alpha"),
                    Some("alpha"),
                ],
            )
            .unwrap();
        assert_eq!(values.origin(), "fixture.html");
        assert_eq!(values.request(), &request);
        assert_eq!(
            values
                .values()
                .iter()
                .map(|value| (value.match_index(), value.text()))
                .collect::<Vec<_>>(),
            [(1, "β test value"), (4, "Alpha"), (5, "alpha")]
        );
        assert!(!values.is_unresolved());
    }
    #[test]
    fn test_normalization_rejects_ambiguous_scalars_and_empty_origin() {
        let request = SelectorRequest::parse("title=h1").unwrap();
        assert!(request.normalize_matches("fixture.html", [Some("First"), Some("Second")]).is_err());
        assert!(request.normalize_matches(" \t", [Some("Title")]).is_err());
        let values = request.normalize_matches("fixture.html", [Some("Title"), Some(" Title ")]).unwrap();
        assert_eq!(values.values().len(), 1);
        assert_eq!(values.values().first().unwrap().match_index(), 0);
    }
    #[test]
    fn test_normalization_tracks_required_missing_values() {
        let optional = SelectorRequest::parse("title=h1").unwrap();
        assert!(!optional.normalize_matches("fixture.html", []).unwrap().is_unresolved());
        let required = optional.with_requirement(Requirement::Required);
        for matches in [vec![], vec![None], vec![Some(" \n")]] {
            let values = required.normalize_matches("fixture.html", matches).unwrap();
            assert!(values.is_unresolved());
            assert!(values.values().is_empty());
        }
        assert!(!required.normalize_matches("fixture.html", [Some("Found")]).unwrap().is_unresolved());
    }
    #[test]
    fn test_request_order_and_duplicate_fields() {
        let requests = SelectorRequest::parse_all(&["subtitle=p", "title=h1"]).unwrap();
        assert_eq!(
            requests.iter().map(SelectorRequest::field).collect::<Vec<_>>(),
            [Field::Subtitle, Field::Title]
        );
        assert!(SelectorRequest::parse_all(&["title=h1", " title =h2"]).is_err());
        assert!(SelectorRequest::parse_all(&[] as &[&str]).is_err());
    }
}
