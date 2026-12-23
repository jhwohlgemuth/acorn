// Consumer-side behavior the package does not provide: theme selection, form validation, toggle groups, search, tabs and the drawer.
const workspace = document.getElementById("workspace");
const icon = workspace.querySelector(".brand img");
const theme = document.getElementById("theme");

theme.addEventListener("change", () => {
  const value = theme.value;
  if (value === "dark") workspace.removeAttribute("data-theme");
  else workspace.setAttribute("data-theme", value);
  icon.src = `../../assets/themes/${value}/app-icon.svg`;
});

const form = document.getElementById("intake");
const title = document.getElementById("title");
const error = document.getElementById("title-error");
const status = workspace.querySelector(".status");
form.addEventListener("submit", (event) => {
  event.preventDefault();
  const valid = title.value.trim() !== "";
  title.setAttribute("aria-invalid", String(!valid));
  error.hidden = valid;
  status.textContent = valid
    ? `Draft "${title.value.trim()}" saved locally.`
    : "Fix the highlighted field.";
  if (!valid) title.focus();
});
form.addEventListener("reset", () => {
  title.removeAttribute("aria-invalid");
  error.hidden = true;
});

for (const group of workspace.querySelectorAll('[role="group"]'))
  group.addEventListener("click", (event) => {
    const pressed = event.target.closest("button");
    if (pressed)
      for (const button of group.querySelectorAll("button"))
        button.setAttribute("aria-pressed", String(button === pressed));
  });

const results = document.getElementById("portfolio-results");
const count = document.getElementById("portfolio-count");
document.getElementById("search").addEventListener("input", (event) => {
  const query = event.target.value.trim().toLowerCase();
  const items = [...results.children];
  for (const item of items) item.hidden = !item.textContent.toLowerCase().includes(query);
  const shown = items.filter((item) => !item.hidden).length;
  count.textContent =
    shown === 0 ? "No activities match." : `${shown} ${shown === 1 ? "activity" : "activities"}`;
});
for (const button of workspace.querySelectorAll("button[data-layout]"))
  button.addEventListener("click", () => {
    results.dataset.layout = button.dataset.layout;
  });

// Synthetic records shown in the drawer.
const RECORDS = {
  forest: {
    title: "Forest survey",
    summary: "Counts trees in sample plots each autumn.",
    people: "Ada Example, field lead",
  },
  river: {
    title: "River observations",
    summary: "Records water level and temperature each week.",
    people: "Sam Sample, data steward",
  },
};
const drawer = document.getElementById("drawer");
const tabs = [...drawer.querySelectorAll('[role="tab"]')];
const background = [...workspace.children].filter((element) => element !== drawer);
let opener;

function selectTab(selected) {
  for (const tab of tabs) {
    const active = tab === selected;
    tab.setAttribute("aria-selected", String(active));
    tab.tabIndex = active ? 0 : -1;
    document.getElementById(tab.getAttribute("aria-controls")).hidden = !active;
  }
}

function closeDrawer() {
  drawer.hidden = true;
  for (const element of background) element.inert = false;
  opener.focus();
}

for (const button of workspace.querySelectorAll("button[data-record]"))
  button.addEventListener("click", () => {
    const record = RECORDS[button.dataset.record];
    opener = button;
    document.getElementById("drawer-heading").textContent = record.title;
    document.querySelector("#panel-summary p").textContent = record.summary;
    document.querySelector("#panel-people p").textContent = record.people;
    selectTab(tabs[0]);
    drawer.hidden = false;
    for (const element of background) element.inert = true;
    document.getElementById("drawer-close").focus();
  });
document.getElementById("drawer-close").addEventListener("click", closeDrawer);
for (const tab of tabs) tab.addEventListener("click", () => selectTab(tab));
drawer.addEventListener("keydown", (event) => {
  const at = tabs.indexOf(document.activeElement);
  const moves = {
    ArrowLeft: (at - 1 + tabs.length) % tabs.length,
    ArrowRight: (at + 1) % tabs.length,
    Home: 0,
    End: tabs.length - 1,
  };
  if (event.key === "Escape") closeDrawer();
  else if (at >= 0 && event.key in moves) {
    event.preventDefault();
    selectTab(tabs[moves[event.key]]);
    tabs[moves[event.key]].focus();
  } else if (event.key === "Tab") {
    const stops = [...drawer.querySelectorAll('button, [tabindex="0"]')].filter(
      (element) => element.tabIndex === 0 && element.offsetParent !== null,
    );
    const edge = event.shiftKey ? stops[0] : stops.at(-1);
    if (document.activeElement === edge) {
      event.preventDefault();
      (event.shiftKey ? stops.at(-1) : stops[0]).focus();
    }
  }
});
