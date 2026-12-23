//! Clean-room Dioxus consumer of the ACORN Workspace Design System.
//!
//! The page uses only package files: `tokens/tokens.css` for values, the HTML consumer's
//! `styles.css` for component styling, and theme artwork under `assets/`. It imports no ACORN
//! crate, route, workspace, session, host or signal context. Running it prints a complete HTML
//! document that can be saved beside `examples/html/index.html` and opened offline.
#![forbid(unsafe_code)]

use dioxus::prelude::*;
use std::rc::Rc;

/// Synthetic activities; patterns never depend on ACORN application data.
const ACTIVITIES: [Activity; 2] = [
    Activity {
        people: "Ada Example, field lead",
        status: "active",
        summary: "Counts trees in sample plots each autumn.",
        title: "Forest survey",
        updated: "2026-11-02",
    },
    Activity {
        people: "Sam Sample, data steward",
        status: "completed",
        summary: "Records water level and temperature each week.",
        title: "River observations",
        updated: "2026-10-14",
    },
];
/// Drawer tabs in display order: ID and label.
const TABS: [(&str, &str); 2] = [("summary", "Summary"), ("people", "People")];
/// One synthetic research activity.
#[derive(Clone, Copy, PartialEq)]
struct Activity {
    people: &'static str,
    status: &'static str,
    summary: &'static str,
    title: &'static str,
    updated: &'static str,
}
impl Activity {
    /// Whether the title or status contains the search text, ignoring case.
    fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        self.title.to_lowercase().contains(&query) || self.status.contains(&query)
    }
}
/// Renders the sample workspace for one package theme ID, optionally with one activity's drawer open.
#[component]
fn App(theme: String, open: Option<usize>) -> Element {
    let mut density = use_signal(|| "Comfortable");
    let mut layout = use_signal(|| "Tiles");
    let mut query = use_signal(String::new);
    let mut selected = use_signal(|| open);
    let mut opener = use_signal(|| None::<Rc<MountedData>>);
    // Runs after the render that closes the drawer, when the opener can take focus again.
    use_effect(move || {
        if selected().is_none() {
            focus(opener.peek().clone());
        }
    });
    let record = selected().and_then(|index| ACTIVITIES.get(index).copied());
    // The attribute must be absent, not "false", or browsers keep the page inert.
    let covered = record.is_some().then_some(true);
    let data_theme = (theme != "dark").then(|| theme.clone());
    let shown = ACTIVITIES
        .iter()
        .enumerate()
        .filter(|(_, activity)| activity.matches(&query()))
        .collect::<Vec<_>>();
    let count = match shown.len() {
        | 0 => "No activities match.".to_owned(),
        | 1 => "1 activity".to_owned(),
        | total => format!("{total} activities"),
    };
    let mut show = move |index: usize, button: Option<Rc<MountedData>>| {
        opener.set(button);
        selected.set(Some(index));
    };
    rsx! {
        div { class: "workspace", id: "workspace", "data-theme": data_theme,
            a { class: "skip-link", href: "#main", inert: covered, "Skip to main content" }
            nav { class: "sidebar", "aria-label": "Primary", inert: covered,
                a { class: "brand", href: "#main",
                    img { src: "../../assets/themes/{theme}/app-icon.svg", alt: "", width: "28", height: "28" }
                    span { "SAMPLE" }
                }
                a { class: "nav-item", href: "#main", "aria-current": "page", "Home" }
                a { class: "nav-item", href: "#activities", "Activities" }
                a { class: "nav-item", href: "#portfolio", "Portfolio" }
            }
            main { id: "main", tabindex: "-1", inert: covered,
                h1 { "Research workspace" }
                p { class: "status", role: "status", "Two sample activities loaded." }
                section { class: "card", id: "activities", "aria-labelledby": "activities-heading",
                    h2 { id: "activities-heading", "Activities" }
                    table { class: "data-table",
                        caption { class: "muted", "Synthetic sample activities" }
                        thead { tr { th { scope: "col", "Title" } th { scope: "col", "Status" } th { scope: "col", "Updated" } } }
                        tbody {
                            for (index, activity) in ACTIVITIES.into_iter().enumerate() {
                                tr { key: "{activity.title}",
                                    td { OpenButton { class: "link", index, onopen: move |(index, button)| show(index, button), "{activity.title}" } }
                                    td { span { class: "badge", "data-status": activity.status, "{activity.status}" } }
                                    td { "{activity.updated}" }
                                }
                            }
                        }
                    }
                }
                section { class: "card", id: "portfolio", "aria-labelledby": "portfolio-heading",
                    h2 { id: "portfolio-heading", "Portfolio" }
                    label { class: "field", r#for: "search", "Search activities" }
                    input { id: "search", r#type: "search", autocomplete: "off", value: "{query}", oninput: move |event| query.set(event.value()) }
                    Choices { label: "Layout", options: ["Tiles", "List"], selected: layout(), onselect: move |option| layout.set(option) }
                    p { class: "muted", role: "status", "{count}" }
                    ul { class: "portfolio", "data-layout": layout().to_lowercase(),
                        for (index, activity) in shown {
                            li { key: "{activity.title}",
                                OpenButton { class: "", index, onopen: move |(index, button)| show(index, button),
                                    strong { "{activity.title}" }
                                    span { class: "badge", "data-status": activity.status, "{activity.status}" }
                                }
                            }
                        }
                    }
                }
                section { class: "card", "aria-labelledby": "settings-heading",
                    h2 { id: "settings-heading", "Settings" }
                    Choices { label: "Density", options: ["Comfortable", "Compact"], selected: density(), onselect: move |option| density.set(option) }
                }
            }
            if let Some(activity) = record {
                Drawer { activity, onclose: move |()| selected.set(None) }
            }
        }
    }
}
/// A labeled group of toggle buttons with one pressed option.
#[component]
fn Choices(label: &'static str, options: [&'static str; 2], selected: &'static str, onselect: EventHandler<&'static str>) -> Element {
    rsx! {
        div { class: "choice-bar", role: "group", "aria-label": label,
            for option in options {
                button { key: "{option}", r#type: "button", "aria-pressed": "{selected == option}", onclick: move |_| onselect.call(option), "{option}" }
            }
        }
    }
}
/// The details-dialog pattern: focus starts on Close, Tab stays inside, Escape closes, and arrow keys move between tabs.
#[component]
fn Drawer(activity: Activity, onclose: EventHandler<()>) -> Element {
    let mut active = use_signal(|| 0_usize);
    let mut close = use_signal(|| None::<Rc<MountedData>>);
    let mut panel = use_signal(|| None::<Rc<MountedData>>);
    let mut tabs = use_signal(|| [const { None::<Rc<MountedData>> }; TABS.len()]);
    let (panel_id, _) = TABS[active()];
    let content = if panel_id == "people" { activity.people } else { activity.summary };
    let mut choose = move |index: usize| {
        active.set(index);
        focus(tabs.read()[index].clone());
    };
    rsx! {
        aside { class: "drawer", role: "dialog", "aria-modal": "true", "aria-labelledby": "drawer-heading",
            onkeydown: move |event| if event.key() == Key::Escape { onclose.call(()) },
            header { class: "drawer-header",
                h2 { id: "drawer-heading", "{activity.title}" }
                button { r#type: "button",
                    onmounted: move |event| {
                        close.set(Some(event.data()));
                        focus(Some(event.data()));
                    },
                    onclick: move |_| onclose.call(()),
                    onkeydown: move |event| if event.key() == Key::Tab && event.modifiers().shift() {
                        event.prevent_default();
                        focus(panel());
                    },
                    "Close"
                }
            }
            div { class: "tabs", role: "tablist", "aria-label": "Activity details",
                for (index, (id, label)) in TABS.into_iter().enumerate() {
                    button { key: "{id}", r#type: "button", role: "tab", id: "tab-{id}",
                        "aria-controls": "panel-{id}",
                        "aria-selected": "{active() == index}",
                        tabindex: if active() == index { "0" } else { "-1" },
                        onmounted: move |event| tabs.write()[index] = Some(event.data()),
                        onclick: move |_| active.set(index),
                        onkeydown: move |event| {
                            let last = TABS.len() - 1;
                            let target = match event.key() {
                                Key::ArrowLeft => Some(index.checked_sub(1).unwrap_or(last)),
                                Key::ArrowRight => Some(if index == last { 0 } else { index + 1 }),
                                Key::Home => Some(0),
                                Key::End => Some(last),
                                _ => None,
                            };
                            if let Some(target) = target {
                                event.prevent_default();
                                choose(target);
                            }
                        },
                        "{label}"
                    }
                }
            }
            div { role: "tabpanel", id: "panel-{panel_id}", "aria-labelledby": "tab-{panel_id}", tabindex: "0",
                onmounted: move |event| panel.set(Some(event.data())),
                onkeydown: move |event| if event.key() == Key::Tab && !event.modifiers().shift() {
                    event.prevent_default();
                    focus(close());
                },
                p { "{content}" }
            }
        }
    }
}
/// A button that opens an activity and reports itself, so focus can return to it.
#[component]
fn OpenButton(class: &'static str, index: usize, onopen: EventHandler<(usize, Option<Rc<MountedData>>)>, children: Element) -> Element {
    let mut button = use_signal(|| None::<Rc<MountedData>>);
    rsx! {
        button { class, r#type: "button", onmounted: move |event| button.set(Some(event.data())), onclick: move |_| onopen.call((index, button())), {children} }
    }
}
/// Wraps the rendered workspace in a standalone document that links only package CSS.
fn document(theme: &str, open: Option<usize>) -> String {
    let body = dioxus_ssr::render_element(rsx! { App { theme: theme.to_owned(), open } });
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>ACORN design system: Dioxus consumer</title>\n<link rel=\"stylesheet\" href=\"../../tokens/tokens.css\">\n<link rel=\"stylesheet\" href=\"../html/styles.css\">\n</head>\n<body>\n{body}\n</body>\n</html>\n"
    )
}

/// Moves keyboard focus to a mounted element; does nothing outside a browser or webview.
fn focus(target: Option<Rc<MountedData>>) {
    if let Some(element) = target {
        spawn(async move {
            // The element may already be gone; losing the request is harmless.
            let _ = element.set_focus(true).await;
        });
    }
}
/// Prints the page for a theme ID and, optionally, the index of the activity whose drawer is open.
fn main() {
    let mut arguments = std::env::args().skip(1);
    let theme = arguments.next().unwrap_or_else(|| "dark".to_owned());
    let open = arguments.next().and_then(|index| index.parse().ok());
    print!("{}", document(&theme, open));
}

#[cfg(test)]
mod tests;
