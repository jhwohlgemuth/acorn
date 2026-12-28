//! Project names that the interface shows as abbreviations, with what they stand for.
use dioxus::prelude::*;

/// What ACORN stands for.
pub(crate) const ACORN: &str = "Accessible Content Optimization for Research Needs";
/// What ASPECT stands for.
const ASPECT: &str = "A Scientific Paradigm for the Efficient Classification of Technology";
/// Each abbreviation and what it stands for.
const NAMES: [(&str, &str); 2] = [("ACORN", ACORN), ("ASPECT", ASPECT)];
/// Interface text whose project names say what they stand for when people point at them.
///
/// Use it for text on the page.
/// Attributes such as `title` and `aria-label` take plain text, and code and people's own files are shown as they are.
#[component]
pub(crate) fn Abbreviated(text: String) -> Element {
    let parts = parts(&text);
    let several = parts.len() > 1;
    let pieces = rsx! {
        for (part, meaning) in parts {
            if let Some(title) = meaning { abbr { title, "{part}" } } else { "{part}" }
        }
    };
    // Headings and buttons put a gap between their children, so text in several pieces stays one child.
    rsx! {
        if several { span { class: "abbreviated", {pieces} } } else { {pieces} }
    }
}
/// Splits text around its project names, each with what it stands for. A name inside a longer word, such as a variable, is text.
fn parts(text: &str) -> Vec<(&str, Option<&'static str>)> {
    let joins = |character: char| character.is_alphanumeric() || character == '_';
    let mut names = NAMES
        .iter()
        .flat_map(|(name, meaning)| {
            text.match_indices(name)
                .map(move |(start, name)| (start, start.saturating_add(name.len()), *meaning))
        })
        .filter(|(start, end, _)| !text[..*start].ends_with(joins) && !text[*end..].starts_with(joins))
        .collect::<Vec<_>>();
    names.sort_unstable();
    let last = names.last().map_or(0, |(_, end, _)| *end);
    let starts = core::iter::once(0).chain(names.iter().map(|(_, end, _)| *end));
    starts
        .zip(&names)
        .flat_map(|(from, (start, end, meaning))| [(&text[from..*start], None), (&text[*start..*end], Some(*meaning))])
        .chain([(&text[last..], None)])
        .filter(|(part, _)| !part.is_empty())
        .collect()
}

#[cfg(test)]
mod tests;
