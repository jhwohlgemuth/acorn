import { themes } from "../../assets/generated/themes/registry.mjs";
import { expect, fn } from "storybook/test";
import catalog from "../components.json";

const docsLink = ({ name, recipe }) => `<a href="./?path=/docs/${recipe.story}" target="_top">${name}</a>`;
const builtFrom = (id) => catalog.patterns.find((pattern) => pattern.id === id).components.map((component) => docsLink(catalog.components.find((recipe) => recipe.id === component))).join(", ");

export function el(tag, attributes = {}, ...children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) {
    if (["checked", "disabled", "open", "readOnly", "required"].includes(name)) node[name] = value;
    else node.setAttribute(name, String(value));
  }
  node.append(...children.flat(Infinity).filter((child) => child !== null && child !== undefined));
  return node;
}

export function scenario({ pattern, description, source, args, argTypes, render, check }) {
  return {
    args: { ...args, onAction: fn() },
    argTypes: { ...argTypes, onAction: { control: false } },
    parameters: {
      docs: {
        description: {
          component: `${description} Built from: ${builtFrom(pattern)}. Interactive design fixtures using the production stylesheet and native browser controls. Source references: ${source}. Data and transitions are local demonstrations; no files, network, WASM operations, or Dioxus state are used.`,
        },
      },
    },
    render: (values, context) => {
      const title = context.title;
      const preview = el(
        "section",
        {
          class: "story-preview scenario-body",
          "aria-label": title.split("/").at(-1),
          "data-checks": "pending",
        },
        render(values, context),
      );
      for (const type of ["change", "click", "input"]) {
        preview.addEventListener(type, (event) =>
          values.onAction?.({
            type,
            label: event.target.getAttribute("aria-label") ?? event.target.textContent.slice(0, 80),
          }),
        );
      }
      return el(
        "main",
        {
          class: "workspace story-shell",
          "data-theme": context.globals.appearance ?? "dark",
          "data-color-scheme": themes.find((theme) => theme.id === (context.globals.appearance ?? "dark")).colorScheme,
          "data-motion": context.globals.motion ?? "paused",
          "data-scenario": title,
        },
        el(
          "header",
          { class: "story-heading" },
          el("p", { class: "story-category" }, "Composed component examples"),
          el("h1", {}, title.split("/").at(-1)),
          el("p", {}, description),
        ),
        preview,
        el(
          "p",
          { class: "scenario-scope" },
          `Interactive design fixture · synthetic data · ${source}. Application acceptance runs separately.`,
        ),
      );
    },
    play: async (context) => {
      const preview = context.canvasElement.querySelector(".story-preview");
      await expect(preview).toBeVisible();
      await check({ ...context, preview });
      preview.dataset.checks = "passed";
    },
    tags: ["autodocs"],
  };
}
