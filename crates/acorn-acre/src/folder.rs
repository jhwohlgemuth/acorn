//! Registered destination folders, their bucket references, and shared variable references.
use crate::AcreError;
use acorn_core::{OneOrMany, SimpleOrDetailed};
use alloc::{collections::BTreeMap, format, string::String, vec::Vec};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Reference to one configured bucket, by unique identifier or zero-based array index.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(untagged)]
pub enum BucketReference {
    /// Unique bucket identifier.
    Identifier(String),
    /// Zero-based index into the configured `buckets` array.
    Index(usize),
}
/// One registered destination folder shared by intake and reporting.
///
/// A string entry is shorthand for an object with only `id`.
#[derive(Clone, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(from = "SimpleOrDetailed<String, FolderDetailsInput>")]
pub struct Folder {
    /// Stable identifier. Aliases and the default path derive from this value.
    pub id: String,
    /// Routing aliases, including folder names, that resolve to this folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aliases: Option<OneOrMany<String>>,
    /// Destination bucket this folder belongs to. Association never alters path precedence or grants access.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bucket: Option<BucketReference>,
    /// Inline member allowlist for intake authorization.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<OneOrMany<String>>,
    /// Destination index path, relative unless it is an absolute URI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Environment-variable references scoped to this folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variables: Option<VariableReferences>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FolderDetailsInput {
    id: String,
    aliases: Option<OneOrMany<String>>,
    bucket: Option<BucketReference>,
    members: Option<OneOrMany<String>>,
    path: Option<String>,
    variables: Option<VariableReferences>,
}
/// Shared destination resolution settings.
#[derive(Clone, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
pub struct FolderOptions {
    /// Absolute local or remote URI used as the base for relative folder paths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
}
/// Environment-variable references declared at the document root or on one folder.
#[derive(Clone, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
pub struct VariableReferences {
    /// Name of one environment variable holding the member allowlist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<String>,
    /// Operator-defined references keyed by catalog name, valued by environment-variable name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub custom: BTreeMap<String, String>,
}
impl BucketReference {
    /// Return the one item this reference names.
    ///
    /// An index selects by position. An identifier must match exactly one item's name, as returned by `name`.
    pub fn resolve<'a, T>(&self, items: &'a [T], name: impl Fn(&'a T) -> Option<&'a str>) -> Result<&'a T, AcreError> {
        match self {
            | Self::Index(index) => {
                let item = items.get(*index);
                item.ok_or_else(|| AcreError::new(format!("Bucket index {index} does not resolve")))
            }
            | Self::Identifier(identifier) => {
                let matches = items.iter().filter(|item| name(*item) == Some(identifier.as_str())).collect::<Vec<_>>();
                match matches.as_slice() {
                    | [item] => Ok(*item),
                    | _ => Err(AcreError::new(format!("Bucket name '{identifier}' does not resolve uniquely"))),
                }
            }
        }
    }
}
impl Folder {
    /// Return the destination path, defaulting to `<id>/index.json` when none is configured.
    #[must_use]
    pub fn path_or_default(&self) -> String {
        self.path.clone().unwrap_or_else(|| format!("{}/index.json", self.id))
    }
    /// Return whether this folder answers to a canonical identifier or one configured alias.
    #[must_use]
    pub fn selects(&self, selector: &str) -> bool {
        self.id == selector || self.aliases.as_ref().is_some_and(|aliases| aliases.iter().any(|alias| alias == selector))
    }
}
impl From<FolderDetailsInput> for Folder {
    fn from(value: FolderDetailsInput) -> Self {
        let FolderDetailsInput {
            id,
            aliases,
            bucket,
            members,
            path,
            variables,
        } = value;
        Self {
            id,
            aliases,
            bucket,
            members,
            path,
            variables,
        }
    }
}
impl From<SimpleOrDetailed<String, FolderDetailsInput>> for Folder {
    fn from(value: SimpleOrDetailed<String, FolderDetailsInput>) -> Self {
        match value {
            | SimpleOrDetailed::Simple(id) => Self { id, ..Self::default() },
            | SimpleOrDetailed::Detailed(details) => Self::from(details),
        }
    }
}
