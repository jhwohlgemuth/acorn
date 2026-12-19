import { expect, userEvent, within } from "storybook/test";
import { el, scenario } from "../scenario.js";

const examples = [
  {
    severity: "Error",
    field: "identifier",
    message: "A research identifier is missing.",
    fix: "Add a stable identifier before sharing this record.",
  },
  {
    severity: "Warning",
    field: "review_date",
    message: "The review date is older than the current reporting period.",
    fix: "Confirm the date with the record owner.",
  },
  {
    severity: "Suggestion",
    field: "description",
    message: "Readers would benefit from a shorter opening sentence.",
    fix: "State the main result first, then describe the method.",
  },
];
const findings = (args) =>
  args.outcome === "Issues"
    ? Array.from({ length: args.count }, (_, index) => ({
        ...examples[index % examples.length],
        record: `research-${index + 1}.json`,
      }))
    : [];

function render(args) {
  const data = findings(args);
  const filter = el(
    "select",
    {},
    ["All", ...examples.map((item) => item.severity)].map((value) =>
      el("option", { value }, value),
    ),
  );
  filter.value = args.filter;
  const count = el("p", { role: "status", "aria-live": "polite" });
  const list = el("div", { class: "scenario-stack", role: "group", "aria-label": "Findings" });
  const update = () => {
    const visible = data.filter(
      (finding) => filter.value === "All" || finding.severity === filter.value,
    );
    count.textContent = `${visible.length} of ${data.length} findings`;
    list.replaceChildren(
      ...visible.map((finding) =>
        el(
          "details",
          {
            class: "diagnostic",
            "data-tone": finding.severity === "Error" ? "danger" : finding.severity.toLowerCase(),
            open: args.expanded,
          },
          el("summary", {}, `${finding.severity}: ${finding.field} · ${finding.record}`),
          el(
            "p",
            {},
            finding.message,
            args.longMessages
              ? " This record is part of a multi-institutional research program with supplemental measurements, provenance notes, and several related datasets. Review the source context before changing the value.".repeat(
                  3,
                )
              : "",
          ),
          el("p", {}, finding.fix),
        ),
      ),
    );
    if (!visible.length)
      list.append(
        el(
          "p",
          { class: "scenario-empty" },
          data.length
            ? "No findings at this severity."
            : args.outcome === "Passed"
              ? "All example checks passed. No corrections are needed."
              : "No results yet. Run validation in the application to populate this report.",
        ),
      );
  };
  filter.addEventListener("change", update);
  const chart = el(
    "div",
    {
      class: "scenario-stack",
      role: "img",
      "aria-label": examples
        .map(
          ({ severity }) =>
            `${data.filter((item) => item.severity === severity).length} ${severity.toLowerCase()}`,
        )
        .join(", "),
    },
    examples.map(({ severity }) => {
      const total = data.filter((item) => item.severity === severity).length;
      return el(
        "div",
        { class: "scenario-bar-row" },
        el("span", {}, severity),
        el(
          "span",
          { class: "scenario-bar-track", "aria-hidden": "true" },
          el("span", {
            class: "scenario-bar",
            style: `width:${data.length ? (total / data.length) * 100 : 0}%`,
          }),
        ),
        el("span", {}, String(total)),
      );
    }),
  );
  update();
  return el(
    "div",
    { class: "results scenario-stack" },
    el("h2", {}, "Research validation report"),
    el(
      "p",
      {},
      "Synthetic findings for design review; these are not results from the ACORN validator.",
    ),
    chart,
    el("label", {}, "Severity", filter),
    count,
    list,
  );
}

export default {
  title: "Patterns/Validation report",
  ...scenario({
    pattern: "validation-report",
    description:
      "A result summary with text-equivalent bars, severity filtering, expandable diagnostics, recovery advice and explicit passed/not-run states.",
    source: "results, diagnostics, disclosure and fields",
    args: { count: 6, expanded: true, filter: "All", longMessages: false, outcome: "Issues" },
    argTypes: {
      count: { control: { type: "range", min: 0, max: 30, step: 1 } },
      expanded: { control: "boolean" },
      filter: { control: "select", options: ["All", "Error", "Warning", "Suggestion"] },
      longMessages: { control: "boolean" },
      outcome: { control: "inline-radio", options: ["Issues", "Passed", "Not run"] },
    },
    render,
    check: async ({ args, preview, step }) => {
      const canvas = within(preview);
      const data = findings(args);
      await step("Filter findings without losing the aggregate text equivalent", async () => {
        await userEvent.selectOptions(canvas.getByRole("combobox", { name: "Severity" }), "Error");
        const errors = data.filter((item) => item.severity === "Error").length;
        await expect(canvas.getByRole("status")).toHaveTextContent(
          `${errors} of ${data.length} findings`,
        );
        await expect(canvas.getByRole("img")).toHaveAccessibleName(new RegExp(`${errors} error`));
        await userEvent.selectOptions(canvas.getByRole("combobox", { name: "Severity" }), "All");
      });
      if (data.length) {
        await step("Inspect and collapse the recommended correction", async () => {
          const details = preview.querySelector("details");
          await userEvent.click(details.querySelector("summary"));
          await expect(details.open).toBe(!args.expanded);
          await userEvent.click(details.querySelector("summary"));
          await expect(details.open).toBe(args.expanded);
        });
      }
      preview.replaceChildren(render(args));
    },
  }),
};

export const AllPassed = { args: { outcome: "Passed" } };
export const CollapsedFindings = { args: { expanded: false } };
export const DenseReport = { args: { count: 30 } };
export const ErrorsOnly = { args: { filter: "Error" } };
export const LongMessages = { args: { longMessages: true, count: 3 } };
export const MixedSeverity = {};
export const NoFindingsAtSeverity = { args: { count: 1, filter: "Suggestion" } };
export const NotRun = { args: { outcome: "Not run" } };
