//! Portable, deterministic validation for ACORN schema values.
//!
//! The [`Validate`] derive collects every independent failure in declaration
//! order and records paths such as `outputs[2].title`. Rules do not normalize
//! input or perform filesystem, clock, or network access, except that `year`
//! rejects future years when the `std` feature supplies a clock.
//!
//! [`Validate`](trait@Validate#built-in-validators) lists every built-in validator and [combinator](trait@Validate#combinators).
//! [`rules`] has most of them as functions.
//!
//! # Whole-value schema rules
//!
//! A `schema(...)` or whole-value `async(...)` validator returns
//! [`Result<(), ValidationReport>`](ValidationReport) so it can report several
//! ordered issues, each at its own sub-path. The generated call always forwards
//! a context as a second argument: `#function(self, &__context)`. Supply a typed
//! context with `context = "expr"` (default `&()`), remap every returned issue's
//! code and message with `code = "..."` / `message = "..."`, and conditionally
//! skip the whole check with `if = "bool_expression"`. Build reports
//! immutably with [`IntoValidationReport::into_report`], [`ValidationReport::merge`],
//! and [`report_of`]:
//!
//! ```
//! # mod validation { pub use acorn_schema::validation::*; }
//! # mod schema { pub use acorn_schema::*; }
//! use acorn_core::validation::ValidationError;
//! use acorn_schema::validation::{report_of, IntoValidationReport, Validate, ValidationReport};
//! use serde::Serialize;
//!
//! #[derive(Clone, Copy, Serialize)]
//! struct Context;
//!
//! #[derive(Serialize, Validate)]
//! #[validate(
//!     schema(
//!         function = "check_identity",
//!         context = "self.ctx",
//!         if = "self.enabled",
//!         code = "identity",
//!         skip_on_field_errors = false,
//!     )
//! )]
//! struct Member {
//!     enabled: bool,
//!     ctx: Context,
//!     #[validate(length(min = 1))]
//!     id: String,
//!     name: String,
//! }
//! fn validate_id(value: &Member, _ctx: &Context) -> Result<(), ValidationReport> {
//!     (!value.id.is_empty())
//!         .then_some(())
//!         .ok_or_else(|| ValidationError::new("id"))
//!         .map_err(|error| error.into_report("id"))
//! }
//! fn validate_name(value: &Member) -> Result<(), ValidationReport> {
//!     (!value.name.is_empty())
//!         .then_some(())
//!         .ok_or_else(|| ValidationError::new("name"))
//!         .map_err(|error| error.into_report("name"))
//! }
//! fn check_identity(value: &Member, ctx: &Context) -> Result<(), ValidationReport> {
//!     ValidationReport::default()
//!         .merge("", report_of(validate_id(value, ctx)))
//!         .merge("", report_of(validate_name(value)))
//!         .finish()
//! }
//! fn main() {
//!     let active = Member { enabled: true, ctx: Context, id: String::new(), name: "A".into() };
//!     assert!(active.validate().is_err());
//!     let skipped = Member { enabled: false, ctx: Context, id: "id-1".into(), name: "A".into() };
//!     assert!(skipped.validate().is_ok());
//! }
//! ```
//!
//! # Examples
//! Combine scalar, optional, collection, and negated validation:
//!
//! ```
//! # mod validation { pub use acorn_schema::validation::*; }
//! # mod schema { pub use acorn_schema::*; }
//! use acorn_core::validation::ValidationError;
//! use acorn_schema::validation::Validate;
//! use serde::Serialize;
//!
//! fn known_channel(value: &str) -> Result<(), ValidationError> {
//!     matches!(value, "web" | "email")
//!         .then_some(())
//!         .ok_or_else(|| ValidationError::new("channel"))
//! }
//! #[derive(Serialize, Validate)]
//! struct Contact {
//!     #[validate(nonempty, length(max = 80))]
//!     name: String,
//!     #[validate(required)]
//!     address: Option<String>,
//!     #[validate(or(email, url))]
//!     destination: String,
//!     #[validate(each(email))]
//!     emails: Vec<String>,
//!     #[validate(not(url), custom(function = "known_channel"))]
//!     channel: String,
//! }
//! fn main() {
//!     let value = Contact {
//!         name: "ACORN".into(),
//!         address: Some("research@example.org".into()),
//!         destination: "https://example.org/contact".into(),
//!         emails: vec!["research@example.org".into()],
//!         channel: "email".into(),
//!     };
//!     assert!(value.validate().is_ok());
//! }
//! ```
//!
//! Whole-value and nested rules compose without losing paths:
//!
//! ```
//! # mod validation { pub use acorn_schema::validation::*; }
//! # mod schema { pub use acorn_schema::*; }
//! use acorn_core::validation::ValidationError;
//! use acorn_schema::validation::{IntoValidationReport, Validate, ValidationReport};
//! use serde::Serialize;
//!
//! #[derive(Serialize, Validate)]
//! struct Child {
//!     #[validate(range(min = 1, max = 10))]
//!     score: u8,
//! }
//! fn has_children(value: &Parent, _context: &()) -> Result<(), ValidationReport> {
//!     (!value.children.is_empty())
//!         .then_some(())
//!         .ok_or_else(|| ValidationError::new("children"))
//!         .map_err(|error| error.into_report(""))
//! }
//! #[derive(Serialize, Validate)]
//! #[validate(schema(function = "has_children"))]
//! struct Parent {
//!     #[validate(nested)]
//!     children: Vec<Child>,
//! }
//! fn main() {
//!     assert!(Parent { children: vec![Child { score: 5 }] }.validate().is_ok());
//! }
//! ```
use crate::OneOrMany;
use acorn_core::options::{SyncConfig, SyncInner, TargetConfig};
use acorn_core::prelude::alloc::{format, vec, Box, String, ToString, Vec};
use acorn_core::util::Checksum;
use acorn_core::validation::ValidationError;
pub use acorn_macros::Validate;
use alloc::borrow::{Cow, ToOwned};
use alloc::collections::{BTreeMap, BTreeSet};
use core::fmt;
use core::future;
use core::slice::Iter;
pub use custom::{
    format_phone_number, format_timestamp, has_at_least_one_truthy, has_image_extension, is_gnd, is_identifier, is_iso_639_1_language_code,
    is_iso_639_3_language_code, is_iso_639_language_code, is_iso_date_or_rfc3339_timestamp, is_license, is_partial_date, is_polygon,
    is_programming_language, IntegerOrString, MonthValue, NumberOrString, PostalCode, YearValue,
};
pub(crate) use custom::{
    validate_affiliation_identifier, validate_agent_identifier, validate_funder_identifier, validate_funding_reference_identifier, validate_license,
    validate_name_identifier, validate_output_funding_identifier, validate_person_or_org_identifier, validate_publisher_identifier,
    validate_related_identifier, validate_related_item_identifier,
};
use serde::{Deserialize, Serialize};

mod custom;
/// Built-in scalar validation rules used by the derive macro.
pub mod rules {
    use super::{Each, ValidationError};
    use crate::geonames::{CodeFormat, GeonamesParser};
    use crate::pid::{Patent, PersistentIdentifierConvert};
    use crate::util::constants::{RE_FAKE_PHONE, RE_PHONE, RE_UNIX_EPOCH};
    use crate::util::Constant;
    use acorn_core::big_o::Expression;
    use acorn_core::prelude::alloc::{format, ToString, Vec};
    use acorn_core::util::SemanticVersion;
    pub use acorn_core::validation::digest;
    use alloc::collections::BTreeSet;
    use convert_case::{Case, Casing};
    use core::borrow::Borrow;
    use core::fmt;
    use core::net::{IpAddr, Ipv4Addr, Ipv6Addr};
    use core::ops::{Bound, RangeBounds};
    use core::str::FromStr;
    use fluent_uri::UriRef;
    use idna::domain_to_ascii;
    #[cfg(feature = "std")]
    use jiff::tz::TimeZone;
    use jiff::{civil::Date, fmt::temporal::Pieces, Timestamp};
    use serde::Serialize;

    /// Validate an angle in degrees, at most one full turn in either direction.
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::angle(-90.0).is_ok());
    /// assert!(rules::angle(360.5).is_err());
    /// ```
    pub fn angle(value: impl ToString) -> Result<(), ValidationError> {
        value
            .to_string()
            .parse::<f64>()
            .ok()
            .filter(|value| (-360.0..=360.0).contains(value))
            .map(|_| ())
            .ok_or_else(|| ValidationError::new("angle").with_message("Provide valid angle in degrees (-360 to 360)"))
    }
    /// Validate an ARK identifier with ACORN's canonical parser.
    pub fn ark(value: &str) -> Result<(), ValidationError> {
        identifier(value.is_ark(), "ARK")
    }
    /// Validate an arXiv identifier with ACORN's canonical parser.
    pub fn arxiv(value: &str) -> Result<(), ValidationError> {
        identifier(value.is_arxiv(), "arXiv")
    }
    /// Validate Big-O notation with the parser used by [`acorn_macros::bigo`].
    pub fn bigo(value: &str) -> Result<(), ValidationError> {
        Expression::parse(value).map(|_| ()).map_err(|error| {
            let mut issue = ValidationError::new("bigo").with_message(format!("Invalid Big-O expression: {error}"));
            issue.add_param("offset".into(), &error.offset());
            issue
        })
    }
    /// Validate camelCase text.
    pub fn camelcase(value: &str) -> Result<(), ValidationError> {
        let valid = value.to_case(Case::Camel);
        valid
            .eq(value)
            .then_some(())
            .ok_or_else(|| ValidationError::new("camelcase").with_message(format!("Provide ID in camelCase format (e.g., {valid})")))
    }
    /// Validate a commit hash containing 7-64 hexadecimal characters.
    pub fn commit(value: &str) -> Result<(), ValidationError> {
        ((7..=64).contains(&value.len()) && value.chars().all(|character| character.is_ascii_hexdigit()))
            .then_some(())
            .ok_or_else(|| ValidationError::new("commit").with_message("Provide valid commit hash (7-64 hexadecimal characters)"))
    }
    /// Validate an ISO 3166-1 alpha-2 country code.
    pub fn country(value: impl ToString) -> Result<(), ValidationError> {
        let value = value.to_string();
        (value.len() == 2 && Constant::country_codes(CodeFormat::Alpha2).contains(&value.to_lowercase()))
            .then_some(())
            .ok_or_else(|| ValidationError::new("country").with_message("Provide valid ISO 3166-1 alpha-2 country code"))
    }
    /// Validate an ACORN-supported ISO 8601 calendar date
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::date("2024-02-29").is_ok());
    /// assert!(rules::date("2025-01-01").is_ok());
    /// assert!(rules::date("2026-02-29").is_err());
    /// assert!(rules::date("1949-12-31").is_err());
    /// ```
    pub fn date(value: &str) -> Result<(), ValidationError> {
        date_only(value).map_err(|_| ValidationError::new("date").with_message("Provide valid ISO 8601 date (e.g., YYYY-MM-DD)"))
    }
    /// Validate a strict `YYYY-MM-DD` calendar date from 1950 through 2029.
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::date_only("2024-02-29").is_ok());
    /// assert!(rules::date_only("2026-02-29").is_err());
    /// ```
    pub fn date_only(value: &str) -> Result<(), ValidationError> {
        let valid_shape = value.len() == 10
            && value
                .bytes()
                .enumerate()
                .all(|(index, byte)| if matches!(index, 4 | 7) { byte == b'-' } else { byte.is_ascii_digit() });
        let valid_year = value
            .get(0..4)
            .and_then(|year| year.parse::<u16>().ok())
            .is_some_and(|year| (1950..=2029).contains(&year));
        (valid_shape && valid_year && value.parse::<Date>().is_ok())
            .then_some(())
            .ok_or_else(|| ValidationError::new("date_only").with_message("Provide a valid calendar date in YYYY-MM-DD format"))
    }
    /// Validate a DOI with ACORN's canonical parser.
    pub fn doi(value: &str) -> Result<(), ValidationError> {
        identifier(value.is_doi(), "DOI")
    }
    /// Validate an email address using the established ACORN-compatible shape
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::email("research@example.org").is_ok());
    /// assert!(rules::email("not an email").is_err());
    /// ```
    pub fn email(value: &str) -> Result<(), ValidationError> {
        let valid_user = |user: &str| {
            !user.is_empty()
                && user.chars().count() <= 64
                && user
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || ".!#$%&'*+/=?^_`{|}~-".contains(character))
        };
        let valid_ascii_domain = |domain: &str| {
            if let Some(literal) = domain.strip_prefix('[').and_then(|value| value.strip_suffix(']')) {
                return IpAddr::from_str(literal).is_ok();
            }
            !domain.is_empty()
                && domain.split('.').all(|label| {
                    !label.is_empty()
                        && label.len() <= 63
                        && label.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
                        && label.as_bytes().last().is_some_and(u8::is_ascii_alphanumeric)
                        && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                })
        };
        let valid = value.rsplit_once('@').is_some_and(|(user, domain)| {
            valid_user(user)
                && domain.chars().count() <= 255
                && (valid_ascii_domain(domain) || domain_to_ascii(domain).is_ok_and(|domain| valid_ascii_domain(&domain)))
        });
        valid.then_some(()).ok_or_else(|| ValidationError::new("email"))
    }
    /// Validate a Handle identifier with ACORN's canonical parser.
    pub fn handle(value: &str) -> Result<(), ValidationError> {
        identifier(value.is_handle(), "Handle")
    }
    fn identifier(value: bool, code: &'static str) -> Result<(), ValidationError> {
        value
            .then_some(())
            .ok_or_else(|| ValidationError::new(code).with_message(format!("Provide valid {code} value")))
    }
    /// Validate an IPv4 address
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::ipv4("192.168.1.1").is_ok());
    /// assert!(rules::ipv4("256.1.1.1").is_err());
    /// ```
    pub fn ipv4(value: &str) -> Result<(), ValidationError> {
        value
            .parse::<Ipv4Addr>()
            .map(|_| ())
            .map_err(|_| ValidationError::new("ipv4").with_message("Provide valid IPv4 address"))
    }
    /// Validate an IPv6 address
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::ipv6("2001:db8::1").is_ok());
    /// assert!(rules::ipv6("192.168.1.1").is_err());
    /// ```
    pub fn ipv6(value: &str) -> Result<(), ValidationError> {
        value
            .parse::<Ipv6Addr>()
            .map(|_| ())
            .map_err(|_| ValidationError::new("ipv6").with_message("Provide valid IPv6 address"))
    }
    /// Validate an ISBN with ACORN's canonical parser.
    pub fn isbn(value: &str) -> Result<(), ValidationError> {
        identifier(value.is_isbn(), "ISBN")
    }
    /// Validate an ISNI with ACORN's canonical parser.
    pub fn isni(value: &str) -> Result<(), ValidationError> {
        identifier(value.is_isni(), "ISNI")
    }
    /// Validate serialized JSON.
    pub fn json(value: impl AsRef<str>) -> Result<(), ValidationError> {
        serde_json::from_str::<serde_json::Value>(value.as_ref())
            .map(|_| ())
            .map_err(|_| ValidationError::new("json").with_message("Provide valid JSON"))
    }
    /// Validate non-empty ASCII kebab-case text without leading, trailing, or repeated hyphens.
    ///
    /// Accepted values can be minted into an RFC 8141 URN namespace-specific string.
    pub fn kebabcase(value: &str) -> Result<(), ValidationError> {
        let valid = value.to_case(Case::Kebab);
        let malformed_hyphens = value.starts_with('-') || value.ends_with('-') || value.contains("--");
        let mintable = !value.is_empty() && value.is_ascii() && !malformed_hyphens;
        let suggestion_usable = !valid.is_empty() && valid.is_ascii();
        let example = if suggestion_usable {
            valid.clone()
        } else {
            "my-research-project".to_string()
        };
        (mintable && valid.eq(value))
            .then_some(())
            .ok_or_else(|| ValidationError::new("kebabcase").with_message(format!("Provide ID in kebab-case format (e.g., {example})")))
    }
    /// Validate a latitude from -90 through 90.
    pub fn latitude(value: impl ToString) -> Result<(), ValidationError> {
        value
            .to_string()
            .parse::<f64>()
            .ok()
            .filter(|value| (-90.0..=90.0).contains(value))
            .map(|_| ())
            .ok_or_else(|| ValidationError::new("latitude").with_message("Provide valid latitude (-90 to 90)"))
    }
    /// Validate a longitude from -180 through 180.
    pub fn longitude(value: impl ToString) -> Result<(), ValidationError> {
        value
            .to_string()
            .parse::<f64>()
            .ok()
            .filter(|value| (-180.0..=180.0).contains(value))
            .map(|_| ())
            .ok_or_else(|| ValidationError::new("longitude").with_message("Provide valid longitude (-180 to 180)"))
    }
    /// Validate text containing at least one non-whitespace Unicode scalar
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::nonempty(" ACORN ").is_ok());
    /// assert!(rules::nonempty("\u{2003}\n").is_err());
    /// ```
    pub fn nonempty(value: &str) -> Result<(), ValidationError> {
        value
            .chars()
            .any(|character| !character.is_whitespace())
            .then_some(())
            .ok_or_else(|| ValidationError::new("nonempty").with_message("Provide text containing a non-whitespace character"))
    }
    /// Validate numeric-like text containing only number syntax characters.
    pub fn numeric(value: &str) -> Result<(), ValidationError> {
        (value.chars().any(|character| character.is_ascii_digit())
            && value
                .chars()
                .all(|character| character.is_ascii_digit() || matches!(character, '+' | '-' | '.' | 'E' | 'e')))
        .then_some(())
        .ok_or_else(|| ValidationError::new("numeric").with_message("Provide numeric text"))
    }
    /// Validate an ORCID with ACORN's canonical parser.
    pub fn orcid(value: &str) -> Result<(), ValidationError> {
        identifier(value.is_orcid(), "ORCiD")
    }
    /// Parse a complete RFC 3339 timestamp with an explicit UTC offset.
    pub fn parse_timestamp(value: &str) -> Result<Timestamp, ValidationError> {
        let bytes = value.as_bytes();
        let numeric_offset = bytes.len().checked_sub(6).and_then(|start| bytes.get(start..)).is_some_and(|offset| {
            offset.len() == 6
                && matches!(offset.first(), Some(b'+' | b'-'))
                && offset
                    .iter()
                    .skip(1)
                    .enumerate()
                    .all(|(index, byte)| if index == 2 { *byte == b':' } else { byte.is_ascii_digit() })
        });
        Pieces::parse(value)
            .ok()
            .filter(|parts| parts.time().is_some() && parts.time_zone_annotation().is_none() && (value.ends_with('Z') || numeric_offset))
            .ok_or_else(|| ValidationError::new("timestamp").with_message("Provide a complete RFC 3339 timestamp with an explicit UTC offset"))
            .and_then(|_| {
                value
                    .parse::<Timestamp>()
                    .map_err(|_| ValidationError::new("timestamp").with_message("Provide a complete RFC 3339 timestamp with an explicit UTC offset"))
            })
    }
    /// Validate a patent identifier with ACORN's canonical parser.
    pub fn patent(value: &str) -> Result<(), ValidationError> {
        Patent::is_valid(value)
            .then_some(())
            .ok_or_else(|| ValidationError::new("patent").with_message("Provide valid patent identifier"))
    }
    /// Validate a phone number while rejecting known placeholder values.
    pub fn phone(value: &str) -> Result<(), ValidationError> {
        match (RE_PHONE.is_match(value).unwrap_or(false), RE_FAKE_PHONE.is_match(value).unwrap_or(false)) {
            | (true, false) => Ok(()),
            | (_, true) => Err(ValidationError::new("phone").with_message("Provide real phone number, not a placeholder")),
            | _ => Err(ValidationError::new("phone").with_message("Provide valid phone number")),
        }
    }
    /// Validate a RAiD identifier with ACORN's canonical parser.
    pub fn raid(value: &str) -> Result<(), ValidationError> {
        identifier(value.is_raid(), "RAiD")
    }
    /// Validate a value, a count or a size that must be in `bounds`, which is any Rust range.
    ///
    /// A value that cannot be compared with the bounds, such as NaN, is never in range.
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    /// use core::ops::Bound;
    ///
    /// assert!(rules::range(&"ACORN".len(), &(1..=80)).is_ok());
    /// assert!(rules::range(&f64::NAN, &(0.0..)).is_err());
    /// let error = rules::range(&0.0, &(Bound::Excluded(0.0), Bound::Included(1.0))).unwrap_err();
    /// assert_eq!(error.to_string(), "Provide a value greater than 0 and at most 1");
    /// ```
    pub fn range<T>(value: &T, bounds: &impl RangeBounds<T>) -> Result<(), ValidationError>
    where
        T: fmt::Display + PartialOrd + Serialize,
    {
        bounds.contains(value).then_some(()).ok_or_else(|| {
            let (start, end) = (bounds.start_bound(), bounds.end_bound());
            let lower = match start {
                | Bound::Excluded(min) => Some((format!("greater than {min}"), "exclusive_min", min)),
                | Bound::Included(min) => Some((format!("at least {min}"), "min", min)),
                | Bound::Unbounded => None,
            };
            let upper = match end {
                | Bound::Excluded(max) => Some((format!("less than {max}"), "exclusive_max", max)),
                | Bound::Included(max) => Some((format!("at most {max}"), "max", max)),
                | Bound::Unbounded => None,
            };
            let sides = lower.iter().chain(&upper).map(|(text, _, _)| text.as_str()).collect::<Vec<_>>();
            let message = match (start, end) {
                | (Bound::Included(min), Bound::Included(max)) => format!("Provide a value from {min} through {max}"),
                | _ => format!("Provide a value {}", sides.join(" and ")),
            };
            let error = ValidationError::new("range").with_message(message);
            lower.into_iter().chain(upper).fold(error, |mut error, (_, name, limit)| {
                error.add_param(name.into(), limit);
                error
            })
        })
    }
    /// Validate a ROR identifier with ACORN's canonical parser.
    pub fn ror(value: &str) -> Result<(), ValidationError> {
        identifier(value.is_ror(), "ROR")
    }
    /// Validate an RRID with ACORN's canonical parser.
    pub fn rrid(value: &str) -> Result<(), ValidationError> {
        identifier(value.is_rrid(), "RRID")
    }
    /// Validate snake_case text.
    pub fn snake_case(value: &str) -> Result<(), ValidationError> {
        let valid = value.to_case(Case::Snake);
        valid
            .eq(value)
            .then_some(())
            .ok_or_else(|| ValidationError::new("snake_case").with_message(format!("Provide ID in snake_case format (e.g., {valid})")))
    }
    /// Validate a two-letter US state or Canadian province abbreviation.
    pub fn state(value: impl ToString) -> Result<(), ValidationError> {
        let value = value.to_string();
        (value.len() == 2 && value.chars().all(|character| character.is_ascii_alphabetic()))
            .then_some(())
            .ok_or_else(|| ValidationError::new("state").with_message("Provide valid US state or Canadian province abbreviation (e.g., CA, NY, ON)"))
    }
    /// Validate an SWHID with ACORN's canonical parser.
    pub fn swhid(value: &str) -> Result<(), ValidationError> {
        identifier(value.is_swhid(), "SWHID")
    }
    /// Validate a complete RFC 3339 timestamp with an explicit UTC offset
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::timestamp("2026-08-29T12:30:00Z").is_ok());
    /// assert!(rules::timestamp("2026-08-29").is_err());
    /// ```
    pub fn timestamp(value: impl ToString) -> Result<(), ValidationError> {
        parse_timestamp(&value.to_string()).map(|_| ())
    }
    /// Validate that `key` returns something else for every item of a collection.
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::unique(&["a", "b"], |item| item).is_ok());
    /// assert!(rules::unique(&["a", "ab"], |item| item.chars().next()).is_err());
    /// ```
    pub fn unique<'a, C, K>(items: &'a C, key: impl Fn(&'a C::Item) -> K) -> Result<(), ValidationError>
    where
        C: Each + ?Sized,
        K: Ord,
    {
        unique_some(items, |item| Some(key(item)))
    }
    /// Validate that `key` returns something else for every item that has a key. Items without one may repeat.
    ///
    /// The error names the position of the first item that repeats an earlier key.
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::unique_some(&[Some(1), None, None], |item| *item).is_ok());
    /// let error = rules::unique_some(&[Some(1), None, Some(1)], |item| *item).unwrap_err();
    /// assert_eq!(error.to_string(), "Provide items that differ from each other; item 3 repeats an earlier one");
    /// ```
    pub fn unique_some<'a, C, K>(items: &'a C, key: impl Fn(&'a C::Item) -> Option<K>) -> Result<(), ValidationError>
    where
        C: Each + ?Sized,
        K: Ord,
    {
        let mut seen = BTreeSet::new();
        let repeated = items.each_iter().position(|item| key(item).is_some_and(|key| !seen.insert(key)));
        repeated.map_or(Ok(()), |index| {
            let position = index.saturating_add(1);
            let message = format!("Provide items that differ from each other; item {position} repeats an earlier one");
            let mut error = ValidationError::new("unique").with_message(message);
            error.add_param("position".into(), &position);
            Err(error)
        })
    }
    /// Validate a ten-digit Unix epoch timestamp.
    pub fn unix_epoch(value: impl Borrow<usize>) -> Result<(), ValidationError> {
        RE_UNIX_EPOCH
            .is_match(&value.borrow().to_string())
            .is_ok_and(core::convert::identity)
            .then_some(())
            .ok_or_else(|| ValidationError::new("epoch").with_message("Provide valid Unix epoch timestamp"))
    }
    /// Validate an absolute HTTP(S) URI with a non-empty authority.
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::uri("https://example.org/research").is_ok());
    /// assert!(rules::uri("urn:example:research").is_err());
    /// ```
    pub fn uri(value: &str) -> Result<(), ValidationError> {
        UriRef::parse(value)
            .ok()
            .filter(|uri| {
                let is_http = uri
                    .scheme()
                    .is_some_and(|scheme| scheme.as_str().eq_ignore_ascii_case("http") || scheme.as_str().eq_ignore_ascii_case("https"));
                let has_host = uri.authority().is_some_and(|authority| !authority.host().is_empty());
                is_http && has_host
            })
            .map(|_| ())
            .ok_or_else(|| ValidationError::new("uri").with_message("Provide an absolute HTTP or HTTPS URI"))
    }
    /// Validate a generic RFC 8141 URN with ACORN's canonical parser.
    ///
    /// This checks syntax only, not namespace registration, assignment, existence, or resolution.
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::urn("urn:example:research").is_ok());
    /// assert!(rules::urn("https://example.org/research").is_err());
    /// ```
    pub fn urn(value: &str) -> Result<(), ValidationError> {
        identifier(value.is_urn(), "URN")
    }
    /// Validate an absolute URL
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::url("https://example.org/research").is_ok());
    /// assert!(rules::url("relative/path").is_err());
    /// ```
    pub fn url(value: &str) -> Result<(), ValidationError> {
        UriRef::parse(value)
            .ok()
            .filter(|uri| uri.scheme().is_some())
            .map(|_| ())
            .ok_or_else(|| ValidationError::new("url"))
    }
    /// Validate a hyphenated UUID value.
    pub fn uuid(value: &str) -> Result<(), ValidationError> {
        let bytes = value.as_bytes();
        (bytes.len() == 36
            && [8, 13, 18, 23].into_iter().all(|index| bytes.get(index) == Some(&b'-'))
            && bytes
                .iter()
                .enumerate()
                .all(|(index, byte)| [8, 13, 18, 23].contains(&index) || byte.is_ascii_hexdigit()))
        .then_some(())
        .ok_or_else(|| ValidationError::new("uuid").with_message("Provide a valid hyphenated UUID"))
    }
    /// Validate ACORN's exact abbreviated semantic-version syntax
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::version("1.2.3").is_ok());
    /// assert!(rules::version("v1.2.3").is_err());
    /// ```
    pub fn version(value: &str) -> Result<(), ValidationError> {
        SemanticVersion::parse_exact(value)
            .map(|_| ())
            .map_err(|_| ValidationError::new("version").with_message("Provide valid semantic version"))
    }
    /// Validate a four-digit year that is not in the future when a clock is available.
    /// ### Examples
    /// ```
    /// use acorn_schema::validation::rules;
    ///
    /// assert!(rules::year(2020).is_ok());
    /// assert!(rules::year("20").is_err());
    /// ```
    pub fn year(value: impl ToString) -> Result<(), ValidationError> {
        let value = value.to_string();
        let parsed = (value.len() == 4)
            .then(|| value.parse::<i16>().ok())
            .flatten()
            .and_then(|year| Date::new(year, 1, 1).ok())
            .map(|date| i32::from(date.year()));
        #[cfg(feature = "std")]
        let valid = parsed.is_some_and(|year| year <= i32::from(Timestamp::now().to_zoned(TimeZone::UTC).year()));
        #[cfg(not(feature = "std"))]
        let valid = parsed.is_some();
        valid
            .then_some(())
            .ok_or_else(|| ValidationError::new("year").with_message("Provide valid ISO 8601 year (e.g., YYYY)"))
    }
    /// Validate text that can be encoded as a ZON string.
    pub fn zon(value: &str) -> Result<(), ValidationError> {
        value
            .chars()
            .find(|character| character.is_control() && !matches!(character, '\n' | '\r' | '\t'))
            .map_or(Ok(()), |character| {
                Err(ValidationError::new("zon").with_message(format!("ZON cannot encode control character U+{:04X}", u32::from(character))))
            })
    }
}
/// Collection abstraction used by `#[validate(each(...))]`.
pub trait Each {
    /// Item validated at each collection index.
    type Item;
    /// Iterator over collection items.
    type Iter<'a>: Iterator<Item = &'a Self::Item>
    where
        Self: 'a;
    /// Iterate over collection items in input order.
    fn each_iter(&self) -> Self::Iter<'_>;
}
/// Convert a core scalar validation error into a schema validation report.
pub trait IntoValidationReport {
    /// Convert a single scalar failure into a one-issue report at `path`.
    fn into_report(self, path: impl Into<String>) -> ValidationReport;
}
/// Value that `#[validate(length(...))]` can measure.
///
/// Implement it for a type of your own to use the rule on fields of that type.
///
/// ```
/// use acorn_schema::validation::Length;
///
/// assert_eq!("Zürich".length(), 6);
/// assert_eq!(vec!["Zürich"].length(), 1);
/// ```
pub trait Length {
    /// Number of characters in a text, or of items in a collection.
    fn length(&self) -> usize;
}
/// Value whose empty representation can skip an `optional(rule)` validation.
pub trait Optional {
    /// Return whether validation should treat this value as absent.
    fn is_absent(&self) -> bool;
}
/// Validate a value and return every issue in deterministic declaration order.
///
/// Derive it and put rules in `#[validate(...)]` attributes. Several rules can share one attribute, and rules on an `Option`
/// field apply only when it holds a value.
///
/// ```
/// # mod validation { pub use acorn_schema::validation::*; }
/// # mod schema { pub use acorn_schema::*; }
/// use acorn_schema::validation::Validate;
/// use serde::Serialize;
///
/// #[derive(Serialize, Validate)]
/// struct Camera {
///     #[validate(angle)]
///     heading: f64,
///     #[validate(range(exclusive_min = 0.0, max = 1e9))]
///     height: f64,
///     #[validate(unique, length(max = 8), each(length(min = 1, max = 20)))]
///     labels: Vec<String>,
/// }
/// fn main() {
///     let camera = Camera { heading: 90.0, height: 0.0, labels: vec!["lab".into(), "lab".into()] };
///     let report = camera.validate().unwrap_err();
///     assert_eq!(report.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>(), ["height", "labels"]);
/// }
/// ```
///
/// # Built-in validators
///
/// `code = "..."` and `message = "..."` override the error of any of them, as in `email(message = "Provide a work address")`.
///
/// ## Sizes and values
///
/// | Attribute | Accepts |
/// |---|---|
/// | [`angle`](rules::angle) | Angle in degrees from -360 through 360. |
/// | `contains(pattern = ...)` | Text or collection that contains the pattern. |
/// | [`latitude`](rules::latitude) | Latitude in degrees from -90 through 90. |
/// | [`length(min = ..., max = ..., equal = ...)`](Length) | Text with that many characters, or collection with that many items. |
/// | `length(..., unit = "bytes")` | Text with that many bytes. |
/// | `length(..., unit = "json")` | Any value with that many bytes when it is serialized as JSON. |
/// | [`longitude`](rules::longitude) | Longitude in degrees from -180 through 180. |
/// | [`nonempty`](rules::nonempty) | Text that is not blank. |
/// | [`range(min = ..., max = ...)`](rules::range) | Ordered value within the bounds, one of which can be left out. A value that cannot be compared, such as NaN, is never in range. |
/// | [`range(exclusive_min = ..., exclusive_max = ...)`](rules::range) | The same without the bounds themselves. Each side can be either kind. |
/// | [`range(within = "RANGE")`](rules::range) | Ordered value in a Rust range, such as a constant. |
/// | `required` | `Option` that holds a value. |
/// | [`unique`](rules::unique) | Collection whose items all differ. |
/// | [`unique(key = "path")`](rules::unique) | Collection for whose items the function or closure `key` returns different values. |
/// | [`unique(key = "path", some)`](rules::unique_some) | The same for a `key` that returns an `Option`. Items without a key may repeat. |
///
/// ## Dates and times
///
/// | Attribute | Accepts |
/// |---|---|
/// | [`date`](rules::date) | ISO 8601 calendar date, with the same limits as `date_only`. |
/// | [`date_only`](rules::date_only) | `YYYY-MM-DD` date from 1950 through 2029. |
/// | [`timestamp`](rules::timestamp) | RFC 3339 timestamp with a UTC offset. |
/// | [`unix_epoch`](rules::unix_epoch) | Ten-digit Unix epoch timestamp. |
/// | [`year`](rules::year) | Four-digit year, which is not in the future when the `std` feature supplies a clock. |
///
/// ## Text formats
///
/// | Attribute | Accepts |
/// |---|---|
/// | [`bigo`](rules::bigo) | Big-O notation. |
/// | [`camelCase`](rules::camelcase) | camelCase text. |
/// | [`commit`](rules::commit) | Commit hash of 7 to 64 hexadecimal characters. |
/// | [`country`](rules::country) | ISO 3166-1 alpha-2 country code. |
/// | [`digest`](rules::digest) | Lowercase SHA-256 digest with its `sha256:` prefix. |
/// | [`email`](rules::email) | Email address. |
/// | [`ipv4`](rules::ipv4) | IPv4 address. |
/// | [`ipv6`](rules::ipv6) | IPv6 address. |
/// | [`json`](rules::json) | JSON text. |
/// | [`kebabcase`](rules::kebabcase) | ASCII kebab-case text. |
/// | [`numeric`](rules::numeric) | Text made only of number characters. |
/// | [`phone`](rules::phone) | Phone number that is not a known placeholder. |
/// | [`snake_case`](rules::snake_case) | snake_case text. |
/// | [`state`](rules::state) | Two-letter US state or Canadian province. |
/// | [`uri`](rules::uri) | Absolute HTTP or HTTPS URI with a host. |
/// | [`url`](rules::url) | Absolute URL with any scheme. |
/// | [`uuid`](rules::uuid) | Hyphenated UUID. |
/// | [`version`](rules::version) | Semantic version, such as `1.2.3`. |
/// | [`zon`](rules::zon) | Text that ZON can encode. |
///
/// ## Persistent identifiers
///
/// | Attribute | Accepts |
/// |---|---|
/// | [`ark`](rules::ark) | Archival Resource Key (ARK). |
/// | [`arxiv`](rules::arxiv) | arXiv identifier. |
/// | [`doi`](rules::doi) | Digital Object Identifier (DOI). |
/// | [`handle`](rules::handle) | Handle. |
/// | [`isbn`](rules::isbn) | International Standard Book Number (ISBN). |
/// | [`isni`](rules::isni) | International Standard Name Identifier (ISNI). |
/// | [`orcid`](rules::orcid) | Open Researcher and Contributor ID (ORCID). |
/// | [`patent`](rules::patent) | Patent number. |
/// | [`raid`](rules::raid) | Research Activity Identifier (RAiD). |
/// | [`ror`](rules::ror) | Research Organization Registry (ROR) identifier. |
/// | [`swhid`](rules::swhid) | Software Hash Identifier (SWHID). |
/// | [`urn`](rules::urn) | Uniform Resource Name (URN). |
///
/// # Combinators
///
/// | Attribute | Purpose |
/// |---|---|
/// | `async(function = "path")` | Run an asynchronous field or whole-value validator. |
/// | `custom(function = "path")` | Call a synchronous validator of your own. |
/// | `each(rule)` | Apply one rule to every item of a collection. |
/// | `nested` | Append the failures of another [`Validate`](trait@Validate) implementation. |
/// | `not(rule)` | Reject values that one synchronous rule accepts. |
/// | `optional(rule)` | Skip one synchronous rule for an empty `String` or `str`. |
/// | `or(rule-a, rule-b, ...)` | Accept values that match at least one of two or more synchronous rules. Plain nested `or` rules are flattened; nested overrides are rejected. Usable inside `each`. |
/// | `schema(function = "path")` | Run a synchronous whole-value validator. The [module documentation](self#whole-value-schema-rules) shows how. |
///
/// Schema and async rules also accept `skip_on_field_errors = false`; the default is to skip them after an earlier field failure.
/// When every `or` alternative fails, validation emits one `or` issue with the offending value rather than aggregating the
/// alternatives' errors.
pub trait Validate {
    /// Validate this value using synchronous rules only.
    fn validate(&self) -> Result<(), ValidationReport>;
    /// Validate this value with all synchronous and asynchronous rules.
    fn validate_async(&self) -> impl future::Future<Output = Result<(), ValidationReport>> + '_ {
        future::ready(self.validate())
    }
}
/// Named property whose presence contributes to a completeness requirement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Property {
    name: &'static str,
    present: bool,
}
/// Fixed collection of properties evaluated as one completeness requirement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PropertySet<const N: usize> {
    properties: [Property; N],
}
/// One validation failure with its structured document path.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ValidationIssue {
    /// Path rendered as `field.subfield[2]`.
    pub path: String,
    /// Scalar validation failure.
    pub error: ValidationError,
}
/// Ordered, flat collection of validation issues.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct ValidationReport(Vec<ValidationIssue>);
impl<C> Each for &C
where
    C: Each + ?Sized,
{
    type Item = C::Item;
    type Iter<'a>
        = C::Iter<'a>
    where
        Self: 'a;
    fn each_iter(&self) -> Self::Iter<'_> {
        (*self).each_iter()
    }
}
impl<T: Length + ?Sized> Length for &T {
    fn length(&self) -> usize {
        (**self).length()
    }
}
impl<T, const N: usize> Each for [T; N] {
    type Item = T;
    type Iter<'a>
        = Iter<'a, T>
    where
        T: 'a;
    fn each_iter(&self) -> Self::Iter<'_> {
        self.iter()
    }
}
impl<T, const N: usize> Length for [T; N] {
    fn length(&self) -> usize {
        N
    }
}
impl<T: Validate, const N: usize> Validate for [T; N] {
    fn validate(&self) -> Result<(), ValidationReport> {
        validate_sequence(self.iter())
    }
    fn validate_async(&self) -> impl future::Future<Output = Result<(), ValidationReport>> + '_ {
        validate_sequence_async(self.iter())
    }
}
impl<T> Each for [T] {
    type Item = T;
    type Iter<'a>
        = Iter<'a, T>
    where
        T: 'a;
    fn each_iter(&self) -> Self::Iter<'_> {
        self.iter()
    }
}
impl<T> Length for [T] {
    fn length(&self) -> usize {
        self.len()
    }
}
impl<T: Length + ?Sized> Length for Box<T> {
    fn length(&self) -> usize {
        (**self).length()
    }
}
impl<T: Validate + ?Sized> Validate for Box<T> {
    fn validate(&self) -> Result<(), ValidationReport> {
        (**self).validate()
    }
    fn validate_async(&self) -> impl future::Future<Output = Result<(), ValidationReport>> + '_ {
        (**self).validate_async()
    }
}
impl<K, V> Each for BTreeMap<K, V> {
    type Item = V;
    type Iter<'a>
        = alloc::collections::btree_map::Values<'a, K, V>
    where
        K: 'a,
        V: 'a;
    fn each_iter(&self) -> Self::Iter<'_> {
        self.values()
    }
}
impl<K, V> Length for BTreeMap<K, V> {
    fn length(&self) -> usize {
        self.len()
    }
}
impl<T> Length for BTreeSet<T> {
    fn length(&self) -> usize {
        self.len()
    }
}
impl Validate for Checksum {
    fn validate(&self) -> Result<(), ValidationReport> {
        Ok(())
    }
}
impl<T: Length + ToOwned + ?Sized> Length for Cow<'_, T> {
    fn length(&self) -> usize {
        (**self).length()
    }
}
#[cfg(feature = "std")]
impl<K, V, S> Length for std::collections::HashMap<K, V, S> {
    fn length(&self) -> usize {
        self.len()
    }
}
#[cfg(feature = "std")]
impl<T, S> Length for std::collections::HashSet<T, S> {
    fn length(&self) -> usize {
        self.len()
    }
}
impl<T> Length for OneOrMany<T> {
    fn length(&self) -> usize {
        self.len()
    }
}
impl Property {
    /// Create a named property with its evaluated presence state.
    pub const fn new(name: &'static str, present: bool) -> Self {
        Self { name, present }
    }
}
impl<const N: usize> PropertySet<N> {
    /// Create a fixed property set.
    pub const fn new(properties: [Property; N]) -> Self {
        Self { properties }
    }
    /// Return every missing property in declaration order.
    pub fn missing(self) -> Vec<String> {
        self.properties
            .into_iter()
            .filter(|property| !property.present)
            .map(|property| property.name.to_string())
            .collect()
    }
    /// Require every property in the set to be present.
    pub fn validate(self) -> Result<(), Vec<String>> {
        let missing = self.missing();
        match missing.is_empty() {
            | true => Ok(()),
            | false => Err(missing),
        }
    }
}
impl Length for str {
    fn length(&self) -> usize {
        self.chars().count()
    }
}
impl Optional for str {
    fn is_absent(&self) -> bool {
        self.is_empty()
    }
}
impl Length for String {
    fn length(&self) -> usize {
        self.as_str().length()
    }
}
impl Optional for String {
    fn is_absent(&self) -> bool {
        self.is_empty()
    }
}
impl<G, L, O, V> Validate for SyncConfig<G, L, O, V>
where
    G: SyncInner + Validate,
    L: SyncInner + Validate,
    O: SyncInner + Validate,
    V: SyncInner + Validate,
{
    fn validate(&self) -> Result<(), ValidationReport> {
        ValidationReport::new()
            .merge("goose", report_of(self.goose.as_ref().map_or(Ok(()), Validate::validate)))
            .merge("llamaSwap", report_of(self.llama_swap.as_ref().map_or(Ok(()), Validate::validate)))
            .merge("opencode", report_of(self.opencode.as_ref().map_or(Ok(()), Validate::validate)))
            .merge("vscode", report_of(self.vscode.as_ref().map_or(Ok(()), Validate::validate)))
            .finish()
    }
}
impl<I> Validate for TargetConfig<I>
where
    I: SyncInner + Validate,
{
    fn validate(&self) -> Result<(), ValidationReport> {
        self.path
            .as_ref()
            .filter(|path| path.is_empty())
            .map_or_else(ValidationReport::new, |_| {
                ValidationReport::from_error("path", ValidationError::new("length").with_message("Length must be at least 1"))
            })
            .merge("", report_of(self.inner.validate()))
            .finish()
    }
}
impl IntoValidationReport for ValidationError {
    fn into_report(self, path: impl Into<String>) -> ValidationReport {
        ValidationReport::from_error(path, self)
    }
}
impl fmt::Display for ValidationIssue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.path.is_empty() {
            | true => write!(formatter, "{}", self.error),
            | false => write!(formatter, "{}: {}", self.path, self.error),
        }
    }
}
impl ValidationIssue {
    /// Create an issue at a structured path.
    pub fn new(path: impl Into<String>, error: ValidationError) -> Self {
        Self { path: path.into(), error }
    }
}
impl core::error::Error for ValidationReport {}
impl fmt::Display for ValidationReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().enumerate().try_for_each(|(index, issue)| match index {
            | 0 => write!(formatter, "{issue}"),
            | _ => write!(formatter, "\n{issue}"),
        })
    }
}
impl ValidationReport {
    /// Create an empty report or one non-empty collection failure at `path`.
    pub fn empty(path: impl Into<String>, empty: bool) -> Self {
        match empty {
            | true => Self::from_error(path, ValidationError::new("nonempty").with_message("Provide at least one item")),
            | false => Self::new(),
        }
    }
    /// Create an empty report.
    pub const fn new() -> Self {
        Self(Vec::new())
    }
    pub(crate) fn unique_identifiers<'a>(self, path: &str, identifiers: impl IntoIterator<Item = &'a str>) -> Self {
        identifiers
            .into_iter()
            .enumerate()
            .fold((BTreeSet::new(), self), |(mut seen, mut report), (index, identifier)| {
                if !seen.insert(identifier) {
                    report.add(
                        format!("{path}[{index}].identifier"),
                        ValidationError::new("duplicate").with_message("Identifiers must be unique within this collection"),
                    );
                }
                (seen, report)
            })
            .1
    }
    /// Create a report containing one scalar failure at `path`.
    pub fn from_error(path: impl Into<String>, error: ValidationError) -> Self {
        Self(vec![ValidationIssue::new(path, error)])
    }
    /// Return whether the report contains no issues.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Return the number of issues.
    pub fn len(&self) -> usize {
        self.0.len()
    }
    /// Iterate over issues in validation order.
    pub fn iter(&self) -> Iter<'_, ValidationIssue> {
        self.0.iter()
    }
    /// Append a scalar failure at `path`.
    pub fn add(&mut self, path: impl Into<String>, error: ValidationError) {
        self.0.push(ValidationIssue::new(path, error));
    }
    /// Append another report while prefixing every path.
    pub fn append_prefixed(&mut self, prefix: &str, report: Self) {
        self.0.extend(report.0.into_iter().map(|issue| ValidationIssue {
            path: match (
                matches!(issue.path.as_str(), "license" | "month" | "year" | "postal_code"),
                prefix.rsplit('.').next() == Some(issue.path.as_str()),
            ) {
                | (true, true) => prefix.to_string(),
                | _ => join_path(prefix, &issue.path),
            },
            error: issue.error,
        }));
    }
    /// Consume this report and append `other`, prefixing every one of its paths.
    pub fn merge(mut self, prefix: &str, other: Self) -> Self {
        self.append_prefixed(prefix, other);
        self
    }
    /// Convert the report into its ordered issues.
    pub fn into_issues(self) -> Vec<ValidationIssue> {
        self.0
    }
    /// Convert an accumulator into the public validation result.
    #[doc(hidden)]
    pub fn finish(self) -> Result<(), Self> {
        match self.is_empty() {
            | true => Ok(()),
            | false => Err(self),
        }
    }
}
impl<T: Validate> Validate for Vec<T> {
    fn validate(&self) -> Result<(), ValidationReport> {
        validate_sequence(self.iter())
    }
    fn validate_async(&self) -> impl future::Future<Output = Result<(), ValidationReport>> + '_ {
        validate_sequence_async(self.iter())
    }
}
impl<T> Each for Vec<T> {
    type Item = T;
    type Iter<'a>
        = Iter<'a, T>
    where
        T: 'a;
    fn each_iter(&self) -> Self::Iter<'_> {
        self.iter()
    }
}
impl<T> Length for Vec<T> {
    fn length(&self) -> usize {
        self.len()
    }
}
/// Append all indexed failures produced by an `each` rule.
#[doc(hidden)]
pub fn apply_each<C, F>(report: &mut ValidationReport, path: &str, collection: &C, mut validate: F)
where
    C: Each + ?Sized,
    C::Item: Serialize,
    F: FnMut(&C::Item) -> Result<(), ValidationError>,
{
    collection.each_iter().enumerate().for_each(|(index, item)| {
        if let Err(mut error) = validate(item) {
            error.add_param("value".into(), item);
            report.add(format!("{path}[{index}]"), error);
        }
    });
}
/// Format an indexed validation path for generated validation code.
#[doc(hidden)]
pub fn index_path(path: &str, index: usize) -> String {
    format!("{path}[{index}]")
}
/// Join a field or index prefix to an existing validation path.
#[doc(hidden)]
pub fn join_path(prefix: &str, path: &str) -> String {
    match (prefix.is_empty(), path.is_empty(), path.starts_with('[')) {
        | (true, _, _) => path.to_string(),
        | (_, true, _) => prefix.to_string(),
        | (_, _, true) => format!("{prefix}{path}"),
        | _ => format!("{prefix}.{path}"),
    }
}
/// Size of `value` serialized as JSON, in bytes. A value that cannot be serialized is larger than any limit.
///
/// ```
/// use acorn_schema::validation::json_size;
///
/// assert_eq!(json_size(&["a", "b"]), r#"["a","b"]"#.len());
/// ```
pub fn json_size<T: Serialize + ?Sized>(value: &T) -> usize {
    serde_json::to_vec(value).map_or(usize::MAX, |bytes| bytes.len())
}
/// Lift a whole-value validation result into an immutable report for chaining.
pub fn report_of(result: Result<(), ValidationReport>) -> ValidationReport {
    result.err().unwrap_or_default()
}
fn validate_sequence<'a, T: Validate + 'a>(items: impl Iterator<Item = &'a T>) -> Result<(), ValidationReport> {
    items
        .enumerate()
        .fold(ValidationReport::new(), |mut report, (index, item)| {
            if let Err(nested) = item.validate() {
                report.append_prefixed(&format!("[{index}]"), nested);
            }
            report
        })
        .finish()
}
async fn validate_sequence_async<'a, T: Validate + 'a>(items: impl Iterator<Item = &'a T>) -> Result<(), ValidationReport> {
    let mut report = ValidationReport::new();
    for (index, item) in items.enumerate() {
        if let Err(nested) = item.validate_async().await {
            report.append_prefixed(&format!("[{index}]"), nested);
        }
    }
    report.finish()
}

#[cfg(test)]
mod tests;
