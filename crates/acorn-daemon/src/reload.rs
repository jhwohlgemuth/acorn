//! Complete ACRE reload validation before the scheduler and assistant service change.
use crate::config::DaemonConfig;
use acorn_acre::WorkflowAction;
use acorn_service::{ServiceError, ServiceErrorKind, ServiceResult};
use std::path::Path;

/// Load one complete replacement and reject settings requiring process restart.
/// ### Errors
/// Returns a bounded, secret-safe service error for malformed configuration, unsupported jobs, or changed listener and TLS settings.
pub fn load(path: &Path, initial: &DaemonConfig) -> ServiceResult<DaemonConfig> {
    DaemonConfig::load(path)
        .map_err(|_| ServiceError::new(ServiceErrorKind::InvalidInput, "daemon configuration is invalid"))
        .and_then(|candidate| {
            let restart_only = candidate.bind() != initial.bind() || candidate.tls() != initial.tls();
            let is_supported = |kind| matches!(kind, WorkflowAction::Check | WorkflowAction::Gather);
            let restart = ServiceError::new(ServiceErrorKind::Unsupported, "daemon listener or TLS settings require restart");
            let unsupported = ServiceError::new(ServiceErrorKind::InvalidInput, "daemon job action has no fixed runner");
            match (restart_only, candidate.jobs().iter().all(|job| is_supported(job.kind()))) {
                | (true, _) => Err(restart),
                | (false, false) => Err(unsupported),
                | (false, true) => Ok(candidate),
            }
        })
}
