import { expect, userEvent, waitFor, within } from "storybook/test";
import { el, scenario } from "../scenario.js";

const PROJECTS = ["forest-carbon/index.json", "coastal-sensors/index.json", "soil-microbes/index.json"];

function render(args, context) {
  const suffix = crypto.randomUUID();
  const titleId = `presentation-title-${suffix}`;
  const helpId = `presentation-notes-help-${suffix}`;
  const opener = el("button", { type: "button", "aria-haspopup": "dialog" }, "Create presentation");
  const list = el("ol");
  const update = () => {
    const rows = [...list.children];
    rows.forEach((row, index) => {
      const [up, down] = row.querySelectorAll("button");
      up.disabled = index === 0;
      down.disabled = index === rows.length - 1;
    });
  };
  const move = (label, glyph, project, shift) => {
    const button = el("button", { type: "button", "aria-label": `Move ${project} ${label}` }, glyph);
    button.addEventListener("click", () => {
      shift(button.closest("li"));
      update();
    });
    return button;
  };
  for (const project of PROJECTS) {
    const name = args.longContent ? `long-term-ecosystem-observations/regional-programs/${project}` : project;
    list.append(
      el(
        "li",
        {},
        el("label", {}, el("input", { type: "checkbox", checked: true }), el("span", {}, name)),
        move("up", "↑", name, (row) => row.previousElementSibling?.before(row)),
        move("down", "↓", name, (row) => row.nextElementSibling?.after(row)),
      ),
    );
  }
  update();
  const cancel = el("button", { type: "button" }, "Cancel");
  const form = el(
    "form",
    {},
    el("h2", { id: titleId }, "Create a presentation of this portfolio"),
    el("p", { class: "small muted" }, "One HTML file that presents in a browser without a network."),
    el("fieldset", { class: "presentation-sources" }, el("legend", {}, "Projects, in slide order"), list),
    el(
      "div",
      { class: "presentation-options" },
      el("label", { class: "field" }, "Slide template", el("select", {}, el("option", {}, "Portfolio review"), el("option", {}, "Project highlights"))),
      el("label", { class: "field" }, "Theme", el("select", {}, el("option", {}, "ACORN Dark"), el("option", {}, "ACORN Light"), el("option", {}, "ORNL"), el("option", {}, "USWDS"))),
    ),
    el("label", { class: "presentation-notes" }, el("input", { type: "checkbox", checked: true, "aria-describedby": helpId }), "Include speaker notes"),
    el("p", { id: helpId, class: "small muted" }, "Anyone with the file can read its speaker notes and source paths."),
    el(
      "details",
      { class: "presentation-outline", open: true },
      el("summary", {}, "3 slides"),
      el("ol", {}, el("li", {}, "Portfolio"), el("li", {}, "Forest carbon"), el("li", {}, "Contacts")),
    ),
    args.failed ? el("p", { class: "error", role: "alert" }, "The presentation files could not load. Nothing was saved.") : null,
    el("div", { class: "actions presentation-actions" }, cancel, el("button", { type: "submit", class: "primary" }, "Download presentation")),
  );
  const dialog = el("dialog", { class: "presentation-dialog", "aria-labelledby": titleId }, form);
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    dialog.close();
  });
  opener.addEventListener("click", () => {
    if (!dialog.open) dialog.showModal();
  });
  cancel.addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => opener.focus());
  requestAnimationFrame(() => {
    if (args.open && dialog.isConnected) {
      if (context.viewMode === "docs") dialog.show();
      else dialog.showModal();
    }
  });
  return el("div", { class: "scenario-stack" }, opener, dialog);
}

export default {
  title: "Patterns/Presentation dialog",
  ...scenario({
    pattern: "presentation-dialog",
    description: "A modal form that includes and orders sources, picks options and previews the result before a download.",
    source: "presentation dialog, fields, buttons and disclosure styles; native HTML dialog behavior",
    args: { failed: false, longContent: false, open: false },
    argTypes: {
      failed: { control: "boolean" },
      longContent: { control: "boolean" },
      open: { control: "boolean" },
    },
    render,
    check: async ({ args, preview, step, viewMode }) => {
      const dialog = preview.querySelector("dialog");
      const opener = within(preview).getByRole("button", { name: "Create presentation", hidden: true });
      if (args.open) {
        await waitFor(() => expect(dialog.open).toBe(true));
        dialog.close();
        await waitFor(() => expect(opener).toHaveFocus());
      }
      await step("Order sources with buttons, then restore focus on close", async () => {
        await userEvent.click(opener);
        await expect(dialog).toHaveAccessibleName("Create a presentation of this portfolio");
        const names = () => [...dialog.querySelectorAll("li label span")].map((item) => item.textContent);
        const [first, second] = names();
        await userEvent.click(within(dialog).getByRole("button", { name: `Move ${second} up` }));
        await expect(names().slice(0, 2)).toEqual([second, first]);
        await userEvent.click(within(dialog).getByRole("button", { name: `Move ${second} down` }));
        await userEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
        await waitFor(() => expect(opener).toHaveFocus());
      });
      if (args.open) {
        if (viewMode === "docs") dialog.show();
        else dialog.showModal();
      }
    },
  }),
};

export const Closed = {};
export const Failed = { args: { failed: true, open: true } };
export const LongContent = { args: { longContent: true, open: true } };
export const Open = { args: { open: true } };
