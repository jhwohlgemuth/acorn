import { expect, userEvent, within } from "storybook/test";
import { el, scenario } from "../scenario.js";

function render(args) {
  const name = el("input", {
    value: args.name,
    required: true,
    readOnly: args.readOnly,
    disabled: args.disabled,
    autocomplete: "off",
  });
  const url = el("input", {
    type: "url",
    value: args.url,
    readOnly: args.readOnly,
    disabled: args.disabled,
    placeholder: "https://example.org/project",
  });
  const notes = el(
    "textarea",
    { rows: 4, readOnly: args.readOnly, disabled: args.disabled },
    args.notes,
  );
  const errorId = `form-errors-${crypto.randomUUID()}`;
  const feedback = el(
    "p",
    { id: errorId, role: "status", "aria-live": "polite" },
    "Complete the required project name, then review the draft.",
  );
  const submit = el(
    "button",
    { type: "submit", disabled: args.disabled || args.readOnly },
    "Review draft",
  );
  const reset = el(
    "button",
    { type: "reset", class: "secondary", disabled: args.disabled || args.readOnly },
    "Reset fields",
  );
  const fields = [name, url];
  fields.forEach((field) => field.setAttribute("aria-describedby", errorId));
  const form = el(
    "form",
    { class: "scenario-stack", novalidate: "" },
    el(
      "div",
      { class: "scenario-columns" },
      el("label", {}, "Project name (required)", name),
      el("label", {}, "Project URL", url),
    ),
    el("label", {}, "Research notes", notes),
    el("div", { class: "scenario-toolbar" }, submit, reset),
    feedback,
  );
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    fields.forEach((field) => field.setAttribute("aria-invalid", String(!field.validity.valid)));
    const errors = [
      name.validity.valid ? "" : "Enter a project name.",
      url.validity.valid ? "" : "Enter a complete URL, such as https://example.org/project.",
    ].filter(Boolean);
    feedback.textContent = errors.length
      ? errors.join(" ")
      : `Draft ready for review: ${name.value}.`;
    feedback.className = errors.length ? "diagnostic" : "status";
    feedback.dataset.tone = errors.length ? "danger" : "success";
    if (errors.length) fields.find((field) => !field.validity.valid).focus();
  });
  form.addEventListener("reset", () => {
    fields.forEach((field) => field.removeAttribute("aria-invalid"));
    feedback.textContent = "Complete the required project name, then review the draft.";
    feedback.className = "";
    delete feedback.dataset.tone;
  });
  return form;
}

export default {
  title: "Patterns/Research intake form",
  ...scenario({
    pattern: "research-intake-form",
    description:
      "A complete form with associated labels, required and URL validation, inline recovery, reset, read-only and disabled states. Use Tab to move through fields and Enter to submit.",
    source: "fields, buttons and editor diagnostics",
    args: {
      disabled: false,
      name: "Forest carbon observations",
      notes: "Compare seasonal measurements across three field sites.",
      readOnly: false,
      url: "https://example.org/forest",
    },
    argTypes: {
      disabled: { control: "boolean" },
      name: { control: "text" },
      notes: { control: "text" },
      readOnly: { control: "boolean" },
      url: { control: "text" },
    },
    render,
    check: async ({ args, preview, step }) => {
      const canvas = within(preview);
      const name = canvas.getByRole("textbox", { name: "Project name (required)" });
      const url = canvas.getByRole("textbox", { name: "Project URL" });
      if (args.disabled || args.readOnly) {
        await step("Protect fields and submission", async () => {
          await expect(canvas.getByRole("button", { name: "Review draft" })).toBeDisabled();
          if (args.disabled) await expect(name).toBeDisabled();
          else await expect(name).toHaveAttribute("readonly");
        });
      } else {
        await step("Show validation errors and focus the first invalid field", async () => {
          await userEvent.clear(name);
          await userEvent.clear(url);
          await userEvent.type(url, "incomplete-url");
          await userEvent.click(canvas.getByRole("button", { name: "Review draft" }));
          await expect(name).toHaveFocus();
          await expect(name).toHaveAttribute("aria-invalid", "true");
          await expect(url).toHaveAttribute("aria-invalid", "true");
          await expect(canvas.getByRole("status")).toHaveTextContent("Enter a project name.");
        });
        await step("Recover with valid input using keyboard submission", async () => {
          await userEvent.type(name, "Updated field study");
          await userEvent.clear(url);
          await userEvent.type(url, "https://example.org/study");
          await userEvent.keyboard("{Enter}");
          await expect(canvas.getByRole("status")).toHaveTextContent(
            "Draft ready for review: Updated field study.",
          );
          await expect(name).toHaveAttribute("aria-invalid", "false");
          await userEvent.click(canvas.getByRole("button", { name: "Reset fields" }));
          await expect(name).toHaveValue(args.name);
          await expect(url).toHaveValue(args.url);
          if (args.name === "" || args.url === "incomplete-url")
            await userEvent.click(canvas.getByRole("button", { name: "Review draft" }));
        });
      }
    },
  }),
};

export const CompleteDraft = {};
export const Disabled = { args: { disabled: true } };
export const EmptyRequired = { args: { name: "", notes: "", url: "" } };
export const InvalidUrl = { args: { url: "incomplete-url" } };
export const LongUnicodeContent = {
  args: {
    name: "Étude des écosystèmes — 水質調査 — Δ measurements across a multinational research collaboration",
    notes:
      "A long research description with multiple paragraphs.\n\nInclude sampling methods, uncertainty estimates, and follow-up questions. ".repeat(
        6,
      ),
  },
};
export const OptionalUrlEmpty = { args: { url: "" } };
export const ReadOnly = { args: { readOnly: true } };
