//! Read-only grounding context: the shared file's ACORN validation, produced by the same portable operation as the Validate tool.
use super::format_of;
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
    let request = |content: &str| Request {
        input: content.to_owned(),
        ..example_request(Tool::Activity)
    };
    file.filter(|file| current.is_none() && format_of(&file.path) == "json").and_then(|file| {
        run(Tool::Activity, &request(&file.content))
            .ok()
            .map(|value| (file.path.clone(), file.content.to_string(), value))
    })
}
