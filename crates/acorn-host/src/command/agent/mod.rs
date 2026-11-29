//! Bounded metadata chat with explicitly selected OpenAI-compatible endpoints.
use super::ask_with;
use acorn_cmd::CancellationToken;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use url::{Host, Url};

/// OpenAI-compatible wire protocol selected by the user.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EndpointMode {
    /// Chat completions, including Ollama's compatible endpoint.
    ChatCompletions,
    /// The Responses protocol.
    Responses,
}
/// Explicit endpoint settings; credentials never belong to this serializable value.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Endpoint {
    /// Exact origin, with HTTPS required outside loopback.
    pub origin: String,
    /// Bounded model selector passed as one argument value.
    pub model: String,
    /// Endpoint request and response shape.
    pub mode: EndpointMode,
    /// Permit only loopback endpoints when offline.
    pub offline: bool,
}
impl Endpoint {
    fn url(&self) -> Result<Url, String> {
        Url::parse(&self.origin)
            .map_err(|_| "Enter a valid endpoint origin".to_string())
            .and_then(|url| {
                if self.origin.len() > 512
                    || url.host_str().is_none()
                    || !(url.scheme() == "https" || url.scheme() == "http" && loopback(&url))
                    || !url.username().is_empty()
                    || url.password().is_some()
                    || url.path() != "/"
                    || url.query().is_some()
                    || url.fragment().is_some()
                {
                    Err("Use an HTTPS origin without a path, credentials, query or fragment; loopback HTTP is also allowed".into())
                } else {
                    Ok(url)
                }
            })
    }
    /// Reject insecure origins, ambiguous URLs and invalid model selectors.
    pub fn validate(&self) -> Result<(), String> {
        self.url().and_then(|url| {
            if self.model.trim().is_empty() || self.model.len() > 256 || self.model.chars().any(char::is_control) {
                Err("Choose a model of 1–256 bytes without control characters".into())
            } else if self.offline && !loopback(&url) {
                Err("Offline mode permits only a local loopback endpoint".into())
            } else {
                Ok(())
            }
        })
    }
}
/// Run metadata chat using a native-resolved credential scoped to this endpoint.
///
/// The companion path, digest and credential are native authority, never caller IPC.
/// Ambient provider credentials are excluded. Offline mode permits loopback only.
pub fn ask_endpoint(
    companion: &Path,
    digest: &str,
    endpoint: &Endpoint,
    credential: Option<&str>,
    context: &Value,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    endpoint.validate().and_then(|()| endpoint.url()).and_then(|url| {
        if !loopback(&url) && credential.is_none_or(str::is_empty) {
            Err("A remote endpoint requires a saved credential for its exact origin and profile".into())
        } else {
            ask_with(companion, digest, None, context, cancellation, endpoint.offline, |command| {
                let mode = match endpoint.mode {
                    | EndpointMode::ChatCompletions => "chat-completions",
                    | EndpointMode::Responses => "responses",
                };
                command
                    .args([
                        "--backend",
                        "openai",
                        "--base-url",
                        url.origin().ascii_serialization().as_str(),
                        "--endpoint-mode",
                        mode,
                    ])
                    .arg(format!("--model={}", endpoint.model))
                    .env("OPENAI_API_KEY", credential.unwrap_or(""))
            })
            .map(|mut value| {
                if let Some(secret) = credential.filter(|secret| !secret.is_empty()) {
                    redact(&mut value, secret);
                }
                value
            })
        }
    })
}
fn loopback(url: &Url) -> bool {
    match url.host() {
        | Some(Host::Ipv4(address)) => address.is_loopback(),
        | Some(Host::Ipv6(address)) => address.is_loopback(),
        | Some(Host::Domain(name)) => name == "localhost",
        | None => false,
    }
}
pub(super) fn redact(value: &mut Value, secret: &str) {
    match value {
        | Value::String(text) => *text = text.replace(secret, "[REDACTED]"),
        | Value::Array(items) => items.iter_mut().for_each(|item| redact(item, secret)),
        | Value::Object(fields) => {
            *fields = core::mem::take(fields)
                .into_iter()
                .map(|(key, mut item)| {
                    redact(&mut item, secret);
                    (key.replace(secret, "[REDACTED]"), item)
                })
                .collect()
        }
        | Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

#[cfg(test)]
mod regression;
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn endpoint(origin: &str) -> Endpoint {
        Endpoint {
            origin: origin.into(),
            model: "fixture-model".into(),
            mode: EndpointMode::ChatCompletions,
            offline: false,
        }
    }

    #[test]
    fn test_endpoint_policy_before_process_creation() {
        for origin in [
            "http://remote.invalid",
            "https://user:secret@remote.invalid",
            "https://remote.invalid/path",
            "https://remote.invalid?key=value",
            "file:///tmp/model",
        ] {
            assert!(endpoint(origin).validate().is_err(), "{origin}");
        }
        let mut remote = endpoint("https://remote.invalid");
        assert!(
            ask_endpoint(Path::new("missing"), "", &remote, None, &json!({}), CancellationToken::new())
                .unwrap_err()
                .contains("saved credential")
        );
        remote.offline = true;
        assert!(remote.validate().unwrap_err().contains("Offline"));
        let mut local = endpoint("http://127.0.0.1:11434");
        local.offline = true;
        assert!(local.validate().is_ok());
    }
    #[cfg(unix)]
    #[test]
    fn test_endpoint_scoped_environment_and_redaction() {
        let body = concat!("if [ \"$1\" = --version ]; then echo 'acorn-cli ", env!("CARGO_PKG_VERSION"), "'; exit; fi\n[ \"$OPENAI_API_KEY\" = synthetic-endpoint-secret ] || exit 8\n[ -z \"${ANTHROPIC_API_KEY-}\" ] || exit 9\n[ -f .env ] || exit 10\nprintf '%s' '{\"result\":{\"text\":\"synthetic-endpoint-secret reply\",\"provenance\":{\"secret\":\"synthetic-endpoint-secret\"}}}'");
        let (_guard, _directory, companion, digest) = super::super::tests::fixture(body);
        let result = ask_endpoint(
            &companion,
            &digest,
            &endpoint("https://example.invalid"),
            Some("synthetic-endpoint-secret"),
            &json!({"message":"fixture"}),
            CancellationToken::new(),
        )
        .unwrap();
        assert!(!result.to_string().contains("synthetic-endpoint-secret"));
        assert_eq!(result.get("text").unwrap(), "[REDACTED] reply");
    }
}
