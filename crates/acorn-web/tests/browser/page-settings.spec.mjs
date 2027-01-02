// Settings sections: what people choose and whether each section is open survive a reload, and Reset puts the defaults back.
// Also Clear saved settings, Delete all data, settings files, and values saved under earlier names.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "./support/test.mjs";

test("Settings sections keep their choices, and reset, clear, export and import them", async ({
  app: { origin, prefix },
  browser,
}) => {
  test.setTimeout(300_000);
  const page = await browser.newPage({
    viewport: { width: 1440, height: 900 },
    reducedMotion: "reduce",
  });
  page.setDefaultTimeout(15000);
  const errors = [];
  // WebKit reports this when a layout observer settles a frame late; nothing is lost.
  const benign = "ResizeObserver loop completed with undelivered notifications.";
  page.on("pageerror", (error) => {
    if (error.message !== benign) errors.push(error.message);
  });
  const visit = (title) => page.locator(`nav a[title="${title}"]`).click();
  const tab = (name) => page.getByRole("tab", { name, exact: true }).click();
  const saved = () =>
    page.evaluate(() => JSON.parse(localStorage.getItem("acorn.v1.settings.pages") || "{}"));
  const until = async (expected, message) => {
    const end = Date.now() + 10000;
    while (!expected(await saved()) && Date.now() < end) await page.waitForTimeout(25);
    assert.ok(expected(await saved()), `${message}: ${JSON.stringify(await saved())}`);
  };
  /** Pick a button by its text, in the named group when several groups have one like it. */
  const pressed = (name, group) => {
    const button = (section) =>
      (group ? section.getByRole("group", { name: group, exact: true }) : section).getByRole(
        "button",
        { name, exact: true },
      );
    return {
      change: (section) => button(section).click(),
      holds: async (section) => (await button(section).getAttribute("aria-pressed")) === "true",
    };
  };
  /** Pick the numbered option of a dropdown. */
  const listed = (label, index) => {
    const list = (section) =>
      section.locator("label", { hasText: label }).locator("select").first();
    return {
      change: (section) => list(section).selectOption({ index }),
      holds: (section) =>
        list(section).evaluate((select, index) => select.selectedIndex === index, index),
    };
  };
  const filled = (label, value) => ({
    change: (section) => section.getByLabel(label, { exact: true }).fill(value),
    holds: async (section) =>
      (await section.getByLabel(label, { exact: true }).inputValue()) === value,
  });
  const planned = async (name) => {
    await visit("Planning");
    await page.getByRole("tab", { name, exact: true }).first().click();
  };
  const graphed = async (name) => {
    await visit("Graph");
    await tab(name);
  };
  const tagged = async (show) => {
    await show();
    const filter = page.locator("details.tag-filter");
    await filter.waitFor();
    if (!(await filter.evaluate((details) => details.open)))
      await filter.locator(".tag-filter-summary").click();
  };
  const ran = async (title) => {
    await visit(title);
    const example = page.getByRole("button", { name: "Use example", exact: true });
    await example.waitFor();
    if (await example.isEnabled()) await example.click();
    await page.locator(".run-actions > button.primary").click();
  };
  const tool = ".tool-page .tool-settings",
    results = ".results .result-settings",
    tags = ".tag-filter-settings";
  // `own` marks a section whose Reset is part of its content; `begins` is how a section opens the first time.
  const cases = [
    {
      id: "portfolio.dashboard",
      show: () => visit("Portfolio"),
      at: ".dashboard-settings",
      setting: pressed("Show", "Tile controls"),
      own: true,
    },
    {
      id: "portfolio.tags",
      show: () => tagged(() => visit("Portfolio")),
      at: tags,
      setting: filled("Filter tags", "wind"),
    },
    {
      id: "planning.overview",
      show: () => planned("Overview"),
      at: ".planning-settings",
      setting: pressed("ON", "Group by wiki"),
      own: true,
    },
    {
      id: "planning.plan-tags",
      show: () => tagged(() => planned("Overview")),
      at: tags,
      setting: pressed("Count"),
    },
    {
      id: "planning.phases",
      show: () => planned("Phase Tracker"),
      at: ".planning-settings",
      setting: pressed("ON", "Fade older phases"),
      own: true,
    },
    {
      id: "planning.phase-tags",
      show: () => tagged(() => planned("Phase Tracker")),
      at: tags,
      setting: pressed("AND"),
    },
    {
      id: "planning.graph",
      show: () => planned("Graph"),
      at: ".planning-network-settings",
      setting: listed("Status", 2),
    },
    {
      id: "planning.search",
      show: () => planned("Search"),
      at: ".planning-search-settings",
      setting: listed("Source", 3),
      own: true,
      begins: true,
    },
    { id: "tool.review", show: () => visit("Review"), at: tool, setting: pressed("Relaxed") },
    { id: "tool.format", show: () => visit("Format metadata"), at: tool, setting: pressed("Off") },
    {
      id: "tool.inspect",
      show: () => visit("Inspect identifier"),
      at: tool,
      setting: pressed("DOI"),
    },
    { id: "tool.diff", show: () => visit("Compare"), at: tool, setting: pressed("JSON Patch") },
    {
      id: "tool.crosswalk",
      show: () => visit("Convert"),
      at: tool,
      setting: pressed("RAiD", "Output standard"),
    },
    {
      id: "tool.big-o",
      show: async () => {
        await visit("Code");
        await tab("Big-O");
      },
      at: tool,
      setting: pressed("Discover pairs"),
    },
    {
      id: "graph.diagram",
      show: () => visit("Graph"),
      at: ".graph-settings",
      setting: listed("Entity type", 1),
    },
    {
      id: "graph.entities",
      show: () => graphed("Entities"),
      at: ".graph-tab-settings",
      setting: filled("Search listed entities", "jade"),
    },
    {
      id: "graph.relationships",
      show: () => graphed("Relationships"),
      at: ".graph-tab-settings",
      setting: pressed("Target"),
    },
    {
      id: "results.discover",
      show: () => ran("Discover identifiers"),
      at: results,
      setting: pressed("Type"),
    },
  ];
  const reset = (section) =>
    section.getByRole("button", { name: /^Reset( [a-z]+ settings)?$/, includeHidden: true });
  const isOpen = (section) => section.evaluate((details) => details.open);
  const reach = async ({ show, at }) => {
    await show();
    const section = page.locator(at);
    await section.waitFor();
    return section;
  };
  const loadSample = async () => {
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page
      .locator(".sidebar-session")
      .getByText(/^11 activities/)
      .waitFor();
  };
  /** Reload the page and wait for the loaded files to come back. */
  const reload = async () => {
    await page.reload();
    await page
      .locator(".sidebar-session")
      .getByText(/^11 activities/)
      .waitFor();
  };
  await test.step("Load the sample with nothing saved", async () => {
    await page.goto(`${origin}${prefix}/`);
    await loadSample();
    assert.deepEqual(await saved(), {}, "Nothing is saved before anyone changes a setting");
  });
  await test.step("Save the choice of each section and whether it is open", async () => {
    for (const { id, begins = false, own, setting, ...where } of cases) {
      const section = await reach(where);
      assert.equal(await isOpen(section), begins, `${id} starts ${begins ? "open" : "closed"}`);
      if (!own)
        assert.equal(
          await reset(section).isEnabled(),
          false,
          `${id} has nothing to reset at first`,
        );
      if (!begins) await section.locator(":scope > summary").click();
      assert.equal(await setting.holds(section), false, `${id} starts at its default`);
      await setting.change(section);
      await until(
        (all) =>
          Object.keys(all[id]?.values ?? {}).length === 1 && (begins || all[id].open === true),
        `${id} saves its choice and that it is open`,
      );
      // A section that starts open is closed instead, so the reload shows that either state is kept.
      if (begins) {
        await section.locator(":scope > summary").click();
        await until((all) => all[id].open === false, `${id} saves that it is closed`);
      }
    }
    const everything = await saved();
    assert.deepEqual(
      Object.keys(everything).toSorted(),
      cases.map(({ id }) => id).toSorted(),
      "Each section is saved under its own name",
    );
  });
  await test.step("Keep each choice after a reload and reset it", async () => {
    await reload();
    for (const { id, begins = false, own, setting, ...where } of cases) {
      const section = await reach(where);
      assert.equal(
        await isOpen(section),
        !begins,
        `${id} is ${begins ? "closed" : "open"} after a reload`,
      );
      if (begins) await section.locator(":scope > summary").click();
      assert.equal(await setting.holds(section), true, `${id} keeps its choice after a reload`);
      if (id === "portfolio.dashboard")
        await section.getByRole("button", { name: "Hide", exact: true }).click();
      else await reset(section).click();
      await until((all) => all[id]?.values === undefined, `${id} forgets its choice on Reset`);
      assert.equal(await setting.holds(section), false, `${id} goes back to its default`);
      assert.equal(await isOpen(section), true, `${id} stays open on Reset`);
      if (!own)
        assert.equal(await reset(section).isEnabled(), false, `${id} has nothing left to reset`);
      if (!begins) await section.locator(":scope > summary").click();
      await until(
        (all) => all[id] === undefined,
        `${id} leaves nothing behind once it is back as it started`,
      );
    }
    assert.equal(
      await page.evaluate(() => localStorage.getItem("acorn.v1.settings.pages")),
      null,
      "Settings at their defaults take no storage",
    );
  });
  await test.step("Keep the input of a tool page on Reset", async () => {
    // Reset on a tool page keeps the input and empties Import seeds, neither of which is saved.
    const convert = await reach({ show: () => visit("Convert"), at: tool });
    await convert.locator(":scope > summary").click();
    await convert.getByLabel("Local identifier").fill("new-record");
    await page.getByRole("button", { name: "Use example", exact: true }).click();
    const input = () =>
      page
        .getByText(/UTF-8 bytes$/)
        .first()
        .innerText();
    const typed = await input();
    assert.match(typed, /^[1-9]/, "The example fills the input");
    await convert.getByLabel("Local identifier").fill("new-record");
    assert.deepEqual(Object.keys(await saved()), ["tool.crosswalk"]);
    assert.equal(
      (await saved())["tool.crosswalk"].values,
      undefined,
      "Input, import seeds and example settings are not saved",
    );
    await reset(convert).click();
    await page.waitForFunction(() => document.querySelector(".import-seeds input").value === "");
    assert.equal(await input(), typed, "Reset keeps the input");
  });
  await test.step("Detect the kind of an identifier opened from results", async () => {
    // An identifier opened from the results of another tool is detected, whatever kind was chosen for the last one.
    const inspector = await reach({ show: () => visit("Inspect identifier"), at: tool });
    if (!(await isOpen(inspector))) await inspector.locator(":scope > summary").click();
    const kind = (name) =>
      inspector
        .getByRole("group", { name: "Identifier", exact: true })
        .getByRole("button", { name, exact: true });
    await kind("DOI").click();
    await until(
      (all) => all["tool.inspect"]?.values?.kind === "doi",
      "Inspect saves the kind that was chosen",
    );
    await visit("Discover identifiers");
    await page.locator("#content-editor").fill("https://ror.org/01qz5mb56");
    await page.getByRole("button", { name: "Discover identifiers", exact: true }).click();
    await page
      .locator(".identifier-row")
      .getByRole("button", { name: "Inspect identifier", exact: true })
      .click();
    await page.getByRole("heading", { name: "Inspect identifier", exact: true }).waitFor();
    assert.equal(
      await kind("AUTO").getAttribute("aria-pressed"),
      "true",
      "The Inspect button detects the kind of identifier",
    );
    await page.getByRole("button", { name: "Inspect identifier", exact: true }).click();
    assert.equal(
      (await page.locator(".results .status").first().innerText()).trim(),
      "valid · ror",
    );
    assert.equal(
      (await saved())["tool.inspect"].values.kind,
      "doi",
      "The saved choice stays for the next visit",
    );
    await reload();
  });
  await test.step("Fall back to the defaults where saved values cannot be read", async () => {
    // Unreadable or outdated storage falls back to the defaults, and clearing saved settings reaches tools already open.
    await page.evaluate(() =>
      localStorage.setItem(
        "acorn.v1.settings.pages",
        JSON.stringify({
          "graph.diagram": { values: { focusRadius: "far", sort: "kind", retired: 1 } },
        }),
      ),
    );
    await reload();
    const graph = await reach({ show: () => visit("Graph"), at: ".graph-settings" });
    await graph.locator(":scope > summary").click();
    assert.equal(
      await graph.getByRole("button", { name: "Sort by entity type" }).getAttribute("aria-pressed"),
      "true",
      "A value that still reads is kept beside one that does not",
    );
    const entities = await reach({ show: () => graphed("Entities"), at: ".graph-tab-settings" });
    await entities.locator(":scope > summary").click();
    await reset(entities).click();
    await until(
      (all) => all["graph.diagram"].values.sort === undefined,
      "Reset beside the entity list also resets the sort that it shares with the diagram",
    );
    await reset(graph).click();
    await until(
      (all) => all["graph.diagram"].values === undefined,
      "Reset forgets a saved setting that no longer exists",
    );
  });
  await test.step("Reset the tag order that Portfolio saves", async () => {
    // Portfolio saves how its tags are ordered with the page's other choices, not with these settings.
    const portfolioTags = await reach({ show: () => tagged(() => visit("Portfolio")), at: tags });
    const count = portfolioTags.getByRole("button", { name: "Count", exact: true });
    if (!(await isOpen(portfolioTags))) await portfolioTags.locator(":scope > summary").click();
    await count.click();
    await reset(portfolioTags).click();
    await page.waitForFunction(
      (at) => document.querySelector(`${at} .page-settings-reset button`).disabled,
      tags,
    );
    assert.equal(
      await count.getAttribute("aria-pressed"),
      "false",
      "Reset also covers the tag order that Portfolio saves",
    );
    assert.equal(
      (await saved())["portfolio.tags"]?.values,
      undefined,
      "The tag order of Portfolio is saved in one place",
    );
  });
  const cleared = await test.step("Clear saved settings while a tool is open", async () => {
    const review = await reach({ show: () => visit("Review"), at: tool });
    await review.locator(":scope > summary").click();
    await review.getByRole("button", { name: "Strict", exact: true }).click();
    await until(
      (all) => all["tool.review"]?.values?.fuzzy === "strict",
      "Review saves a new choice",
    );
    await visit("Settings");
    await page.locator("#appearance-settings > summary").click();
    await page.getByRole("button", { name: "Clear saved settings" }).click();
    await page
      .getByRole("status")
      .getByText(/page settings/)
      .waitFor();
    assert.equal(
      await page.evaluate(() => localStorage.getItem("acorn.v1.settings.pages")),
      null,
      "Clear saved settings removes every page's settings",
    );
    const cleared = await reach({ show: () => visit("Review"), at: tool });
    assert.equal(await isOpen(cleared), false, "Clear saved settings closes the section again");
    await cleared.locator(":scope > summary").click();
    assert.equal(
      await cleared.getByRole("button", { name: "Off", exact: true }).getAttribute("aria-pressed"),
      "true",
      "Clear saved settings resets a tool that was already open",
    );
    return cleared;
  });
  await test.step("Keep the format of an open YAML file", async () => {
    // A YAML file open in Review stays YAML when settings go back to their defaults, whichever review tool resets them.
    const yaml = () =>
      cleared.getByRole("button", { name: "YAML", exact: true }).getAttribute("aria-pressed");
    const tree = page.locator(".loaded-tree");
    await tree.evaluate((details) => {
      for (const node of [details, ...details.querySelectorAll("details")]) node.open = true;
    });
    await tree
      .locator(".file-leaf")
      .filter({ hasText: "index.yaml" })
      .first()
      .evaluate((leaf) => leaf.click());
    await page.waitForFunction(() => document.querySelector("#content")?.value.includes("kitsune"));
    assert.equal(await yaml(), "true", "Review detects YAML");
    for (const name of ["FAIR", "Readability"]) {
      await page
        .locator(".review-modes")
        .getByRole("tab", { name: new RegExp(name, "i") })
        .click();
      assert.equal(
        await reset(cleared).isEnabled(),
        false,
        `${name} has nothing to reset for a YAML file`,
      );
    }
    await page.locator(".review-modes").getByRole("tab").first().click();
    await cleared.getByRole("button", { name: "Strict", exact: true }).click();
    await visit("Settings");
    await page.locator("#appearance-settings > summary").click();
    await page.getByRole("button", { name: "Clear saved settings" }).click();
    await reach({ show: () => visit("Review"), at: tool });
    await cleared.locator(":scope > summary").click();
    assert.equal(
      await cleared
        .getByRole("button", { name: "Strict", exact: true })
        .getAttribute("aria-pressed"),
      "false",
    );
    assert.equal(await yaml(), "true", "Clear saved settings keeps the format of the open file");
  });
  await test.step("Explain a filter that hides the linked phase", async () => {
    // A saved filter that hides the linked phase is explained instead of leaving the phase out.
    const phases = await reach({ show: () => planned("Phase Tracker"), at: ".planning-settings" });
    await page.locator(".planning-phase-open").first().click();
    const notice = page.getByRole("status").getByText(/filters hide the linked phase/);
    assert.equal(await notice.count(), 0, "A listed phase needs no notice");
    await phases.locator(":scope > summary").click();
    await phases.getByLabel("Filter phases", { exact: true }).fill("matches nothing");
    await notice.waitFor();
    await reset(phases).click();
    await notice.waitFor({ state: "detached" });
  });
  await test.step("Reset a value that is too long to save", async () => {
    // A value too long to save can still be reset.
    const long = await reach({ show: () => graphed("Entities"), at: ".graph-tab-settings" });
    await long.locator(":scope > summary").click();
    await long.getByLabel("Search listed entities", { exact: true }).fill("x".repeat(5000));
    await page.waitForFunction(
      () => !document.querySelector(".graph-tab-settings .page-settings-reset button").disabled,
    );
    assert.equal(
      (await saved())["graph.entities"].values,
      undefined,
      "A value over 4 KiB is not saved",
    );
    await reset(long).click();
    await page.waitForFunction(
      () => document.querySelector(".graph-tab-settings .page-settings-reset button").disabled,
    );
  });
  await test.step("Show the filters of a graph link without saving them", async () => {
    // A graph link shows its own filters without replacing the saved ones.
    const filters = await reach({ show: () => visit("Graph"), at: ".graph-settings" });
    const entityType = filters.getByLabel("Entity type", { exact: true });
    await filters.locator(":scope > summary").click();
    await entityType.selectOption("organization");
    await until(
      (all) => all["graph.diagram"]?.values?.entity === "organization",
      "The graph saves a chosen filter",
    );
    for (const linked of ["activity", ""]) {
      const link = new URL(page.url());
      link.searchParams.delete("gkind");
      if (linked) link.searchParams.set("gkind", linked);
      await page.goto(link.href);
      await page.waitForFunction(
        (linked) => document.querySelector(".graph-settings select")?.value === linked,
        linked,
      );
      assert.equal(
        (await saved())["graph.diagram"].values.entity,
        "organization",
        `A link ${linked ? "with another" : "without a"} filter keeps the saved one`,
      );
    }
    await visit("Portfolio");
    await visit("Graph");
    await page.waitForFunction(
      () => document.querySelector(".graph-settings select")?.value === "organization",
    );
  });
  await test.step("Check linked content with the default settings", async () => {
    // Content from a link is checked with the default settings, not with those of the person who opens it.
    await page.evaluate(() =>
      localStorage.setItem(
        "acorn.v1.settings.pages",
        JSON.stringify({
          "tool.review": { open: true, values: { format: "yaml", standard: "datacite" } },
        }),
      ),
    );
    await page.goto(`${origin}${prefix}/review?code=%7B%22linked%22%3Atrue%7D`);
    await page.waitForFunction(
      () => document.querySelector("#content")?.value === '{"linked":true}',
    );
    assert.equal(
      await page
        .locator(tool)
        .getByRole("button", { name: "JSON", exact: true })
        .getAttribute("aria-pressed"),
      "true",
      "A code link starts from the default format",
    );
    assert.equal(
      (await saved())["tool.review"].values.standard,
      "datacite",
      "A code link keeps the saved settings",
    );
  });
  // Each clear button removes what STORAGE.md says it does.
  const rows = (await readFile(new URL("../../STORAGE.md", import.meta.url), "utf8"))
    .split("## Local storage")[1]
    .split("## Page settings")[0]
    .split("\n")
    .filter((line) => line.startsWith("| `acorn"))
    .map((line) => line.split("|").map((cell) => cell.trim()));
  const stored = rows.map((cells) => ({
    key: cells[1].replaceAll("`", ""),
    removed: cells.at(-2).split(/[,;] /),
  }));
  assert.ok(stored.length > 20, `STORAGE.md lists ${stored.length} local storage keys`);
  const kept = (button) =>
    stored.filter(({ removed }) => !removed.includes(button)).map(({ key }) => key);
  // WebKit reports a request that a reload cuts off as an error of the page.
  const settled = (tab) => tab.waitForLoadState("networkidle");
  const cleaned = await browser.newPage();
  cleaned.setDefaultTimeout(15000);
  cleaned.on("pageerror", (error) => {
    if (error.message !== benign) errors.push(error.message);
  });
  const skipped = await test.step("Save the folders to skip", async () => {
    await cleaned.goto(`${origin}${prefix}/`);
    await cleaned.locator('nav a[title="Settings"]').click();
    await cleaned.locator("#app-data > summary").click();
    const skipped = cleaned.getByLabel("Skip folders when loading");
    const folders = Array.from({ length: 32 }, (_, index) => `${index}-`.padEnd(128, "x")).join(
      ", ",
    );
    await skipped.fill(folders);
    await skipped.press("Tab");
    await cleaned.waitForFunction(() => localStorage.getItem("acorn.v1.settings.loader") !== null);
    await settled(cleaned);
    await cleaned.reload();
    await cleaned.waitForFunction(
      (value) => document.querySelector(".skipped-folders-field input")?.value === value,
      folders,
    );
    return skipped;
  });
  const present = (keys) =>
    cleaned.evaluate((keys) => keys.filter((key) => localStorage.getItem(key) !== null), keys);
  const left = async (keys, message) => {
    const all = stored.map(({ key }) => key);
    const end = Date.now() + 10000;
    while ((await present(all)).length !== keys.length && Date.now() < end)
      await cleaned.waitForTimeout(25);
    assert.deepEqual(await present(all), keys, message);
  };
  await test.step("Delete all data, then clear saved settings", async () => {
    await cleaned.locator("#browser-storage > summary").click();
    await cleaned.locator("#appearance-settings > summary").click();
    await cleaned.evaluate(
      async (keys) => {
        keys
          .filter((key) => localStorage.getItem(key) === null)
          .forEach((key) => localStorage.setItem(key, "x"));
        localStorage.setItem(
          "acorn.v1.settings.pages",
          JSON.stringify({
            "graph.diagram": { values: { query: "private", sort: "kind" } },
            "planning.search": { values: { filters: { path: "private" } } },
          }),
        );
        const opening = indexedDB.open("acorn.local-sources", 1);
        opening.onupgradeneeded = () =>
          opening.result.createObjectStore("sources", { keyPath: "root" });
        await new Promise((resolve, reject) => {
          opening.onsuccess = resolve;
          opening.onerror = () => reject(opening.error);
        });
        const transaction = opening.result.transaction("sources", "readwrite");
        transaction.objectStore("sources").put({ root: "private", mode: "folder", handle: null });
        await new Promise((resolve, reject) => {
          transaction.oncomplete = resolve;
          transaction.onerror = () => reject(transaction.error);
        });
        opening.result.close();
      },
      stored.map(({ key }) => key),
    );
    await cleaned.getByRole("button", { name: "Delete all data" }).click();
    await cleaned
      .locator(".notifications .notification-text")
      .getByText("Workspace data deleted.", { exact: true })
      .waitFor();
    await left(
      kept("Delete all data"),
      "Delete all data removes everything that comes from the reader's files, and nothing else",
    );
    assert.deepEqual(
      await cleaned.evaluate(() => JSON.parse(localStorage.getItem("acorn.v1.settings.pages"))),
      { "graph.diagram": { values: { sort: "kind" } } },
      "Delete all data forgets searches and keeps other choices",
    );
    assert.deepEqual(
      await cleaned.evaluate(() => window.acornWorkspace.localSources()),
      [],
      "Delete all data forgets opened folders",
    );
    await cleaned.getByRole("button", { name: "Clear saved settings" }).click();
    const both = kept("Delete all data").filter((key) =>
      kept("Clear saved settings").includes(key),
    );
    await left(both, "Clear saved settings removes the other choices");
    assert.equal(
      await skipped.inputValue(),
      ".git, node_modules, target",
      "Clear saved settings shows the default folders to skip",
    );
  });
  const exported = await test.step("Export settings without anything from the files", async () => {
    // A settings file carries choices to another browser, without anything from the reader's files.
    await cleaned.evaluate(() => {
      localStorage.setItem("acorn.v1.appearance.theme", "dark");
      localStorage.setItem("acorn.v1.bookmarks.planning", JSON.stringify([{ plan: "private" }]));
      localStorage.setItem(
        "acorn.v1.history.bucket",
        JSON.stringify({ repositories: ["https://example.com/private"], refs: [] }),
      );
      localStorage.setItem("acorn.v1.settings.loader", JSON.stringify({ skippedFolders: "dist" }));
      localStorage.setItem(
        "acorn.v1.settings.pages",
        JSON.stringify({
          "graph.diagram": { open: true, values: { query: "private", sort: "kind" } },
        }),
      );
      localStorage.setItem("acorn.v1.state.sidebar.closed", "true");
    });
    const downloading = cleaned.waitForEvent("download");
    await cleaned.getByRole("button", { name: "Export settings" }).click();
    const download = await downloading;
    assert.equal(download.suggestedFilename(), "acorn-settings.json");
    const exported = JSON.parse(await readFile(await download.path(), "utf8"));
    assert.deepEqual(
      [exported.format, exported.version, exported.appearance.theme, exported.settings.loader],
      ["acorn.settings", 1, "dark", { skippedFolders: "dist" }],
    );
    assert.deepEqual(exported.settings.pages, {
      "graph.diagram": { open: true, values: { sort: "kind" } },
    });
    assert.doesNotMatch(
      JSON.stringify(exported),
      /private/,
      "The file holds no bookmarks, recent inputs or searches",
    );
    return exported;
  });
  await test.step("Import settings in another browser", async () => {
    const other = await (await browser.newContext()).newPage();
    other.setDefaultTimeout(15000);
    other.on("pageerror", (error) => {
      if (error.message !== benign) errors.push(error.message);
    });
    await other.goto(`${origin}${prefix}/`);
    await other.locator('nav a[title="Settings"]').click();
    await other.locator("#appearance-settings > summary").click();
    // An opened section saves its state a moment later, which must not count as a change made by the import.
    await other.waitForFunction(() =>
      localStorage
        .getItem("acorn.v1.state.settings-sections.open")
        ?.includes("appearance-settings"),
    );
    await other.evaluate(() => {
      localStorage.setItem("acorn.v1.appearance.syntax-theme", "nord");
      localStorage.setItem("acorn.v1.bookmarks.planning", "[]");
    });
    const chosen = (settings) =>
      other.locator("#settings-file").setInputFiles({
        name: "settings.json",
        mimeType: "application/json",
        buffer: Buffer.from(typeof settings === "string" ? settings : JSON.stringify(settings)),
      });
    const transfer = other.getByRole("group", { name: "Use these settings somewhere else" });
    const keys = () =>
      other.evaluate(() =>
        Object.fromEntries(
          Object.entries(localStorage).filter(([key]) =>
            /^acorn\.v1\.(?:appearance|bookmarks|layout|settings|state)\./.test(key),
          ),
        ),
      );
    const before = await keys();
    for (const [settings, message] of [
      ["{}", /not an ACORN settings file/],
      [{ ...exported, version: 2 }, /newer version/],
      [{ ...exported, appearance: { theme: "neon" } }, /“theme” under “appearance”/],
    ]) {
      await chosen(settings);
      await transfer.getByRole("alert").filter({ hasText: message }).waitFor();
      assert.deepEqual(await keys(), before, "A file that cannot be used changes nothing");
    }
    await chosen({ ...exported, bookmarks: { planning: [] } });
    await transfer
      .getByRole("status")
      .getByText(
        "Settings imported. Reload the page to use them. One value that this version does not know was left out.",
        { exact: true },
      )
      .waitFor();
    assert.equal(await transfer.getByRole("alert").count(), 0);
    await settled(other);
    await transfer.getByRole("button", { name: "Reload page" }).click();
    await other.waitForFunction(
      () =>
        document.documentElement.dataset.theme === "dark" &&
        document.querySelector(".skipped-folders-field input")?.value === "dist",
    );
    const received = await keys();
    assert.equal(
      received["acorn.v1.appearance.syntax-theme"],
      undefined,
      "Import replaces the settings that were there",
    );
    assert.equal(received["acorn.v1.bookmarks.planning"], "[]", "Import leaves bookmarks alone");
    assert.equal(received["acorn.v1.state.sidebar.closed"], "true");
    assert.deepEqual(JSON.parse(received["acorn.v1.settings.pages"]), exported.settings.pages);
    await other.context().close();
  });
  const moves = await test.step("Move values saved under earlier names", async () => {
    // Values saved under the names that older versions used move to the names in use now.
    const moves = await cleaned.evaluate(() => ({
      local: Object.entries(renamedLocal),
      session: Object.entries(renamedSession),
    }));
    assert.ok(
      moves.local.length > 20 && moves.session.length === 1,
      "The startup script lists the earlier names",
    );
    await cleaned.addInitScript(({ local, session }) => {
      if (window.name !== "earlier") return;
      window.name = "";
      window.acornEarlier = true;
      localStorage.clear();
      local.forEach(([before]) => localStorage.setItem(before, before));
      localStorage.setItem("acorn.theme.v1", "dark");
      localStorage.setItem("acorn-debug-log", "true");
      localStorage.setItem("acorn-sidebar-collapsed", "true");
      localStorage.setItem("acorn.v1.layout.tabs", "newer");
      session.forEach(([before]) => sessionStorage.setItem(before, before));
      document.addEventListener("readystatechange", () => {
        window.acornMoved ??= {
          local: { ...localStorage },
          session: { ...sessionStorage },
          theme: document.documentElement.dataset.theme,
        };
      });
    }, moves);
    await cleaned.evaluate(() => {
      window.name = "earlier";
    });
    await settled(cleaned);
    await cleaned.reload();
    const moved = await cleaned.evaluate(() => window.acornMoved);
    assert.deepEqual(
      moved.local,
      Object.fromEntries(
        moves.local.map(([before, after]) => [
          after,
          {
            "acorn.v1.layout.tabs": "newer",
            "acorn.v1.appearance.theme": "dark",
            "acorn.v1.state.debug-log.open": "true",
            "acorn.v1.state.sidebar.closed": "true",
          }[after] ?? before,
        ]),
      ),
      "Every value moves to its new name, and a newer value is kept",
    );
    assert.deepEqual(
      moved.session,
      Object.fromEntries(moves.session.map(([before, after]) => [after, before])),
    );
    assert.equal(moved.theme, "dark", "A theme saved under the earlier name applies at once");
    assert.equal(
      await cleaned.evaluate(() => window.acornInitialSidebarCollapsed),
      true,
      "A sidebar collapsed under the earlier name starts collapsed",
    );
    return moves;
  });
  await test.step("Name saved values that cannot be used in the debug log", async () => {
    const log = cleaned.getByRole("region", { name: "Debug log" });
    await log.waitFor();
    // The startup check names each value that cannot be used, without repeating or changing what is stored.
    await log.getByText("saved value acorn.v1.bookmarks.planning is not JSON").waitFor();
    const notes = await log.innerText();
    assert.match(notes, /saved value acorn\.v1\.view\.graph is not JSON/);
    assert.doesNotMatch(
      notes,
      /saved value acorn\.v1\.(?:appearance\.theme|state\.sidebar\.closed|workspace)/,
      "A usable value is not reported",
    );
    const [storedBookmarks] = moves.local.find(
      ([, after]) => after === "acorn.v1.bookmarks.planning",
    );
    assert.ok(!notes.includes(storedBookmarks), "The log does not repeat what a value holds");
    assert.equal(
      await cleaned.evaluate(() => localStorage.getItem("acorn.v1.bookmarks.planning")),
      storedBookmarks,
      "The check changes nothing",
    );
    await log.getByRole("button", { name: "Close" }).click();
    assert.equal(
      await cleaned.evaluate(() => localStorage.getItem("acorn.v1.state.debug-log.open")),
      "false",
      "Closing the debug log saves that it is closed",
    );
    await settled(cleaned);
    await cleaned.reload();
    await cleaned.locator(".workspace").waitFor();
    assert.equal(await log.count(), 0, "A closed debug log stays closed after a reload");
    await cleaned.close();
  });
  await test.step("Reset without storage", async () => {
    // Where the browser refuses storage, Reset still follows the settings in use.
    const blocked = await browser.newPage({
      viewport: { width: 1440, height: 900 },
      reducedMotion: "reduce",
    });
    blocked.setDefaultTimeout(15000);
    await blocked.addInitScript(() => {
      for (const name of ["getItem", "setItem", "removeItem"]) {
        const original = Storage.prototype[name];
        Storage.prototype[name] = function (key, ...rest) {
          if (key === "acorn.v1.settings.pages")
            throw new DOMException("Storage is blocked", "SecurityError");
          return original.call(this, key, ...rest);
        };
      }
    });
    await blocked.goto(`${origin}${prefix}/`);
    await blocked.getByRole("button", { name: "Try Sample Data" }).click();
    await blocked
      .locator(".sidebar-session")
      .getByText(/^11 activities/)
      .waitFor();
    await blocked.locator('nav a[title="Graph"]').click();
    const without = blocked.locator(".graph-settings");
    await without.locator(":scope > summary").click();
    await without
      .getByRole("group", { name: "Neighborhood" })
      .getByRole("button", { name: "ON", exact: true })
      .click();
    await without.getByLabel("Search entities", { exact: true }).fill("jade");
    await without.getByLabel("Search entities", { exact: true }).fill("");
    assert.equal(await reset(without).isEnabled(), true, "Reset stays available without storage");
    await reset(without).click();
    await blocked.waitForFunction(
      () => document.querySelector(".graph-settings .page-settings-reset button").disabled,
    );
    await blocked.close();
  });
  assert.deepEqual(errors, []);
});
