//! Identity and conflict rules for typed research-activity evidence.
//!
//! Stored values win. Evidence that agrees with a stored entry changes nothing, evidence that adds to it fills the gaps, and
//! evidence that contradicts it is recorded as a conflict beside the other provenance. Merging the same evidence again gives the
//! same result.
//!
//! | Entry | Same entry when |
//! | --- | --- |
//! | Date | The type matches. Coverage, collection, validity and other dates also need the same instant. |
//! | Contributor, organization, funder | An identifier matches, or the names match and no identifier of the same type differs. `Doe, Jane` matches `Jane Doe`. |
//! | Role | The role name matches and the periods are not separate. Roles that the same evidence just added are not compared. |
//! | Award | The award number or DOI matches. A leading `DE-` of a DOE contract number is ignored. |
//! | Rights | The license identifier, URI or statement matches, or both entries state an access condition. An SPDX address is its license identifier. |
use super::merge_values;
use acorn_core::util::StringConversion;
use acorn_schema::pid::{Identifier, PID};
use acorn_schema::standard::crosswalk::RaidAssertions;
use acorn_schema::standard::rads::output::{Award, Funding};
use acorn_schema::standard::rads::{ActivityContributor, ActivityOrganization, MetadataField, StructuredRights, TypedIdentifier};
use acorn_schema::util::constants::METADATA_KEY;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use strum::EnumMessage;

/// Metadata list whose entries have an identity beyond exact equality.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Collection(MetadataField);
/// Typed `meta` fields that a provider states explicitly, in research activity data form.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct StructuredMetadata(Map<String, Value>);
impl Collection {
    /// Collection stored at a full path such as `meta.typedDates`.
    pub(super) fn at(path: &str) -> Option<Self> {
        let name = path.strip_prefix(METADATA_KEY).and_then(|rest| rest.strip_prefix('.'));
        let collection = name.map(|name| Self(name.into()));
        collection.filter(|collection| collection.is_named() || collection.0.is_rights() || collection.0.is_typed_dates())
    }
    /// Name under which `fields` already holds this field, so that a record never carries both names of one field.
    pub(super) fn stored_name(fields: &Map<String, Value>, path: &str, name: String) -> String {
        let field = Some(MetadataField::from(name.as_str())).filter(|known| path == METADATA_KEY && !known.is_other() && !fields.contains_key(&name));
        let accepted = field.iter().flat_map(EnumMessage::get_serializations);
        accepted
            .copied()
            .find(|accepted| fields.contains_key(*accepted))
            .map_or(name, str::to_string)
    }
    /// Merge observed entries into stored ones and return the conflicts.
    pub(super) fn merge(&self, stored: Value, observed: Value, path: &str) -> (Value, Vec<Value>) {
        let original = entries(stored.clone());
        let (merged, conflicts) = entries(observed)
            .into_iter()
            .fold((original.clone(), Vec::new()), |(merged, conflicts), entry| {
                let (merged, found) = self.merge_entry(&original, merged, entry, path);
                (merged, conflicts.into_iter().chain(found).collect())
            });
        let value = if merged == original && !stored.is_null() {
            stored
        } else {
            Value::Array(merged)
        };
        (value, conflicts)
    }
    fn merge_entry(&self, original: &[Value], merged: Vec<Value>, entry: Value, path: &str) -> (Vec<Value>, Vec<Value>) {
        let lifted = self.lift(&entry);
        let path = format!("{path}[{}]", self.label(&lifted));
        let (observed, disputed) = self.without_disputed_awards(original, lifted, &path);
        let results = self
            .matching(&merged, &observed)
            .into_iter()
            .map(|(index, stored)| {
                let (fields, conflicts) = self.merge_fields(stored.clone(), observed.clone(), &path);
                (index, fields == stored, fields, conflicts)
            })
            .filter(|(index, _, _, conflicts)| !self.0.is_roles() || conflicts.is_empty() || original.get(*index) == merged.get(*index))
            .collect::<Vec<_>>();
        let is_known = merged.contains(&entry) || results.iter().any(|(_, unchanged, _, conflicts)| *unchanged && conflicts.is_empty());
        let (merged, conflicts) = match (is_known, results.as_slice()) {
            | (true, _) => (merged, Vec::new()),
            | (false, []) => match self.competing(original, &observed) {
                | Some(stored) => (merged, vec![conflict(&path, stored, entry)]),
                | None => {
                    let entry = if disputed.is_empty() { entry } else { self.write(observed) };
                    (merged.into_iter().chain([entry]).collect(), Vec::new())
                }
            },
            | (false, [(_, true, _, conflicts)]) => (merged, conflicts.clone()),
            | (false, [(index, false, fields, conflicts)]) => {
                let replaced = merged.into_iter().enumerate().map(|(position, value)| match position == *index {
                    | true => self.write(fields.clone()),
                    | false => value,
                });
                (replaced.collect(), conflicts.clone())
            }
            | (false, several) => {
                let labels = several
                    .iter()
                    .filter_map(|(index, ..)| merged.get(*index))
                    .map(|value| Value::String(self.label(&self.lift(value))))
                    .collect();
                (merged, vec![conflict(&path, Value::Array(labels), entry)])
            }
        };
        (merged, disputed.into_iter().chain(conflicts).collect())
    }
    /// Fill gaps in one stored entry. An entry that holds one assertion, such as a date, takes nothing from evidence that contradicts it.
    fn merge_fields(&self, stored: Map<String, Value>, observed: Map<String, Value>, path: &str) -> (Map<String, Value>, Vec<Value>) {
        let (merged, conflicts) = observed
            .into_iter()
            .fold((stored.clone(), Vec::new()), |(mut merged, conflicts), (field, value)| {
                let path = format!("{path}.{field}");
                let current = merged.get(&field).cloned().filter(|value| !self.is_placeholder(&field, value));
                let (value, found) = match (self.nested(&field), current) {
                    | (Some(nested), current) => nested.merge(current.unwrap_or(Value::Null), value, &path),
                    | (None, None) => (value, Vec::new()),
                    | (None, Some(current)) if self.agrees(&field, &current, &value) => (current, Vec::new()),
                    | (None, Some(current)) => (current.clone(), vec![conflict(&path, current, value)]),
                };
                merged.insert(field, value);
                (merged, conflicts.into_iter().chain(found).collect())
            });
        match self.is_named() || conflicts.is_empty() {
            | true => (merged, conflicts),
            | false => (stored, conflicts),
        }
    }
    /// Whether two values of one field say the same thing in different spellings.
    fn agrees(&self, field: &str, stored: &Value, observed: &Value) -> bool {
        let is_identifier = matches!(field, "doi" | "identifier" | "ror" | "url" | "value") || field.ends_with("Uri");
        let is_implied = self.0.is_affiliations() || self.0.is_identifiers() || matches!(field, "agent" | "organization");
        let same_text = match (stored.as_str(), observed.as_str()) {
            | (Some(stored), Some(observed)) => {
                let [stored_at, observed_at] = [stored, observed].map(|value| value.trim().parse::<Timestamp>().ok());
                let same_instant = stored_at.is_some() && (stored_at == observed_at || is_same_day(stored, observed));
                let same_identifier = is_identifier && address(stored) == address(observed);
                same_instant || same_identifier || self.comparable(field, stored) == self.comparable(field, observed)
            }
            | _ => stored == observed,
        };
        is_implied || self.is_placeholder(field, observed) || same_text
    }
    /// Form in which every spelling of a text value is equal.
    fn comparable(&self, field: &str, value: &str) -> String {
        match (&self.0, field) {
            | (MetadataField::Awards, "identifier") => Award::comparable_number(value),
            | (MetadataField::Contributors, "name") => ActivityContributor::comparable_name(value),
            | _ => value.normalized(),
        }
    }
    /// Label of a stored entry that rules the observed one out: another license, or another identifier of the same type.
    fn competing(&self, original: &[Value], observed: &Map<String, Value>) -> Option<Value> {
        let mut stored = original.iter().map(|entry| self.lift(entry));
        let competing = match self.0 {
            | MetadataField::Identifiers => stored.find(|fields| self.shares_scheme(fields, observed)),
            | MetadataField::Rights => stored.find(|fields| license(fields).is_some() && license(observed).is_some()),
            | _ => None,
        };
        competing.map(|stored| Value::String(self.label(&stored)))
    }
    /// Whether two entries that share a name are nevertheless different.
    fn differs(&self, left: &Map<String, Value>, right: &Map<String, Value>) -> bool {
        match self.0 {
            | MetadataField::Roles => {
                let period = |fields: &Map<String, Value>| {
                    ["startDate", "endDate"].map(|field| text(fields, field).and_then(|value| value.trim().parse::<Timestamp>().ok()))
                };
                let ([left_start, left_end], [right_start, right_end]) = (period(left), period(right));
                let precedes = |end: Option<Timestamp>, start: Option<Timestamp>| end.zip(start).is_some_and(|(end, start)| end <= start);
                left_start != right_start && (precedes(left_end, right_start) || precedes(right_end, left_start))
            }
            | _ => self.shares_scheme(left, right),
        }
    }
    /// Whether entries are identified by name when they share no identifier.
    fn is_named(&self) -> bool {
        self.0.is_contributors() || self.0.is_funders() || self.0.is_organizations()
    }
    /// Whether a name only repeats the ROR of an organization whose name the source did not give.
    fn is_placeholder(&self, field: &str, value: &Value) -> bool {
        let name = value
            .as_str()
            .filter(|value| field == "name" && !value.trim().contains(char::is_whitespace));
        let is_ror = name
            .and_then(|name| Identifier::new(name).normalized())
            .is_some_and(|name| name.kind == PID::ROR);
        (self.0.is_funders() || self.0.is_organizations()) && is_ror
    }
    /// Normalized identities of one entry, each with the prefix of its type.
    fn keys(&self, fields: &Map<String, Value>) -> Vec<String> {
        let own = |field: &str| text(fields, field).map(str::to_string);
        let name = fields.get("name").filter(|value| self.is_placeholder("name", value)).map(identifier_key);
        match self.0 {
            | MetadataField::Affiliations | MetadataField::Identifiers => vec![identifier_key(&Value::Object(fields.clone()))],
            | MetadataField::Awards => {
                let numbers = own("identifier")
                    .into_iter()
                    .flat_map(|value| [value.normalized(), Award::comparable_number(&value)])
                    .map(|value| format!("award:{value}"));
                let dois = [own("doi"), own("identifier")]
                    .into_iter()
                    .flatten()
                    .filter_map(|value| Identifier::new(value).normalized())
                    .filter(|value| value.kind == PID::DOI)
                    .map(|value| value.identity_key());
                numbers.chain(dois).collect()
            }
            | MetadataField::Contributors | MetadataField::Organizations => {
                let identifiers = entries(fields.get("identifiers").cloned().unwrap_or_default());
                identifiers.iter().map(identifier_key).chain(name).collect()
            }
            | MetadataField::TypedDates => {
                let kind = own("dateType").unwrap_or_default();
                let written = own("date").unwrap_or_default();
                let date = written.trim().parse::<Timestamp>().map_or(written, |instant| instant.to_string());
                let information = own("information").map(|value| value.normalized()).unwrap_or_default();
                match kind.as_str() {
                    | "Collected" | "Coverage" | "Valid" => vec![format!("{kind}:{date}")],
                    | "Other" => vec![format!("{kind}:{date}:{information}")],
                    | _ => vec![kind],
                }
            }
            | MetadataField::Funders => {
                let ror = own("ror").map(|value| identifier_key(&serde_json::json!({"value": value, "scheme": "ROR"})));
                let scheme = own("identifierType").or(own("schemeUri"));
                let registered = own("identifier").map(|value| identifier_key(&serde_json::json!({"value": value, "scheme": scheme})));
                ror.into_iter().chain(registered).chain(name).collect()
            }
            | MetadataField::Rights => {
                let access = fields.get("access").map(|_| "access".to_string());
                let license = license(fields).map(|value| format!("license:{value}"));
                let uri = own("rightsUri").map(|value| format!("uri:{}", address(&value)));
                let is_statement = access.is_none() && license.is_none() && uri.is_none();
                let statement = own("rights")
                    .filter(|_| is_statement)
                    .map(|value| format!("statement:{}", value.normalized()));
                license.into_iter().chain(uri).chain(statement).chain(access).collect()
            }
            | _ => Vec::new(),
        }
    }
    /// Text that names one entry in the path of a conflict.
    fn label(&self, fields: &Map<String, Value>) -> String {
        let field = if self.0.is_roles() { "role" } else { "name" };
        let name = text(fields, field).map(StringConversion::normalized).unwrap_or_default();
        self.keys(fields).into_iter().next().unwrap_or(name)
    }
    /// Structured form of an entry, which authors may also write as text.
    fn lift(&self, entry: &Value) -> Map<String, Value> {
        let structured = match (&self.0, entry) {
            | (MetadataField::Affiliations | MetadataField::Identifiers, Value::String(value)) => {
                serde_json::to_value(TypedIdentifier::from(value.clone()))
            }
            | (MetadataField::Contributors, Value::String(value)) => serde_json::to_value(ActivityContributor::from(value.clone())),
            | (MetadataField::Funders, Value::String(value)) => serde_json::to_value(Funding::from(value.clone())),
            | (MetadataField::Organizations, Value::String(value)) => serde_json::to_value(ActivityOrganization::from(value.clone())),
            | (MetadataField::Rights, Value::String(value)) => serde_json::to_value(StructuredRights::from(value.clone())),
            | (_, value) => Ok(value.clone()),
        };
        match structured.map(without_gaps) {
            | Ok(Value::Object(fields)) => fields,
            | Ok(_) | Err(_) => Map::new(),
        }
    }
    /// Stored entries that describe the same thing as the observed one. A shared identifier outranks a shared name.
    fn matching(&self, stored: &[Value], observed: &Map<String, Value>) -> Vec<(usize, Map<String, Value>)> {
        let keys = self.keys(observed);
        let lifted = stored.iter().map(|entry| self.lift(entry)).enumerate().collect::<Vec<_>>();
        let identified = lifted
            .iter()
            .filter(|(_, fields)| self.keys(fields).iter().any(|key| keys.contains(key)))
            .cloned()
            .collect::<Vec<_>>();
        let field = if self.0.is_roles() { "role" } else { "name" };
        let name = |fields: &Map<String, Value>| text(fields, field).map(|value| self.comparable(field, value));
        let is_comparable = self.0.is_roles() || (self.is_named() && name(observed).is_some());
        let named = lifted
            .into_iter()
            .filter(|(_, fields)| is_comparable && name(fields) == name(observed) && !self.differs(fields, observed));
        match identified.is_empty() {
            | true => named.collect(),
            | false => identified,
        }
    }
    fn nested(&self, field: &str) -> Option<Self> {
        let nested = Some(MetadataField::from(field)).filter(|name| match self.0 {
            | MetadataField::Contributors => name.is_affiliations() || name.is_identifiers() || name.is_roles(),
            | MetadataField::Funders => name.is_awards(),
            | MetadataField::Organizations => name.is_identifiers() || name.is_roles(),
            | _ => false,
        });
        nested.map(Self)
    }
    /// Whether two entries hold identifiers of the same type.
    fn shares_scheme(&self, left: &Map<String, Value>, right: &Map<String, Value>) -> bool {
        let schemes = |fields: &Map<String, Value>| {
            let keys = self.keys(fields).into_iter();
            keys.filter_map(|key| key.split_once(':').map(|(scheme, _)| scheme.to_string()))
                .filter(|scheme| !scheme.is_empty())
                .collect::<Vec<_>>()
        };
        let known = schemes(left);
        schemes(right).iter().any(|scheme| known.contains(scheme))
    }
    /// Entry in the form that the schema reads, which requires a list of awards even when it is empty.
    fn write(&self, fields: Map<String, Value>) -> Value {
        let key = MetadataField::Awards.to_string();
        let is_incomplete = self.0.is_funders() && !fields.contains_key(&key);
        let awards = is_incomplete.then(|| (key, Value::Array(Vec::new())));
        Value::Object(fields.into_iter().chain(awards).collect())
    }
    /// Set aside awards that the stored record already credits to a different funder.
    fn without_disputed_awards(&self, original: &[Value], observed: Map<String, Value>, path: &str) -> (Map<String, Value>, Vec<Value>) {
        let collection = Self(MetadataField::Awards);
        let awards = |fields: &Map<String, Value>| entries(fields.get(collection.0.as_ref()).cloned().unwrap_or_default());
        let matched = self.matching(original, &observed).into_iter().map(|(index, _)| index).collect::<Vec<_>>();
        let (own, others): (Vec<_>, Vec<_>) = original
            .iter()
            .map(|entry| self.lift(entry))
            .enumerate()
            .partition(|(index, _)| matched.contains(index));
        let holds = |funder: &Map<String, Value>, award: &Map<String, Value>| !collection.matching(&awards(funder), award).is_empty();
        let holder = |award: &Value| {
            let fields = collection.lift(award);
            let is_credited = own.iter().any(|(_, funder)| holds(funder, &fields));
            let other = others.iter().find(|(_, funder)| !is_credited && holds(funder, &fields));
            other.map(|(_, funder)| (collection.label(&fields), funder.get("name").cloned().unwrap_or_default()))
        };
        let (kept, disputed): (Vec<_>, Vec<_>) = awards(&observed)
            .into_iter()
            .filter(|_| self.0.is_funders())
            .map(|award| (holder(&award), award))
            .partition(|(holder, _)| holder.is_none());
        let name = observed.get("name").cloned().unwrap_or_default();
        let conflicts = disputed
            .into_iter()
            .filter_map(|(holder, _)| holder)
            .map(|(award, holder)| conflict(&format!("{path}.{}[{award}].funder", collection.0), holder, name.clone()))
            .collect::<Vec<_>>();
        let undisputed = Value::Array(kept.into_iter().map(|(_, award)| award).collect());
        let fields = match conflicts.is_empty() {
            | true => observed,
            | false => observed.into_iter().chain([(collection.0.to_string(), undisputed)]).collect(),
        };
        match without_gaps(Value::Object(fields)) {
            | Value::Object(fields) => (fields, conflicts),
            | _ => (Map::new(), conflicts),
        }
    }
}
impl From<StructuredMetadata> for Map<String, Value> {
    fn from(value: StructuredMetadata) -> Self {
        value.0
    }
}
impl From<Map<String, Value>> for StructuredMetadata {
    fn from(value: Map<String, Value>) -> Self {
        Self(value)
    }
}
impl From<RaidAssertions> for StructuredMetadata {
    fn from(value: RaidAssertions) -> Self {
        Self::default()
            .with(MetadataField::Contributors, value.contributors)
            .with(MetadataField::Organizations, value.organizations)
            .with(MetadataField::TypedDates, value.typed_dates)
    }
}
impl StructuredMetadata {
    /// Whether the provider stated no typed field.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Merge other evidence into this metadata, keeping its own values, and return the conflicts.
    pub(crate) fn merge(self, other: Self) -> (Self, Vec<Value>) {
        match merge_values(Value::Object(self.0), Value::Object(other.0), METADATA_KEY.to_string()) {
            | (Value::Object(fields), conflicts) => (Self(fields), conflicts),
            | (_, conflicts) => (Self::default(), conflicts),
        }
    }
    /// Add the entries of one field, given as a [`MetadataField`] or by name. A field without entries is left out.
    pub(crate) fn with(self, field: impl Into<MetadataField>, values: impl IntoIterator<Item = impl Serialize>) -> Self {
        let entries = values
            .into_iter()
            .filter_map(|value| serde_json::to_value(value).ok())
            .map(without_gaps)
            .collect::<Vec<_>>();
        let added = (!entries.is_empty()).then(|| (field.into().to_string(), Value::Array(entries)));
        Self(self.0.into_iter().chain(added).collect())
    }
}
/// Comparable form of an identifier or web address.
fn address(value: &str) -> String {
    Identifier::new(value).normalized().map_or_else(
        || value.trim().trim_end_matches('/').to_ascii_lowercase(),
        |identifier| identifier.identity_key(),
    )
}
fn conflict(path: &str, existing: Value, observed: Value) -> Value {
    serde_json::json!({
        "kind": "field-conflict",
        "path": path,
        "existing": existing,
        "observed": observed,
    })
}
fn entries(value: Value) -> Vec<Value> {
    match value {
        | Value::Array(values) => values,
        | Value::Null => Vec::new(),
        | value => vec![value],
    }
}
/// Key shared by every spelling of an identifier. A type that ACORN does not know keeps its authored name.
fn identifier_key(value: &Value) -> String {
    let identifier = match value {
        | Value::String(value) => TypedIdentifier::from(value.clone()),
        | value => serde_json::from_value(value.clone()).unwrap_or_else(|_| TypedIdentifier::from(value.to_string())),
    };
    let scheme = identifier.scheme.clone().or(identifier.scheme_uri.clone()).unwrap_or_default();
    match identifier.recognize(None) {
        | Some(identifier) => identifier.identity_key(),
        | None => format!("{}:{}", scheme.normalized().replace(':', "-"), identifier.value.trim()),
    }
}
/// Whether an observed date without a time of day falls on the calendar day of the stored one.
fn is_same_day(stored: &str, observed: &str) -> bool {
    observed.ends_with("T00:00:00Z") && stored.as_day() == observed.as_day()
}
/// License that an entry states by identifier or SPDX address.
fn license(fields: &Map<String, Value>) -> Option<String> {
    StructuredRights::license_key(text(fields, "rightsIdentifier"), text(fields, "rightsUri"))
}
fn text<'a>(fields: &'a Map<String, Value>, field: &str) -> Option<&'a str> {
    fields.get(field).and_then(Value::as_str)
}
/// Remove fields that hold no value.
fn without_gaps(value: Value) -> Value {
    match value {
        | Value::Object(fields) => {
            let is_gap = |value: &Value| value.is_null() || value.as_array().is_some_and(Vec::is_empty);
            let cleaned = fields.into_iter().map(|(field, value)| (field, without_gaps(value)));
            Value::Object(cleaned.filter(|(_, value)| !is_gap(value)).collect())
        }
        | Value::Array(values) => Value::Array(values.into_iter().map(without_gaps).collect()),
        | value => value,
    }
}

#[cfg(test)]
mod tests;
