import { expect, userEvent, waitFor, within } from "storybook/test";
import { el, scenario } from "../scenario.js";

const SOURCES = [
  ["Drone campaign", "Created or edited in ACORN. The only copy is saved here.", "2", "6.1 KiB"],
  ["field-notes", "A copy of a folder on this device.", "48", "1.2 MiB"],
  ["Forest carbon", "A copy of a repository.", "310", "9.8 MiB"],
];

/** Text whose mentions of ACORN say what it stands for, as the workspace shows them. */
function abbreviated(text) {
  return text.split(/\b(ACORN)\b/).map((part) => (part === "ACORN" ? el("abbr", { title: "Accessible Content Optimization for Research Needs" }, part) : part));
}
function icon(path) {
  const span = el("span", { hidden: "" });
  span.innerHTML = `<svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${path}</svg>`;
  return span.firstElementChild;
}
function render(args) {
  const id = `saved-data-${crypto.randomUUID()}`;
  const sources = args.empty ? [] : SOURCES.map(([name, ...rest]) => [args.longContent ? `long-term-ecosystem-observations-${name}` : name, ...rest]);
  const text = () => {
    if (args.failed) return [el("strong", {}, "Not saved. "), "Your latest changes are open here but this browser could not save them. Download a copy from Settings."];
    if (args.empty) return ["Files you open are saved in this browser, on this device only."];
    return [el("strong", {}, "3 sources · 11.0 MiB saved in this browser. "), "Opening local files or a folder replaces what is loaded; buckets, templates and sample data are added to it."];
  };
  const link = el("a", { href: `#${id}` }, "See what is saved");
  link.addEventListener("click", (event) => {
    event.preventDefault();
    details.focus();
  });
  const close = el("button", { type: "button", class: "load-status-close", "aria-label": "Close saved data note", title: "Close" }, icon('<path d="M6 6l12 12M18 6 6 18"/>'));
  close.addEventListener("click", () => {
    note.remove();
    details.focus();
  });
  const note = el(
    "div",
    { class: "saved-note", "data-tone": args.failed ? "warning" : "info", role: args.failed ? "alert" : "note", "aria-label": "Saved data" },
    icon(args.failed ? '<path d="M12 3 2 20h20zM12 9v5M12 17h.01"/>' : '<ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v14c0 1.7 3.6 3 8 3s8-1.3 8-3V5M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"/>'),
    el("p", {}, ...text(), " ", link),
    ...(args.failed ? [] : [close]),
  );
  const head = el("thead", {}, el("tr", {}, ...["Source", "Where it lives", "Files", "Saved here"].map((name) => el("th", { scope: "col" }, name))));
  const rows = sources.map(([name, ...cells]) => el("tr", {}, el("th", { scope: "row" }, name), ...cells.map((cell) => el("td", {}, ...abbreviated(cell)))));
  const answer = el("p", { role: "status", class: "status", hidden: "" }, "The browser declined. Browsers often agree after you bookmark or install this site. Until then, download a copy of anything you need to keep.");
  const protect = el("button", { type: "button" }, "Protect saved data");
  protect.addEventListener("click", () => answer.removeAttribute("hidden"));
  const details = el(
    "div",
    { id, tabindex: "-1", role: "group", "aria-label": "Browser storage" },
    sources.length
      ? el("div", { class: "table-scroll saved-sources" }, el("table", { "aria-label": "Saved sources" }, head, el("tbody", {}, ...rows)))
      : el("p", { class: "small muted" }, "No sources are loaded, so no files are saved."),
    el("p", { class: "small storage-protection" }, "Not protected: the browser may delete this data when disk space runs low or after a long time without a visit."),
    el("div", { class: "actions" }, protect),
    answer,
  );
  return el("div", { class: "scenario-stack" }, note, details);
}

export default {
  title: "Patterns/Saved data",
  ...scenario({
    pattern: "saved-data",
    description: "A note that says what is saved and where, and a table that lists each saved source.",
    source: "saved note, table, status and button styles",
    args: { empty: false, failed: false, longContent: false },
    argTypes: {
      empty: { control: "boolean" },
      failed: { control: "boolean" },
      longContent: { control: "boolean" },
    },
    render,
    check: async ({ args, preview, step }) => {
      const view = within(preview);
      await expect(view.getByRole(args.failed ? "alert" : "note", { name: "Saved data" })).toBeVisible();
      if (!args.empty) await expect(within(view.getByRole("table", { name: "Saved sources" })).getAllByRole("rowheader")).toHaveLength(3);
      await step("Follow the note to the details, then ask for protection", async () => {
        await userEvent.click(view.getByRole("link", { name: "See what is saved" }));
        await waitFor(() => expect(view.getByRole("group", { name: "Browser storage" })).toHaveFocus());
        await userEvent.click(view.getByRole("button", { name: "Protect saved data" }));
        await expect(view.getByRole("status")).toHaveTextContent(/The browser declined/);
      });
      if (args.failed) await expect(view.queryByRole("button", { name: "Close saved data note" })).toBeNull();
    },
  }),
};

export const Default = {};
export const Empty = { args: { empty: true } };
export const Failed = { args: { failed: true } };
export const LongContent = { args: { longContent: true } };
