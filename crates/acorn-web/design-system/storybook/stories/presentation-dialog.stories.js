import { expect, userEvent, waitFor, within } from "storybook/test";
import { el, scenario } from "../scenario.js";

const PROJECTS = ["forest-carbon/index.json", "coastal-sensors/index.json", "soil-microbes/index.json"];

const SLIDES = [
  { title: "Portfolio review", detail: "4 slides", body: "<h1>Portfolio</h1><ul><li>Forest carbon</li><li>Coastal sensors</li></ul>" },
  { title: "Project highlights", detail: "3 slides", body: "<h1>Forest carbon</h1><p>Plots measured each spring.</p>" },
];
const THEMES = [
  { title: "ACORN Dark", colors: "background:#0f1c22;color:#f4f7f5;--rule:#74d3a0" },
  { title: "ACORN Light", colors: "background:#ffffff;color:#17211c;--rule:#00662c" },
  { title: "ORNL", colors: "background:#ffffff;color:#373a36;--rule:#00662c" },
  { title: "USWDS", colors: "background:#ffffff;color:#1b1b1b;--rule:#005ea2" },
];
/** Name, what it does, its key, icon, and whether these slides need it. */
const PLUGINS = [
  ["Slide menu", "A list of slides to jump to.", "M", "M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01"],
  ["Topic bar", "A bar of 3 to 10 topics above the slides.", "", "M3 4h5v16H3zM9.500 4h5v11h-5zM16 4h5v14h-5z", false, false],
  ["Detail dots", "Shows how many slides are below a topic.", "", "M12 4v2m0 4v4m0 4v2"],
  ["Search", "Finds text in the slides.", "Ctrl+Shift+F", "M17 10.500a6.500 6.500 0 1 1-13 0 6.500 6.500 0 0 1 13 0Zm-2 5 6 6"],
  ["Laser pointer", "A red dot in place of the mouse pointer.", "Q", "M12 3v3m0 12v3M3 12h3m12 0h3"],
  ["Zoom", "Magnifies where you click. On Linux, hold Ctrl instead.", "Alt+click", "m16 16 5 5M10.500 7v7m-3.500-3.500h7"],
  ["Copy code", "A button that copies source code.", "", "M8 8h12v12H8zM4 16V4h12", true],
  ["Glossary", "Explains abbreviations you point at.", "", "M4 19.500A2.500 2.500 0 0 1 6.500 17H20V4H6.500A2.500 2.500 0 0 0 4 6.500ZM4 6.500v13M9 10l2 2 4-4"],
  ["References", "Shows a publication where a slide cites it.", "", "m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2Z"],
  ["Phase steps", "Walks through the phases of a plan.", "", "M4 15s1-1 4-1 5 2 8 2 4-1 4-1V3s-1 1-4 1-5-2-8-2-4 1-4 1Zm0 7v-7", true],
  ["Charts", "Draws charts from portfolio numbers.", "", "M4 3v17h17M7 16l4-3 4-5 5-4"],
  ["Math", "Typesets formulas between dollar signs.", "", "M18 5H6l6 7-6 7h12", true],
  ["Code highlighting", "Colors source code that names its language.", "", "m8 7-5 5 5 5m8-10 5 5-5 5m-3-13-2 16", true],
  ["Markdown", "Slides you write in your own template, with steps.", "", "M3 17V7l4 5 4-5v10M17.500 7v10m-3.500-3.500 3.500 3.500 3.500-3.500", true],
];

/** Cards like the theme choices in Appearance, each covered by its radio button and pictured by a still first slide; the frame runs nothing and is hidden from assistive technology. */
function previews(legend, name, choices) {
  const page = ({ body, colors }) =>
    `<!doctype html><html lang="en"><title>Slide</title><body style="margin:0;padding:40px;font:40px sans-serif;${colors}">${body}<hr style="border:3px solid var(--rule)"></body></html>`;
  const card = (choice, index) =>
    el(
      "label",
      { class: "theme-selector presentation-preview" },
      el(
        "span",
        { class: "presentation-slide", "aria-hidden": "true", inert: "" },
        el("iframe", { title: "First slide", tabindex: "-1", sandbox: "", srcdoc: page(choice) }),
      ),
      el("span", { class: "theme-selector-name" }, choice.title),
      choice.detail ? el("span", { class: "theme-selector-note" }, choice.detail) : null,
      el("input", { type: "radio", name, value: choice.title, checked: index === 0 }),
    );
  return el("fieldset", { class: "presentation-previews" }, el("legend", {}, legend), el("div", {}, ...choices.map(card)));
}

function render(args, context) {
  const suffix = crypto.randomUUID();
  const titleId = `presentation-title-${suffix}`;
  const helpId = `presentation-notes-help-${suffix}`;
  const opener = el("button", { type: "button", "aria-haspopup": "dialog", "aria-label": "Present this portfolio", title: "Create a presentation" }, "Present");
  const list = el("ol");
  const restored = el("ul");
  const leftOut = el("details", { class: "presentation-left-out", hidden: "" }, el("summary", {}), restored);
  const update = () => {
    const rows = [...list.children];
    rows.forEach((row, index) => {
      row.querySelector(".presentation-drag").setAttribute("aria-label", `Move ${row.dataset.name}, ${index + 1} of ${rows.length}`);
      const [up, down] = row.querySelectorAll(".presentation-move");
      up.disabled = index === 0;
      down.disabled = index === rows.length - 1;
    });
    const count = restored.children.length;
    leftOut.hidden = count === 0;
    leftOut.querySelector("summary").textContent = `Left out: ${count} ${count === 1 ? "project" : "projects"}`;
  };
  const icon = (path) => {
    const span = el("span");
    span.innerHTML = `<svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${path}"/></svg>`;
    return span.firstElementChild;
  };
  // Rows slide from where they were seen to where a change puts them, and new rows fade in.
  const animated = (change) => {
    const rows = () => [...list.children, ...restored.children];
    const place = (row) => row.getBoundingClientRect().top - row.parentElement.getBoundingClientRect().top;
    const places = new Map(rows().map((row) => [row, place(row)]));
    rows().forEach((row) => row.style.removeProperty("transform"));
    change();
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    for (const row of rows()) {
      const by = places.has(row) ? places.get(row) - place(row) : undefined;
      if (by === 0) continue;
      row.animate(by === undefined ? { opacity: [0, 1] } : { transform: [`translateY(${by}px)`, "translateY(0)"] }, { duration: 200, easing: "cubic-bezier(.2, 0, 0, 1)" });
    }
  };
  const shift = (row, to) => animated(() => {
    const rows = [...list.children].filter((other) => other !== row);
    if (rows[to]) rows[to].before(row);
    else list.append(row);
    update();
  });
  const source = (name) => {
    const drag = el("button", { type: "button", class: "presentation-drag", title: "Drag to reorder, or press the up and down arrow keys" }, icon("M4 6h16M4 12h16M4 18h16"));
    const remove = el("button", { type: "button", class: "presentation-remove", "aria-label": `Leave out ${name}`, title: "Leave out" }, icon("M5 5l14 14M19 5 5 19"));
    const move = (label, path, step) => {
      const button = el("button", { type: "button", class: "presentation-move", "aria-label": `Move ${name} ${label}`, title: `Move ${label}` }, icon(path));
      button.addEventListener("click", () => {
        shift(row, [...list.children].indexOf(row) + step);
        const [up, down] = row.querySelectorAll(".presentation-move");
        (button.disabled ? (button === up ? down : up) : button).focus();
      });
      return button;
    };
    const row = el("li", { "data-name": name }, drag, el("span", {}, name), move("up", "m6 15 6-6 6 6", -1), move("down", "m6 9 6 6 6-6", 1), remove);
    drag.addEventListener("keydown", (event) => {
      const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
      if (!step) return;
      event.preventDefault();
      shift(row, Math.max(0, [...list.children].indexOf(row) + step));
      drag.focus();
    });
    let start;
    const target = (y) => [...list.children].filter((other) => other !== row && other.getBoundingClientRect().top + other.offsetHeight / 2 < y).length;
    drag.addEventListener("pointerdown", (event) => {
      start = event.clientY;
      drag.setPointerCapture(event.pointerId);
      row.setAttribute("data-dragging", "");
    });
    drag.addEventListener("pointermove", (event) => {
      if (row.hasAttribute("data-dragging")) row.style.transform = `translateY(${event.clientY - start}px)`;
    });
    const end = (event) => {
      if (!row.hasAttribute("data-dragging")) return;
      row.removeAttribute("data-dragging");
      shift(row, event.type === "pointerup" ? target(event.clientY) : [...list.children].indexOf(row));
    };
    drag.addEventListener("pointerup", end);
    drag.addEventListener("pointercancel", end);
    remove.addEventListener("click", () => {
      const back = el("button", { type: "button", "aria-label": `Add back ${name}` }, "Add back");
      const entry = el("li", {}, el("span", {}, name), back);
      back.addEventListener("click", () => {
        animated(() => {
          entry.remove();
          list.append(row);
          update();
        });
        drag.focus();
      });
      animated(() => {
        restored.append(entry);
        row.remove();
        update();
      });
      (list.querySelector(".presentation-remove") ?? leftOut.querySelector("summary")).focus();
    });
    return row;
  };
  for (const project of PROJECTS) {
    const name = args.longContent ? `long-term-ecosystem-observations/regional-programs/${project}` : project;
    list.append(source(name));
  }
  update();
  const option = ([title, description, key, path, idle, on = true], attributes = {}, help = {}) =>
    el(
      "label",
      { class: "presentation-option", ...(idle ? { "data-idle": "true" } : {}) },
      el("input", { type: "checkbox", checked: on && !idle, ...(idle ? { disabled: "" } : {}), ...attributes }),
      icon(path),
      el("span", {}, title),
      idle ? el("em", {}, "Not needed") : key ? el("kbd", {}, key) : null,
      el("small", help, description),
    );
  const drop = (label, attributes) =>
    el("label", { class: "presentation-drop" }, icon("M12 3v12m5-7-5-5-5 5m14 7v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"), el("span", {}, label), el("small", { class: "muted" }, "Drop here or choose"), el("input", { type: "file", ...attributes }));
  const notesTitleId = `presentation-extras-${suffix}`;
  const notes = el(
    "section",
    { class: "presentation-section", "aria-labelledby": notesTitleId },
    el("h3", { id: notesTitleId }, "Speaker notes"),
    option(
      ["Include speaker notes", "Opens a window with your notes and a timer. Anyone with the file can read them and the source paths.", "S", "M4 5h6a2 2 0 0 1 2 2v13a2 2 0 0 0-2-2H4zm16 0h-6a2 2 0 0 0-2 2v13a2 2 0 0 1 2-2h6z"],
      { "aria-describedby": helpId },
      { id: helpId },
    ),
  );
  const pluginsHelpId = `presentation-plugins-help-${suffix}`;
  const pluginsTitleId = `presentation-plugins-title-${suffix}`;
  const usable = PLUGINS.filter(([, , , , idle]) => !idle);
  const pluginCount = el("span", { class: "presentation-count", role: "status" }, `${usable.length - 1} of ${usable.length} on`);
  const plugins = el(
    "section",
    { class: "presentation-section presentation-plugins", "aria-labelledby": pluginsTitleId },
    el("header", {}, el("h3", { id: pluginsTitleId }, "Plugins"), pluginCount, el("p", { class: "small muted" }, "Controls for you and your audience. Ones these slides do not need are off.")),
    el("div", { class: "presentation-options", role: "group", "aria-labelledby": pluginsTitleId }, ...PLUGINS.map((plugin) => option(plugin))),
    drop("Add plugin files (JS, CSS, JSON settings)", { multiple: "", accept: ".js,.css,.json", "aria-describedby": pluginsHelpId }),
    el("p", { id: pluginsHelpId, class: "small muted" }, "Add all of a plugin's files, using its browser build. Files you add later join them; one with the same name takes its place. A plugin's code runs for everyone who opens the presentation. Its network requests are blocked and it cannot reach this workspace, but it could open a web page."),
  );
  plugins.addEventListener("change", () => {
    pluginCount.textContent = `${plugins.querySelectorAll('input[type="checkbox"]:checked').length} of ${usable.length} on`;
  });
  const contentsId = `presentation-contents-${suffix}`;
  const outline = (path, title, count, list, open) =>
    el("details", { class: "presentation-outline", open }, el("summary", {}, icon(path), title, count ? el("span", { class: "presentation-count" }, `${count}`) : null), list);
  const cancel = el("button", { type: "button" }, "Cancel");
  const close = el("button", { type: "button", class: "load-status-close", "aria-label": "Close presentation dialog", title: "Close (Esc)" }, icon("m6 6 12 12M18 6 6 18"));
  const download = el("button", { type: "button" }, "Download HTML");
  const form = el(
    "form",
    {},
    el("div", { class: "presentation-heading" }, el("h2", { id: titleId }, "Create a presentation of this portfolio"), close),
    el("p", { class: "small muted" }, "Opens in a new tab. Download HTML saves one file that presents without a network."),
    el("fieldset", { class: "presentation-sources" }, el("legend", {}, "Projects, in slide order"), list, leftOut),
    previews("Slide template", `template-${suffix}`, SLIDES.map((slide) => ({ ...slide, colors: THEMES[0].colors }))),
    el("p", { class: "small muted" }, "Several projects: contents, then one project after another with its challenge, approach and results below it, and closing contacts. Each preview shows the first slide."),
    drop("Use your own slide template (JSON)", { accept: ".json,application/json" }),
    previews("Theme", `theme-${suffix}`, THEMES.map((theme) => ({ ...theme, body: SLIDES[0].body }))),
    notes,
    plugins,
    el(
      "section",
      { class: "presentation-section", "aria-labelledby": contentsId },
      el("h3", { id: contentsId }, "What you get"),
      el(
        "div",
        { class: "presentation-contents" },
        outline(
          "M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01",
          "4 slides",
          0,
          el(
            "ol",
            {},
            el("li", {}, el("span", {}, "Portfolio")),
            el("li", {}, el("span", {}, "Forest carbon"), el("ul", { "aria-label": "Below Forest carbon" }, el("li", {}, el("span", {}, "Challenge and approach")))),
            el("li", {}, el("span", {}, "Contacts")),
          ),
          true,
        ),
        outline("M12 3 2 20h20zM12 10v4m0 3h.01", "Not shown on slides", 1, el("ul", {}, el("li", {}, "coastal-sensors/index.json has no lead image")), false),
      ),
    ),
    el(
      "div",
      { class: "presentation-footer" },
      args.failed ? el("p", { class: "error", role: "alert" }, "The presentation files could not load. Nothing was saved.") : null,
      el("div", { class: "actions presentation-actions" }, el("p", { class: "muted" }, "Portfolio review in ACORN Dark"), cancel, download, el("button", { type: "submit", class: "primary" }, "Open presentation")),
    ),
  );
  const dialog = el("dialog", { class: "presentation-dialog", "aria-labelledby": titleId }, form);
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    dialog.close();
  });
  opener.addEventListener("click", () => {
    if (!dialog.open) dialog.showModal();
  });
  [cancel, close].forEach((button) => button.addEventListener("click", () => dialog.close()));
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
    description: "A modal form that includes and orders sources, picks a template and theme from pictures of the first slide, and previews the result before opening or downloading it.",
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
      const opener = within(preview).getByRole("button", { name: "Present this portfolio", hidden: true });
      if (args.open) {
        await waitFor(() => expect(dialog.open).toBe(true));
        dialog.close();
        await waitFor(() => expect(opener).toHaveFocus());
      }
      await step("Order sources from the keyboard, leave one out, then restore focus on close", async () => {
        await userEvent.click(opener);
        await expect(dialog).toHaveAccessibleName("Create a presentation of this portfolio");
        const names = () => [...dialog.querySelectorAll(".presentation-sources ol > li > span")].map((item) => item.textContent);
        const [first, second] = names();
        const handle = within(dialog).getByRole("button", { name: `Move ${second}, 2 of 3` });
        handle.focus();
        await userEvent.keyboard("{ArrowUp}");
        await expect(handle).toHaveFocus();
        await expect(names().slice(0, 2)).toEqual([second, first]);
        await userEvent.keyboard("{ArrowDown}");
        await expect(names().slice(0, 2)).toEqual([first, second]);
        await userEvent.click(within(dialog).getByRole("button", { name: `Move ${second} up` }));
        await expect(names().slice(0, 2)).toEqual([second, first]);
        await expect(within(dialog).getByRole("button", { name: `Move ${second} up` })).toBeDisabled();
        await userEvent.click(within(dialog).getByRole("button", { name: `Move ${second} down` }));
        await userEvent.click(within(dialog).getByRole("button", { name: `Leave out ${second}` }));
        await expect(names()).not.toContain(second);
        await userEvent.click(within(dialog).getByText("Left out: 1 project"));
        await userEvent.click(within(dialog).getByRole("button", { name: `Add back ${second}` }));
        await expect(names()).toContain(second);
        const theme = within(dialog).getByRole("radio", { name: "USWDS" });
        await userEvent.click(theme.closest("label").querySelector(".theme-selector-name"));
        await expect(theme).toBeChecked();
        await userEvent.click(within(dialog).getByRole("radio", { name: "ACORN Dark" }));
        const search = within(dialog).getByRole("checkbox", { name: /^Search/ });
        await userEvent.click(search);
        await expect(within(dialog).getByText("7 of 9 on")).toBeVisible();
        await userEvent.click(search);
        await expect(within(dialog).getByText("8 of 9 on")).toBeVisible();
        await userEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
        await waitFor(() => expect(opener).toHaveFocus());
        await userEvent.click(opener);
        await userEvent.click(within(dialog).getByRole("button", { name: "Close presentation dialog" }));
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
