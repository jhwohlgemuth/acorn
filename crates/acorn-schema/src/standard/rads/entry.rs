//! Metadata entries written either as plain text or as an object.
//!
//! Each entry is read completely before it is interpreted. A bad entry is therefore reported at its own position and
//! key, and the rest of a JSON document can still be checked.
use crate::pid::raid::SpatialCoverage;
use crate::standard::modelkit::kitfile::{is_json_error, StrictValue};
use crate::standard::rads::common::{ActivityOrganization, ControlledSubject, RightsAccess, StructuredRights, TypedIdentifier, TypedRelatedResource};
use crate::types::OneOrMany;
use acorn_core::prelude::alloc::{format, String, Vec};
use core::fmt;
use core::marker::PhantomData;
use schemars::JsonSchema;
use serde::de::value::MapAccessDeserializer;
use serde::de::{DeserializeOwned, DeserializeSeed, Error, IgnoredAny, IntoDeserializer, MapAccess, SeqAccess, Unexpected, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

/// JSON Schema of an entry that accepts plain text or an object.
#[derive(JsonSchema)]
#[schemars(untagged)]
#[allow(dead_code)]
pub(super) enum StringOrStructured<T> {
    String(String),
    Structured(T),
}
/// Entry that is written as plain text when it holds nothing else.
pub(super) trait PlainText: From<String> + Serialize {
    /// Text that may stand for the whole entry.
    fn text(&self) -> &str;
}
struct Entries<T>(PhantomData<T>);
struct Entry<T>(T);
struct EntryVisitor<T>(PhantomData<T>);
struct Fields {
    current: Option<(String, Value)>,
    remaining: serde_json::map::IntoIter,
}
impl<'de, T> Visitor<'de> for Entries<T>
where
    T: DeserializeOwned + From<String>,
{
    type Value = Option<Vec<T>>;
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("text, an object, or a list of them")
    }
    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        EntryVisitor(PhantomData).visit_map(map).map(|Entry(value)| Some(Vec::from([value])))
    }
    fn visit_none<E: Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut values: A) -> Result<Self::Value, A::Error> {
        let mut entries = Vec::new();
        loop {
            match values.next_element::<Entry<T>>() {
                | Ok(Some(Entry(value))) => entries.push(value),
                | Ok(None) => break Ok(Some(entries)),
                | Err(why) => {
                    while is_json_error::<A::Error>() && matches!(values.next_element::<IgnoredAny>(), Ok(Some(_))) {}
                    break Err(why);
                }
            }
        }
    }
    fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
        Ok(Some(Vec::from([T::from(String::from(value))])))
    }
    fn visit_unit<E: Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }
}
impl<'de, T> Deserialize<'de> for Entry<T>
where
    T: DeserializeOwned + From<String>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(EntryVisitor(PhantomData))
    }
}
impl<'de, T> Visitor<'de> for EntryVisitor<T>
where
    T: DeserializeOwned + From<String>,
{
    type Value = Entry<T>;
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("text or an object")
    }
    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        StrictValue::deserialize(MapAccessDeserializer::new(map)).and_then(|StrictValue(value)| match value {
            | Value::Object(fields) => {
                let entry = T::deserialize(MapAccessDeserializer::new(Fields::from(fields)));
                entry.map(Entry).map_err(A::Error::custom)
            }
            | _ => Err(A::Error::invalid_type(Unexpected::Map, &self)),
        })
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut values: A) -> Result<Self::Value, A::Error> {
        while matches!(values.next_element::<IgnoredAny>(), Ok(Some(_))) {}
        Err(A::Error::invalid_type(Unexpected::Seq, &self))
    }
    fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
        Ok(Entry(T::from(String::from(value))))
    }
}
impl From<serde_json::Map<String, Value>> for Fields {
    fn from(fields: serde_json::Map<String, Value>) -> Self {
        Self {
            current: None,
            remaining: fields.into_iter(),
        }
    }
}
impl PlainText for ActivityOrganization {
    fn text(&self) -> &str {
        &self.name
    }
}
impl PlainText for ControlledSubject {
    fn text(&self) -> &str {
        &self.subject
    }
}
impl PlainText for SpatialCoverage {
    fn text(&self) -> &str {
        &self.id
    }
}
impl PlainText for StructuredRights {
    fn text(&self) -> &str {
        match &self.access {
            | Some(RightsAccess::Embargoed) => "embargoed",
            | Some(RightsAccess::Open) => "open",
            | None => self.rights_identifier.as_deref().or(self.rights.as_deref()).unwrap_or_default(),
        }
    }
}
impl PlainText for TypedIdentifier {
    fn text(&self) -> &str {
        &self.value
    }
}
impl PlainText for TypedRelatedResource {
    fn text(&self) -> &str {
        &self.identifier.value
    }
}
impl<'de> MapAccess<'de> for Fields {
    type Error = serde_json::Error;
    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, Self::Error> {
        self.current = self.remaining.next();
        self.current
            .as_ref()
            .map(|(key, _)| seed.deserialize(key.as_str().into_deserializer()))
            .transpose()
    }
    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, Self::Error> {
        let (key, value) = self.current.take().unwrap_or_default();
        seed.deserialize(value).map_err(|why| Self::Error::custom(format!("{key}: {why}")))
    }
}
/// Read a list of entries, or one entry without brackets. A missing list is empty.
pub(crate) fn deserialize_entries<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + From<String>,
{
    deserializer.deserialize_any(Entries(PhantomData)).map(Option::unwrap_or_default)
}
/// Read one optional entry.
pub(super) fn deserialize_string_or_structured<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + From<String>,
{
    Option::<Entry<T>>::deserialize(deserializer).map(|value| value.map(|Entry(value)| value))
}
/// Read an optional list of entries, or one entry without brackets.
pub(super) fn deserialize_string_or_structured_vec<'de, D, T>(deserializer: D) -> Result<Option<OneOrMany<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + From<String>,
{
    deserializer
        .deserialize_any(Entries(PhantomData))
        .map(|values| values.map(OneOrMany::from))
}
/// Read an object, naming the field in which an error occurs.
pub(crate) fn read_object<T: DeserializeOwned>(fields: serde_json::Map<String, Value>) -> Result<T, serde_json::Error> {
    T::deserialize(MapAccessDeserializer::new(Fields::from(fields)))
}
/// Write a list of entries, using plain text for each one that reading its text alone would restore.
pub(super) fn serialize_entries<S, T>(values: &[T], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: PlainText,
{
    let entries = values.iter().map(|value| {
        let plain = serde_json::to_value(T::from(String::from(value.text())));
        serde_json::to_value(value).map(|object| match plain {
            | Ok(plain) if plain == object => Value::String(String::from(value.text())),
            | _ => object,
        })
    });
    match entries.collect::<Result<Vec<_>, _>>() {
        | Ok(entries) => serializer.collect_seq(entries),
        | Err(why) => Err(serde::ser::Error::custom(why)),
    }
}
/// Write an optional list of entries as [`serialize_entries`] does.
pub(super) fn serialize_optional_entries<S, T>(values: &Option<OneOrMany<T>>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: PlainText,
{
    match values {
        | None => serializer.serialize_none(),
        | Some(values) => serialize_entries(values.as_slice(), serializer),
    }
}
