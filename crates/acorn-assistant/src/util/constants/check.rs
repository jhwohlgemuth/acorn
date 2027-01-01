//! Limits of the checks that ACORN runs for a research profile.

/// What completes a day, a month or a year to the timestamp that ACORN's rule for dates takes. The first is for a whole timestamp.
pub(crate) const DATE_ENDINGS: [&str; 4] = ["", "T00:00:00Z", "-01T00:00:00Z", "-01-01T00:00:00Z"];
/// Scheme of a keyword in ACORN's own vocabulary.
pub(crate) const KEYWORDS: &str = "ACORN";
/// Most places in a text where a Big-O expression is looked for.
pub(crate) const MAX_CANDIDATES: usize = 1024;
/// Most different Big-O expressions compared. Every two are compared, so eight make 28 lines.
pub(crate) const MAX_EXPRESSIONS: usize = 8;
/// Longest identifier checked, in bytes.
pub(crate) const MAX_IDENTIFIER: usize = 512;
/// How much of each text is looked through, in bytes. Documents are shorter, and a message can be longer.
pub(crate) const MAX_SCAN: usize = 131_072;
