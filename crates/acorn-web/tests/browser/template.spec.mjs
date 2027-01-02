// Project templates: the picker, links with ?template, ?code and ?url, drafts, ZIP download, an editor in a new tab and YAML projects.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "./support/test.mjs";

const starterCode = (
  await readFile(
    new URL("../../assets/templates/single-activity/index.json", import.meta.url),
    "utf8",
  )
).replace(/\r\n?/g, "\n");

// The drone's render needs WebGL, and a build machine has no graphics card.
test.use({
  basePathOnly: true,
  browserFlags: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
});
test("A project starts from a template or a link and keeps what is open", async ({
  app: { origin, prefix },
  browser,
}) => {
  test.setTimeout(120_000);
  const errors = [];
  const context = await browser.newContext({ acceptDownloads: true });
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  const page = await context.newPage();
  page.setDefaultTimeout(20000);
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("request", (request) => {
    if (request.url().startsWith("https://"))
      errors.push(`Unexpected network request: ${request.url()}`);
  });
  const chooseHomeTemplate = async (name) => {
    await page.getByRole("button", { name: /Start from template/ }).click();
    await page
      .getByRole("region", { name: "Project templates" })
      .getByRole("button", { name })
      .click();
  };

  const visit = async (path) => {
    await page.goto(`${origin}${prefix}` + path);
    await page.locator("main").waitFor();
    if (path === "/") await page.locator(".home .load-tile > button strong").first().waitFor();
  };
  const preview = page.getByRole("region", { name: "Template preview" });
  const picker = page.getByRole("region", { name: "Project templates" });
  const selectContentTemplates = picker.locator(".template-list");
  const locals = page.locator(".local-sources .bucket-source");
  const note = page.locator(".saved-note");
  await test.step("Fit the ways to start in one row at both widths", async () => {
    await visit("/");
    assert.deepEqual(await page.locator(".home .load-tile > button strong").allTextContents(), [
      "Open file or folder",
      "Start from template",
      "Drop content",
    ]);
    const homeTilesShareRow = () =>
      page
        .locator(".home .load-tile")
        .evaluateAll((tiles) =>
          tiles.every(
            (tile) =>
              Math.abs(tile.getBoundingClientRect().top - tiles[0].getBoundingClientRect().top) < 2,
          ),
        );
    await page.setViewportSize({ width: 390, height: 844 });
    await page.waitForFunction(
      () => getComputedStyle(document.querySelector("main")).marginLeft === "0px",
    );
    assert.equal(
      await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1),
      true,
    );
    assert.equal(await homeTilesShareRow(), true);
    await page.getByRole("button", { name: /Start from template/ }).click();
    await page.getByRole("region", { name: "Project templates" }).waitFor();
    assert.equal(
      await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1),
      true,
    );
    await page.getByRole("button", { name: /Start from template/ }).click();
    await page.setViewportSize({ width: 1440, height: 900 });
    assert.equal(await homeTilesShareRow(), true);
  });
  await test.step("Preview a template and cancel", async () => {
    await chooseHomeTemplate(/Single activity/);
    await preview.getByText("single-activity/index.json").waitFor();
    await page.waitForFunction(() => document.activeElement?.classList.contains("template-create"));
    await preview.getByRole("button", { name: "Cancel" }).click();
    await page.waitForFunction(() => document.activeElement?.dataset.templateTrigger === "true");
    assert.match(await page.locator(".sidebar-session").innerText(), /0 activities · 0 files/);
  });
  await test.step("Copy and clear a link to a template", async () => {
    await chooseHomeTemplate(/Single activity/);
    await page.evaluate(() => window.acornUrl.setParameters("theme", "dark"));
    await preview.getByRole("button", { name: "Copy template link" }).click();
    await page.waitForFunction(() => new URL(location.href).searchParams.has("template"));
    assert.equal(new URL(page.url()).searchParams.get("theme"), "dark");
    assert.equal(await page.evaluate(() => navigator.clipboard.readText()), page.url());
    await preview.getByRole("button", { name: "Cancel" }).click();
    await page.getByRole("button", { name: "Clear template link" }).click();
    await page.waitForFunction(() => !new URL(location.href).searchParams.has("template"));
    assert.equal(new URL(page.url()).searchParams.get("theme"), "dark");
  });
  await test.step("Create a project that another tab restores", async () => {
    await chooseHomeTemplate(/Single activity/);
    await preview.getByRole("button", { name: "Create from template" }).click();
    await page.getByRole("heading", { name: "Review", exact: true }).waitFor();
    await page.waitForFunction(() =>
      document.querySelector(".sidebar-session")?.textContent.includes("1 activity"),
    );
    assert.equal(
      JSON.parse(await page.locator("#content").inputValue()).meta.identifier.length > 0,
      true,
    );
    await page.waitForURL(/\/review(?:\?|$)/);
    const restored = await context.newPage();
    await restored.goto(`${origin}${prefix}` + "/review");
    await restored.getByRole("heading", { name: "Review", exact: true }).waitFor();
    await restored.waitForFunction(() =>
      document.querySelector(".sidebar-session")?.textContent.includes("1 activity"),
    );
    await restored.close();
  });
  await test.step("Download the project as a ZIP", async () => {
    await visit("/");
    assert.equal(
      await page.getByRole("button", { name: "Download current project ZIP" }).count(),
      0,
    );
    await visit("/settings");
    await page.locator("#app-data > summary").click();
    const download = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download current project ZIP" }).click();
    const archive = await readFile(await (await download).path());
    assert.equal(archive.toString("ascii", 0, 4), "PK\u0003\u0004");
    assert.ok(archive.includes(Buffer.from("single-activity/index.json")));
    assert.ok(archive.includes(Buffer.from("single-activity/00.svg")));
  });
  await test.step("Keep unsaved changes beside a new project", async () => {
    // Unsaved changes to one record stay when a project is created beside it.
    await page.locator('nav a[title="Review"]').click();
    await page.waitForFunction(() =>
      document.getElementById("content")?.value.includes("single-activity"),
    );
    const edited = (await page.locator("#content").inputValue()).replace(
      '"identifier": "single-activity"',
      '"identifier": "unsaved-change"',
    );
    assert.ok(edited.includes("unsaved-change"));
    await page.locator("#content-editor").fill(edited);
    await page.locator('nav a[title="Home"]').click();
    await chooseHomeTemplate(/Project with papers/);
    await preview.getByRole("button", { name: "Create from template" }).click();
    await page.waitForURL(/\/review(?:\?|$)/);
    await page.waitForFunction(() =>
      document.getElementById("content")?.value.includes("publication-first"),
    );
    const tree = page.locator("details.loaded-tree");
    if ((await tree.getAttribute("open")) === null) await tree.locator(":scope > summary").click();
    const folder = tree
      .locator(".file-tree details > summary")
      .filter({ hasText: "Single activity" });
    if ((await folder.locator("..").getAttribute("open")) === null) await folder.click();
    await folder.locator("..").locator(".file-leaf").filter({ hasText: "index.json" }).click();
    await page.waitForFunction(
      (text) => document.getElementById("content")?.value === text,
      edited,
    );
    assert.equal(
      await page
        .locator("#content")
        .inputValue()
        .then((value) => JSON.parse(value).meta.identifier.length > 0),
      true,
    );
    await page.waitForFunction(() =>
      document.querySelector(".sidebar-session")?.textContent.includes("3 activities"),
    );
  });
  await test.step("List each project among the saved sources", async () => {
    // A template project joins what is loaded, as its own local source.
    await visit("/");
    await locals.nth(1).waitFor({ state: "attached" });
    const names = await locals.evaluateAll((rows) => rows.map((row) => row.textContent));
    assert.equal(names.length, 2, names.join("\n"));
    assert.ok(
      names.some((name) => name.includes("Single activity")) &&
        names.some((name) => name.includes("Project with papers")),
      names.join("\n"),
    );
    await note.getByText(/2 sources · .* saved in/).waitFor();
    await note.getByRole("link", { name: "See what is saved" }).click();
    const saved = page.getByRole("table", { name: "Saved sources" });
    await saved.waitFor();
    assert.equal(await saved.locator("tbody tr").count(), 2);
    assert.equal(
      await saved.getByText(/only copy/i).count(),
      2,
      "a template project has no other copy",
    );
    await page.waitForFunction(() => {
      const box = document.querySelector("#browser-storage")?.getBoundingClientRect();
      return box && box.top < innerHeight && box.bottom > 0;
    });
  });
  await test.step("Keep the note about saved data closed after a reload", async () => {
    // Closing the note keeps it closed after a reload.
    await visit("/");
    await note.getByRole("button", { name: "Close saved data note" }).click();
    await note.waitFor({ state: "detached" });
    await page.waitForFunction(
      () =>
        document.activeElement?.matches(".remote-entry > summary") &&
        localStorage.getItem("acorn.v1.state.saved-note.hidden") === "true",
    );
    await visit("/");
    await locals.nth(1).waitFor({ state: "attached" });
    assert.equal(await note.count(), 0, "a closed note stays closed");
  });
  await test.step("Ask before a link replaces a draft", async () => {
    const code = '{"hello":"é + ?"}';
    await visit(`/review?code=${encodeURIComponent(code)}`);
    await page.waitForFunction(
      (expected) => document.getElementById("content")?.value === expected,
      code,
    );
    await page.waitForFunction(() =>
      document.querySelector(".sidebar-session")?.textContent.includes("3 activities"),
    );
    assert.match(await page.locator(".sidebar-session").innerText(), /3 activities/);
    await page.locator("#content-editor").fill("edited draft");
    await page.evaluate(() => window.acornUrl.setParameters("theme", "light"));
    assert.equal(await page.getByRole("group", { name: "Replace editor draft" }).count(), 0);
    await page.evaluate(() => window.acornUrl.setParameters("code", "new linked draft"));
    await page.getByRole("group", { name: "Replace editor draft" }).waitFor();
    assert.equal(await page.locator("#content").inputValue(), "edited draft");
    await page.getByRole("button", { name: "Keep current draft" }).click();
    assert.equal(await page.locator("#content").inputValue(), "edited draft");
  });
  await test.step("Explain links that cannot be used", async () => {
    await visit("/review?code=%ZZ");
    await page.getByRole("alert").filter({ hasText: "malformed encoding" }).waitFor();
    await visit("/review?code=a&template=single-activity");
    await page.getByRole("alert").filter({ hasText: "Choose only one" }).waitFor();
    await visit("/review?code=a&code=b");
    await page.getByRole("alert").filter({ hasText: "Choose only one" }).waitFor();
    await visit(`/review?code=${"x".repeat(8200)}`);
    await page.getByRole("alert").filter({ hasText: "too long" }).waitFor();
  });
  await test.step("Fill in a file address from a link", async () => {
    await visit("/review?url=https%3A%2F%2Ffiles.example.test%2Factivity.json");
    await page.locator("details.loaded-tree[open] .url-file-loader input").waitFor();
    assert.equal(
      await page.locator(".url-file-loader input").inputValue(),
      "https://files.example.test/activity.json",
    );
  });
  await test.step("Create a project from a linked draft", async () => {
    await visit(`/review?code=${encodeURIComponent(starterCode)}`);
    await page.waitForFunction(
      (expected) => document.getElementById("content")?.value === expected,
      starterCode,
    );
    await page.getByRole("button", { name: "Create project from draft" }).click();
    await page.getByRole("button", { name: "Confirm create project" }).click();
    await page.waitForFunction(() =>
      document.querySelector(".sidebar-session")?.textContent.includes("1 activity"),
    );
    await page.waitForFunction(() => !new URL(location.href).searchParams.has("code"));
    // Reloading before the save lands would bring back the projects that this one replaced.
    await page.waitForFunction(
      async () => (await window.acornWorkspaceStorage.restore())?.files?.length === 1,
    );
  });
  await test.step("Search and sort the templates", async () => {
    await visit("/review");
    await page.locator("details.loaded-tree > summary").click();
    await page.getByRole("button", { name: /From Template/ }).click();
    assert.equal(await selectContentTemplates.getByRole("button").count(), 19);
    const templateSearch = picker.getByRole("searchbox", { name: "Search templates" });
    await templateSearch.fill("imagery");
    await page.waitForFunction(
      () => document.querySelector(".template-list")?.querySelectorAll("button").length === 1,
    );
    await templateSearch.fill("no matching starter");
    await picker.getByText(/No templates match/).waitFor();
    await templateSearch.fill("^Imagery");
    await picker.getByRole("button", { name: "Regular expression" }).click();
    await page.waitForFunction(
      () => document.querySelector(".template-list")?.querySelectorAll("button").length === 1,
    );
    await templateSearch.fill("PUBLICATION");
    await picker.getByRole("button", { name: "Match case" }).click();
    await picker.getByText(/No templates match/).waitFor();
    await picker.getByRole("button", { name: "Match case" }).click();
    await templateSearch.fill("");
    await picker.getByRole("button", { name: "Name Z to A" }).click();
    await page.waitForFunction(
      () =>
        document.querySelector(".template-list button")?.dataset.templateId === "single-activity",
    );
  });
  await test.step("Preview a template as YAML", async () => {
    await picker
      .getByRole("group", { name: "Format" })
      .getByRole("button", { name: "YAML" })
      .click();
    await selectContentTemplates.getByRole("button", { name: /Single activity/ }).click();
    await preview.getByText("single-activity/index.yaml").waitFor();
    await preview.locator(".template-preview .token").first().waitFor();
    await preview.locator(".template-preview .token.key").first().waitFor();
    assert.notEqual(
      await preview
        .locator(".token.key")
        .first()
        .evaluate((node) => getComputedStyle(node).color),
      await preview
        .locator(".template-preview code")
        .evaluate((node) => getComputedStyle(node).color),
      "YAML preview keys have syntax coloring",
    );
    await preview.getByRole("button", { name: "Cancel" }).click();
  });
  await test.step("Keep an editor in a new tab in step", async () => {
    const popoutPromise = context.waitForEvent("page");
    await page
      .locator(".code-editor:has(#content)")
      .getByRole("button", { name: "Open code editor in new tab" })
      .click();
    const popout = await popoutPromise;
    popout.on("pageerror", (error) => errors.push(error.message));
    await popout.locator("#content").waitFor({ state: "attached" });
    assert.equal(await popout.locator("details.loaded-tree").count(), 0);
    assert.equal(await popout.getByRole("button", { name: /From Template/ }).count(), 0);
    assert.equal(
      await popout.locator("#content").inputValue(),
      await page.locator("#content").inputValue(),
    );
    await page.evaluate(() => window.acornChrome.theme.choose("dark"));
    await popout.locator('.workspace[data-theme="dark"]').waitFor();
    await page.evaluate(() => window.acornChrome.theme.chooseAccent("clu"));
    await popout.locator('.workspace[data-theme="grid"][data-grid-accent="clu"]').waitFor();
    await page.evaluate(() => window.acornChrome.theme.chooseSyntax("nord"));
    await popout.locator('.workspace[data-syntax-theme="nord"]').waitFor();
    await page.evaluate(() => window.acornChrome.theme.reset());
    await popout
      .locator('.workspace[data-theme="light"][data-grid-accent="tron"][data-syntax-theme="auto"]')
      .waitFor();
    await page.getByRole("button", { name: /From Template/ }).click();
    await selectContentTemplates.getByRole("button", { name: /Collaboration project/ }).click();
    await preview.getByText("collaboration-project/index.json").waitFor();
    await preview
      .getByRole("group", { name: "Format" })
      .getByRole("button", { name: "YAML" })
      .click();
    await preview.getByText("collaboration-project/index.yaml").waitFor();
    await preview.locator(".template-preview .token").first().waitFor();
    await preview.getByRole("button", { name: "Create from template" }).click();
    await page.waitForFunction(() =>
      document.getElementById("content")?.value.includes("collaboration"),
    );
    await popout.waitForFunction(() =>
      document.getElementById("content")?.value.includes("collaboration-project"),
    );
    await page.waitForFunction(() =>
      document.querySelector(".sidebar-session")?.textContent.includes("2 activities"),
    );
    await page.waitForFunction(
      () =>
        document.querySelector('[role="group"][aria-label="Format"] button[aria-pressed=true]')
          ?.textContent === "YAML",
    );
    assert.equal(
      await page.locator("#content").inputValue(),
      await popout.locator("#content").inputValue(),
    );
    await popout.setViewportSize({ width: 390, height: 844 });
    assert.equal(
      await popout.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1),
      true,
    );
    await popout.close();
  });
  const yamlContext = await browser.newContext({ viewport: { width: 1280, height: 800 } });
  const yamlPage = await yamlContext.newPage();
  yamlPage.setDefaultTimeout(20000);
  yamlPage.on("pageerror", (error) => errors.push(error.message));
  const listed = (count) =>
    yamlPage.waitForFunction(
      (expected) => document.querySelector(".sidebar-session")?.textContent.includes(expected),
      count,
    );
  const record = yamlPage.locator('[data-path="minimal/index.yaml"]').first();
  const yamlPicker = yamlPage.getByRole("region", { name: "Project templates" });
  await test.step("Keep a YAML project through a reload, Validate and an edit", async () => {
    // A project created as YAML stays in Portfolio after a reload, Validate, and a saved edit checked in Review.
    await yamlPage.goto(`${origin}${prefix}/`);
    await yamlPage.getByRole("button", { name: /Start from template/ }).click();
    await yamlPicker
      .getByRole("group", { name: "Format" })
      .getByRole("button", { name: "YAML" })
      .click();
    await yamlPicker.getByRole("button", { name: /Minimal activity/ }).click();
    await yamlPage.getByRole("button", { name: "Create from template" }).click();
    await yamlPage.getByRole("heading", { name: "Review", exact: true }).waitFor();
    await listed("1 activity");
    await yamlPage.waitForFunction(async () =>
      Object.keys((await window.acornWorkspaceStorage?.restore())?.validations ?? {}).includes(
        "minimal/index.yaml",
      ),
    );
    await yamlPage.goto(`${origin}${prefix}/portfolio`);
    await record.waitFor();
    await listed("1 activity");
    // Validate is available only while something has not been validated, as after an edit is saved.
    const validate = yamlPage
      .locator(".batch-actions")
      .getByRole("button", { name: "Validate", exact: true });
    assert.deepEqual(
      [await validate.isDisabled(), await validate.getAttribute("title")],
      [true, "Every file has been validated"],
    );
    assert.equal(await record.getAttribute("data-dirty"), "false");
    await yamlPage.locator('nav a[title="Review"]').click();
    await yamlPage.locator(".code-editor.cm-ready").first().waitFor();
    await yamlPage.waitForFunction(() =>
      document.getElementById("content")?.value.includes("title:"),
    );
    await yamlPage.locator("#content-editor").press("ControlOrMeta+End");
    await yamlPage.keyboard.insertText("\n# edited");
    await yamlPage.getByRole("button", { name: "Save to workspace" }).click();
    await listed("0 activities");
    await yamlPage.locator('nav a[title="Portfolio"]').click();
    await validate.click();
    await listed("1 activity");
    await yamlPage
      .locator(".batch-actions button:disabled")
      .getByText("Validate", { exact: true })
      .waitFor();
    assert.equal(await record.getAttribute("data-dirty"), "false", "Validate keeps a YAML record");
  });
  await test.step("Choose an image for a drone project in YAML", async () => {
    // A drone project created as YAML offers catalog renders and keeps the rest of its text when one is chosen.
    await yamlPage.goto(`${origin}${prefix}/`);
    await yamlPage.getByRole("button", { name: /Start from template/ }).click();
    await yamlPicker
      .getByRole("group", { name: "Format" })
      .getByRole("button", { name: "YAML" })
      .click();
    await yamlPicker.getByRole("button", { name: /Drone campaign/ }).click();
    await yamlPage.getByRole("button", { name: "Create from template" }).click();
    await yamlPage.getByRole("heading", { name: "Review", exact: true }).waitFor();
    await listed("2 activities");
    await yamlPage.waitForFunction(() =>
      document.getElementById("content")?.value.includes("identifier: drone-campaign"),
    );
    const campaign = await yamlPage.locator("#content").inputValue();
    await yamlPage.locator('nav a[title="Portfolio"]').click();
    await yamlPage.locator('[data-path="drone-campaign/index.yaml"]').first().click();
    const drawer = yamlPage.locator(".details-drawer");
    await drawer.getByRole("button", { name: "Select image for Example drone campaign" }).click();
    const images = yamlPage.locator("#drone-image-dialog");
    await images.getByRole("button", { name: "Use image" }).click();
    await images.waitFor({ state: "detached" });
    await drawer
      .locator(".details-images figcaption")
      .getByText("Illustrative render of the DJI Matrice 350 RTK, front view")
      .waitFor();
    const chosen = await yamlPage.waitForFunction(
      async () =>
        (await window.acornWorkspaceStorage?.restore())?.files?.find(
          (file) =>
            file.path === "drone-campaign/index.yaml" && file.content.includes("acorn-render-"),
        )?.content,
    );
    const withoutMedia = (text) =>
      text.replace(/\r\n/g, "\n").replace(/  media:\n(?:  [- ] .*\n)+/, "");
    assert.equal(
      withoutMedia(await chosen.jsonValue()),
      withoutMedia(campaign),
      "only the image list changes",
    );
    await listed("2 activities");
    await yamlContext.close();
  });
  assert.deepEqual(errors, []);
});
