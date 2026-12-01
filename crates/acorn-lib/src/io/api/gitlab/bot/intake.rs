//! Pure note preparation and explicit admission without bot handlers or queue workers.
use super::{EventDetails, HookActor, HookPayload, MergeRequestNoteEvent, WebhookDelivery};
use crate::io::{
    api::webhooks::{
        store::{EnqueueStatus, OperationQueue},
        OperationSpec,
    },
    ApiResult,
};
use color_eyre::eyre::eyre;

/// Queue only one selected retained note, preserving the existing durable duplicate identity.
///
/// The caller must verify capture freshness, source/project authority and explicit selection
/// before calling this function. It never advances the poll cursor or processes queued work.
pub fn admit_note(queue: &OperationQueue, source: &EventDetails) -> ApiResult<EnqueueStatus> {
    prepare_note(source).and_then(|operation| match operation {
        | Some(operation) => queue.enqueue_reviewed_spec(&format!("gitlab-event:{}", source.identifier), &operation),
        | None => Err(eyre!("The selected note does not represent a supported intake operation")),
    })
}
/// Prepare the canonical operation represented by one captured merge-request note.
///
/// Unsupported note events yield `None`. No configured bot handler is called, and no
/// queue, cursor, remote branch or callback is touched. Source/project authorization
/// and the content hash belong to the caller's retained capture contract.
pub fn prepare_note(source: &EventDetails) -> ApiResult<Option<OperationSpec>> {
    match MergeRequestNoteEvent::try_from(source) {
        | Ok(_) => match source.note.as_ref() {
            | None => Ok(None),
            | Some(note) => WebhookDelivery {
                delivery_id: format!("gitlab-event:{}", source.identifier),
                event: HookPayload::Note {
                    actor: HookActor::new(
                        source.project_id,
                        source.author_id,
                        &source.author_username,
                        source.author.is_bot || note.author.is_bot,
                    ),
                    note_id: note.identifier,
                    body: note.body.clone(),
                    noteable_type: note.noteable_type.clone(),
                    noteable_id: note.noteable_id,
                    noteable_iid: note.noteable_iid,
                    system: note.system,
                    confidential: note.confidential,
                    internal: note.internal,
                },
            }
            .operation(),
        },
        | Err(_) => Ok(None),
    }
}
