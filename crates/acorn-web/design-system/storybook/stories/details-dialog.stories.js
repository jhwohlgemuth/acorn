import { expect, userEvent, waitFor, within } from "storybook/test";
import { el, scenario } from "../scenario.js";

function render(args, context) {
  const titleId = `dialog-title-${crypto.randomUUID()}`;
  const descriptionId = `dialog-description-${crypto.randomUUID()}`;
  const opener = el("button", { type: "button" }, "Open activity details");
  const close = el("button", { type: "button", class: "secondary" }, "Close details");
  const dialog = el(
    "dialog",
    {
      class: "card scenario-dialog",
      "aria-labelledby": titleId,
      "aria-describedby": descriptionId,
    },
    el("h2", { id: titleId }, args.title),
    el(
      "p",
      { id: descriptionId },
      args.unavailable
        ? "Details are temporarily unavailable. Close this dialog and try again later."
        : "A synthetic research activity with methods, outcomes and related work.",
    ),
    args.unavailable
      ? el(
          "p",
          { class: "diagnostic", "data-tone": "danger", role: "alert" },
          "The example detail request failed.",
        )
      : el(
          "div",
          { class: "scenario-stack" },
          el("p", {}, "Status: Active · Owner: Example research team"),
          el(
            "details",
            { open: true },
            el("summary", {}, "Research summary"),
            el(
              "p",
              {},
              "Field observations connect seasonal environmental changes with long-term research outcomes. ".repeat(
                args.longContent ? 20 : 1,
              ),
            ),
          ),
        ),
    el("div", { class: "scenario-dialog-actions" }, close),
  );
  opener.addEventListener("click", () => {
    if (!dialog.open) dialog.showModal();
  });
  close.addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => opener.focus());
  requestAnimationFrame(() => {
    if (args.open && dialog.isConnected) {
      if (context.viewMode === "docs") dialog.show();
      else dialog.showModal();
    }
  });
  return el(
    "div",
    { class: "scenario-stack" },
    el(
      "p",
      {},
      "Open the dialog, tab through its contents, then close it or press Escape to return focus to the trigger.",
    ),
    opener,
    dialog,
  );
}

export default {
  title: "Patterns/Details dialog",
  ...scenario({
    pattern: "details-dialog",
    description:
      "A native dialog demonstration with a labelled heading, scrollable detail content, error state and focus restoration. Canvas uses a modal; Docs renders open examples without blocking the page.",
    source: "cards, disclosure, buttons and diagnostic styles; native HTML dialog behavior",
    args: {
      longContent: false,
      open: false,
      title: "Forest carbon observations",
      unavailable: false,
    },
    argTypes: {
      longContent: { control: "boolean" },
      open: { control: "boolean" },
      title: { control: "text" },
      unavailable: { control: "boolean" },
    },
    render,
    check: async ({ args, preview, step, viewMode }) => {
      const canvas = within(preview);
      const dialog = preview.querySelector("dialog");
      const opener = canvas.getByRole("button", { name: "Open activity details" });
      if (args.open) {
        await waitFor(() => expect(dialog.open).toBe(true));
        dialog.close();
        await waitFor(() => expect(opener).toHaveFocus());
      }
      await step("Open a labelled dialog and restore focus on close", async () => {
        await userEvent.click(opener);
        await expect(dialog).toBeVisible();
        await expect(dialog).toHaveAccessibleName(args.title);
        await userEvent.click(within(dialog).getByRole("button", { name: "Close details" }));
        await expect(dialog.open).toBe(false);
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
export const LongContent = { args: { longContent: true, open: true } };
export const LongTitle = {
  args: {
    open: true,
    title:
      "International ecosystem observations across several geographic regions and reporting periods",
  },
};
export const Open = { args: { open: true } };
export const Unavailable = { args: { open: true, unavailable: true } };
