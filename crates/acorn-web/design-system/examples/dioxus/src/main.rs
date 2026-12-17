//! Clean-room Dioxus consumer of the ACORN Workspace Design System (WDS-05).
//!
//! The page uses only package files: `tokens/tokens.css` for values, the HTML consumer's
//! `styles.css` for component styling, and theme artwork under `assets/`. It imports no ACORN
//! crate, route, workspace, session, host or signal context. Running it prints a complete HTML
//! document that can be saved beside `examples/html/index.html` and opened offline.
#![forbid(unsafe_code)]

use dioxus::prelude::*;

/// Synthetic activity rows; patterns never depend on ACORN application data.
const ACTIVITIES: [(&str, &str, &str); 2] = [
    ("Forest survey", "active", "2026-11-02"),
    ("River observations", "completed", "2026-10-14"),
];

/// Renders the sample workspace for one package theme ID.
#[component]
fn App(theme: String) -> Element {
    let mut density = use_signal(|| "Comfortable");
    let data_theme = (theme != "dark").then(|| theme.clone());
    rsx! {
        div { class: "workspace", id: "workspace", "data-theme": data_theme,
            a { class: "skip-link", href: "#main", "Skip to main content" }
            nav { class: "sidebar", "aria-label": "Primary",
                a { class: "brand", href: "#main",
                    img { src: "../../assets/themes/{theme}/app-icon.svg", alt: "", width: "28", height: "28" }
                    span { "SAMPLE" }
                }
                a { class: "nav-item", href: "#main", "aria-current": "page", "Home" }
                a { class: "nav-item", href: "#activities", "Activities" }
            }
            main { id: "main", tabindex: "-1",
                h1 { "Research workspace" }
                p { class: "status", role: "status", "Two sample activities loaded." }
                section { class: "card", id: "activities", "aria-labelledby": "activities-heading",
                    h2 { id: "activities-heading", "Activities" }
                    table { class: "data-table",
                        caption { class: "muted", "Synthetic sample activities" }
                        thead { tr { th { scope: "col", "Title" } th { scope: "col", "Status" } th { scope: "col", "Updated" } } }
                        tbody {
                            for (title, status, updated) in ACTIVITIES {
                                tr { key: "{title}", td { "{title}" } td { span { class: "badge", "data-status": status, "{status}" } } td { "{updated}" } }
                            }
                        }
                    }
                }
                section { class: "card", "aria-labelledby": "settings-heading",
                    h2 { id: "settings-heading", "Settings" }
                    div { class: "choice-bar", role: "group", "aria-label": "Density",
                        for option in ["Comfortable", "Compact"] {
                            button { key: "{option}", r#type: "button", "aria-pressed": "{density() == option}", onclick: move |_| density.set(option), "{option}" }
                        }
                    }
                }
            }
        }
    }
}

/// Wraps the rendered workspace in a standalone document that links only package CSS.
fn document(theme: &str) -> String {
    let body = dioxus_ssr::render_element(rsx! { App { theme: theme.to_owned() } });
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>ACORN design system: Dioxus consumer</title>\n<link rel=\"stylesheet\" href=\"../../tokens/tokens.css\">\n<link rel=\"stylesheet\" href=\"../html/styles.css\">\n</head>\n<body>\n{body}\n</body>\n</html>\n"
    )
}

fn main() {
    let theme = std::env::args().nth(1).unwrap_or_else(|| "dark".to_owned());
    print!("{}", document(&theme));
}

#[cfg(test)]
mod tests;
