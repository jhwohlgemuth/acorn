//! Shared schema export projection for direct and routed callers.
use crate::io::ApiResult;
use acorn_core::util::MimeType;
use acorn_schema::standard::Standard;
use acorn_service::SchemaSource;

/// Generated schema serialization for modeled metadata standards.
pub trait StandardSchema {
    /// Serialize this standard as deterministic JSON or YAML schema text.
    fn schema(self, format: &MimeType) -> ApiResult<String>;
}
impl StandardSchema for Standard {
    fn schema(self, format: &MimeType) -> ApiResult<String> {
        SchemaSource::from(self).schema(format).map_err(Into::into)
    }
}
