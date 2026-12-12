//! Portable bucket-relative path handling for planning input.
//!
//! Host code confines real filesystem paths with `acorn_host::fs::SafePath`; that type wraps `std::path::PathBuf`
//! and is unavailable in this `no_std` crate. These helpers apply the same rule to the `/`-separated strings the
//! portable parser receives: no empty, absolute, drive-qualified, or traversal paths.
use crate::util::constants::app::PLANNING_ROOT;
use acorn_core::prelude::alloc::{String, Vec};
use core::iter::once;

/// Parent directory of a `/`-separated path; empty at the bucket root.
pub(super) fn bucket_parent(path: &str) -> &str {
    path.rsplit_once('/').map(|(parent, _)| parent).unwrap_or_default()
}
/// Resolve `relative` against `base` without leaving the bucket; `None` when `..` escapes it.
pub(super) fn join(base: &str, relative: &str) -> Option<String> {
    base.split('/')
        .chain(relative.split('/'))
        .filter(|component| !component.is_empty() && *component != ".")
        .try_fold(Vec::new(), |components: Vec<&str>, component| match component {
            | ".." => components.split_last().map(|(_, rest)| rest.to_vec()),
            | _ => Some(components.into_iter().chain(once(component)).collect()),
        })
        .map(|components| components.join("/"))
}
/// Normalize a bucket-relative path; reject empty, absolute, drive-qualified, and traversal paths.
/// ### Example
/// ```rust
/// use acorn_schema::planning::normalize_path;
///
/// assert_eq!(normalize_path("a\\b/./c.md"), Some("a/b/c.md".to_string()));
/// assert_eq!(normalize_path("../outside.md"), None);
/// assert_eq!(normalize_path("C:/wiki/plan.md"), None);
/// ```
pub fn normalize_path(path: &str) -> Option<String> {
    let unified = path.replace('\\', "/");
    let components: Vec<&str> = unified
        .split('/')
        .filter(|component| !component.is_empty() && *component != ".")
        .collect();
    let absolute = unified.starts_with('/') || components.first().is_some_and(|first| first.contains(':'));
    let traversal = components.contains(&"..");
    let valid = !absolute && !traversal && !components.is_empty();
    valid.then(|| components.join("/"))
}
/// Directory prefix of a path, including its trailing `/`.
pub(super) fn wiki_folder(path: &str) -> &str {
    path.rfind('/').and_then(|index| path.get(..=index)).unwrap_or_default()
}
/// Bucket-relative `.wiki` root containing a path, using the outermost exact `.wiki` directory component.
pub fn wiki_root(path: &str) -> Option<String> {
    let components: Vec<&str> = path.split('/').collect();
    let directories = components.len().saturating_sub(1);
    components
        .iter()
        .take(directories)
        .position(|component| *component == PLANNING_ROOT)
        .map(|index| components.iter().take(index.saturating_add(1)).copied().collect::<Vec<_>>().join("/"))
}
