// Mirrors the Dioxus selection state for toggle groups and the number stepper so
// the catalog specimens behave like the application. Choice-bar layout and paging
// run the production scripts, so chevron (overflow) mode is computed exactly as
// in the app: below 700px or whenever the options exceed the available width.
import scrollChoiceSource from "../../assets/scripts/scroll-choice.js?raw";
import scrollIntoViewSource from "../../assets/scripts/scroll-choice-into-view.js?raw";

const scrollChoice = new Function("__acornArgs", scrollChoiceSource);
const scrollChoiceIntoView = new Function("__acornArgs", scrollIntoViewSource);

const press = (group, chosen) => {
    for (const button of group.querySelectorAll(":scope > button")) button.setAttribute("aria-pressed", String(button === chosen));
};

function chooseInBar(bar, button) {
    const buttons = [...bar.querySelectorAll(":scope > button")];
    press(bar, button);
    bar.style.setProperty("--choice-index", String(buttons.indexOf(button)));
    scrollChoiceIntoView(bar.parentElement.dataset.choiceGroup);
}

function step(field, button) {
    const inputs = [...field.querySelectorAll("input[type=number]")];
    const [input] = inputs;
    const min = Number(input.min || -Infinity);
    const max = Number(input.max || Infinity);
    const direction = button.getAttribute("aria-label").startsWith("Increase") ? 1 : -1;
    const value = Math.min(max, Math.max(min, (Number(input.value) || 0) + direction));
    for (const each of inputs) each.value = String(value);
    syncStepper(field);
}

function syncStepper(field) {
    const [input] = field.querySelectorAll("input[type=number]");
    const [decrease, increase] = field.querySelectorAll(".integer-stepper button");
    if (!input.disabled) {
        decrease.disabled = Number(input.value) <= Number(input.min || -Infinity);
        increase.disabled = Number(input.value) >= Number(input.max || Infinity);
    }
}

function toggleMultiple(group, button) {
    const options = [...group.querySelectorAll(":scope > button:not([data-value=all])")];
    const all = group.querySelector(":scope > button[data-value=all]");
    if (button === all) {
        const next = all.getAttribute("aria-pressed") !== "true";
        for (const option of [all, ...options]) option.setAttribute("aria-pressed", String(next));
    } else {
        button.setAttribute("aria-pressed", String(button.getAttribute("aria-pressed") !== "true"));
        all?.setAttribute("aria-pressed", String(options.every((option) => option.getAttribute("aria-pressed") === "true")));
    }
}

/** Give every choice bar a unique group name, then lay it out with the production script once mounted. */
export function wireControls(root, prefix) {
    for (const scroll of root.querySelectorAll(".choice-scroll[data-choice-group]")) {
        scroll.dataset.choiceGroup = `${prefix}-${scroll.dataset.choiceGroup}`;
        scrollChoiceIntoView(scroll.dataset.choiceGroup);
    }
    root.querySelectorAll(".integer-stepper").forEach((stepper) => syncStepper(stepper.closest(".field")));
    root.addEventListener("input", (event) => {
        const field = event.target.closest(".graph-radius-control");
        if (field) {
            for (const input of field.querySelectorAll("input[type=number]")) if (input !== event.target) input.value = event.target.value;
            syncStepper(field);
        }
    });
    root.addEventListener("click", (event) => {
        const button = event.target.closest("button");
        const group = button?.parentElement;
        const active = Boolean(button && group && !button.disabled);
        if (!active) {
            // Clicks outside a control, or on a disabled option, change nothing.
        } else if (button.classList.contains("choice-arrow")) {
            const scroll = button.parentElement.querySelector(".choice-scroll");
            scrollChoice([scroll.dataset.choiceGroup, button === button.parentElement.lastElementChild ? 1 : -1]);
        } else if (group.classList.contains("choice-bar")) {
            chooseInBar(group, button);
        } else if (group.classList.contains("integer-stepper")) {
            step(group.closest(".field"), button);
        } else if (group.matches(".vocabulary-choices, .graph-sort-choices")) {
            press(group, button);
            group.style.setProperty("--choice-index", String([...group.querySelectorAll(":scope > button")].indexOf(button)));
        } else if (group.classList.contains("skip-check-choices")) {
            toggleMultiple(group, button);
        } else if (group.matches(".result-filters, .grid-accent-choices")) {
            press(group, button);
        }
    });
}
