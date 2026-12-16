use super::*;

#[test]
fn test_coalescing_finish_transitions() {
    assert_eq!(CoalescingState::Running.finish(), Ok(CoalescingState::Idle));
    assert_eq!(CoalescingState::RunningPending.finish(), Ok(CoalescingState::Queued));
}
#[test]
fn test_coalescing_rejects_invalid_start_and_finish() {
    assert_eq!(
        CoalescingState::Idle.start(),
        Err(CoalescingTransitionError::Start {
            state: CoalescingState::Idle
        })
    );
    assert_eq!(
        CoalescingState::Queued.finish(),
        Err(CoalescingTransitionError::Finish {
            state: CoalescingState::Queued
        })
    );
}
#[test]
fn test_coalescing_start_transition() {
    assert_eq!(CoalescingState::Queued.start(), Ok(CoalescingState::Running));
}
#[test]
fn test_coalescing_trigger_transitions() {
    assert_eq!(CoalescingState::Idle.trigger(), CoalescingState::Queued);
    assert_eq!(CoalescingState::Queued.trigger(), CoalescingState::Queued);
    assert_eq!(CoalescingState::Running.trigger(), CoalescingState::RunningPending);
    assert_eq!(CoalescingState::RunningPending.trigger(), CoalescingState::RunningPending);
}
#[test]
fn test_job_values_use_stable_serialized_spellings() {
    assert_eq!(
        serde_json::to_value([
            JobTrigger::FileChange,
            JobTrigger::Interval,
            JobTrigger::Manual,
            JobTrigger::Replay,
            JobTrigger::Startup,
        ])
        .expect("job triggers"),
        serde_json::json!(["file-change", "interval", "manual", "replay", "startup"])
    );
    assert_eq!(
        serde_json::to_value([
            RunState::Failed,
            RunState::Interrupted,
            RunState::Queued,
            RunState::Running,
            RunState::Succeeded,
        ])
        .expect("run states"),
        serde_json::json!(["failed", "interrupted", "queued", "running", "succeeded"])
    );
    assert_eq!(
        serde_json::to_value([
            CoalescingState::Idle,
            CoalescingState::Queued,
            CoalescingState::Running,
            CoalescingState::RunningPending,
        ])
        .expect("coalescing states"),
        serde_json::json!(["idle", "queued", "running", "running-pending"])
    );
}
#[test]
fn test_run_state_classifies_terminal_states() {
    assert!(!RunState::Queued.is_terminal());
    assert!(!RunState::Running.is_terminal());
    assert!(RunState::Failed.is_terminal());
    assert!(RunState::Interrupted.is_terminal());
    assert!(RunState::Succeeded.is_terminal());
}
