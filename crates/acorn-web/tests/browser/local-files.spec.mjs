// Rename and delete files kept in the workspace: with taps on a phone-sized touch screen, upright and sideways, then with
// a keyboard. Checks target sizes, name errors, focus, unsaved changes, images and what is left after a reload, that a
// renamed file's bookmark can be removed, that refreshing a device folder named for today keeps new files, and that
// files keep loading when Home is left without replacing newer work. LOCAL_FILES_SHOTS saves pictures in a folder per browser.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { todayFolder } from "../../scripts/source-name.mjs";
import { repository } from "./support/inputs.mjs";
import { test } from "./support/test.mjs";

const pixel = Buffer.from(
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==",
  "base64",
);
const tree = (page) => page.locator(".loaded-tree").first();
const row = (page, name) =>
  tree(page)
    .locator(".file-row")
    .filter({ has: page.getByRole("button", { name, exact: true }) });
const action = (page, verb, name) =>
  tree(page).getByRole("button", { name: `${verb} ${name}`, exact: true });
const dialog = (page) => page.locator("#file-dialog");
/** Every control in `selector` is at least a finger wide and inside the screen. */
const assertTappable = async (page, selector) => {
  const boxes = await page.locator(selector).evaluateAll((nodes) =>
    nodes.map((node) => {
      const { bottom, height, left, right, top, width } = node.getBoundingClientRect();
      const { opacity, visibility } = getComputedStyle(node);
      return {
        bottom,
        height,
        label: node.getAttribute("aria-label") || node.textContent,
        left,
        opacity,
        right,
        top,
        visibility,
        width,
      };
    }),
  );
  assert.ok(boxes.length > 0, `${selector} is on the page`);
  const { height, width } = page.viewportSize();
  for (const box of boxes) {
    assert.ok(
      box.width >= 44 && box.height >= 44,
      `${box.label} is large enough to tap: ${box.width}×${box.height}`,
    );
    assert.ok(
      box.left >= 0 && box.right <= width,
      `${box.label} fits the screen: ${box.left}–${box.right}`,
    );
    assert.ok(
      box.opacity === "1" && box.visibility === "visible",
      `${box.label} is shown without hovering`,
    );
    if (selector.startsWith("#file-dialog") || selector.startsWith(".details-footer"))
      assert.ok(
        box.top >= 0 && box.bottom <= height,
        `${box.label} is on screen: ${box.top}–${box.bottom}`,
      );
  }
};
const addFiles = async (page, press, files) => {
  await press(page.getByRole("button", { name: "Open file or folder" }));
  const chosen = page.waitForEvent("filechooser").then((chooser) =>
    chooser.setFiles(
      files.map(([name, mimeType, content]) => ({
        name,
        mimeType,
        buffer: Buffer.from(content),
      })),
    ),
  );
  await Promise.all([press(page.getByRole("button", { name: "Files", exact: true })), chosen]);
  await page
    .locator(".sidebar-session")
    .filter({ hasText: `${files.length} files` })
    .waitFor({ state: "attached" });
};
const openTree = async (page, press) => {
  if (!(await tree(page).evaluate((node) => node.open)))
    await press(tree(page).locator(":scope > summary"));
  await tree(page).locator(".file-row").first().waitFor();
};

test("Files kept in the workspace are renamed, deleted and loaded without losing work", async ({
  app: { origin, prefix },
  browser,
  browserName,
}) => {
  test.setTimeout(240_000);
  const shots =
    process.env.LOCAL_FILES_SHOTS &&
    resolve(repository, process.env.LOCAL_FILES_SHOTS, browserName);
  const errors = [];
  const openPage = async (context) => {
    const page = await context.newPage();
    page.setDefaultTimeout(20000);
    // The browser reports this when a size observer needs one more frame; nothing is lost.
    const benign = "ResizeObserver loop completed with undelivered notifications.";
    page.on("pageerror", (error) => {
      if (error.message !== benign) errors.push(error.message);
    });
    await page.goto(`${origin}${prefix}/`);
    await page.waitForFunction(() => window.acornWorkspace && window.acornDetails);
    return page;
  };
  const phone = await browser.newContext({
    viewport: { width: 390, height: 844 },
    isMobile: true,
    hasTouch: true,
    reducedMotion: "reduce",
  });
  const page = await openPage(phone);
  const tap = (locator) => locator.tap();
  const name = dialog(page).getByLabel("File name");
  const footer = page.locator("#details-drawer .details-footer");
  const today = await test.step("Open files on a phone", async () => {
    await addFiles(page, tap, [
      ["index.json", "application/json", '{"title": "Site"}'],
      ["notes.md", "text/markdown", "# Notes\n"],
      ["plan.md", "text/markdown", "# Plan\n"],
      ["photo.png", "image/png", pixel],
    ]);
    const today = await todayFolder(page);
    await openTree(page, tap);
    assert.equal(await tree(page).locator(".file-row").count(), 4);
    await assertTappable(page, ".loaded-tree .file-action");
    assert.equal(
      await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
      true,
      "The page does not scroll sideways",
    );
    if (shots) {
      await action(page, "Rename", "notes.md").scrollIntoViewIfNeeded();
      await page.screenshot({ path: `${shots}/files-phone.png` });
    }

    return today;
  });
  await test.step("Rename a file with taps", async () => {
    await action(page, "Rename", "notes.md").tap();
    await assertTappable(page, "#file-dialog button");
    assert.equal(await name.inputValue(), "notes", "Only the name can be edited");
    assert.equal(
      await dialog(page).locator(".file-name-type").innerText(),
      ".md",
      "The type is shown as plain text",
    );
    assert.match(
      await name.evaluate(
        (field) =>
          document.getElementById(field.getAttribute("aria-describedby").split(" ")[0]).textContent,
      ),
      /keeps its type \(\.md\)/,
    );
    for (const [wrong, message] of [
      ["plan", /plan\.md already exists/],
      ["a/b", /without slashes/],
      [".md", /Enter a file name/],
    ]) {
      await name.fill(wrong);
      await dialog(page).getByRole("button", { name: "Rename", exact: true }).tap();
      await dialog(page).getByRole("alert").filter({ hasText: message }).waitFor();
    }
    if (shots) await page.screenshot({ path: `${shots}/rename-phone.png` });
    // Another type is only part of the name, and the file's own is not repeated.
    await name.fill("notes.png");
    await dialog(page).getByRole("button", { name: "Rename", exact: true }).tap();
    await action(page, "Rename", "notes.png.md").tap();
    await name.fill("field notes.md");
    await dialog(page).getByRole("button", { name: "Rename", exact: true }).tap();
    await row(page, "field notes.md").waitFor();
    assert.equal(await row(page, "notes.md").count(), 0);
    await page.waitForFunction(
      () => document.activeElement?.getAttribute("aria-label") === "Rename field notes.md",
    );
  });
  await test.step("Keep a file when its deletion is cancelled", async () => {
    // The back gesture asks the browser to close the dialog without a key press.
    await action(page, "Delete", "field notes.md").tap();
    await dialog(page).getByRole("heading", { name: "Delete field notes.md?" }).waitFor();
    await assertTappable(page, "#file-dialog button");
    if (shots) await page.screenshot({ path: `${shots}/delete-phone.png` });
    await dialog(page).evaluate((node) => {
      if (node.dispatchEvent(new Event("cancel", { cancelable: true }))) node.close();
    });
    await dialog(page).waitFor({ state: "detached" });
    await action(page, "Delete", "field notes.md").tap();
    await dialog(page).getByRole("button", { name: "Keep", exact: true }).tap();
    await dialog(page).waitFor({ state: "detached" });
    assert.equal(await row(page, "field notes.md").count(), 1, "Keep leaves the file");
  });
  await test.step("Rename and delete in the drawer, upright and sideways", async () => {
    // From the drawer, held upright and sideways: an image has no Review button but can be renamed.
    await tree(page).getByRole("button", { name: "photo.png", exact: true }).tap();
    await footer.getByRole("button", { name: "Rename photo.png" }).waitFor();
    await assertTappable(page, ".details-footer button");
    assert.equal(await footer.getByRole("button", { name: "Open in Review" }).count(), 0);
    await footer.getByRole("button", { name: "Rename photo.png" }).tap();
    await dialog(page).getByLabel("File name").fill("site");
    await dialog(page).getByRole("button", { name: "Rename", exact: true }).tap();
    await footer.getByRole("button", { name: "Rename site.png" }).waitFor();
    await page.waitForFunction(
      () => document.querySelector("#details-drawer .details-standalone-image")?.naturalWidth > 0,
    );
    await page.locator(".details-close").tap();
    await page.setViewportSize({ width: 844, height: 390 });
    await tree(page).getByRole("button", { name: "index.json", exact: true }).tap();
    await footer.getByRole("button", { name: "Open in Review" }).waitFor();
    await assertTappable(page, ".details-footer button");
    if (shots) await page.screenshot({ path: `${shots}/drawer-sideways.png` });
    await page.setViewportSize({ width: 390, height: 844 });
    await assertTappable(page, ".details-footer button");
    if (shots) await page.screenshot({ path: `${shots}/drawer-phone.png` });
    await footer.getByRole("button", { name: "Delete index.json" }).tap();
    await dialog(page).getByRole("button", { name: "Delete file", exact: true }).tap();
    await page.locator("#details-drawer[open]").waitFor({ state: "detached" });
    await row(page, "index.json").waitFor({ state: "detached" });
  });
  await test.step("Restore the changes after a reload and delete the rest", async () => {
    // Longer than the app waits before it saves.
    await page.waitForTimeout(1500);
    await page.reload();
    await page.waitForFunction(() => window.acornWorkspace && window.acornDetails);
    await openTree(page, tap);
    assert.deepEqual(
      await tree(page).locator(".file-row > .file-leaf").allTextContents(),
      ["field notes.md", "plan.md", "site.png"],
      "The changes are saved",
    );
    await page.waitForFunction(
      () => document.querySelector(".loaded-tree .file-thumb")?.naturalWidth > 0,
    );
    assert.deepEqual(await tree(page).locator(".tree-folder > summary").allTextContents(), [today]);
    for (const file of ["field notes.md", "plan.md", "site.png"]) {
      await action(page, "Delete", file).tap();
      await dialog(page).getByRole("button", { name: "Delete file", exact: true }).tap();
      await dialog(page).waitFor({ state: "detached" });
    }
    await page.locator(".loaded-tree").waitFor({ state: "detached" });
    await phone.close();
  });
  // With a keyboard, in Review: unsaved changes follow a renamed file, and Save writes to its new name.
  const desktop = await browser.newContext({
    viewport: { width: 1280, height: 900 },
    reducedMotion: "reduce",
  });
  const review = await openPage(desktop);
  const click = (locator) => locator.click();
  await test.step("Rename, save and delete with the keyboard in Review", async () => {
    await addFiles(review, click, [
      ["one.md", "text/markdown", "# One\n"],
      ["two.md", "text/markdown", "# Two\n"],
    ]);
    await review.locator('nav a[title="Review"]').click();
    await openTree(review, click);
    await tree(review).getByRole("button", { name: "one.md", exact: true }).click();
    const editor = review.locator("#content-editor .cm-content, .cm-content").first();
    await editor.filter({ hasText: "# One" }).waitFor();
    await editor.click();
    await review.keyboard.press("ControlOrMeta+End");
    await review.keyboard.type("Unsaved line");
    await action(review, "Rename", "one.md").press("Enter");
    await review.waitForFunction(() => document.activeElement?.id === "file-dialog-focus");
    await review.keyboard.press("ControlOrMeta+a");
    await review.keyboard.type("renamed");
    await review.keyboard.press("Enter");
    await row(review, "renamed.md").waitFor();
    assert.match(await editor.textContent(), /Unsaved line/, "Renaming keeps unsaved changes");
    assert.equal(
      await tree(review)
        .getByRole("button", { name: "renamed.md", exact: true })
        .getAttribute("aria-pressed"),
      "true",
      "The renamed file stays selected",
    );
    await review.getByRole("button", { name: /^Save/ }).first().click();
    await tree(review).getByRole("button", { name: "two.md", exact: true }).click();
    await editor.filter({ hasText: "# Two" }).waitFor();
    await tree(review).getByRole("button", { name: "renamed.md", exact: true }).click();
    await editor.filter({ hasText: "Unsaved line" }).waitFor();
    await action(review, "Delete", "renamed.md").press("Enter");
    await review.waitForFunction(() => document.activeElement?.textContent === "Keep");
    await review.keyboard.press("Escape");
    await dialog(review).waitFor({ state: "detached" });
    await review.waitForFunction(
      () => document.activeElement?.getAttribute("aria-label") === "Delete renamed.md",
    );
    await review.keyboard.press("Enter");
    await dialog(review).getByRole("button", { name: "Delete file", exact: true }).press("Enter");
    await row(review, "renamed.md").waitFor({ state: "detached" });
    await review.waitForFunction(
      () => !document.querySelector(".cm-content")?.textContent.includes("Unsaved line"),
    );
    await review.waitForFunction(() => document.activeElement?.matches(".loaded-tree > summary"));
    assert.equal(await row(review, "two.md").count(), 1);
  });
  await test.step("Offer no buttons for the files of the sample", async () => {
    // The sample is read again from its original, so its files cannot be renamed or deleted one by one.
    await review.locator('nav a[title="Home"]').click();
    await review
      .getByRole("button", { name: /sample/i })
      .first()
      .click();
    await review
      .locator(".sidebar-session")
      .filter({ hasNotText: /(^|\D)1 file/ })
      .waitFor({ state: "attached" });
    await review.locator('nav a[title="Portfolio"]').click();
    await openTree(review, click);
    await tree(review)
      .locator(".tree-folder")
      .filter({ hasText: "Sample data" })
      .first()
      .waitFor({ state: "attached" });
    assert.equal(
      await tree(review).locator(".file-action").count(),
      2,
      "Only the added file has buttons",
    );
    if (shots) await review.screenshot({ path: `${shots}/files-desktop.png` });
    await desktop.close();
  });
  await test.step("Keep loading files when Home is left at once", async () => {
    // Leaving Home at once does not drop files that are still loading.
    const hurried = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      reducedMotion: "reduce",
    });
    const leaving = await openPage(hurried);
    await leaving.getByRole("button", { name: "Open file or folder" }).click();
    // The change event starts the load; the page is left as soon as the app has the files.
    await leaving.evaluate(() => {
      const lookup = window.acornWorkspace.localSources;
      window.acornWorkspace.localSources = async () => {
        document.querySelector('nav a[title="Settings"]').click();
        await new Promise((done) => setTimeout(done, 300));
        return lookup();
      };
    });
    const pending = leaving.waitForEvent("filechooser").then((chooser) =>
      chooser.setFiles({
        name: "late.md",
        mimeType: "text/markdown",
        buffer: Buffer.from("# Late\n"),
      }),
    );
    await Promise.all([
      leaving.getByRole("button", { name: "Files", exact: true }).click(),
      pending,
    ]);
    await leaving
      .locator(".sidebar-session")
      .filter({ hasText: "1 file" })
      .waitFor({ state: "attached" });
    assert.match(leaving.url(), /settings/, "The page was left before the files loaded");
    await hurried.close();
  });
  // Files still being read when Home is left load as well. Reads wait until the test lets them go on.
  const reading = await browser.newContext({
    viewport: { width: 1280, height: 900 },
    reducedMotion: "reduce",
  });
  await reading.addInitScript(() => {
    const read = File.prototype.arrayBuffer;
    let gate = Promise.withResolvers();
    let held = 0;
    window.heldReads = () => held;
    window.holdReads = () => {
      gate = Promise.withResolvers();
      held = 0;
    };
    window.releaseReads = () => gate.resolve();
    File.prototype.arrayBuffer = async function () {
      held += 1;
      await gate.promise;
      return read.call(this);
    };
  });
  const slow = await openPage(reading);
  const visit = (title) => slow.locator(`nav a[title="${title}"]`).click();
  const openSlowly = async (name, mimeType, content) => {
    await visit("Home");
    await slow.evaluate(() => window.holdReads());
    await slow.getByRole("button", { name: "Open file or folder" }).click();
    const chosen = slow
      .waitForEvent("filechooser")
      .then((chooser) => chooser.setFiles({ name, mimeType, buffer: Buffer.from(content) }));
    await Promise.all([slow.getByRole("button", { name: "Files", exact: true }).click(), chosen]);
    await slow.waitForFunction(() => window.heldReads() > 0);
  };
  await test.step("Show the buckets of a configuration once Home is open again", async () => {
    // An ACRE configuration waits for Home, which then shows its buckets and wikis.
    await openSlowly(
      "buckets.acorn.yaml",
      "application/yaml",
      await readFile(
        new URL("../../scripts/fixtures/acre-buckets.acorn.yaml", import.meta.url),
        "utf8",
      ),
    );
    await visit("Settings");
    await slow.evaluate(() => window.releaseReads());
    await slow.getByText("Review its buckets and wikis on Home").first().waitFor();
    await visit("Home");
    await slow.getByRole("region", { name: "Configured buckets and wikis" }).waitFor();
  });
  await test.step("Load files while other pages are visited", async () => {
    // Only looking at other pages is no reason to leave the files out.
    await openSlowly("first.md", "text/markdown", "# First\n");
    const pages = await slow
      .locator('nav[aria-label="Primary"] a[title]')
      .evaluateAll((links) =>
        links.map((link) => link.title).filter((title) => title !== "Settings"),
      );
    assert.ok(pages.length > 8, `Pages in the sidebar: ${pages}`);
    for (const title of [...pages, "Settings"]) await visit(title);
    await slow.evaluate(() => window.releaseReads());
    await slow
      .locator(".sidebar-session")
      .filter({ hasText: "1 file" })
      .waitFor({ state: "attached" });
    assert.match(slow.url(), /settings/, "The page was left before the file was read");
    await slow.getByText("1 files loaded").first().waitFor();
  });
  await test.step("Show how the load ends after coming back to Home", async () => {
    // Home shows how the load ends for someone who comes back to it.
    await openSlowly("second.md", "text/markdown", "# Second\n");
    await visit("Settings");
    await visit("Home");
    await slow.evaluate(() => window.releaseReads());
    await slow.locator(".load-status").getByText("1 files loaded").waitFor();
    await openTree(slow, click);
    await tree(slow).getByRole("button", { name: "second.md", exact: true }).waitFor();
  });
  await test.step("Keep text written while files were read", async () => {
    // Text written while the files were being read stays.
    await openSlowly("third.md", "text/markdown", "# Third\n");
    await visit("Review");
    await slow.locator(".cm-content").filter({ hasText: "# Second" }).click();
    await slow.keyboard.press("ControlOrMeta+End");
    await slow.keyboard.insertText("Written meanwhile");
    await slow.evaluate(() => window.releaseReads());
    await slow.getByText("The opened files were not loaded").first().waitFor();
    assert.match(
      await slow.locator(".cm-content").textContent(),
      /# Second.*Written meanwhile/,
      "New text is kept",
    );
    await openTree(slow, click);
    assert.equal(await row(slow, "third.md").count(), 0);
    // So does text pasted on another tool's page, which belongs to no file.
    await slow.getByText("The opened files were not loaded").first().waitFor({ state: "hidden" });
    await openSlowly("fourth.md", "text/markdown", "# Fourth\n");
    await visit("Convert");
    await slow.locator("#content-editor").click();
    await slow.keyboard.press("ControlOrMeta+a");
    await slow.keyboard.insertText('{"name": "Pasted"}');
    await slow.evaluate(() => window.releaseReads());
    await slow.getByText("The opened files were not loaded").first().waitFor();
    assert.match(await slow.locator("#content-editor").textContent(), /Pasted/);
    assert.equal(await row(slow, "fourth.md").count(), 0);
    await reading.close();
  });
  await test.step("Remove the bookmark of a renamed file from the drawer", async () => {
    // A bookmark follows a renamed index file out of Portfolio, and the drawer can still remove it.
    const kept = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      reducedMotion: "reduce",
    });
    const saved = await openPage(kept);
    const activity = await readFile(
      new URL("../../../../tests/fixtures/data/valid_project/index.json", import.meta.url),
      "utf8",
    );
    await addFiles(saved, click, [
      ["index.json", "application/json", activity],
      ["notes.md", "text/markdown", "# Notes\n"],
    ]);
    await saved.locator('nav a[title="Portfolio"]').click();
    await saved.locator(".catalog-activity-section .planning-bookmark-toggle").first().click();
    await openTree(saved, click);
    await action(saved, "Rename", "index.json").click();
    await saved.locator("#file-dialog-focus").fill("site");
    await saved.keyboard.press("Enter");
    await saved
      .locator(".page-empty")
      .getByText("The loaded activities have other file names.")
      .waitFor();
    await saved.locator('nav a[title="Home"]').click();
    await openTree(saved, click);
    await tree(saved).getByRole("button", { name: "site.json", exact: true }).click();
    const bookmark = saved.locator(".details-drawer .planning-bookmark-toggle");
    assert.equal(await bookmark.getAttribute("aria-pressed"), "true");
    await bookmark.click();
    await bookmark.waitFor({ state: "detached" });
    await kept.close();
  });
  await test.step("Keep new files when a device folder named for today is refreshed", async () => {
    // New files stay out of a device folder that has today's date for a name, so refreshing it keeps them.
    const dated = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      reducedMotion: "reduce",
    });
    // Chromium's own folder picker cannot be automated; without it the app uses a file input.
    await dated.addInitScript(() => {
      delete window.showDirectoryPicker;
    });
    const device = await openPage(dated);
    const day = await todayFolder(device);
    const parent = await mkdtemp(join(tmpdir(), "acorn-dated-"));
    try {
      await mkdir(join(parent, day));
      await writeFile(join(parent, day, "notes.md"), "# Notes\n");
      const choose = (button) =>
        Promise.all([
          device.waitForEvent("filechooser").then((chooser) => chooser.setFiles(join(parent, day))),
          button.click(),
        ]);
      await device.getByRole("button", { name: "Open file or folder" }).click();
      await choose(device.getByRole("button", { name: "Folder", exact: true }));
      await device
        .locator(".sidebar-session")
        .filter({ hasText: /(^|\D)1 file/ })
        .waitFor({ state: "attached" });
      await device.locator('nav a[title="Convert"]').click();
      await device.locator("#content-editor").click();
      await device.keyboard.press("ControlOrMeta+a");
      await device.keyboard.insertText('{"name": "Site"}');
      await device.locator(".tool-settings > summary").click();
      for (const [group, choice] of [
        ["Input standard", "ANY"],
        ["Output format", "YAML"],
      ])
        await device
          .getByRole("group", { name: group, exact: true })
          .getByRole("button", { name: choice, exact: true })
          .click();
      await device.locator("#tool-run").click();
      await device.getByText(`Added ${day}-2/notes.yaml in workspace.`).first().waitFor();
      await device.locator('nav a[title="Home"]').click();
      await writeFile(join(parent, day, "more.md"), "# More\n");
      await choose(
        device.locator(".local-sources").getByRole("button", { name: "Refresh…", exact: true }),
      );
      await device.getByText(`Refreshed ${day}: 2 files.`).first().waitFor();
      await device
        .locator(".sidebar-session")
        .filter({ hasText: "3 files" })
        .waitFor({ state: "attached" });
      await openTree(device, click);
      assert.equal(
        await row(device, "notes.yaml").count(),
        1,
        "Refreshing the device folder keeps the converted file",
      );
      if (shots)
        await device.screenshot({ path: `${shots}/dated-device-folder.png`, fullPage: true });
    } finally {
      await rm(parent, { recursive: true, force: true });
    }
  });
  assert.deepEqual(errors, []);
});
