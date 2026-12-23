//! Display names for loaded sources: repository buckets, local folders and wikis, loose files and the bundled sample.
//!
//! A source is identified by its key, the top-level workspace folder its files sit under; loose files share the empty key.
//! Names are labels beside that key, so renaming a source never moves a file or breaks a plan identifier, bookmark or link.
use crate::session::Workspace;
use acorn_schema::planning::WikiKey;
use alloc::collections::BTreeSet;

/// First words of a random name.
const ADJECTIVES: [&str; 32] = [
    "amber", "ancient", "autumn", "azure", "bold", "brisk", "bright", "calm", "clever", "cobalt", "copper", "coral", "crimson", "eager", "gentle",
    "golden", "hidden", "indigo", "ivory", "jade", "lively", "lunar", "mellow", "misty", "noble", "quiet", "rustic", "silver", "solar", "swift",
    "verdant", "violet",
];
/// Longest accepted name, in characters.
pub const NAME_LIMIT: usize = 64;
/// Second words of a random name.
const NOUNS: [&str; 32] = [
    "acorn", "badger", "beacon", "birch", "cannon", "canyon", "cedar", "comet", "compass", "condor", "falcon", "fern", "forest", "glacier", "harbor",
    "heron", "lantern", "maple", "meadow", "meteor", "oak", "orchard", "otter", "pebble", "prairie", "raven", "reef", "river", "sparrow", "summit",
    "thicket", "willow",
];
/// Folder that holds a planning wiki.
const WIKI_FOLDER: &str = ".wiki";
impl Workspace {
    /// Name for a new source: `base` made valid, with a number added when another source already has it.
    pub fn available_name(&self, key: &str, base: &str) -> String {
        let cleaned = base.chars().filter(|character| !character.is_control()).collect::<String>();
        // Leaves room for the number.
        let shortened = cleaned.trim().chars().take(NAME_LIMIT.saturating_sub(8)).collect::<String>();
        let stem = match shortened.trim() {
            | "" => "source",
            | text => text,
        };
        core::iter::once(stem.to_owned())
            .chain((2_usize..).map(|number| format!("{stem}-{number}")))
            .find(|name| !self.name_taken(key, name))
            .unwrap_or_else(|| stem.to_owned())
    }
    /// Whether the source `key` still has files here, or a repository bucket whose files are not fetched yet.
    pub fn has_source(&self, key: &str) -> bool {
        self.buckets.contains_key(key) || self.files.iter().any(|file| source_key(&file.path) == key)
    }
    /// Whether a source other than `key` already shows `name`, ignoring case.
    fn name_taken(&self, key: &str, name: &str) -> bool {
        let wanted = name.to_lowercase();
        let folders = self.files.iter().map(|file| source_key(&file.path)).filter(|folder| !folder.is_empty());
        self.names
            .keys()
            .chain(self.buckets.keys())
            .map(String::as_str)
            .chain(folders)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter(|other| *other != key)
            .any(|other| self.source_name(other).to_lowercase() == wanted)
    }
    /// Visible name of the source `key`: its chosen name, else the repository's project name, else the folder name.
    ///
    /// A workspace saved with one repository before buckets existed keeps that repository apart from its folders, under the key that
    /// [`Workspace::bucket_list`] and planning give it.
    pub fn source_name(&self, key: &str) -> String {
        let project = || self.bucket_list().get(key).map(|bucket| bucket.source.project_name().to_owned());
        self.names.get(key).cloned().or_else(project).unwrap_or_else(|| key.to_owned())
    }
    /// Keys of local sources whose files carry no usable name: loose files, and a `.wiki` folder opened on its own, whose
    /// parent folder the browser does not reveal.
    pub fn unnamed_sources(&self) -> Vec<String> {
        ["", WIKI_FOLDER]
            .into_iter()
            .filter(|key| self.source.is_none() && !self.names.contains_key(*key) && self.has_source(key))
            .map(str::to_owned)
            .collect()
    }
    /// Visible name of a loaded wiki: the source's name, followed by the wiki's folder when it is not at the source's root.
    pub fn wiki_name(&self, wiki: &WikiKey) -> String {
        let (key, root) = match &wiki.bucket {
            | Some(bucket) => (bucket.as_str(), wiki.root.as_str()),
            | None => wiki.root.split_once('/').unwrap_or((wiki.root.as_str(), WIKI_FOLDER)),
        };
        let name = self.source_name(key);
        if root == WIKI_FOLDER {
            name
        } else {
            format!("{name}: {root}")
        }
    }
    /// This workspace with the source `key` named from `base`, made unique; a source that has a name keeps it.
    pub fn with_default_name(mut self, key: &str, base: &str) -> Self {
        if !self.names.contains_key(key) {
            let name = self.available_name(key, base);
            self.names.insert(key.to_owned(), name);
        }
        self
    }
    /// This workspace with the source `key` renamed to `name`, trimmed.
    ///
    /// Fails when the name is empty, too long, has control characters or is already used by another source, or when the source is gone.
    pub fn with_source_name(&self, key: &str, name: &str) -> Result<Self, String> {
        let name = name.trim();
        let mut next = self.namespaced();
        if !next.has_source(key) {
            Err("This source is no longer loaded.".into())
        } else if !valid_name(name) {
            Err(format!("Enter a name of 1 to {NAME_LIMIT} characters."))
        } else if next.name_taken(key, name) {
            Err(format!("Another source is already named {name}."))
        } else {
            next.names.insert(key.to_owned(), name.to_owned());
            Ok(next)
        }
    }
}
/// Two-word name chosen by `seed`, such as `azure-cannon`.
pub fn random_name(seed: usize) -> String {
    let word = |words: &[&'static str; 32], index: usize| words.get(index.checked_rem(words.len()).unwrap_or_default()).copied().unwrap_or_default();
    format!(
        "{}-{}",
        word(&ADJECTIVES, seed),
        word(&NOUNS, seed.checked_div(ADJECTIVES.len()).unwrap_or_default())
    )
}
/// Key of the source that holds a workspace path: its top-level folder, or empty for a loose file.
pub fn source_key(path: &str) -> &str {
    path.split_once('/').map_or("", |(folder, _)| folder)
}
/// Whether `name` can be shown and stored as a source name.
pub fn valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= NAME_LIMIT && !name.chars().any(char::is_control)
}
#[cfg(test)]
mod tests;
