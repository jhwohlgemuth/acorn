//! References to environment variables, written `${NAME}`.
//!
//! ACRE never holds a secret value. An attribute that needs one names the environment variable that holds it, and the host
//! reads that variable when the value is used.
use crate::error::AcreError;
use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
};
use core::{fmt, str::FromStr};
use schemars::{generate::SchemaGenerator, json_schema, JsonSchema, Schema};
use serde::{Deserialize, Serialize};

/// JSON Schema pattern accepted for an [`EnvironmentReference`].
const ENVIRONMENT_REFERENCE_PATTERN: &str = r"^\$\{[A-Za-z_][A-Za-z0-9_]*\}$";
/// Name of an environment variable whose value is supplied at use, written `${NAME}`.
///
/// `NAME` starts with an ASCII letter or `_` and continues with ASCII letters, digits or `_`. Anything else, including a
/// literal secret, is rejected when parsed.
/// ### Example
/// ```
/// use acorn_acre::EnvironmentReference;
///
/// let reference: EnvironmentReference = "${OPENAI_API_KEY}".parse().unwrap();
/// assert_eq!(reference.name(), "OPENAI_API_KEY");
/// assert_eq!(reference.to_string(), "${OPENAI_API_KEY}");
/// assert!("sk-literal-key".parse::<EnvironmentReference>().is_err());
/// ```
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct EnvironmentReference {
    name: String,
}
impl EnvironmentReference {
    /// Return the referenced environment-variable name, without `${` and `}`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}
impl fmt::Display for EnvironmentReference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "${{{}}}", self.name)
    }
}
impl FromStr for EnvironmentReference {
    type Err = AcreError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let name = value
            .strip_prefix("${")
            .and_then(|rest| rest.strip_suffix('}'))
            .filter(|name| is_environment_name(name));
        name.map(|name| Self { name: name.to_string() })
            .ok_or_else(|| AcreError::new("Expected an environment-variable reference such as ${API_KEY}; literal values are not accepted"))
    }
}
impl JsonSchema for EnvironmentReference {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("EnvironmentReference")
    }
    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        let description = format!("Environment-variable reference written as ${{NAME}}, matching {ENVIRONMENT_REFERENCE_PATTERN}");
        json_schema!({"type": "string", "pattern": ENVIRONMENT_REFERENCE_PATTERN, "description": description})
    }
    fn inline_schema() -> bool {
        true
    }
}
impl TryFrom<String> for EnvironmentReference {
    type Error = AcreError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}
impl From<EnvironmentReference> for String {
    fn from(value: EnvironmentReference) -> Self {
        value.to_string()
    }
}
/// Whether `value` is a portable environment-variable name: an ASCII letter or `_`, then ASCII letters, digits or `_`.
pub(crate) fn is_environment_name(value: &str) -> bool {
    let mut characters = value.chars();
    characters.next().is_some_and(|first| first == '_' || first.is_ascii_alphabetic())
        && characters.all(|character| character == '_' || character.is_ascii_alphanumeric())
}
