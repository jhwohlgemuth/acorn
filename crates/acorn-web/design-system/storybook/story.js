import { themes } from "../../assets/generated/themes/registry.mjs";
import catalog from "../components.json";
import markup from "../index.html?raw";
import { expect, fn, userEvent } from "storybook/test";
import { wireControls } from "./controls.js";

const documentTemplate = new DOMParser().parseFromString(markup, "text/html");
const componentFor = (id) => catalog.components.find((component) => component.id === id);
const sourceText = (component) => component.source.map(({ path, selector, symbol }) => [path, selector ?? symbol].filter(Boolean).join(" ")).join("; ");
const docsLink = ({ name, recipe }) => `<a href="./?path=/docs/${recipe.story}" target="_top">${name}</a>`;
const patternsText = (component) => {
    const patterns = catalog.patterns.filter((pattern) => pattern.components.includes(component.id));
    return patterns.length === 0 ? "" : ` Composed in: ${patterns.map(docsLink).join(", ")}.`;
};
const keyboardText = (component) => component.keyboard.interactions.map(({ keys, action }) => `${keys.join(", ")}: ${action}`).join(" ") || "Not focusable.";

const element = (tag, text, className) => {
    const node = document.createElement(tag);
    node.textContent = text;
    if (className) node.className = className;
    return node;
};

async function exercise({ canvasElement, step }) {
    const preview = canvasElement.querySelector(".story-preview");
    await step("Render the selected specimen with production styling", async () => {
        await expect(preview).toBeVisible();
        await expect(preview.querySelector(".catalog-item")).toBeVisible();
        await expect(preview.querySelector(".workspace")).toHaveAttribute("data-theme");
    });
    const disabled = preview.querySelector("button:disabled, input:disabled, select:disabled, textarea:disabled");
    if (disabled) {
        await step("Disabled control remains unavailable", async () => {
            await expect(disabled).toBeDisabled();
            const log = canvasElement.querySelector("output").textContent;
            await userEvent.click(disabled);
            await expect(canvasElement.querySelector("output")).toHaveTextContent(log);
        });
    }
    const button = [...preview.querySelectorAll("button:enabled")].find((candidate) => candidate.checkVisibility());
    if (button) {
        await step("Activate the native button with the keyboard", async () => {
            button.focus();
            await expect(button).toHaveFocus();
            await userEvent.keyboard("{Enter}");
            await expect(canvasElement.querySelector("output")).toHaveTextContent("click:");
        });
    }
    const input = preview.querySelector("input:not(:disabled):not([readonly]):not([type]), textarea:not(:disabled):not([readonly])");
    if (input) {
        await step("Edit a field and observe the input event", async () => {
            const original = input.value;
            await userEvent.clear(input);
            await userEvent.type(input, "Storybook sample");
            await expect(input).toHaveValue("Storybook sample");
            await expect(canvasElement.querySelector("output")).toHaveTextContent("input:");
            await userEvent.clear(input);
            // Pasted, not typed: one keystroke at a time, a long name can outlast the test's limit on a busy computer.
            if (original) await userEvent.paste(original);
            await expect(input).toHaveValue(original);
        });
    }
    const disclosure = preview.querySelector("details");
    if (disclosure) {
        await step("Toggle native disclosure", async () => {
            const original = disclosure.open;
            await userEvent.click(disclosure.querySelector("summary"));
            await expect(disclosure.open).toBe(!original);
            await userEvent.click(disclosure.querySelector("summary"));
            await expect(disclosure.open).toBe(original);
        });
    }
    preview.dataset.checks = "passed";
}

export function metadata(id) {
    const component = componentFor(id);
    const items = [...documentTemplate.querySelectorAll(`#${id} .catalog-item`)].map((item) => item.id);
    return {
        args: { disableControls: false, onAction: fn(), specimen: "all", text: "" },
        argTypes: {
            disableControls: { control: "boolean", description: "Disable native controls in this preview. Existing disabled specimens stay disabled." },
            onAction: { control: false, description: "Observed native click, input and change events; no application commands run." },
            specimen: { control: "select", options: ["all", ...items], description: "Inspect one catalog example or the full family." },
            text: { control: "text", description: "Optional replacement for the first text field or plain text button; empty keeps the fixture." },
        },
        parameters: {
            docs: { description: { component: `${component.name}. Source: ${sourceText(component)}. Semantics: ${component.semantics.role}. Keyboard: ${keyboardText(component)}.${patternsText(component)} These stories render catalog HTML with production CSS. Native controls are interactive; Dioxus routing, file access, editor, map and agent behavior require the application smoke tests.` } },
        },
        play: exercise,
        render: (args, context) => render(id, args, context),
        tags: ["autodocs"],
    };
}

function render(id, args, context) {
    const component = componentFor(id);
    const specimen = documentTemplate.getElementById(id).cloneNode(true);
    const shell = element("main", "", "workspace story-shell");
    shell.dataset.theme = context.globals.appearance ?? "dark";
    shell.dataset.colorScheme = themes.find((theme) => theme.id === shell.dataset.theme).colorScheme;
    shell.dataset.motion = context.globals.motion ?? "paused";
    const heading = element("header", "", "story-heading");
    heading.append(element("p", `${component.category} / component laboratory`, "story-category"), element("h1", component.name), element("p", "Inspect visual states, native interactions, and accessibility findings. These synthetic specimens share production styles; application behavior is tested separately."));
    const preview = element("section", "", "story-preview");
    preview.setAttribute("aria-label", `${component.name} preview`);
    preview.dataset.checks = "pending";
    specimen.querySelectorAll(".workspace").forEach((workspace) => { workspace.dataset.theme = shell.dataset.theme; workspace.dataset.colorScheme = shell.dataset.colorScheme; });
    specimen.querySelectorAll(".catalog-ref").forEach((reference) => reference.remove());
    if (args.specimen !== "all") {
        specimen.querySelectorAll(".catalog-item").forEach((item) => {
            if (item.id !== args.specimen && !item.querySelector(`[id="${CSS.escape(args.specimen)}"]`)) item.remove();
        });
    }
    specimen.querySelectorAll("img[src]").forEach((image) => { image.src = `./${image.getAttribute("src")}`; });
    const editable = specimen.querySelector("input:not(:disabled):not([type]), textarea:not(:disabled), button:not(:disabled):not(:has(svg))");
    if (args.text && editable) {
        if (editable.matches("input, textarea")) editable.value = args.text;
        else editable.textContent = args.text;
    }
    if (args.disableControls) specimen.querySelectorAll("button, input, select, textarea").forEach((control) => { control.disabled = true; });
    const prefix = `story-${crypto.randomUUID()}`;
    const identifiers = new Map([...specimen.querySelectorAll("[id]")].map((node) => [node.id, `${prefix}-${node.id}`]));
    identifiers.set(specimen.id, `${prefix}-${specimen.id}`);
    for (const node of [specimen, ...specimen.querySelectorAll("*")]) {
        for (const attribute of node.attributes) {
            if (attribute.name === "id") node.id = identifiers.get(attribute.value);
            else if (["aria-describedby", "aria-labelledby", "for"].includes(attribute.name)) node.setAttribute(attribute.name, attribute.value.split(" ").map((value) => identifiers.get(value) ?? value).join(" "));
            else if (attribute.name === "href" && identifiers.has(attribute.value.slice(1))) node.setAttribute("href", `#${identifiers.get(attribute.value.slice(1))}`);
            else if (attribute.value.includes("url(#")) node.setAttribute(attribute.name, attribute.value.replace(/url\(#([^)]*)\)/g, (original, value) => identifiers.has(value) ? `url(#${identifiers.get(value)})` : original));
        }
    }
    wireControls(specimen, prefix);
    preview.append(specimen);
    const facts = element("dl", "", "story-facts");
    for (const [name, value] of [["Source", sourceText(component)], ["CSS selectors", component.selectors.join(", ")], ["Semantic role", component.semantics.role], ["Keyboard contract", keyboardText(component)], ["Inventory states", component.states.map(({ name }) => name).join(", ")], ["Selected example", args.specimen], ["Test scope", "Render, native focus/edit/activation/disclosure checks. Accessibility findings appear in the Accessibility panel; manual assistive-technology and Dioxus acceptance remain separate."]]) {
        facts.append(element("dt", name), element("dd", value));
    }
    const events = element("details", "", "story-events");
    events.open = true;
    const output = element("output", "No events yet. Interact with a specimen or replay its tests.");
    output.setAttribute("aria-label", "Interaction events");
    output.setAttribute("aria-live", "polite");
    events.append(element("summary", "Interaction events · latest 12"), output);
    const history = [];
    for (const eventType of ["change", "click", "input"]) {
        preview.addEventListener(eventType, (event) => {
            if (event.target.closest("a")) event.preventDefault();
            const target = event.target.closest("button, input, select, textarea, summary, a") ?? event.target;
            const name = target.getAttribute("aria-label") ?? target.labels?.[0]?.textContent.trim() ?? target.textContent.trim().slice(0, 80);
            const detail = `${eventType}: ${name || target.tagName.toLowerCase()}`;
            history.push(detail);
            history.splice(0, Math.max(0, history.length - 12));
            output.textContent = history.join("\n");
            args.onAction?.({ type: eventType, name });
        });
    }
    shell.append(heading, preview, facts, events);
    return shell;
}
