import { expect, userEvent, within } from "storybook/test";
import { el, scenario } from "../scenario.js";

const names = [
  "Forest carbon observations",
  "River water quality",
  "Neutron imaging dataset",
  "Urban heat mapping",
  "Materials discovery",
  "Coastal resilience",
];
const statuses = ["Active", "Paused", "Completed"];
const records = (args) =>
  Array.from({ length: args.count }, (_, index) => ({
    name: `${names[index % names.length]}${args.longTitles ? " — an international collaboration studying regional changes over multiple decades" : ""}${index >= names.length ? ` · Site ${index + 1}` : ""}`,
    status: statuses[index % statuses.length],
  }));

function render(args) {
  const data = records(args);
  const search = el("input", {
    type: "search",
    value: args.search,
    placeholder: "Search activities",
  });
  const status = el(
    "select",
    {},
    ["All", ...statuses].map((value) => el("option", { value }, value)),
  );
  status.value = args.status;
  const layout = el(
    "select",
    {},
    ["Tiles", "List"].map((value) => el("option", { value }, value)),
  );
  layout.value = args.layout;
  const count = el("p", { role: "status", "aria-live": "polite" });
  const collection = el("div", { "aria-label": "Activities", role: "group" });
  const details = el("section", {
    class: "card scenario-details",
    "aria-label": "Selected activity",
  });
  const select = (record) => {
    collection
      .querySelectorAll("button")
      .forEach((button) =>
        button.setAttribute("aria-pressed", String(button.dataset.name === record.name)),
      );
    details.replaceChildren(
      el("h2", {}, record.name),
      el("p", {}, `${record.status} · Synthetic research activity`),
      el("p", {}, "Compare objectives, methods, and results in this details specimen."),
    );
  };
  const update = () => {
    const filtered = data.filter(
      (record) =>
        record.name.toLowerCase().includes(search.value.toLowerCase()) &&
        (status.value === "All" || record.status === status.value),
    );
    count.textContent = `${filtered.length} of ${data.length} activities`;
    collection.className = layout.value === "Tiles" ? "scenario-grid" : "scenario-stack";
    collection.replaceChildren(
      ...filtered.map((record) => {
        const button = el(
          "button",
          {
            class: layout.value === "Tiles" ? "catalog-activity-card" : "catalog-activity-row",
            "aria-pressed": "false",
            "data-name": record.name,
          },
          el("span", { class: "catalog-activity-card-title" }, record.name),
          el(
            "span",
            { class: "catalog-activity-status", "data-status": record.status.toLowerCase() },
            record.status,
          ),
        );
        button.addEventListener("click", () => select(record));
        return button;
      }),
    );
    if (!filtered.length)
      collection.append(
        el(
          "p",
          { class: "scenario-empty" },
          data.length
            ? "No activities match these filters. Clear filters to see all activities."
            : "No activities loaded. Load research data in the application to create a portfolio.",
        ),
      );
    details.replaceChildren(
      el("h2", {}, "Activity details"),
      el("p", {}, "Select an activity to inspect its summary."),
    );
    if (args.selected && filtered.length) select(filtered[0]);
  };
  const reset = el("button", { class: "secondary", type: "button" }, "Clear filters");
  reset.addEventListener("click", () => {
    search.value = "";
    status.value = "All";
    update();
  });
  for (const control of [search, status, layout])
    control.addEventListener(control === search ? "input" : "change", update);
  update();
  return el(
    "div",
    { class: "scenario-stack" },
    el(
      "div",
      { class: "scenario-toolbar" },
      el("label", {}, "Search", search),
      el("label", {}, "Status", status),
      el("label", {}, "Layout", layout),
      reset,
    ),
    count,
    collection,
    details,
  );
}

export default {
  title: "Patterns/Portfolio explorer",
  ...scenario({
    pattern: "portfolio-explorer",
    description:
      "A filterable research portfolio with status selection, tile/list layouts, live counts and keyboard-selectable details. Includes dense, empty, long-title and no-match examples.",
    source: "portfolio cards, fields and results",
    args: {
      count: 6,
      layout: "Tiles",
      longTitles: false,
      search: "",
      selected: false,
      status: "All",
    },
    argTypes: {
      count: { control: { type: "range", min: 0, max: 30, step: 1 } },
      layout: { control: "inline-radio", options: ["Tiles", "List"] },
      longTitles: { control: "boolean" },
      search: { control: "text" },
      selected: { control: "boolean" },
      status: { control: "select", options: ["All", ...statuses] },
    },
    render,
    check: async ({ args, preview, step }) => {
      const canvas = within(preview);
      await step("Filter to an empty result and recover", async () => {
        await userEvent.clear(canvas.getByRole("searchbox"));
        await userEvent.type(canvas.getByRole("searchbox"), "not-in-this-fixture");
        await expect(canvas.getByRole("status")).toHaveTextContent(`0 of ${args.count} activities`);
        await userEvent.click(canvas.getByRole("button", { name: "Clear filters" }));
        await expect(canvas.getByRole("status")).toHaveTextContent(
          `${args.count} of ${args.count} activities`,
        );
      });
      if (args.count) {
        await step("Filter by status, switch layout, and select with Enter", async () => {
          await userEvent.selectOptions(canvas.getByRole("combobox", { name: "Status" }), "Paused");
          await expect(canvas.getByRole("status")).toHaveTextContent(
            `${records(args).filter((record) => record.status === "Paused").length} of ${args.count} activities`,
          );
          await userEvent.click(canvas.getByRole("button", { name: "Clear filters" }));
          await userEvent.selectOptions(canvas.getByRole("combobox", { name: "Layout" }), "List");
          const first = within(canvas.getByRole("group", { name: "Activities" })).getAllByRole(
            "button",
          )[0];
          first.focus();
          await userEvent.keyboard("{Enter}");
          await expect(first).toHaveAttribute("aria-pressed", "true");
          await expect(canvas.getByRole("region", { name: "Selected activity" })).toHaveTextContent(
            records(args)[0].name,
          );
        });
      }
      preview.replaceChildren(render(args));
    },
  }),
};

export const ActiveOnly = { args: { status: "Active" } };
export const DenseCollection = { args: { count: 30 } };
export const EmptyWorkspace = { args: { count: 0 } };
export const ListView = { args: { layout: "List" } };
export const LongTitles = { args: { longTitles: true } };
export const MixedStatus = {};
export const NoMatches = { args: { search: "unmatched query" } };
export const SelectedActivity = { args: { selected: true } };
