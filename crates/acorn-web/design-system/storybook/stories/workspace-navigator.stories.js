import { expect, userEvent, waitFor, within } from "storybook/test";
import { el, scenario } from "../scenario.js";

const files = (args) =>
  Array.from({ length: args.count }, (_, index) => ({
    folder: index % 2 ? "field-studies/river" : "field-studies/forest",
    name: `${args.longPaths ? "international-observations-2026-supplementary-research-data-" : "research-"}${index + 1}.json`,
    text: JSON.stringify(
      { title: index % 2 ? "River observations" : "Forest survey", version: index + 1 },
      null,
      2,
    ),
  }));

function render(args) {
  const data = files(args);
  const tree = el("nav", { "aria-label": "Workspace files", class: "scenario-stack" });
  const heading = el("h2", {}, "File preview");
  const content = el(
    "pre",
    { class: "scenario-code", tabindex: "0" },
    "Select a file to inspect its synthetic content.",
  );
  const status = el("p", { role: "status" }, `${data.length} local example files`);
  const choose = (file) => {
    tree
      .querySelectorAll("button")
      .forEach((button) =>
        button.setAttribute(
          "aria-pressed",
          String(button.dataset.path === `${file.folder}/${file.name}`),
        ),
      );
    heading.textContent = file.name;
    content.textContent = file.text;
    status.textContent = `Selected ${file.folder}/${file.name}`;
  };
  const root = el(
    "details",
    { class: "loaded-tree", open: args.expanded },
    el("summary", {}, "field-studies"),
  );
  for (const folder of [...new Set(data.map((file) => file.folder))].sort()) {
    const group = el(
      "details",
      { class: "loaded-tree", open: args.expanded },
      el("summary", {}, folder.split("/").at(-1)),
    );
    for (const file of data.filter((file) => file.folder === folder)) {
      const button = el(
        "button",
        { class: "file-leaf", "aria-pressed": "false", "data-path": `${file.folder}/${file.name}` },
        file.name,
      );
      button.addEventListener("click", () => choose(file));
      group.append(button);
    }
    root.append(group);
  }
  if (data.length) tree.append(root);
  if (!data.length)
    tree.append(
      el(
        "p",
        { class: "scenario-empty" },
        "No files loaded. Choose a workspace in the application to begin.",
      ),
    );
  if (args.selected && data.length) choose(data[0]);
  return el(
    "div",
    { class: "scenario-stack" },
    status,
    el(
      "div",
      { class: "scenario-columns scenario-workspace" },
      tree,
      el("section", { class: "card", "aria-label": "File preview" }, heading, content),
    ),
  );
}

export default {
  title: "Patterns/Workspace navigator",
  ...scenario({
    pattern: "workspace-navigator",
    description:
      "Nested folder disclosures and file selection beside a source preview. Inspect long paths, dense folders, a preselected file and an empty workspace. Native disclosures support Enter and Space; file buttons support Enter.",
    source: "loaded-tree, file-leaf and code-editor",
    args: { count: 6, expanded: true, longPaths: false, selected: false },
    argTypes: {
      count: { control: { type: "range", min: 0, max: 24, step: 1 } },
      expanded: { control: "boolean" },
      longPaths: { control: "boolean" },
      selected: { control: "boolean" },
    },
    render,
    check: async ({ args, preview, step }) => {
      const canvas = within(preview);
      if (args.count) {
        await step("Expand and collapse a folder", async () => {
          const group = preview.querySelector("details");
          group.querySelector("summary").focus();
          await userEvent.click(group.querySelector("summary"));
          await expect(group.open).toBe(!args.expanded);
          await userEvent.click(group.querySelector("summary"));
          await expect(group.open).toBe(args.expanded);
          group.open = true;
          const nested = group.querySelector("details");
          await expect(nested.querySelector("summary")).toBeVisible();
          nested.open = true;
        });
        await step("Select a file and expose its content", async () => {
          const button = canvas.getAllByRole("button")[0];
          await waitFor(async () => {
            button.focus();
            await expect(button).toHaveFocus();
          });
          await userEvent.keyboard("{Enter}");
          await expect(button).toHaveAttribute("aria-pressed", "true");
          await expect(canvas.getByRole("status")).toHaveTextContent(button.dataset.path);
          await expect(canvas.getByRole("region", { name: "File preview" })).toHaveTextContent(
            '"title":',
          );
        });
      } else await expect(canvas.getByText(/No files loaded/)).toBeVisible();
      preview.replaceChildren(render(args));
    },
  }),
};

export const CollapsedFolders = { args: { expanded: false } };
export const DenseWorkspace = { args: { count: 24 } };
export const EmptyWorkspace = { args: { count: 0 } };
export const LongPaths = { args: { longPaths: true } };
export const NestedFolders = {};
export const SelectedFile = { args: { selected: true } };
