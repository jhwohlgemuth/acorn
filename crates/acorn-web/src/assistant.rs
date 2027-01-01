//! Oakley browser assistant: the selected-source projection and consent record of the contract with the assistant service (`assistant/contract.md`).
use acorn_analysis::CheckDiagnostic;
use acorn_core::util::MimeType;
use acorn_web::session::{SuppliedFile, Workspace};
use acorn_web::util::constants::assistant::{DIAGNOSTIC_LIMIT, LABEL_LIMIT, LOOPBACK, REPLY_LIMIT, SOURCE_LIMIT, TURNS_LIMIT, TURN_COUNT};
use display::ReplyView;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub(crate) mod capability;
pub(crate) mod context;
pub(crate) mod display;
pub(crate) mod fixes;
pub(crate) mod notes;
pub(crate) mod review;

/// What one chat reply means for the panel.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ChatOutcome {
    /// The session expired or was refused: drop it, consent and the conversation.
    Expired,
    /// A user-facing failure; the conversation stays.
    Failed(String),
    /// Too many requests: how many seconds to wait before the next one.
    Limited(u64),
    /// A checked reply to add as an assistant turn.
    Reply(ReplyView),
    /// The reply names another provider or model: discard it and clear consent.
    ServiceChanged,
}
/// What the user agreed to send, and where; Send is enabled only while the current record equals the confirmed one.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct Consent {
    /// Service origin the messages go to.
    pub origin: String,
    /// The connected service's model.
    pub model: String,
    /// The connected service's provider kind.
    pub provider: String,
    /// Whether the loaded content goes along with the messages.
    pub shares: bool,
}
/// A connected assistant service session, held in page memory only.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct Service {
    /// Operator's data handling statement, shown before consent.
    pub data_handling: String,
    /// Configured model.
    pub model: String,
    /// Exact service origin.
    pub origin: String,
    /// Configured provider kind.
    pub provider: String,
    /// Opaque session bearer. It is never written out, so a copy in another window has none.
    #[serde(skip)]
    pub session: String,
}
/// The `source` object of a chat request: exactly the selected text and its bounded validation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct SharedSource {
    /// The selected file's exact text.
    pub content: String,
    /// `sha256:` and the lowercase hex digest of `content`.
    pub fingerprint: String,
    /// Document format, from the path extension.
    pub format: &'static str,
    /// Workspace path, used as a name only.
    pub label: String,
    /// Current validation result, when one exists and is not stale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation: Option<SharedValidation>,
}
/// Bounded validation projection.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct SharedValidation {
    /// Real number of diagnostics, including any left out.
    pub diagnostic_count: usize,
    /// The first diagnostics that fit.
    pub diagnostics: Vec<CheckDiagnostic>,
    /// Whether any diagnostic was left out.
    pub truncated: bool,
    /// Whether the file validated.
    pub valid: bool,
}
impl ChatOutcome {
    /// Maps a `/v1/chat` status and body, checking a reply against the source that was sent.
    pub(crate) fn from_reply(status: u16, body: &Value, sent: Option<&SharedSource>, service: &Service) -> Self {
        let retry = body.get("retry_after").and_then(Value::as_u64).unwrap_or(5);
        match (status, body.get("error").and_then(Value::as_str)) {
            | (200, _) => Self::checked(body, sent, service),
            | (401, _) => Self::Expired,
            | (413, _) => Self::Failed("The message and the shared content are too large for the assistant service.".into()),
            | (429, Some("busy")) => Self::Failed(format!("Oakley is still answering. Try again in {retry} seconds.")),
            | (429, _) => Self::Limited(retry.max(1)),
            | (502, _) => Self::Failed("The model provider failed. Try again later.".into()),
            | (504, _) => Self::Failed("The assistant service timed out.".into()),
            | (status, _) => Self::Failed(format!("The assistant service answered with status {status}.")),
        }
    }
    fn checked(body: &Value, sent: Option<&SharedSource>, service: &Service) -> Self {
        let provenance = json!({"provider": service.provider, "model": service.model});
        match (body.get("provenance") == Some(&provenance), ReplyView::from_body(body, sent)) {
            | (false, _) => Self::ServiceChanged,
            | (true, Ok(view)) => Self::Reply(view),
            | (true, Err(why)) => Self::Failed(why),
        }
    }
}
impl Service {
    /// Checks a `/v1/sessions` reply from `origin`.
    pub(crate) fn from_reply(origin: &str, status: u16, body: &Value) -> Result<Self, String> {
        let text = |pointer: &str| body.pointer(pointer).and_then(Value::as_str).unwrap_or_default().to_owned();
        let service = Self {
            data_handling: text("/service/data_handling"),
            model: text("/service/model"),
            origin: origin.to_owned(),
            provider: text("/service/provider"),
            session: text("/session"),
        };
        let session_ok = service.session.len() == 43
            && service
                .session
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
        let described = ["acp", "fixture", "openai-compatible"].contains(&service.provider.as_str())
            && !service.model.is_empty()
            && !service.data_handling.is_empty();
        match (status, session_ok && described) {
            | (201, true) => Ok(service),
            | (201, false) => Err("The assistant service sent an unexpected session reply.".into()),
            | (401, _) => Err("The access bearer was refused.".into()),
            | (429, _) => Err("Too many connection attempts. Try again in a minute.".into()),
            | (status, _) => Err(format!("The assistant service answered with status {status}.")),
        }
    }
}
impl SharedSource {
    /// Projects the selected file and its current validation; `Err` when the text alone exceeds the source budget.
    pub(crate) fn project(file: &SuppliedFile, validation: Option<&Value>) -> Result<Self, String> {
        let bare = Self {
            content: file.content.to_string(),
            fingerprint: fingerprint(&file.content),
            format: format_of(&file.path),
            label: label_of(&file.path),
            validation: None,
        };
        let current = validation.filter(|value| value.get("stale") != Some(&Value::Bool(true)) && value.get("valid").is_some_and(Value::is_boolean));
        let fits = bare.size() <= SOURCE_LIMIT;
        let too_large = format!(
            "{} is larger than the 120 KiB that can be shared. Choose a smaller file or turn off sharing.",
            file.path
        );
        match (fits, current) {
            | (true, Some(value)) => Ok(bare.with_validation(value)),
            | (true, None) => Ok(bare),
            | (false, _) => Err(too_large),
        }
    }
    /// Serialized size in bytes.
    pub(crate) fn size(&self) -> usize {
        serde_json::to_vec(self).map_or(usize::MAX, |bytes| bytes.len())
    }
    fn with_validation(self, value: &Value) -> Self {
        let raw = value.get("diagnostics").and_then(Value::as_array).cloned().unwrap_or_default();
        let projected = raw.iter().filter_map(shared_diagnostic).take(DIAGNOSTIC_LIMIT).collect::<Vec<_>>();
        let empty = Self {
            validation: Some(SharedValidation {
                diagnostic_count: raw.len(),
                diagnostics: Vec::new(),
                truncated: true,
                valid: value.get("valid").and_then(Value::as_bool).unwrap_or(false),
            }),
            ..self
        };
        let room = SOURCE_LIMIT.saturating_sub(empty.size());
        let sizes = projected
            .iter()
            .map(|item| serde_json::to_vec(item).map_or(usize::MAX, |bytes| bytes.len().saturating_add(1)));
        let kept = sizes
            .scan(0usize, |total, size| {
                *total = total.saturating_add(size);
                Some(*total)
            })
            .take_while(|total| *total <= room)
            .count();
        let diagnostics = projected.into_iter().take(kept).collect::<Vec<_>>();
        let validation = empty.validation.clone().map(|base| SharedValidation {
            truncated: diagnostics.len() < raw.len(),
            diagnostics,
            ..base
        });
        Self { validation, ..empty }
    }
}
/// Builds the start of a `/v1/chat` body: the message, the newest turns that fit, and the shared source.
pub(crate) fn chat_body(message: &str, turns: &[Value], source: Option<&SharedSource>) -> Value {
    let recent = recent_turns(turns);
    match source {
        | Some(source) => json!({"message": message, "turns": recent, "source": source}),
        | None => json!({"message": message, "turns": recent}),
    }
}
fn clip(value: &str, limit: usize) -> String {
    value.chars().take(limit).collect()
}
/// `sha256:` followed by the lowercase hex SHA-256 of the UTF-8 bytes.
pub(crate) fn fingerprint(content: &str) -> String {
    format!("sha256:{:x}", Sha256::digest(content.as_bytes()))
}
/// Contract document format for a workspace path.
pub(crate) fn format_of(path: &str) -> &'static str {
    MimeType::from(path).document_format().unwrap_or("other")
}
/// The path, keeping its last 256 characters when it is longer.
fn label_of(path: &str) -> String {
    let count = path.chars().count();
    path.chars().skip(count.saturating_sub(LABEL_LIMIT)).collect()
}
/// The newest of `turns` that fit 18 entries and 24 KiB, oldest first.
pub(crate) fn recent_turns(turns: &[Value]) -> Vec<Value> {
    let history = turns
        .iter()
        .filter_map(|turn| {
            let text = turn.get("text").and_then(Value::as_str).filter(|text| !text.is_empty());
            let role = match turn.get("role").and_then(Value::as_str) {
                | Some("user") => Some(("user", 8192)),
                | Some(_) => Some(("assistant", REPLY_LIMIT)),
                | None => None,
            };
            role.zip(text)
                .map(|((role, limit), text)| json!({"role": role, "text": clip(text, limit)}))
        })
        .collect::<Vec<_>>();
    let newest = history.into_iter().rev().take(TURN_COUNT).collect::<Vec<_>>();
    let sizes = newest
        .iter()
        .map(|turn| serde_json::to_vec(turn).map_or(usize::MAX, |bytes| bytes.len().saturating_add(1)));
    let kept = sizes
        .scan(2usize, |total, size| {
            *total = total.saturating_add(size);
            Some(*total)
        })
        .take_while(|total| *total <= TURNS_LIMIT)
        .count();
    newest.into_iter().take(kept).rev().collect()
}
/// The loaded file that a request named `label`, while it still holds the text with this fingerprint.
pub(crate) fn reviewed_file<'a>(workspace: &'a Workspace, label: &str, original: &str) -> Option<&'a SuppliedFile> {
    let is_shortened = label.chars().count() == LABEL_LIMIT;
    let is_reviewed = |file: &&SuppliedFile| fingerprint(&file.content) == original;
    let is_named = |file: &&SuppliedFile| is_shortened && file.path.ends_with(label);
    let exact = workspace.files.iter().find(|file| file.path == label);
    exact
        .or_else(|| workspace.files.iter().filter(is_named).find(is_reviewed))
        .filter(is_reviewed)
}
/// The exact service origin the user typed, or `None` when it is not HTTPS (or HTTP on loopback) without a path.
pub(crate) fn service_origin(value: &str) -> Option<String> {
    let trimmed = value.trim().trim_end_matches('/');
    let (scheme, authority) = trimmed.split_once("://").unwrap_or_default();
    let host = authority
        .rsplit_once(':')
        .filter(|(_, port)| !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()))
        .map_or(authority, |(host, _)| host);
    let plain = !authority.is_empty() && !authority.contains(['/', '?', '#', '@', ' ', '\\']);
    let allowed = scheme == "https" || (scheme == "http" && LOOPBACK.contains(&host));
    (plain && allowed && !host.is_empty()).then(|| trimmed.to_ascii_lowercase())
}
/// Projects one WASM diagnostic, or `None` when a field is outside the contract's enumerations. Free-form parameters are never sent.
pub(crate) fn shared_diagnostic(value: &Value) -> Option<CheckDiagnostic> {
    let text = |name: &str, limit: usize| value.get(name).and_then(Value::as_str).map(|item| clip(item, limit));
    let projected = json!({
        "category": value.get("category"),
        "code": text("code", 128),
        "kind": value.get("kind"),
        "message": text("message", 1024),
        "path": text("path", 512),
        "severity": value.get("severity"),
    });
    serde_json::from_value::<CheckDiagnostic>(projected)
        .ok()
        .filter(|diagnostic| !diagnostic.message.is_empty())
}
/// User-facing text for a transport failure in a browser or in ACORN Desktop.
pub(crate) fn transport_error(why: &str) -> String {
    match why {
        | "busy" => "Oakley is still working on another request. Wait for it or cancel it.".into(),
        | "cancelled" => "Cancelled".into(),
        | "offline" => "Offline allows only an assistant service on this computer.".into(),
        | "unreachable" => "The assistant service is unavailable. Check that it is running and that its origin is correct.".into(),
        | _ => "The assistant service is unavailable. Check its origin and that it allows this page.".into(),
    }
}

#[cfg(test)]
#[path = "tests/assistant.rs"]
mod tests;
