//! Names of loaded sources.

/// First words of a random name.
pub const ADJECTIVES: [&str; 32] = [
    "amber", "ancient", "autumn", "azure", "bold", "brisk", "bright", "calm", "clever", "cobalt", "copper", "coral", "crimson", "eager", "gentle",
    "golden", "hidden", "indigo", "ivory", "jade", "lively", "lunar", "mellow", "misty", "noble", "quiet", "rustic", "silver", "solar", "swift",
    "verdant", "violet",
];
/// Element that receives focus when a new source has been named.
pub const LOADER_TRIGGER: &str = "home-source-trigger";
/// Longest accepted name, in characters.
pub const NAME_LIMIT: usize = 64;
/// Second words of a random name.
pub const NOUNS: [&str; 32] = [
    "acorn", "badger", "beacon", "birch", "cannon", "canyon", "cedar", "comet", "compass", "condor", "falcon", "fern", "forest", "glacier", "harbor",
    "heron", "lantern", "maple", "meadow", "meteor", "oak", "orchard", "otter", "pebble", "prairie", "raven", "reef", "river", "sparrow", "summit",
    "thicket", "willow",
];
/// Folder that holds a planning wiki.
pub const WIKI_FOLDER: &str = ".wiki";
