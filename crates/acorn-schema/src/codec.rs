//! Portable content codecs for schema-owned document types.
use crate::pid::raid;
use crate::standard::rads::ResearchActivity;
use crate::standard::{cff::Cff, ckan, czml, datacite, invenio, modelkit::kitfile::Kitfile, text, zon};
#[cfg(feature = "std")]
use crate::standard::{dcat, huwise};
use crate::types::OneOrMany;
use acorn_core::prelude::{format, vec, String, ToString, Vec};
use acorn_core::util::{decode_toml_value, encode_toml_value, MarkdownDecode, MarkdownSupport, MimeType};
use acorn_core::Diagnostic;
use acorn_macros::With;
use bon::Builder;
use core::fmt;
use eserde::path::Segment;
use serde::de::DeserializeOwned;
use serde::Serialize;

macro_rules! single_document_codec {
    ($($kind:ty => $label:literal),+ $(,)?) => {
        $(impl DocumentCodec for $kind {
            const NAME: &'static str = $label;
            fn decode(content: &str, format: &MimeType) -> Result<Self, Vec<Diagnostic>> {
                decode_single(content, format)
            }
            fn encode(&self, format: &MimeType) -> Result<String, Diagnostic> {
                encode_structured(self, format)
            }
        })+
    };
}
/// Decode and encode a schema document without performing host I/O.
pub trait DocumentCodec: Sized {
    /// Human-readable document name used in codec diagnostics.
    const NAME: &'static str;
    /// Decode complete document content in the selected format.
    fn decode(content: &str, format: &MimeType) -> Result<Self, Vec<Diagnostic>>;
    /// Encode the document in the selected format.
    fn encode(&self, format: &MimeType) -> Result<String, Diagnostic>;
}
single_document_codec!(datacite::Record => "DataCite record", invenio::Record => "Invenio record");
#[cfg(feature = "std")]
single_document_codec!(dcat::Dataset => "DCAT dataset", huwise::Dataset => "HuWise dataset");
impl DocumentCodec for Cff {
    const NAME: &'static str = "CFF";
    fn decode(content: &str, format: &MimeType) -> Result<Self, Vec<Diagnostic>> {
        match format {
            | MimeType::Json => eserde::json::from_str::<Self>(content).map_err(|errors| {
                errors
                    .iter()
                    .map(|error| Diagnostic::decode(error.message()).with_path(error.path().map(ToString::to_string)))
                    .collect()
            }),
            | MimeType::Cff | MimeType::Yaml => serde_norway::from_str(content).map_err(|error| vec![Diagnostic::decode(error.to_string())]),
            | _ => Err(vec![Diagnostic::unsupported(format, Self::NAME)]),
        }
    }
    fn encode(&self, format: &MimeType) -> Result<String, Diagnostic> {
        encode_structured(self, format)
    }
}
impl DocumentCodec for ckan::Package {
    const NAME: &'static str = "CKAN package";
    fn decode(content: &str, format: &MimeType) -> Result<Self, Vec<Diagnostic>> {
        ckan::Package::parse(content, format.clone())
            .map_err(|error| vec![Diagnostic::decode(error.to_string())])
            .and_then(|packages| match packages {
                | OneOrMany::One(package) => Ok(package),
                | OneOrMany::Many(mut packages) if packages.len() == 1 => packages.pop().ok_or_else(|| vec![Diagnostic::expected_one(Self::NAME, 0)]),
                | OneOrMany::Many(packages) => Err(vec![Diagnostic::expected_one(Self::NAME, packages.len())]),
            })
    }
    fn encode(&self, format: &MimeType) -> Result<String, Diagnostic> {
        encode_structured(self, format)
    }
}
impl DocumentCodec for czml::Document {
    const NAME: &'static str = "CZML document";
    fn decode(content: &str, format: &MimeType) -> Result<Self, Vec<Diagnostic>> {
        match format {
            | MimeType::Json => serde_json::from_str::<serde_json::Value>(content)
                .map_err(|error| vec![Diagnostic::decode(error.to_string())])
                .and_then(|document| eserde::json::from_str::<Self>(content).map_err(|errors| filter_czml_diagnostics(&document, &errors))),
            | _ => Err(vec![Diagnostic::unsupported(format, Self::NAME)]),
        }
    }
    fn encode(&self, format: &MimeType) -> Result<String, Diagnostic> {
        match format {
            | MimeType::Json => serde_json::to_string(self).map_err(|error| Diagnostic::encode(error.to_string())),
            | _ => Err(Diagnostic::unsupported(format, Self::NAME)),
        }
    }
}
/// Keep the CZML decode diagnostics that describe the source, dropping follow-on errors from resuming mid-value.
///
/// The content already parsed as JSON, so a diagnostic at an ancestor of an earlier diagnostic, or at a path the
/// document does not contain, comes from the error pass continuing inside a value it already rejected.
/// If every diagnostic would be dropped, all of them are kept so an error is never lost.
fn filter_czml_diagnostics(document: &serde_json::Value, errors: &eserde::DeserializationErrors) -> Vec<Diagnostic> {
    let located = errors
        .iter()
        .map(|error| {
            (
                error.path().map(|path| path.iter().cloned().collect::<Vec<_>>()).unwrap_or_default(),
                error,
            )
        })
        .collect::<Vec<_>>();
    let genuine = located
        .iter()
        .enumerate()
        .filter(|(position, (segments, _))| {
            let resolves = segments
                .iter()
                .try_fold(document, |value, segment| match segment {
                    | Segment::Seq { index } => value.get(*index),
                    | Segment::Map { key } => value.get(key.as_str()),
                    | Segment::Enum { .. } => Some(value),
                })
                .is_some();
            let follows_earlier = located.iter().take(*position).any(|(earlier, _)| earlier.starts_with(segments));
            resolves && !follows_earlier
        })
        .map(|(_, (_, error))| *error)
        .collect::<Vec<_>>();
    let selected = if genuine.is_empty() {
        located.iter().map(|(_, error)| *error).collect()
    } else {
        genuine
    };
    selected
        .into_iter()
        .map(|error| Diagnostic::decode(error.message()).with_path(error.path().map(ToString::to_string)))
        .collect()
}
impl DocumentCodec for Kitfile {
    const NAME: &'static str = "Kitfile";
    fn decode(content: &str, format: &MimeType) -> Result<Self, Vec<Diagnostic>> {
        decode_structured(content, format)
    }
    fn encode(&self, format: &MimeType) -> Result<String, Diagnostic> {
        match format {
            | MimeType::Json => self.to_resolved_json().map_err(|error| Diagnostic::decode(error.to_string())),
            | MimeType::Yaml => self.to_yaml().map_err(|error| Diagnostic::decode(error.to_string())),
            | _ => Err(Diagnostic::unsupported(format, Self::NAME)),
        }
    }
}
impl DocumentCodec for raid::Metadata {
    const NAME: &'static str = "RAiD metadata";
    fn decode(content: &str, format: &MimeType) -> Result<Self, Vec<Diagnostic>> {
        match format {
            | MimeType::Json => eserde::json::from_str::<Self>(content).map_err(|errors| {
                errors
                    .iter()
                    .map(|error| Diagnostic::decode(error.message()).with_path(error.path().map(ToString::to_string)))
                    .collect()
            }),
            | MimeType::Yaml => serde_norway::from_str(content).map_err(|error| vec![Diagnostic::decode(error.to_string())]),
            | _ => Err(vec![Diagnostic::unsupported(format, Self::NAME)]),
        }
    }
    fn encode(&self, format: &MimeType) -> Result<String, Diagnostic> {
        encode_structured(self, format)
    }
}
impl DocumentCodec for ResearchActivity {
    const NAME: &'static str = "research activity";
    fn decode(content: &str, format: &MimeType) -> Result<Self, Vec<Diagnostic>> {
        match format {
            | MimeType::Json => decode_research_activity_json(content),
            | MimeType::Jsonc => jsonc_parser::parse_to_serde_value::<serde_json::Value>(content, &Default::default())
                .map_err(|error| vec![Diagnostic::decode(error.to_string())])
                .and_then(|value| {
                    serde_json::to_string(&value)
                        .map_err(|error| vec![Diagnostic::decode(error.to_string())])
                        .and_then(|json| decode_research_activity_json(&json))
                }),
            | MimeType::Markdown => Self::from_markdown(content).map_err(|error| vec![Diagnostic::decode(error)]),
            | MimeType::Toml => decode_toml_value(content)
                .map_err(|error| vec![Diagnostic::decode(error)])
                .and_then(|value| {
                    serde_json::to_string(&value)
                        .map_err(|error| vec![Diagnostic::decode(error.to_string())])
                        .and_then(|json| decode_research_activity_json(&json))
                }),
            | MimeType::Yaml => serde_norway::from_str(content).map_err(|error| vec![Diagnostic::decode(error.to_string())]),
            | MimeType::Zon => zon::decode_value(content)
                .map_err(|error| vec![Diagnostic::decode(error.to_string())])
                .and_then(|value| {
                    serde_json::to_string(&value)
                        .map_err(|error| vec![Diagnostic::decode(error.to_string())])
                        .and_then(|json| decode_research_activity_json(&json))
                }),
            | _ => Err(vec![Diagnostic::unsupported(format, Self::NAME)]),
        }
    }
    fn encode(&self, format: &MimeType) -> Result<String, Diagnostic> {
        match format {
            | MimeType::Json | MimeType::Jsonc => serde_json::to_string_pretty(self).map_err(|error| Diagnostic::encode(error.to_string())),
            | MimeType::Markdown => Ok(self.to_markdown()),
            | MimeType::Toml => serde_json::to_value(self)
                .map_err(|error| Diagnostic::encode(error.to_string()))
                .and_then(|value| encode_toml_value(&value).map_err(Diagnostic::encode)),
            | MimeType::Yaml => serde_json::to_string(self)
                .map_err(|error| Diagnostic::encode(error.to_string()))
                .and_then(|json| serde_norway::from_str::<serde_norway::Value>(&json).map_err(|error| Diagnostic::encode(error.to_string())))
                .and_then(|value| serde_norway::to_string(&value).map_err(|error| Diagnostic::encode(error.to_string()))),
            | MimeType::Zon => zon::encode_with_last_key(self, "logbook").map_err(|error| Diagnostic::encode(error.to_string())),
            | _ => Err(Diagnostic::unsupported(format, Self::NAME)),
        }
    }
}
impl DocumentCodec for text::Text {
    const NAME: &'static str = "text";
    fn decode(content: &str, format: &MimeType) -> Result<Self, Vec<Diagnostic>> {
        match format {
            | MimeType::Markdown | MimeType::Text => Ok(Self::from(content)),
            | _ => decode_structured(content, format),
        }
    }
    fn encode(&self, format: &MimeType) -> Result<String, Diagnostic> {
        match format {
            | MimeType::Markdown | MimeType::Text => Ok(self.content.clone()),
            | _ => encode_structured(self, format),
        }
    }
}
fn decode_research_activity_json(content: &str) -> Result<ResearchActivity, Vec<Diagnostic>> {
    // Check the complete input: eserde's streaming reader does not reject trailing JSON.
    serde_json::from_str::<serde::de::IgnoredAny>(content)
        .map_err(|error| vec![Diagnostic::decode(error.to_string())])
        .and_then(|_| {
            eserde::json::from_str::<ResearchActivity>(content).map_err(|errors| {
                errors
                    .iter()
                    .map(|error| Diagnostic::decode(error.message()).with_path(error.path().map(ToString::to_string)))
                    .collect()
            })
        })
}
fn decode_single<T: DeserializeOwned + DocumentCodec>(content: &str, format: &MimeType) -> Result<T, Vec<Diagnostic>> {
    let decoded = match format {
        | MimeType::Json => serde_json::from_str::<OneOrMany<T>>(content).map_err(|error| vec![Diagnostic::decode(error.to_string())]),
        | MimeType::Yaml => serde_norway::from_str::<OneOrMany<T>>(content).map_err(|error| vec![Diagnostic::decode(error.to_string())]),
        | _ => Err(vec![Diagnostic::unsupported(format, T::NAME)]),
    };
    decoded.and_then(|value| match value {
        | OneOrMany::One(value) => Ok(value),
        | OneOrMany::Many(mut values) if values.len() == 1 => values.pop().ok_or_else(|| vec![Diagnostic::expected_one(T::NAME, 0)]),
        | OneOrMany::Many(values) => Err(vec![Diagnostic::expected_one(T::NAME, values.len())]),
    })
}
fn decode_structured<T: DeserializeOwned + DocumentCodec>(content: &str, format: &MimeType) -> Result<T, Vec<Diagnostic>> {
    match format {
        | MimeType::Json => serde_json::from_str(content).map_err(|error| vec![Diagnostic::decode(error.to_string())]),
        | MimeType::Jsonc => jsonc_parser::parse_to_serde_value::<serde_json::Value>(content, &Default::default())
            .map_err(|error| vec![Diagnostic::decode(error.to_string())])
            .and_then(|value| serde_json::from_value(value).map_err(|error| vec![Diagnostic::decode(error.to_string())])),
        | MimeType::Cff | MimeType::Yaml => serde_norway::from_str(content).map_err(|error| vec![Diagnostic::decode(error.to_string())]),
        | MimeType::Zon => zon::decode(content).map_err(|error| vec![Diagnostic::decode(error.to_string())]),
        | _ => Err(vec![Diagnostic::unsupported(format, T::NAME)]),
    }
}
/// Decode a generic structured value in a portable schema format.
pub fn decode_value(content: &str, format: &MimeType) -> Result<serde_json::Value, Diagnostic> {
    match format {
        | MimeType::Json => serde_json::from_str(content).map_err(|error| Diagnostic::decode(error.to_string())),
        | MimeType::Jsonc => jsonc_parser::parse_to_serde_value(content, &Default::default()).map_err(|error| Diagnostic::decode(error.to_string())),
        | MimeType::Toml => decode_toml_value(content).map_err(Diagnostic::decode),
        | MimeType::Yaml => serde_norway::from_str(content).map_err(|error| Diagnostic::decode(error.to_string())),
        | MimeType::Zon => zon::decode_value(content).map_err(|error| Diagnostic::decode(error.to_string())),
        | _ => Err(Diagnostic::unsupported(format, "structured document")),
    }
}
fn encode_structured<T: DocumentCodec + Serialize>(value: &T, format: &MimeType) -> Result<String, Diagnostic> {
    match format {
        | MimeType::Json | MimeType::Jsonc => serde_json::to_string_pretty(value).map_err(|error| Diagnostic::encode(error.to_string())),
        | MimeType::Cff | MimeType::Yaml => serde_norway::to_string(value).map_err(|error| Diagnostic::encode(error.to_string())),
        | MimeType::Zon => zon::encode(value).map_err(|error| Diagnostic::encode(error.to_string())),
        | _ => Err(Diagnostic::unsupported(format, T::NAME)),
    }
}
/// Encode a generic structured value in a portable schema format.
pub fn encode_value(value: &serde_json::Value, format: &MimeType) -> Result<String, Diagnostic> {
    match format {
        | MimeType::Json | MimeType::Jsonc => serde_json::to_string_pretty(value).map_err(|error| Diagnostic::encode(error.to_string())),
        | MimeType::Toml => encode_toml_value(value).map_err(Diagnostic::encode),
        | MimeType::Yaml => serde_norway::to_string(value).map_err(|error| Diagnostic::encode(error.to_string())),
        | MimeType::Zon => zon::encode(value).map_err(|error| Diagnostic::encode(error.to_string())),
        | _ => Err(Diagnostic::unsupported(format, "structured document")),
    }
}
