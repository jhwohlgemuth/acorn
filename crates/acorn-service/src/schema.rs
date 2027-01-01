//! JSON Schema text of the metadata standards that ACORN models and of browser storage.
use crate::{ServiceError, ServiceErrorKind, ServiceResult};
use acorn_acre::AcreConfiguration;
use acorn_core::prelude::{format, String, ToString};
use acorn_core::util::MimeType;
use acorn_schema::browser_storage::LocalStorage;
use acorn_schema::pid::raid;
use acorn_schema::standard::modelkit::kitfile::Kitfile;
use acorn_schema::standard::rads::ResearchActivity;
use acorn_schema::standard::{cff::Cff, ckan, czml, datacite, dcat, dublin_core::DublinCoreDocument, huwise, invenio, text::Text, Standard};
use core::fmt;
use core::str::FromStr;
use schemars::{schema_for, JsonSchema};

/// Name that selects [`SchemaSource::BrowserStorage`].
const BROWSER_STORAGE: &str = "browser-storage";
/// What a generated schema describes.
///### Example
/// ```
/// use acorn_core::util::MimeType;
/// use acorn_service::SchemaSource;
///
/// let source = "browser-storage".parse::<SchemaSource>().unwrap();
/// assert!(source.schema(&MimeType::Json).unwrap().contains("acorn.v1."));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SchemaSource {
    /// What the browser workspace keeps in local storage.
    BrowserStorage,
    /// Documents of one metadata standard.
    Standard(Standard),
}
impl fmt::Display for SchemaSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            | Self::BrowserStorage => formatter.write_str(BROWSER_STORAGE),
            | Self::Standard(standard) => write!(formatter, "{standard}"),
        }
    }
}
impl From<Standard> for SchemaSource {
    fn from(standard: Standard) -> Self {
        Self::Standard(standard)
    }
}
impl FromStr for SchemaSource {
    type Err = ServiceError;
    /// Reads `browser-storage`, or the name or alias of a standard.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let unknown = || ServiceError::new(ServiceErrorKind::Unsupported, format!("Unsupported schema '{name}'"));
        let standard = || serde_json::from_value::<Standard>(name.into()).map(Self::Standard);
        match name {
            | BROWSER_STORAGE => Ok(Self::BrowserStorage),
            | _ => standard().map_err(|_| unknown()),
        }
    }
}
impl SchemaSource {
    /// Write the schema as deterministic JSON or YAML text.
    pub fn schema(self, format: &MimeType) -> ServiceResult<String> {
        let unsupported = |why: &str| ServiceError::new(ServiceErrorKind::Unsupported, why);
        match self {
            | Self::BrowserStorage => schema_text::<LocalStorage>(format),
            | Self::Standard(standard) => match standard {
                | Standard::ApplicationConfigurationResearchEnablement => schema_text::<AcreConfiguration>(format),
                | Standard::CitationFileFormat => schema_text::<Cff>(format),
                | Standard::Ckan => schema_text::<ckan::Package>(format),
                | Standard::Czml => schema_text::<czml::Document>(format),
                | Standard::Datacite => schema_text::<datacite::Record>(format),
                | Standard::Dcat => schema_text::<dcat::Dataset>(format),
                | Standard::Document | Standard::Text => schema_text::<Text>(format),
                | Standard::DublinCore => schema_text::<DublinCoreDocument>(format),
                | Standard::Huwise => schema_text::<huwise::Dataset>(format),
                | Standard::Invenio => schema_text::<invenio::Record>(format),
                | Standard::Kitfile | Standard::ModelKit => schema_text::<Kitfile>(format),
                | Standard::Oci => Err(unsupported("OCI checking has no single generated schema")),
                | Standard::Raid => schema_text::<raid::Metadata>(format),
                | Standard::ResearchActivityData => schema_text::<ResearchActivity>(format),
            },
        }
    }
}
fn schema_text<T: JsonSchema>(format: &MimeType) -> ServiceResult<String> {
    let schema = schema_for!(T);
    let failed = |syntax: &str, why: String| ServiceError::new(ServiceErrorKind::Internal, format!("Serialize {syntax} schema — {why}"));
    let unsupported = "Schema export supports only JSON or YAML output";
    match format {
        | MimeType::Json => serde_json::to_string_pretty(&schema).map_err(|why| failed("JSON", why.to_string())),
        | MimeType::Yaml => serde_norway::to_string(&schema).map_err(|why| failed("YAML", why.to_string())),
        | _ => Err(ServiceError::new(ServiceErrorKind::Unsupported, unsupported)),
    }
}
