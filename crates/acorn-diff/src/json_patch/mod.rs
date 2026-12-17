//! Deterministic [RFC 6902 JSON Patch](https://www.rfc-editor.org/rfc/rfc6902) primitives.
use crate::{ArrayDiffStrategy, DiffError, JsonDiffOptions, Limit};
use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec::{self, Vec},
};
use core::{cmp, fmt, slice};
use serde::{Serialize, Serializer};
use serde_json::Value;
use similar::{
    algorithms::{myers, Capture, Replace},
    DiffTag,
};

/// Length of the empty serialized patch, `[]`.
const EMPTY_PATCH_BYTES: usize = 2;
/// Computes deterministic patches between JSON values.
pub trait DiffValue {
    /// Compute a patch that transforms this value into `after`.
    fn diff(&self, after: &Self) -> JsonPatch;
}
trait DiffValueAt {
    fn diff_at(&self, after: &Value, path: &str, collector: &mut Collector) -> Result<(), DiffError>;
    fn diff_changed_at(&self, after: &Value, path: &str, collector: &mut Collector) -> Result<(), DiffError>;
}
/// Creates validated [RFC 6902](https://www.rfc-editor.org/rfc/rfc6902) operations.
///
/// [`Operation`] has the same constructors and [`Operation::kind`] as inherent methods; this trait delegates to them
/// and remains for compatibility.
pub trait Rfc6902: Sized {
    /// Creates an `add` operation.
    fn add(path: impl Into<String>, value: Value) -> Result<Self, PointerError>;
    /// Creates a `copy` operation.
    fn copy(from: impl Into<String>, path: impl Into<String>) -> Result<Self, PointerError>;
    /// Returns this operation's kind.
    fn kind(&self) -> OperationKind;
    /// Creates a `move` operation.
    fn move_(from: impl Into<String>, path: impl Into<String>) -> Result<Self, PointerError>;
    /// Creates a `remove` operation.
    fn remove(path: impl Into<String>) -> Result<Self, PointerError>;
    /// Creates a `replace` operation.
    fn replace(path: impl Into<String>, value: Value) -> Result<Self, PointerError>;
    /// Creates a `test` operation.
    fn test(path: impl Into<String>, value: Value) -> Result<Self, PointerError>;
}
/// The RFC 6902 operation represented by an [`Operation`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OperationKind {
    /// Adds a value.
    Add,
    /// Copies a value.
    Copy,
    /// Moves a value.
    Move,
    /// Removes a value.
    Remove,
    /// Replaces a value.
    Replace,
    /// Tests a value.
    Test,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum OperationRepr {
    Add { path: String, value: Value },
    Copy { from: String, path: String },
    Move { from: String, path: String },
    Remove { path: String },
    Replace { path: String, value: Value },
    Test { path: String, value: Value },
}
/// An invalid JSON Pointer or move relationship.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PointerError {
    /// A pointer contains a `~` escape other than `~0` or `~1`.
    InvalidEscape(String),
    /// A pointer is not empty and does not begin with `/`.
    MissingLeadingSlash(String),
    /// A move destination is a child of its source.
    MoveIntoChild {
        /// Source pointer.
        from: String,
        /// Destination pointer.
        path: String,
    },
}
/// A [`fmt::Write`] sink that only counts bytes.
struct ByteCount(usize);
/// Accumulates generated operations and enforces optional limits as each one is emitted.
struct Collector {
    limits: Option<JsonDiffOptions>,
    operations: Vec<Operation>,
    output_bytes: usize,
    visited: usize,
}
/// A deterministic sequence of RFC 6902 operations.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct JsonPatch(Vec<Operation>);
/// A validated RFC 6902 operation.
#[derive(Clone, Debug, PartialEq)]
pub struct Operation(OperationRepr);
impl fmt::Write for ByteCount {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0 = self.0.saturating_add(text.len());
        Ok(())
    }
}
impl Collector {
    /// Creates a collector that enforces `limits`, or rejects at once when even the empty patch `[]` is too long.
    fn bounded(limits: JsonDiffOptions) -> Result<Self, DiffError> {
        let collector = Self {
            limits: Some(limits),
            output_bytes: EMPTY_PATCH_BYTES,
            ..Self::unbounded()
        };
        match EMPTY_PATCH_BYTES > limits.max_output_bytes {
            | true => Err(Limit::OutputBytes.exceeded(limits.max_output_bytes)),
            | false => Ok(collector),
        }
    }
    /// Returns the alignment-work ceiling when the sequence strategy is selected.
    fn alignment_budget(&self) -> Option<usize> {
        self.limits
            .filter(|limits| limits.array_strategy == ArrayDiffStrategy::Sequence)
            .map(|limits| limits.max_alignment_work)
    }
    fn into_patch(self) -> JsonPatch {
        JsonPatch(self.operations)
    }
    /// Appends `operation` only when it fits within every limit, so a failure never leaves a partial patch to return.
    fn push(&mut self, operation: Operation) -> Result<(), DiffError> {
        let admitted = match self.limits {
            | None => Ok(()),
            | Some(limits) => {
                let operations = self.operations.len().saturating_add(1);
                let separator = usize::from(!self.operations.is_empty());
                let output_bytes = self.output_bytes.saturating_add(separator).saturating_add(operation.serialized_len());
                match (operations > limits.max_operations, output_bytes > limits.max_output_bytes) {
                    | (true, _) => Err(Limit::Operations.exceeded(limits.max_operations)),
                    | (_, true) => Err(Limit::OutputBytes.exceeded(limits.max_output_bytes)),
                    | _ => {
                        self.output_bytes = output_bytes;
                        Ok(())
                    }
                }
            }
        };
        admitted.map(|()| self.operations.push(operation))
    }
    const fn unbounded() -> Self {
        Self {
            limits: None,
            operations: Vec::new(),
            output_bytes: 0,
            visited: 0,
        }
    }
    /// Counts one compared pair of differing values against the node limit.
    fn visit(&mut self) -> Result<(), DiffError> {
        self.visited = self.visited.saturating_add(1);
        match self.limits {
            | Some(limits) if self.visited > limits.max_nodes => Err(Limit::Nodes.exceeded(limits.max_nodes)),
            | _ => Ok(()),
        }
    }
}
impl JsonDiffOptions {
    /// Computes a patch that transforms `before` into `after` within these limits.
    ///
    /// Both documents are preflighted for depth and value count before any comparison. Operations and their compact
    /// serialized bytes, including the enclosing `[` and `]`, are counted as they are emitted. A failure returns the
    /// first exceeded [`Limit`] and no partial patch.
    ///
    /// # Errors
    ///
    /// Returns [`DiffError::LimitExceeded`] when either document, the visited values, the emitted operations or the
    /// serialized patch would exceed a configured ceiling.
    ///
    /// ```
    /// use acorn_diff::{DiffError, JsonDiffOptions, Limit};
    /// use serde_json::json;
    ///
    /// let options = JsonDiffOptions::new().with_max_operations(1);
    /// let patch = options.diff(&json!({"a": 1}), &json!({"a": 2})).expect("one operation fits");
    /// assert_eq!(patch.operations().len(), 1);
    /// let error = options.diff(&json!({"a": 1}), &json!({"b": 2})).expect_err("two operations do not fit");
    /// assert_eq!(error, DiffError::LimitExceeded { limit: Limit::Operations, maximum: 1 });
    /// ```
    pub fn diff(&self, before: &Value, after: &Value) -> Result<JsonPatch, DiffError> {
        self.preflight(before)
            .and_then(|()| self.preflight(after))
            .and_then(|()| Collector::bounded(*self))
            .and_then(|mut collector| before.diff_at(after, "", &mut collector).map(|()| collector.into_patch()))
    }
    /// Rejects a document whose depth or value count exceeds these options, without recursion.
    ///
    /// The pending stack never holds more than [`JsonDiffOptions::max_nodes`] entries, and children are counted before
    /// they are queued, so an over-limit container is rejected without visiting its members.
    fn preflight(&self, root: &Value) -> Result<(), DiffError> {
        let mut outcome = self.admit(1, 1);
        let mut nodes = 1_usize;
        let mut pending: Vec<(&Value, usize)> = match outcome {
            | Ok(()) => alloc::vec![(root, 1)],
            | Err(_) => Vec::new(),
        };
        while let (Ok(()), Some((value, depth))) = (outcome, pending.pop()) {
            let child_depth = depth.saturating_add(1);
            let children = child_count(value);
            nodes = nodes.saturating_add(children);
            outcome = match children {
                | 0 => Ok(()),
                | _ => self.admit(child_depth, nodes),
            };
            match (outcome, value) {
                | (Ok(()), Value::Array(items)) => items.iter().for_each(|child| pending.push((child, child_depth))),
                | (Ok(()), Value::Object(members)) => members.values().for_each(|child| pending.push((child, child_depth))),
                | _ => {}
            }
        }
        outcome
    }
    fn admit(&self, depth: usize, nodes: usize) -> Result<(), DiffError> {
        match (depth > self.max_depth, nodes > self.max_nodes) {
            | (true, _) => Err(Limit::Depth.exceeded(self.max_depth)),
            | (_, true) => Err(Limit::Nodes.exceeded(self.max_nodes)),
            | _ => Ok(()),
        }
    }
}
impl Extend<Operation> for JsonPatch {
    fn extend<T: IntoIterator<Item = Operation>>(&mut self, operations: T) {
        self.0.extend(operations);
    }
}
impl FromIterator<Operation> for JsonPatch {
    fn from_iter<T: IntoIterator<Item = Operation>>(operations: T) -> Self {
        Self(operations.into_iter().collect())
    }
}
impl IntoIterator for JsonPatch {
    type IntoIter = vec::IntoIter<Operation>;
    type Item = Operation;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
impl JsonPatch {
    /// Creates a patch that applies `operations` in order.
    ///
    /// ```
    /// use acorn_diff::{JsonPatch, Operation};
    /// use serde_json::json;
    ///
    /// let patch = JsonPatch::from_operations(vec![
    ///     Operation::add("/name", json!("ACORN")).expect("valid pointer"),
    ///     Operation::remove("/draft").expect("valid pointer"),
    /// ]);
    /// assert_eq!(patch.len(), 2);
    /// let paths = patch.iter().map(Operation::path).collect::<Vec<_>>();
    /// assert_eq!(paths, ["/name", "/draft"]);
    /// ```
    #[must_use]
    pub const fn from_operations(operations: Vec<Operation>) -> Self {
        Self(operations)
    }
    /// Consumes the patch and returns its operations in order.
    #[must_use]
    pub fn into_operations(self) -> Vec<Operation> {
        self.0
    }
    /// Returns whether the patch has no operations.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Iterates over the operations in order.
    pub fn iter(&self) -> slice::Iter<'_, Operation> {
        self.0.iter()
    }
    /// Returns the number of operations.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }
    /// Returns the patch operations.
    #[must_use]
    pub fn operations(&self) -> &[Operation] {
        &self.0
    }
}
impl<'patch> IntoIterator for &'patch JsonPatch {
    type IntoIter = slice::Iter<'patch, Operation>;
    type Item = &'patch Operation;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
impl Operation {
    /// Creates an `add` operation.
    ///
    /// # Errors
    ///
    /// Returns [`PointerError`] when `path` is not a valid JSON Pointer.
    pub fn add(path: impl Into<String>, value: Value) -> Result<Self, PointerError> {
        validated(path.into()).map(|path| Self(OperationRepr::Add { path, value }))
    }
    /// Creates a `copy` operation.
    ///
    /// # Errors
    ///
    /// Returns [`PointerError`] when `from` or `path` is not a valid JSON Pointer.
    pub fn copy(from: impl Into<String>, path: impl Into<String>) -> Result<Self, PointerError> {
        validated(from.into()).and_then(|from| validated(path.into()).map(|path| Self(OperationRepr::Copy { from, path })))
    }
    /// Returns this operation's kind.
    #[must_use]
    pub fn kind(&self) -> OperationKind {
        OperationKind::from(&self.0)
    }
    /// Creates a `move` operation.
    ///
    /// # Errors
    ///
    /// Returns [`PointerError`] when a pointer is invalid or `path` is a child of `from`.
    pub fn move_(from: impl Into<String>, path: impl Into<String>) -> Result<Self, PointerError> {
        validated(from.into()).and_then(|from| {
            validated(path.into()).and_then(|path| match is_proper_prefix(&from, &path) {
                | true => Err(PointerError::MoveIntoChild { from, path }),
                | false => Ok(Self(OperationRepr::Move { from, path })),
            })
        })
    }
    /// Returns the target JSON Pointer, the RFC 6902 `path` member.
    #[must_use]
    pub fn path(&self) -> &str {
        match &self.0 {
            | OperationRepr::Add { path, .. }
            | OperationRepr::Copy { path, .. }
            | OperationRepr::Move { path, .. }
            | OperationRepr::Remove { path }
            | OperationRepr::Replace { path, .. }
            | OperationRepr::Test { path, .. } => path,
        }
    }
    /// Creates a `remove` operation.
    ///
    /// # Errors
    ///
    /// Returns [`PointerError`] when `path` is not a valid JSON Pointer.
    pub fn remove(path: impl Into<String>) -> Result<Self, PointerError> {
        validated(path.into()).map(|path| Self(OperationRepr::Remove { path }))
    }
    /// Creates a `replace` operation.
    ///
    /// # Errors
    ///
    /// Returns [`PointerError`] when `path` is not a valid JSON Pointer.
    pub fn replace(path: impl Into<String>, value: Value) -> Result<Self, PointerError> {
        validated(path.into()).map(|path| Self(OperationRepr::Replace { path, value }))
    }
    /// Returns the exact length of this operation's compact JSON serialization.
    fn serialized_len(&self) -> usize {
        let kind = OperationKind::from(&self.0).name();
        let parts = match &self.0 {
            | OperationRepr::Add { path, value } | OperationRepr::Replace { path, value } | OperationRepr::Test { path, value } => {
                [r#"","path":"#.len(), escaped_len(path), r#","value":"#.len(), compact_len(value)]
            }
            | OperationRepr::Copy { from, path } | OperationRepr::Move { from, path } => {
                [r#"","from":"#.len(), escaped_len(from), r#","path":"#.len(), escaped_len(path)]
            }
            | OperationRepr::Remove { path } => [r#"","path":"#.len(), escaped_len(path), 0, 0],
        };
        [r#"{"op":""#.len(), kind.len(), "}".len()]
            .into_iter()
            .chain(parts)
            .fold(0, usize::saturating_add)
    }
    /// Returns the source JSON Pointer of a `copy` or `move`, the RFC 6902 `from` member.
    #[must_use]
    pub fn source(&self) -> Option<&str> {
        match &self.0 {
            | OperationRepr::Copy { from, .. } | OperationRepr::Move { from, .. } => Some(from),
            | _ => None,
        }
    }
    /// Creates a `test` operation.
    ///
    /// # Errors
    ///
    /// Returns [`PointerError`] when `path` is not a valid JSON Pointer.
    pub fn test(path: impl Into<String>, value: Value) -> Result<Self, PointerError> {
        validated(path.into()).map(|path| Self(OperationRepr::Test { path, value }))
    }
    /// Returns the value of an `add`, `replace` or `test`.
    #[must_use]
    pub fn value(&self) -> Option<&Value> {
        match &self.0 {
            | OperationRepr::Add { value, .. } | OperationRepr::Replace { value, .. } | OperationRepr::Test { value, .. } => Some(value),
            | _ => None,
        }
    }
}
impl Rfc6902 for Operation {
    fn add(path: impl Into<String>, value: Value) -> Result<Self, PointerError> {
        Self::add(path, value)
    }
    fn copy(from: impl Into<String>, path: impl Into<String>) -> Result<Self, PointerError> {
        Self::copy(from, path)
    }
    fn kind(&self) -> OperationKind {
        Self::kind(self)
    }
    fn move_(from: impl Into<String>, path: impl Into<String>) -> Result<Self, PointerError> {
        Self::move_(from, path)
    }
    fn remove(path: impl Into<String>) -> Result<Self, PointerError> {
        Self::remove(path)
    }
    fn replace(path: impl Into<String>, value: Value) -> Result<Self, PointerError> {
        Self::replace(path, value)
    }
    fn test(path: impl Into<String>, value: Value) -> Result<Self, PointerError> {
        Self::test(path, value)
    }
}
impl Serialize for Operation {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.0.serialize(serializer)
    }
}
impl From<&OperationRepr> for OperationKind {
    fn from(value: &OperationRepr) -> Self {
        match value {
            | OperationRepr::Add { .. } => Self::Add,
            | OperationRepr::Copy { .. } => Self::Copy,
            | OperationRepr::Move { .. } => Self::Move,
            | OperationRepr::Remove { .. } => Self::Remove,
            | OperationRepr::Replace { .. } => Self::Replace,
            | OperationRepr::Test { .. } => Self::Test,
        }
    }
}
impl OperationKind {
    /// Returns the RFC 6902 `op` member value.
    const fn name(self) -> &'static str {
        match self {
            | Self::Add => "add",
            | Self::Copy => "copy",
            | Self::Move => "move",
            | Self::Remove => "remove",
            | Self::Replace => "replace",
            | Self::Test => "test",
        }
    }
}
impl core::error::Error for PointerError {}
impl fmt::Display for PointerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            | Self::InvalidEscape(pointer) => write!(formatter, "JSON Pointer contains an invalid '~' escape: {pointer}"),
            | Self::MissingLeadingSlash(pointer) => write!(formatter, "JSON Pointer must be empty or begin with '/': {pointer}"),
            | Self::MoveIntoChild { from, path } => write!(formatter, "cannot move {from} into its child {path}"),
        }
    }
}
impl DiffValue for Value {
    fn diff(&self, after: &Self) -> JsonPatch {
        let mut collector = Collector::unbounded();
        self.diff_at(after, "", &mut collector)
            .map(|()| collector.into_patch())
            .unwrap_or_default()
    }
}
impl DiffValueAt for Value {
    fn diff_at(&self, after: &Value, path: &str, collector: &mut Collector) -> Result<(), DiffError> {
        match self == after {
            | true => Ok(()),
            | false => self.diff_changed_at(after, path, collector),
        }
    }
    fn diff_changed_at(&self, after: &Value, path: &str, collector: &mut Collector) -> Result<(), DiffError> {
        let visited = collector.visit();
        match (visited, self, after) {
            | (Ok(()), Value::Object(before), Value::Object(after)) => {
                let before_keys = before.keys().collect::<BTreeSet<_>>();
                let after_keys = after.keys().collect::<BTreeSet<_>>();
                before_keys
                    .difference(&after_keys)
                    .try_for_each(|key| collector.push(Operation(OperationRepr::Remove { path: join(path, key) })))
                    .and_then(|()| {
                        before_keys.intersection(&after_keys).try_for_each(|key| {
                            let before_value = &before[*key];
                            let after_value = &after[*key];
                            match before_value == after_value {
                                | true => Ok(()),
                                | false => before_value.diff_changed_at(after_value, &join(path, key), collector),
                            }
                        })
                    })
                    .and_then(|()| {
                        after_keys.difference(&before_keys).try_for_each(|key| {
                            collector.push(Operation(OperationRepr::Add {
                                path: join(path, key),
                                value: after[*key].clone(),
                            }))
                        })
                    })
            }
            | (Ok(()), Value::Array(before), Value::Array(after)) => match collector.alignment_budget() {
                | Some(budget) if alignment_work(before, after) <= budget => diff_sequence(before, after, path, collector),
                | _ => diff_positional(before, after, path, collector),
            },
            | (Ok(()), _, _) => {
                let operation = Operation(OperationRepr::Replace {
                    path: path.to_string(),
                    value: after.clone(),
                });
                collector.push(operation)
            }
            | (Err(error), _, _) => Err(error),
        }
    }
}
/// Returns the worst-case element comparisons Myers alignment needs after trimming the common prefix and suffix.
fn alignment_work(before: &[Value], after: &[Value]) -> usize {
    let prefix = before.iter().zip(after).take_while(|(left, right)| left == right).count();
    let before_rest = before.get(prefix..).unwrap_or_default();
    let after_rest = after.get(prefix..).unwrap_or_default();
    let suffix = before_rest
        .iter()
        .rev()
        .zip(after_rest.iter().rev())
        .take_while(|(left, right)| left == right)
        .count();
    let changed = before_rest
        .len()
        .saturating_sub(suffix)
        .saturating_add(after_rest.len().saturating_sub(suffix));
    changed.saturating_mul(changed)
}
fn child_count(value: &Value) -> usize {
    match value {
        | Value::Array(items) => items.len(),
        | Value::Object(members) => members.len(),
        | _ => 0,
    }
}
/// Returns the length of `value`'s compact JSON text without allocating it.
fn compact_len(value: &Value) -> usize {
    let mut count = ByteCount(0);
    let written = fmt::write(&mut count, format_args!("{value}"));
    written.map_or(usize::MAX, |()| count.0)
}
/// Returns the length of `text` as a quoted JSON string, escaped as `serde_json` escapes it.
/// Compares arrays by shared index, then removes the surplus from the end or appends the new tail.
fn diff_positional(before: &[Value], after: &[Value], path: &str, collector: &mut Collector) -> Result<(), DiffError> {
    let shared = cmp::min(before.len(), after.len());
    before
        .iter()
        .zip(after)
        .take(shared)
        .enumerate()
        .try_for_each(|(index, (before, after))| match before == after {
            | true => Ok(()),
            | false => before.diff_changed_at(after, &format!("{path}/{index}"), collector),
        })
        .and_then(|()| {
            (after.len()..before.len()).rev().try_for_each(|index| {
                collector.push(Operation(OperationRepr::Remove {
                    path: format!("{path}/{index}"),
                }))
            })
        })
        .and_then(|()| {
            after.iter().skip(shared).try_for_each(|value| {
                collector.push(Operation(OperationRepr::Add {
                    path: format!("{path}/-"),
                    value: value.clone(),
                }))
            })
        })
}
/// Aligns arrays with Myers' algorithm and translates the edit script with one target cursor.
///
/// Equal runs advance the cursor. Removals happen at the cursor without advancing it, and insertions add at the cursor
/// and advance it. Paired deletions and insertions (a `Replace` run) are compared element by element first.
fn diff_sequence(before: &[Value], after: &[Value], path: &str, collector: &mut Collector) -> Result<(), DiffError> {
    let mut hook = Replace::new(Capture::new());
    let aligned = myers::diff_deadline_raw(&mut hook, before, 0..before.len(), after, 0..after.len(), None);
    let operations = match aligned {
        | Ok(()) => hook.into_inner().into_ops(),
        | Err(never) => match never {},
    };
    operations
        .iter()
        .try_fold(0_usize, |cursor, operation| {
            let (tag, old, new) = operation.as_tag_tuple();
            let removed = before.get(old).unwrap_or_default();
            let added = after.get(new).unwrap_or_default();
            match tag {
                | DiffTag::Equal => Ok(cursor.saturating_add(added.len())),
                | DiffTag::Delete | DiffTag::Insert | DiffTag::Replace => replace_run(removed, added, path, cursor, collector),
            }
        })
        .map(|_| ())
}
fn escaped_len(text: &str) -> usize {
    let escaped = text
        .chars()
        .map(|character| match character {
            | '"' | '\\' | '\u{8}' | '\u{c}' | '\n' | '\r' | '\t' => 2,
            | '\0'..='\u{1f}' => 6,
            | _ => character.len_utf8(),
        })
        .fold(0_usize, usize::saturating_add);
    escaped.saturating_add(2)
}
fn has_invalid_escape(pointer: &str) -> bool {
    pointer
        .as_bytes()
        .iter()
        .enumerate()
        .any(|(index, character)| *character == b'~' && !matches!(pointer.as_bytes().get(index.saturating_add(1)), Some(b'0' | b'1')))
}
fn is_proper_prefix(from: &str, path: &str) -> bool {
    path.len() > from.len() && path.starts_with(from) && path.as_bytes().get(from.len()).copied() == Some(b'/')
}
fn join(path: &str, token: &str) -> String {
    fn escape(token: &str) -> String {
        token.replace('~', "~0").replace('/', "~1")
    }
    format!("{path}/{}", escape(token))
}
/// Rewrites `removed` at `cursor` into `added`, returning the cursor after the last added element.
fn replace_run(removed: &[Value], added: &[Value], path: &str, cursor: usize, collector: &mut Collector) -> Result<usize, DiffError> {
    let shared = cmp::min(removed.len(), added.len());
    let after_shared = cursor.saturating_add(shared);
    removed
        .iter()
        .zip(added)
        .enumerate()
        .try_for_each(|(offset, (before, after))| before.diff_at(after, &format!("{path}/{}", cursor.saturating_add(offset)), collector))
        .and_then(|()| {
            removed.iter().skip(shared).try_for_each(|_| {
                collector.push(Operation(OperationRepr::Remove {
                    path: format!("{path}/{after_shared}"),
                }))
            })
        })
        .and_then(|()| {
            added.iter().skip(shared).enumerate().try_for_each(|(offset, value)| {
                collector.push(Operation(OperationRepr::Add {
                    path: format!("{path}/{}", after_shared.saturating_add(offset)),
                    value: value.clone(),
                }))
            })
        })
        .map(|()| cursor.saturating_add(added.len()))
}
fn validated(pointer: String) -> Result<String, PointerError> {
    match (!pointer.is_empty() && !pointer.starts_with('/'), has_invalid_escape(&pointer)) {
        | (true, _) => Err(PointerError::MissingLeadingSlash(pointer)),
        | (_, true) => Err(PointerError::InvalidEscape(pointer)),
        | _ => Ok(pointer),
    }
}

#[cfg(test)]
mod tests;
