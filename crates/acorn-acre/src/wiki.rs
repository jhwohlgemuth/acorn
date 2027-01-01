//! Planning wikis designated by an ACRE document.
use crate::{bucket::BucketSourceInput, AcreError, BucketSource};
use acorn_core::SimpleOrDetailed;
use alloc::string::String;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

type WikiInput = SimpleOrDetailed<String, WikiDetailsInput>;
/// Designated planning wiki.
///
/// A string entry is shorthand for an object with only `source`.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(try_from = "WikiInput")]
pub struct Wiki {
    /// Wiki name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Wiki description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Repository or folder that holds a `.wiki` folder, or the `.wiki` folder itself, classified by the same rules as a bucket source
    pub source: BucketSource,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct WikiDetailsInput {
    name: Option<String>,
    description: Option<String>,
    source: BucketSourceInput,
}
impl TryFrom<&str> for Wiki {
    type Error = AcreError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        BucketSource::classify(value, "wiki").map(|source| Self {
            name: None,
            description: None,
            source,
        })
    }
}
impl TryFrom<WikiInput> for Wiki {
    type Error = AcreError;

    fn try_from(value: WikiInput) -> Result<Self, Self::Error> {
        match value {
            | SimpleOrDetailed::Simple(source) => Self::try_from(source.as_str()),
            | SimpleOrDetailed::Detailed(WikiDetailsInput { name, description, source }) => {
                let classified = match source {
                    | SimpleOrDetailed::Simple(value) => BucketSource::classify(&value, "wiki"),
                    | SimpleOrDetailed::Detailed(repository) => Ok(repository),
                };
                classified.map(|source| Self { name, description, source })
            }
        }
    }
}
