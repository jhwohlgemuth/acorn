//! Read-only grounding context: the shared file's ACORN validation, produced by the same portable operation as the Validate tool.
//!
//! It stays with Oakley: the workspace keeps showing an edited file as not validated until the user validates it.
use acorn_core::util::MimeType;
use acorn_web::operations::{example_request, run, Request, Tool};
use acorn_web::session::{SuppliedFile, Workspace};
use serde_json::Value;

/// The selected JSON file, when the workspace holds no current validation of it.
pub(crate) fn unvalidated_selection(workspace: &Workspace) -> Option<SuppliedFile> {
    workspace
        .selected_file()
        .filter(|file| !workspace.is_validated(&file.path) && MimeType::from(file.path.as_str()).is_json())
        .cloned()
}
/// Runs the portable research-activity validation on `content`; `None` outside the browser or on an operation error.
pub(crate) fn validate_activity(content: &str) -> Option<Value> {
    let request = Request {
        input: content.to_owned(),
        ..example_request(Tool::Activity)
    };
    run(Tool::Activity, &request).ok()
}
