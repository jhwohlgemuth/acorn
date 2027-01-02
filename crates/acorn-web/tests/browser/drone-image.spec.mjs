// Drone project images: Portfolio and the details drawer offer catalog drone renders for a record with an `ACORN model` keyword.
// Pictures go to target/drone-image.
import assert from "node:assert/strict";
import { mkdir, readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { repository } from "./support/inputs.mjs";
import { test } from "./support/test.mjs";

const output = resolve(repository, "target/drone-image");
const templates = new URL("../../assets/templates/", import.meta.url);
const campaign = JSON.parse(
  await readFile(new URL("drone-campaign/index.json", templates), "utf8"),
);
campaign.meta.keywords = [
  {
    subject: "DJI Matrice 350 RTK",
    subjectScheme: "ACORN model",
    valueUri: "acorn:drone/dji-matrice-350-rtk",
  },
];
const campaignText = `${JSON.stringify(campaign, null, 2)}\n`;
const illustration = await readFile(
  new URL("illustrations/drone-survey-multirotor.svg", templates),
  "utf8",
);
const plain = {
  ...campaign,
  title: "Ground transect",
  meta: { ...campaign.meta, identifier: "ground-transect", keywords: [] },
};
// Files in path order, as a restored workspace requires.
const files = [
  { path: "flight/00.svg", content: illustration },
  { path: "flight/index.json", content: campaignText },
  { path: "ground/index.json", content: `${JSON.stringify(plain, null, 2)}\n` },
];
const validations = Object.fromEntries(
  files
    .filter((file) => file.path.endsWith(".json"))
    .map((file) => [file.path, { valid: true, value: JSON.parse(file.content) }]),
);
const workspace = { files, selected: "flight/index.json", skipped: 0, validations };
const title = campaign.title;
const templateCaption = campaign.meta.media[0].caption;

test("A drone project takes its pictures from the model catalog", async ({
  app: { origin, prefix },
  browser,
}) => {
  test.setTimeout(240_000);
  await mkdir(output, { recursive: true });
  const page = await browser.newPage({
    viewport: { width: 1440, height: 900 },
    acceptDownloads: true,
  });
  const errors = [];
  const requests = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("request", (request) => requests.push(request.url()));
  const models = () =>
    requests
      .filter((url) => url.includes("/Assets/Models/"))
      .map((url) => new URL(url).pathname.replace(/^.*\/Assets\/Models\//, ""));
  const card = page
    .locator(".catalog-activity-item")
    .filter({ has: page.locator('[data-path="flight/index.json"]') })
    .first();
  const open = page.getByRole("button", { name: `Select image for ${title}` });
  const cover = () =>
    card
      .locator("img.catalog-activity-cover, img.catalog-activity-thumb")
      .first()
      .getAttribute("src");
  const dialog = page.getByRole("dialog", { name: `Choose an image for ${title}` });
  const aircraft = dialog.getByRole("group", { name: "Aircraft" });
  const previews = (suffix) =>
    page.waitForFunction(
      (end) => {
        const images = [...document.querySelectorAll(".drone-image-option img")];
        return (
          images.length === 35 &&
          images.every((image) => image.getAttribute("src").endsWith(end)) &&
          images[0].complete &&
          images[0].naturalWidth === 220
        );
      },
      suffix,
      { timeout: 15000 },
    );
  const pick = async (names, view) => {
    // The drones the record already shows are ticked once the list loads.
    await aircraft.getByRole("checkbox").first().waitFor();
    for (const box of await aircraft.getByRole("checkbox", { checked: true }).all())
      await box.evaluate((input) => input.click());
    for (const name of names) await aircraft.getByRole("checkbox", { name }).check();
    const option = dialog.getByRole("button", { name: view, exact: true });
    await option.click();
    assert.equal(await option.getAttribute("aria-pressed"), "true");
    await previews(view === "Top" ? "-small-top.png.bin" : "-small.png.bin");
  };
  const drawer = page.locator("#details-drawer");
  const captions = () => drawer.locator(".details-images figcaption").allInnerTexts();
  const drawerOpen = drawer.getByRole("button", { name: `Select image for ${title}` });
  const render = "flight/acorn-render-dji-matrice-350-rtk-front.png";
  const latest = "flight/acorn-render-skydio-x10-top.png";
  await test.step("Offer the picker only for a record with an aircraft", async () => {
    await page.goto(`${origin}${prefix}/portfolio`);
    await page.getByText("No research activities loaded").waitFor({ timeout: 120000 });
    // The live channel ignores messages until the saved workspace has been restored, so repeat until Portfolio lists the record.
    await page.evaluate((payload) => {
      const channel = new BroadcastChannel("acorn.v1.message.workspace");
      const send = () => channel.postMessage({ sender: "drone-image.spec", payload });
      const timer = setInterval(
        () =>
          document.querySelector('[data-path="flight/index.json"]')
            ? (clearInterval(timer), channel.close())
            : send(),
        500,
      );
      send();
    }, workspace);
    await open.first().waitFor();
    assert.equal(
      await page.getByRole("button", { name: "Select image for Ground transect" }).count(),
      0,
      "records without an aircraft get no picker",
    );
    assert.deepEqual(models(), [], "nothing is fetched before the picker opens");
  });
  await test.step("Place the picker beside the bookmark in both layouts", async () => {
    // In both layouts the picker sits just right of the bookmark, on its line, and clear of the title and picture.
    const layouts = page.getByRole("group", { name: "Portfolio layout" });
    for (const layout of ["Cards", "List"]) {
      await layouts.getByRole("button", { name: layout }).click();
      const boxes = await card.evaluate((item) => {
        const box = (element) => {
          const { top, bottom, left, right } = element.getBoundingClientRect();
          return { top, bottom, left, right };
        };
        const title = document.createRange();
        title.selectNodeContents(
          item.querySelector(".catalog-activity-card-title, .catalog-activity-title"),
        );
        const [bookmark, picker] = [
          ...item.querySelectorAll(".catalog-activity-bookmark button"),
        ].map(box);
        return {
          layout: item.dataset.layout,
          bookmark,
          picker,
          title: box(title),
          picture: box(item.querySelector("img")),
        };
      });
      const { bookmark, picker, picture } = boxes;
      assert.equal(boxes.layout, layout.toLowerCase());
      assert.ok(
        Math.abs(bookmark.top - picker.top) < 1 &&
          picker.left >= bookmark.right &&
          picker.left - bookmark.right <= 8,
        JSON.stringify(boxes),
      );
      assert.ok(boxes.title.right <= bookmark.left, JSON.stringify(boxes));
      if (layout === "Cards") {
        assert.ok(bookmark.top >= picture.bottom, JSON.stringify(boxes));
        await card.screenshot({ path: resolve(output, "cards.png") });
      }
    }
  });
  const before = await cover();
  await test.step("Inspect the choices and cancel", async () => {
    // Open, inspect, cancel with Escape: focus returns and nothing changes.
    await open.first().click();
    await dialog.waitFor();
    await aircraft.getByRole("checkbox").first().waitFor();
    assert.equal(await aircraft.getByRole("checkbox").count(), 35);
    await page.waitForFunction(
      () => document.querySelector(".drone-image-option img")?.naturalWidth === 220,
      null,
      { timeout: 15000 },
    );
    const own = aircraft.getByRole("checkbox").first();
    assert.match(
      await own.evaluate((input) => input.closest("label").innerText),
      /DJI Matrice 350 RTK\s+This record's aircraft/,
    );
    assert.equal(await own.isChecked(), true, "the record's aircraft is preselected");
    const front = dialog
      .getByRole("group", { name: "View" })
      .getByRole("button", { name: "Front" });
    assert.equal(await front.getAttribute("aria-pressed"), "true");
    assert.equal(await front.locator("svg").count(), 1, "each view shows an icon beside its name");
    assert.deepEqual(
      models().filter((path) => !/-small(?:-top)?\.png\.bin$/.test(path)),
      ["runtime.json"],
      "only the manifest and thumbnails load",
    );
    await page.screenshot({ path: resolve(output, "dialog.png") });
    await page.keyboard.press("Escape");
    await dialog.waitFor({ state: "detached" });
    assert.equal(
      await open.first().evaluate((button) => button === document.activeElement),
      true,
      "focus returns to the trigger",
    );
    assert.equal(await cover(), before, "cancel changes nothing");
  });
  await test.step("Choose a top view from Portfolio", async () => {
    // Choose the Skydio X10 top view from Portfolio; the switch also changes the previews.
    await open.first().click();
    await dialog.waitFor();
    await pick([/Skydio X10/], "Top");
    await dialog.getByRole("button", { name: "Use image" }).click();
    await dialog.waitFor({ state: "detached" });
    await page.waitForFunction((previous) => {
      const image = document.querySelector(
        '.catalog-activity-item:has([data-path="flight/index.json"]) img',
      );
      return image && image.getAttribute("src") !== previous;
    }, before);
    assert.match(await cover(), /^data:image\/png;base64,/);
    assert.deepEqual(
      models().filter(
        (path) => !/-small(?:-top)?\.png\.bin$/.test(path) && path !== "runtime.json",
      ),
      ["drones/previews/skydio-x10-top.png.bin"],
      "only the chosen render is fetched",
    );
    assert.equal(
      models().filter((path) => path === "runtime.json").length,
      1,
      "the manifest loads once",
    );
    await page.screenshot({ path: resolve(output, "portfolio.png") });
  });
  await test.step("Replace the render from the details drawer", async () => {
    // The details drawer shows the render first, keeps the template image and offers the picker too.
    await card.locator('[data-path="flight/index.json"]').click();
    await drawer.waitFor();
    assert.deepEqual(await captions(), [
      "Illustrative render of the Skydio X10, top view",
      templateCaption,
    ]);
    await drawerOpen.click();
    await dialog.waitFor();
    await dialog.getByRole("button", { name: "Use image" }).click();
    await dialog.waitFor({ state: "detached" });
    await page.waitForFunction(() =>
      document
        .querySelector("#details-drawer .details-images figcaption")
        ?.textContent.includes("DJI Matrice 350 RTK"),
    );
    assert.deepEqual(
      await captions(),
      ["Illustrative render of the DJI Matrice 350 RTK, front view", templateCaption],
      "a new choice replaces the earlier render",
    );
    await page.screenshot({ path: resolve(output, "details.png") });
  });
  await test.step("Align the buttons of the drawer", async () => {
    // Select and Present share one row, lower than the tabs, at the right edge, nearer the image than the text below it.
    const gaps = await drawer.evaluate((panel) => {
      const box = (element) => element.getBoundingClientRect();
      const tools = panel.querySelector(".details-tools");
      const [select, button] = [...tools.querySelectorAll(":scope>button")].map(box);
      const gallery = box(panel.querySelector(".details-images"));
      const next = box(tools.nextElementSibling);
      return {
        above: button.top - gallery.bottom,
        below: next.top - button.bottom,
        right: Math.abs(gallery.right - button.right),
        row: Math.abs(select.top - button.top),
        tab: box(panel.querySelector("[role=tab]")).height - button.height,
      };
    });
    assert.ok(
      gaps.right <= 1 &&
        gaps.above >= 0 &&
        gaps.above < gaps.below &&
        gaps.below >= 12 &&
        gaps.row < 1 &&
        gaps.tab > 0,
      JSON.stringify(gaps),
    );
  });
  await test.step("Keep the record when a render does not load", async () => {
    // A failed fetch keeps the dialog open with a message and leaves the record untouched.
    await page.route("**/previews/*-front.png.bin", (route) => route.abort());
    await drawerOpen.click();
    await dialog.waitFor();
    await pick([/Skydio X10/], "Front");
    await dialog.getByRole("button", { name: "Use image" }).click();
    await dialog.getByText("could not load", { exact: false }).waitFor();
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await dialog.waitFor({ state: "detached" });
    await page.unroute("**/previews/*-front.png.bin");
    assert.deepEqual(await captions(), [
      "Illustrative render of the DJI Matrice 350 RTK, front view",
      templateCaption,
    ]);
    await page.getByRole("button", { name: "Close details" }).click();
  });
  await test.step("Store the render and restore it after a reload", async () => {
    // Storage (IndexedDB) holds the render file in place of the earlier one, and it survives a reload.
    await page.waitForFunction(
      (path) =>
        JSON.parse(localStorage.getItem("acorn.v1.workspace.changed") || "{}").paths?.includes(
          path,
        ),
      render,
    );
    const notice = await page.evaluate(() =>
      JSON.parse(localStorage.getItem("acorn.v1.workspace.changed")),
    );
    assert.deepEqual(notice.paths.toSorted(), [
      "flight/00.svg",
      render,
      "flight/index.json",
      "ground/index.json",
    ]);
    assert.ok(
      notice.removed.includes("flight/acorn-render-skydio-x10-top.png"),
      "the earlier render file is removed",
    );
    await page.reload();
    await card.locator('[data-path="flight/index.json"]').waitFor({ timeout: 60000 });
    // Restored raster files come back as blob URLs from the asset registry.
    assert.match(
      await cover(),
      /^(?:data:image\/png;base64,|blob:)/,
      "the chosen render survives a reload",
    );
    await card.locator('[data-path="flight/index.json"]').click();
    await drawer.waitFor();
    assert.deepEqual(
      await captions(),
      ["Illustrative render of the DJI Matrice 350 RTK, front view", templateCaption],
      "the record keeps the render after a reload",
    );
  });
  await test.step("Ask for the manifest again after it failed", async () => {
    // A manifest that could not load is requested again when the picker reopens.
    await page.route("**/Models/runtime.json", (route) => route.abort());
    await drawerOpen.click();
    await dialog.getByRole("alert").filter({ hasText: "could not load" }).waitFor();
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await page.unroute("**/Models/runtime.json");
    await drawerOpen.click();
    await pick([/Skydio X10/], "Top");
  });
  await test.step("Drop a save that is canceled while it loads", async () => {
    // Cancelling while the render is still loading leaves the record as it was.
    let release;
    const released = new Promise((done) => {
      release = done;
    });
    await page.route("**/previews/*-top.png.bin", async (route) => {
      await released;
      await route.continue();
    });
    const late = page.waitForResponse("**/previews/skydio-x10-top.png.bin");
    await dialog.getByRole("button", { name: "Use image" }).click();
    await dialog.getByRole("button", { name: "Saving…" }).waitFor();
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await dialog.waitFor({ state: "detached" });
    release();
    await (await late).finished();
    await page.waitForTimeout(1500);
    assert.deepEqual(
      await captions(),
      ["Illustrative render of the DJI Matrice 350 RTK, front view", templateCaption],
      "a cancelled save is dropped",
    );
    await page.unroute("**/previews/*-top.png.bin");
  });
  await test.step("Save a render without crypto.subtle", async () => {
    // Plain HTTP at a network address has no crypto.subtle; the render is still checked and saved.
    await page.evaluate(() =>
      Object.defineProperty(crypto, "subtle", { configurable: true, value: undefined }),
    );
    await drawerOpen.click();
    await pick([/Skydio X10/], "Top");
    await dialog.getByRole("button", { name: "Use image" }).click();
    await dialog.waitFor({ state: "detached" });
    await page.waitForFunction(() =>
      document
        .querySelector("#details-drawer .details-images figcaption")
        ?.textContent.includes("Skydio X10"),
    );
    await page.evaluate(() => {
      delete crypto.subtle;
    });
  });
  await test.step("Show several drones at once", async () => {
    // A project may show several drones at once.
    await drawerOpen.click();
    await pick([/DJI Matrice 350 RTK/, /Skydio X10/], "Top");
    await page.screenshot({ path: resolve(output, "several.png") });
    await dialog.getByRole("button", { name: "Use 2 images" }).click();
    await dialog.waitFor({ state: "detached" });
    await page.waitForFunction(
      () => document.querySelectorAll("#details-drawer .details-images figcaption").length === 3,
    );
    assert.deepEqual(
      await captions(),
      [
        "Illustrative render of the DJI Matrice 350 RTK, top view",
        "Illustrative render of the Skydio X10, top view",
        templateCaption,
      ],
      "each selected drone gets an image",
    );
    await page.getByRole("button", { name: "Close details" }).click();
    await page.waitForFunction(
      (path) =>
        JSON.parse(localStorage.getItem("acorn.v1.workspace.changed") || "{}").paths?.includes(
          path,
        ),
      latest,
    );
  });
  await test.step("Show the new image in Review", async () => {
    // Review shows the selected record with its new image.
    await page.locator('a[href$="/review"]').first().click();
    await page.waitForFunction(() =>
      document
        .querySelector(".cm-content")
        ?.textContent.includes("acorn-render-skydio-x10-top.png"),
    );
  });
  await test.step("Put the renders in the project ZIP", async () => {
    // The project ZIP carries the render.
    await page.goto(`${origin}${prefix}/settings`);
    await page.locator("#app-data summary").click();
    const [download] = await Promise.all([
      page.waitForEvent("download"),
      page.getByRole("button", { name: "Download current project ZIP" }).click(),
    ]);
    const zip = await readFile(await download.path());
    assert.ok(
      zip.includes(latest) && zip.includes("flight/acorn-render-dji-matrice-350-rtk-top.png"),
      "the ZIP includes the render",
    );
  });
  assert.deepEqual(
    requests.filter(
      (url) => !url.startsWith(origin) && !url.startsWith("data:") && !url.startsWith("blob:"),
    ),
    [],
    "no external request",
  );
  assert.deepEqual(errors, []);
});
