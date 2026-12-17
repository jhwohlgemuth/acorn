#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

mod json_patch;
mod unified;

use core::fmt;
pub use json_patch::{DiffValue, JsonPatch, Operation, OperationKind, PointerError, Rfc6902};
pub use unified::unified_diff;

/// Default number of unchanged context lines around each unified hunk.
const DEFAULT_CONTEXT_RADIUS: usize = 3;
/// Default ceiling on sequence-alignment work units for one array comparison.
const DEFAULT_MAX_ALIGNMENT_WORK: usize = 1_000_000;
/// Default nesting depth ceiling; matches `serde_json`'s parser recursion limit.
const DEFAULT_MAX_DEPTH: usize = 128;
/// Default input ceiling for each side of a unified diff (16 MiB).
const DEFAULT_MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;
/// Default line ceiling for each side of a unified diff.
///
/// Line alignment is quadratic in the worst case: interleaved edits took about 4 s at 20,000 lines and 417 s at 200,000
/// lines (x86_64 Linux, release, December 2026), so this ceiling keeps the adversarial case near four seconds.
const DEFAULT_MAX_LINES: usize = 20_000;
/// Default ceiling on JSON values in each compared document.
const DEFAULT_MAX_NODES: usize = 1_000_000;
/// Default ceiling on emitted JSON Patch operations.
const DEFAULT_MAX_OPERATIONS: usize = 100_000;
/// Default ceiling on rendered output bytes (64 MiB).
const DEFAULT_MAX_OUTPUT_BYTES: usize = 64 * 1024 * 1024;
/// How JSON arrays are compared.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum ArrayDiffStrategy {
    /// Compare elements that share an index, then remove or append the length difference.
    #[default]
    Positional,
    /// Align elements with Myers' algorithm and emit index-shifted `add`, `remove` and `replace` operations.
    ///
    /// Alignment is attempted only when `(n + m)²`, for the `n` and `m` elements left after trimming the common prefix
    /// and suffix, fits [`JsonDiffOptions::max_alignment_work`]; otherwise that array is compared positionally. Moves and
    /// copies are never inferred.
    Sequence,
}
/// A deterministic resource limit was exceeded or an output sink failed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum DiffError {
    /// The work needed more than `maximum` units of `limit`.
    LimitExceeded {
        /// The resource that ran out.
        limit: Limit,
        /// The configured ceiling, in the unit [`Limit`] documents.
        maximum: usize,
    },
    /// The output sink returned [`core::fmt::Error`].
    Sink,
}
/// A bounded resource of a diff operation.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum Limit {
    /// Sequence-alignment work units for one array comparison.
    AlignmentWork,
    /// Nesting depth of one JSON document; a scalar root has depth 1.
    Depth,
    /// Bytes of one unified-diff input.
    InputBytes,
    /// Lines of one unified-diff input.
    Lines,
    /// JSON values in one document, counting the root and every nested value.
    Nodes,
    /// Emitted JSON Patch operations.
    Operations,
    /// Bytes of rendered output: compact serialized JSON Patch or unified text.
    OutputBytes,
}
/// Whether unified output marks a final line that lacks a newline.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum MissingNewlineHint {
    /// Omit the marker.
    Omit,
    /// Emit `\ No newline at end of file` after such a line.
    #[default]
    Show,
}
/// Deterministic limits and strategy for bounded JSON Patch generation.
///
/// Every limit is an inclusive ceiling. A zero limit rejects any work that needs the resource; it is never replaced by a
/// default.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct JsonDiffOptions {
    array_strategy: ArrayDiffStrategy,
    max_alignment_work: usize,
    max_depth: usize,
    max_nodes: usize,
    max_operations: usize,
    max_output_bytes: usize,
}
/// Deterministic limits and presentation settings for bounded unified diffs.
///
/// Every limit is an inclusive ceiling applied to each input separately (bytes, lines) or to the rendered text
/// (output bytes). A zero limit rejects any work that needs the resource; it is never replaced by a default.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct UnifiedDiffOptions {
    context_radius: usize,
    max_input_bytes: usize,
    max_lines: usize,
    max_output_bytes: usize,
    missing_newline_hint: MissingNewlineHint,
}
impl core::error::Error for DiffError {}
impl fmt::Display for DiffError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            | Self::LimitExceeded { limit, maximum } => write!(formatter, "diff exceeded the {limit} limit of {maximum}"),
            | Self::Sink => formatter.write_str("diff output sink failed"),
        }
    }
}
impl Default for JsonDiffOptions {
    fn default() -> Self {
        Self::new()
    }
}
impl JsonDiffOptions {
    /// Returns the array comparison strategy.
    #[must_use]
    pub const fn array_strategy(&self) -> ArrayDiffStrategy {
        self.array_strategy
    }
    /// Returns the sequence-alignment work ceiling for one array comparison.
    ///
    /// The positional strategy performs no alignment work. With [`ArrayDiffStrategy::Sequence`], an array whose
    /// worst-case alignment needs more units falls back to positional comparison instead of failing.
    #[must_use]
    pub const fn max_alignment_work(&self) -> usize {
        self.max_alignment_work
    }
    /// Returns the nesting depth ceiling for each document.
    #[must_use]
    pub const fn max_depth(&self) -> usize {
        self.max_depth
    }
    /// Returns the value-count ceiling for each document.
    #[must_use]
    pub const fn max_nodes(&self) -> usize {
        self.max_nodes
    }
    /// Returns the emitted-operation ceiling.
    #[must_use]
    pub const fn max_operations(&self) -> usize {
        self.max_operations
    }
    /// Returns the ceiling on compact serialized patch bytes.
    #[must_use]
    pub const fn max_output_bytes(&self) -> usize {
        self.max_output_bytes
    }
    /// Creates options with the default limits and positional arrays.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            array_strategy: ArrayDiffStrategy::Positional,
            max_alignment_work: DEFAULT_MAX_ALIGNMENT_WORK,
            max_depth: DEFAULT_MAX_DEPTH,
            max_nodes: DEFAULT_MAX_NODES,
            max_operations: DEFAULT_MAX_OPERATIONS,
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
        }
    }
    /// Sets the array comparison strategy.
    #[must_use]
    pub const fn with_array_strategy(self, array_strategy: ArrayDiffStrategy) -> Self {
        Self { array_strategy, ..self }
    }
    /// Sets the sequence-alignment work ceiling for one array comparison.
    #[must_use]
    pub const fn with_max_alignment_work(self, max_alignment_work: usize) -> Self {
        Self { max_alignment_work, ..self }
    }
    /// Sets the nesting depth ceiling for each document.
    #[must_use]
    pub const fn with_max_depth(self, max_depth: usize) -> Self {
        Self { max_depth, ..self }
    }
    /// Sets the value-count ceiling for each document.
    #[must_use]
    pub const fn with_max_nodes(self, max_nodes: usize) -> Self {
        Self { max_nodes, ..self }
    }
    /// Sets the emitted-operation ceiling.
    #[must_use]
    pub const fn with_max_operations(self, max_operations: usize) -> Self {
        Self { max_operations, ..self }
    }
    /// Sets the ceiling on compact serialized patch bytes.
    #[must_use]
    pub const fn with_max_output_bytes(self, max_output_bytes: usize) -> Self {
        Self { max_output_bytes, ..self }
    }
}
impl fmt::Display for Limit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            | Self::AlignmentWork => "alignment work",
            | Self::Depth => "depth",
            | Self::InputBytes => "input byte",
            | Self::Lines => "line",
            | Self::Nodes => "node",
            | Self::Operations => "operation",
            | Self::OutputBytes => "output byte",
        };
        formatter.write_str(name)
    }
}
impl Limit {
    const fn exceeded(self, maximum: usize) -> DiffError {
        DiffError::LimitExceeded { limit: self, maximum }
    }
}
impl Default for UnifiedDiffOptions {
    fn default() -> Self {
        Self::new()
    }
}
impl UnifiedDiffOptions {
    /// Returns the number of unchanged context lines around each hunk.
    #[must_use]
    pub const fn context_radius(&self) -> usize {
        self.context_radius
    }
    /// Returns the byte ceiling for each input.
    #[must_use]
    pub const fn max_input_bytes(&self) -> usize {
        self.max_input_bytes
    }
    /// Returns the line ceiling for each input.
    #[must_use]
    pub const fn max_lines(&self) -> usize {
        self.max_lines
    }
    /// Returns the rendered output byte ceiling.
    #[must_use]
    pub const fn max_output_bytes(&self) -> usize {
        self.max_output_bytes
    }
    /// Returns whether output marks a final line that lacks a newline.
    #[must_use]
    pub const fn missing_newline_hint(&self) -> MissingNewlineHint {
        self.missing_newline_hint
    }
    /// Creates options with the default limits, three context lines and the missing-newline hint.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            context_radius: DEFAULT_CONTEXT_RADIUS,
            max_input_bytes: DEFAULT_MAX_INPUT_BYTES,
            max_lines: DEFAULT_MAX_LINES,
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
            missing_newline_hint: MissingNewlineHint::Show,
        }
    }
    /// Sets the number of unchanged context lines around each hunk.
    #[must_use]
    pub const fn with_context_radius(self, context_radius: usize) -> Self {
        Self { context_radius, ..self }
    }
    /// Sets the byte ceiling for each input.
    #[must_use]
    pub const fn with_max_input_bytes(self, max_input_bytes: usize) -> Self {
        Self { max_input_bytes, ..self }
    }
    /// Sets the line ceiling for each input.
    #[must_use]
    pub const fn with_max_lines(self, max_lines: usize) -> Self {
        Self { max_lines, ..self }
    }
    /// Sets the rendered output byte ceiling.
    #[must_use]
    pub const fn with_max_output_bytes(self, max_output_bytes: usize) -> Self {
        Self { max_output_bytes, ..self }
    }
    /// Sets whether output marks a final line that lacks a newline.
    #[must_use]
    pub const fn with_missing_newline_hint(self, missing_newline_hint: MissingNewlineHint) -> Self {
        Self {
            missing_newline_hint,
            ..self
        }
    }
}

#[cfg(test)]
mod tests;
