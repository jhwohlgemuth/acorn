//! Search, filter and find input with the code editor Find toggles inside the field.
use super::SearchOptions;
use dioxus::prelude::*;

/// Toggles inside every search input, in the code editor's Find order: name, glyph, title and option key.
const OPTIONS: [(&str, &str, &str, &str); 3] = [
    ("Match case", "Aa", "Match uppercase and lowercase exactly", "case"),
    ("Regular expression", ".*", "Use a regular expression", "re"),
    ("Whole word", "ab", "Match whole words only", "word"),
];
/// Whether `options` has the toggle named by `key` turned on.
fn enabled(options: SearchOptions, key: &str) -> bool {
    match key {
        | "case" => options.case_sensitive,
        | "re" => options.regex,
        | _ => options.whole_word,
    }
}
/// `options` with the toggle named by `key` flipped.
fn toggled(options: SearchOptions, key: &str) -> SearchOptions {
    match key {
        | "case" => SearchOptions {
            case_sensitive: !options.case_sensitive,
            ..options
        },
        | "re" => SearchOptions {
            regex: !options.regex,
            ..options
        },
        | _ => SearchOptions {
            whole_word: !options.whole_word,
            ..options
        },
    }
}
/// Labeled search input whose Aa, .* and ab toggles edit `options`; `error` reports an invalid regular expression.
#[component]
pub fn SearchField(
    label: &'static str,
    #[props(default)] visible_label: Option<&'static str>,
    placeholder: &'static str,
    mut query: Signal<String>,
    mut options: Signal<SearchOptions>,
    error: Option<String>,
    #[props(default)] compact: bool,
) -> Element {
    rsx! { div { class: if compact { "search-control compact" } else { "search-control" },
        div { class: "field",
            span { "{visible_label.unwrap_or(label)}" }
            div { class: "search-input",
                input { r#type: "search", value: query(), placeholder, "aria-label": label, oninput: move |event| query.set(event.value()) }
                div { class: "search-options", role: "group", "aria-label": "{label} options",
                    for (name, glyph, title, key) in OPTIONS {
                        button { key: "{key}", r#type: "button", class: "search-option", "data-option": key, "aria-label": name, title, "aria-pressed": enabled(options(), key), onclick: move |_| options.set(toggled(options(), key)),
                            span { class: "search-option-glyph", "aria-hidden": "true", "{glyph}" }
                        }
                    }
                }
            }
        }
        if let Some(error) = error { p { class: "search-error", role: "alert", "Invalid regex: {error}" } }
    } }
}
