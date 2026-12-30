//! Dated folders for content added to the workspace.
//!
//! Content that arrives without a folder of its own, such as a loose file, a converted result or a reviewed copy, goes into a
//! top-level folder named for the day it was added. Loaded folders, repositories, templates and the bundled sample keep theirs,
//! because refresh, rename and remove find them by that folder.
use crate::session::{Selection, SuppliedFile};

impl Selection {
    /// This selection with every loose file moved into the folder for `date`; files inside a folder keep their path.
    pub fn dated(self, date: &str) -> Self {
        let files = self
            .files
            .into_iter()
            .map(|file| {
                let path = if file.path.contains('/') {
                    file.path
                } else {
                    dated_path(&file.path, date)
                };
                SuppliedFile { path, content: file.content }
            })
            .collect();
        Self { files, ..self }
    }
}
/// `path` inside the folder for `date`, replacing the date folder it is already in.
pub fn dated_path(path: &str, date: &str) -> String {
    let inner = path
        .split_once('/')
        .filter(|(folder, _)| is_date_folder(folder))
        .map_or(path, |(_, rest)| rest);
    format!("{date}/{inner}")
}
/// Folder for content added on `date`: the date itself, or numbered from 2 while `taken` reports the name as occupied.
///
/// A folder opened from this device can have a date for a name, and refreshing it replaces everything under that name.
pub fn free_date_folder(date: &str, taken: impl Fn(&str) -> bool) -> String {
    core::iter::once(date.to_owned())
        .chain((2..=u16::MAX).map(|number| format!("{date}-{number}")))
        .find(|folder| !taken(folder))
        .unwrap_or_else(|| date.to_owned())
}
/// Whether a top-level folder name is a calendar date written `YYYY-MM-DD`, with a number from 2 after it when that name was taken.
pub fn is_date_folder(folder: &str) -> bool {
    let number = |part: &str, digits: usize| {
        let numeric = part.len() == digits && part.bytes().all(|byte| byte.is_ascii_digit());
        numeric.then(|| part.parse::<u16>().ok()).flatten()
    };
    match folder.split('-').collect::<Vec<_>>().as_slice() {
        | [year, month, day, rest @ ..] => {
            let month_valid = number(month, 2).is_some_and(|value| (1..=12).contains(&value));
            let day_valid = number(day, 2).is_some_and(|value| (1..=31).contains(&value));
            let suffix_valid = match rest {
                | [] => true,
                | [suffix] => !suffix.starts_with('0') && number(suffix, suffix.len()).is_some_and(|value| value >= 2),
                | _ => false,
            };
            number(year, 4).is_some() && month_valid && day_valid && suffix_valid
        }
        | _ => false,
    }
}
#[cfg(test)]
mod tests;
