//! Full-screen slideshow shared by Portfolio images and plan assets: a dimmed backdrop, a close button and the shared
//! [`Carousel`], opened at a chosen slide, plus the button that opens it.
use crate::media::{plural_title, Carousel};
use crate::script;
use crate::ui::Icon;
use dioxus::prelude::*;

/// Icon button that opens a slideshow full screen; `label` names what it opens, as in "Open `label` full screen".
/// `class` places it, such as over an image or in a card header.
#[component]
pub(crate) fn FullScreenButton(id: String, label: String, class: &'static str, onclick: EventHandler<MouseEvent>) -> Element {
    rsx! {
        button { id, r#type: "button", class: "full-screen-button {class}", "aria-label": "Open {label} full screen", title: "Full screen", onclick: move |event| onclick.call(event), Icon { name: "maximize" } }
    }
}
/// Full-screen dialog `id` holding `children` (each a `figure.carousel-slide`) in the shared [`Carousel`], opened at
/// `start`. Swipes, the carousel buttons and the arrow keys move between slides; Escape, the close button or a
/// backdrop click set `shown` to `None` and focus the element `return_focus`. `item` names one slide, as in
/// [`Carousel`], and `label` names what the slides belong to.
#[component]
pub(crate) fn Slideshow(
    id: &'static str,
    label: String,
    item: &'static str,
    count: usize,
    start: usize,
    shown: Signal<Option<usize>>,
    return_focus: String,
    children: Element,
) -> Element {
    let mut shown = shown;
    // A signal keeps `close` copyable for each control that calls it.
    let target = use_signal(|| return_focus);
    let mut close = move || {
        shown.set(None);
        script::focus_element(&target.peek());
    };
    use_effect(move || {
        script::show_carousel_slide(id, start);
        script::focus_element(id);
    });
    let items = plural_title(item);
    rsx! {
        div { id, class: "slideshow", role: "dialog", "aria-modal": "true", "aria-label": "{items} of {label}", tabindex: "-1", "data-carousel-keys": "true",
            // `carousel.js` handles the arrow keys through `data-carousel-keys`; `details.js` leaves Escape to this dialog.
            onkeydown: move |event| {
                let escape = event.key() == Key::Escape;
                if escape { event.prevent_default(); event.stop_propagation(); close(); }
            },
            div { class: "slideshow-backdrop", "aria-hidden": "true", onclick: move |_| close() }
            button { r#type: "button", class: "slideshow-close", "aria-label": "Close {item}s", title: "Close (Esc)", onclick: move |_| close(), Icon { name: "x" } }
            Carousel { label: label.clone(), count, item, class: "slideshow-carousel", {children} }
        }
    }
}
