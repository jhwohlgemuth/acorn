//! Portable daemon run states and deterministic run coalescing.
//!
//! Job identifiers and schedules are ACRE values owned by `acorn-acre`.
use core::fmt;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Queue state used to collapse repeated triggers into at most one pending run.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoalescingState {
    /// No run is queued or active.
    Idle,
    /// One run is ready to start.
    Queued,
    /// One run is active with no pending rerun.
    Running,
    /// One run is active and one rerun is pending.
    RunningPending,
}
/// Invalid coalescing state transition.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CoalescingTransitionError {
    /// A run cannot finish from the supplied state.
    Finish {
        /// State that rejected the transition.
        state: CoalescingState,
    },
    /// A run cannot start from the supplied state.
    Start {
        /// State that rejected the transition.
        state: CoalescingState,
    },
}
/// Cause recorded for one daemon job run.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum JobTrigger {
    /// A watched input changed.
    FileChange,
    /// A configured interval elapsed.
    Interval,
    /// An operator requested a new run.
    Manual,
    /// An operator replayed an earlier run.
    Replay,
    /// The daemon started with the job enabled.
    Startup,
}
/// Durable lifecycle state for one daemon job run.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RunState {
    /// The run completed unsuccessfully.
    Failed,
    /// The daemon stopped while the run was active.
    Interrupted,
    /// The run is waiting for the global worker.
    Queued,
    /// The run is active.
    Running,
    /// The run completed successfully.
    Succeeded,
}
impl CoalescingState {
    /// Finish the active run and expose any coalesced rerun
    pub const fn finish(self) -> Result<Self, CoalescingTransitionError> {
        match self {
            | Self::Running => Ok(Self::Idle),
            | Self::RunningPending => Ok(Self::Queued),
            | state => Err(CoalescingTransitionError::Finish { state }),
        }
    }
    /// Start the single queued run
    pub const fn start(self) -> Result<Self, CoalescingTransitionError> {
        match self {
            | Self::Queued => Ok(Self::Running),
            | state => Err(CoalescingTransitionError::Start { state }),
        }
    }
    /// Submit a trigger while retaining at most one queued or pending run.
    #[must_use]
    pub const fn trigger(self) -> Self {
        match self {
            | Self::Idle | Self::Queued => Self::Queued,
            | Self::Running | Self::RunningPending => Self::RunningPending,
        }
    }
}
impl core::error::Error for CoalescingTransitionError {}
impl fmt::Display for CoalescingTransitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            | Self::Finish { state } => write!(formatter, "cannot finish a run from {state:?}"),
            | Self::Start { state } => write!(formatter, "cannot start a run from {state:?}"),
        }
    }
}
impl RunState {
    /// Return whether the run has a durable final outcome.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Failed | Self::Interrupted | Self::Succeeded)
    }
}

#[cfg(test)]
mod tests;
