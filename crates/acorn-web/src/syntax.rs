use crate::oakley;
use crate::script;
use crate::ui::{editor_popout, Icon};
use crate::window_sync::popout_noun;
use acorn_web::presentation::diff_text;
use acorn_web::util::constants::ui::{EDITOR_ASSETS, HIGHLIGHT_LIMIT};
use dioxus::prelude::*;
use strum::{AsRefStr, EnumIter, IntoEnumIterator};

/// What an editor marks in its text and steps through, in the order of the navigation bars.
#[derive(AsRefStr, Clone, Copy, Debug, EnumIter, Eq, PartialEq)]
#[strum(serialize_all = "lowercase")]
enum AnnotationKind {
    /// Errors and warnings of a check.
    Issue,
    /// Fixes that Oakley proposed or made.
    Fix,
}
/// Steps through one kind of annotation. The editor script fills it in and shows it when there are any.
#[component]
fn AnnotationNav(id: &'static str, kind: AnnotationKind, readonly: bool) -> Element {
    let name = kind.as_ref().to_owned();
    let (heading, group) = match kind {
        | AnnotationKind::Fix => ("Fixes", "Fix navigation"),
        | AnnotationKind::Issue => ("Issues", "Issue navigation"),
    };
    rsx! {
        div { class: "editor-annotation-nav editor-{name}-nav", "data-kind": "{name}", role: "group", "aria-label": group, hidden: true,
            span { class: "editor-annotation-label", "{heading}" }
            button { r#type: "button", class: "copy-code", title: "Previous {name} (←)", "aria-label": "Previous {name}", "aria-keyshortcuts": "ArrowLeft", onclick: move |_| { script::navigate_editor_annotation(id, kind.as_ref(), -1); }, span { "←" } span { "Prev" } }
            span { class: "editor-annotation-position", "aria-live": "polite", "0 of 0" }
            button { r#type: "button", class: "copy-code", title: "Next {name} (→)", "aria-label": "Next {name}", "aria-keyshortcuts": "ArrowRight", onclick: move |_| { script::navigate_editor_annotation(id, kind.as_ref(), 1); }, span { "Next" } span { "→" } }
            span { class: "editor-annotation-message", role: "status", "aria-live": "polite" }
            if kind == AnnotationKind::Fix && !readonly {
                span { class: "editor-fix-decision", role: "group", "aria-label": "Decision about this fix", hidden: true,
                    button { r#type: "button", class: "copy-code editor-fix-accept", title: "Apply this fix as an unsaved change", "aria-label": "Accept fix", onclick: move |_| { script::decide_editor_fix(id, true); }, "Accept" }
                    button { r#type: "button", class: "copy-code editor-fix-decline", title: "Keep the text as it is", "aria-label": "Decline fix", onclick: move |_| { script::decide_editor_fix(id, false); }, "Decline" }
                }
            }
        }
    }
}
#[component]
pub(crate) fn Code(text: String, language: String, #[props(default)] copyable: bool) -> Element {
    let rendered = use_resource(use_reactive((&text, &language), |(text, language)| async move {
        if text.encode_utf16().count() > HIGHLIGHT_LIMIT {
            None
        } else {
            script::highlight(&text, &language).await.ok()
        }
    }));
    rsx! {
        span { class: if copyable { "inline-code" } else { "code-text" },
            code { class: "syntax language-{language}",
                if let Some(Some(html)) = rendered.read().as_ref() { span { dangerous_inner_html: html.clone() } }
                else { "{text}" }
            }
            if copyable { CopyButton { text } }
        }
    }
}
/// Highlighted code with line numbers and a copy button. When `text` is an excerpt, `copied` is the whole text to copy.
/// `scrollable` lets the keyboard reach a block whose height the page limits.
#[component]
pub(crate) fn CodeBlock(
    text: String,
    language: String,
    #[props(default = "Copy code")] label: &'static str,
    #[props(default)] copied: Option<String>,
    #[props(default)] scrollable: bool,
) -> Element {
    let whole = copied.unwrap_or_else(|| text.clone());
    rsx! {
        div { class: "code-block",
            div { class: "code-toolbar", CopyButton { text: whole, label, icon_only: true } }
            div { class: "code-viewport",
                pre { tabindex: scrollable.then_some("0"), Code { text, language } }
                div { class: "line-numbers", "aria-hidden": "true" }
            }
        }
    }
}
/// Shows a change for review: its unified diff, or the complete updated text when the diff exceeds a limit.
#[component]
pub(crate) fn DiffReview(before: String, after: String, before_label: String, after_label: String, language: String, label: &'static str) -> Element {
    match diff_text(&before, &after, &before_label, &after_label) {
        | Ok(diff) => rsx! { CodeBlock { text: diff, language: "diff", label } },
        | Err(why) => {
            let notice = format!("The {why}, so the changes cannot be highlighted. Review the complete updated text before accepting it.");
            rsx! {
                p { role: "status", "{notice}" }
                CodeBlock { text: after, language, label: "Copy updated text" }
            }
        }
    }
}
#[component]
pub(crate) fn CodeEditor(
    id: &'static str,
    label: String,
    value: String,
    language: String,
    rows: u32,
    #[props(default)] readonly: bool,
    #[props(default)] annotations: Vec<serde_json::Value>,
    #[props(default)] fullscreen: bool,
    #[props(default)] run_action: bool,
    #[props(default)] run_disabled: bool,
    #[props(default)] run_error: Option<String>,
    #[props(default)] save_action: bool,
    #[props(default)] save_disabled: bool,
    #[props(default)] hide_popout: bool,
    #[props(default)] popout_state: Option<String>,
    #[props(default)] title_icon: Option<&'static str>,
    oninput: EventHandler<String>,
) -> Element {
    let mut edited = use_signal(|| None::<String>);
    use_effect(use_reactive(
        (&value, &language, &label, &annotations),
        move |(value, language, label, annotations)| {
            // Echoed keystrokes must not replace newer edits or reset the editor's selection.
            let is_echo = edited
                .peek()
                .as_ref()
                .is_some_and(|typed| *typed == value || *typed == value.replace("\r\n", "\n"));
            let replacement = if is_echo {
                None
            } else {
                edited.set(None);
                Some(value.clone())
            };
            script::sync_editor(id, replacement, language, label, annotations, value);
        },
    ));
    let native = oakley::available();
    // The desktop shell opens popouts only from its main window.
    let hide_popout = hide_popout || (native && editor_popout());
    let popout_label = format!("Open code editor in new {}", popout_noun());
    rsx! {
        document::Link { rel: "license", title: "CodeMirror dependency licenses", href: "{EDITOR_ASSETS}/LICENSES.txt" }
        document::Script { src: "{EDITOR_ASSETS}/editor.js" }
        div { class: "code-editor", "data-language": language, style: "--editor-height:calc({rows} * 1.6em + 20px)",
            div { class: "editor-toolbar", role: "group", "aria-label": "{label} editor controls",
                if fullscreen { span { class: "editor-fullscreen-name", if let Some(icon) = title_icon { Icon { name: icon } } "{label}" } }
                div { class: "editor-tools", role: "group", "aria-label": "Editing controls",
                    button { r#type: "button", class: "copy-code editor-icon-action", "aria-label": "Fold all", title: "Fold all regions (Ctrl+Alt+[)", onclick: move |_| { script::fold_editor(id); }, Icon { name: "fold" } }
                    button { r#type: "button", class: "copy-code editor-icon-action", "aria-label": "Expand all", title: "Expand all regions (Ctrl+Alt+])", onclick: move |_| { script::expand_editor(id); }, Icon { name: "expand" } }
                    button { r#type: "button", class: "copy-code editor-icon-action editor-wrap-toggle", "aria-label": "Wrap lines", "aria-pressed": "true", title: "Disable word wrap", onclick: move |_| { script::toggle_editor_wrap(id); }, Icon { name: "wrap" } }
                    button { r#type: "button", class: "copy-code editor-icon-action editor-find-toggle", "aria-label": "Find", "aria-pressed": "false", title: "Find in editor (Ctrl+F)", onclick: move |_| { script::toggle_editor_find(id); }, Icon { name: "search" } }
                    div { class: "editor-font-size", role: "group", "aria-label": "Editor font size",
                        button { r#type: "button", class: "copy-code", "data-font-change": "decrease", "aria-label": "Decrease font size", title: "Decrease font size", onclick: move |_| { script::change_editor_font_size(id, -1); }, Icon { name: "font-small" } }
                        button { r#type: "button", class: "copy-code", "data-font-change": "increase", "aria-label": "Increase font size", title: "Increase font size", onclick: move |_| { script::change_editor_font_size(id, 1); }, Icon { name: "font-big" } }
                        button { r#type: "button", class: "copy-code", "data-font-change": "reset", "aria-label": "Reset font size", title: "Reset font size", disabled: true, onclick: move |_| { script::change_editor_font_size(id, 0); }, Icon { name: "reset" } }
                    }
                    span { class: "editor-window-group", role: "group", "aria-label": "Window controls",
                        CopyButton { text: value.clone(), icon_only: true }
                        if fullscreen { span { class: "editor-fullscreen-group",
                            button { r#type: "button", class: "copy-code editor-fullscreen-toggle editor-icon-action", "aria-label": "Full screen", title: "Full screen (Esc to exit)", onclick: move |_| { script::toggle_editor_fullscreen(id); }, span { class: "enter-fullscreen-icon", Icon { name: "maximize" } } span { class: "exit-fullscreen-icon", Icon { name: "minimize" } } }
                        } }
                        if !hide_popout { button { r#type: "button", class: "copy-code editor-icon-action", "aria-label": popout_label.clone(), title: popout_label, onclick: move |_| { script::open_editor_in_new_tab(id, popout_state.clone()); }, Icon { name: "external" } } }
                    }
                }
                span { class: "editor-toolbar-spacer", "aria-hidden": "true" }
                if let Some(message) = run_error { span { class: "editor-run-error", title: "{message}", "{message}" } }
                for kind in AnnotationKind::iter() { AnnotationNav { id, kind, readonly } }
                if run_action && run_disabled { span { class: "editor-run-status", role: "status", "aria-live": "polite", "Running…" } }
                if run_action { span { class: "editor-run-group",
                    button { r#type: "button", class: "primary editor-run-action", disabled: run_disabled, "aria-keyshortcuts": "Control+R", title: "Run (Ctrl+R)", onclick: move |_| { script::run_editor_tool(); }, Icon { name: "play" } "Run" }
                    if save_action { button { r#type: "button", class: "editor-save-action", disabled: save_disabled, "aria-keyshortcuts": "Control+S Meta+S", title: "Save to workspace (Ctrl+S)", onclick: move |_| { script::save_editor_tool(); }, Icon { name: "save" } "Save" } }
                } }
            }
            div { class: "editor-surface" }
            textarea { id, "aria-label": label, rows: "{rows}", readonly, spellcheck: "false", autocapitalize: "off", autocomplete: "off", value, oninput: move |event| {
                let value = event.value();
                edited.set(Some(value.clone()));
                oninput.call(value);
            } }
        }
    }
}
#[component]
pub(crate) fn CopyButton(text: String, #[props(default = "Copy code")] label: &'static str, #[props(default)] icon_only: bool) -> Element {
    rsx! {
        button { class: if icon_only { "copy-code editor-icon-action" } else { "copy-code" }, r#type: "button", "aria-label": label, title: "Copy to clipboard", onclick: move |_| {
            script::copy_text(&text);
        }, Icon { name: "copy" } if !icon_only { "{label}" } }
    }
}
