//! Bounds on the JSON Schemas that callers supply.

/// Most schema checks that run or compile at once. A check cannot be stopped, so it keeps its place until it ends, also when nobody waits.
pub(crate) const MAX_CHECKS: usize = 2;
/// Most work of one check: the work of the schema for one value, times the number of values. It takes about a second.
pub(crate) const MAX_CHECK_WORK: usize = 200_000_000;
/// Largest compiled pattern, in bytes. Patterns run in linear time, and this bounds their memory.
pub(crate) const MAX_PATTERN: usize = 512 * 1024;
/// Deepest nesting of a schema with its references followed. With nested data it decides how much of [`STACK`] a check can use.
pub(crate) const MAX_SCHEMA_DEPTH: usize = 256;
/// Most work for one value: the parts of a schema with every reference followed, each counted as often as it is checked. Without a bound,
/// 40 short definitions can take hours to check.
pub(crate) const MAX_SCHEMA_WORK: usize = 100_000;
/// Stack of the thread that compiles and checks a schema, in bytes. Both call themselves for every level of the schema and the data, and a
/// full stack would end the whole service.
pub(crate) const STACK: usize = 64 * 1024 * 1024;
