//! Read-only grounding context: the shared file's ACORN validation, produced by the same portable operation as the Validate tool.
use acorn_core::util::MimeType;
use acorn_web::operations::{example_request, run, Request, Tool};
use acorn_web::session::Workspace;
use serde_json::Value;

/// The selected JSON file's path, text and a new validation result, when the workspace holds no current one.
///
/// Runs locally and never leaves the browser; the result joins the projection the user reviews before consenting.
pub(crate) fn missing_validation(workspace: &Workspace) -> Option<(String, String, Value)> {
    let file = workspace.selected_file();
    let current = file
        .and_then(|file| workspace.validations.get(&file.path))
        .filter(|value| value.get("stale") != Some(&Value::Bool(true)));
    file.filter(|file| current.is_none() && MimeType::from(file.path.as_str()).is_json())
        .and_then(|file| validate_activity(&file.content).map(|value| (file.path.clone(), file.content.to_string(), value)))
}
/// Runs the portable research-activity validation on `content`; `None` outside the browser or on an operation error.
pub(crate) fn validate_activity(content: &str) -> Option<Value> {
    let request = Request {
        input: content.to_owned(),
        ..example_request(Tool::Activity)
    };
    run(Tool::Activity, &request).ok()
}
