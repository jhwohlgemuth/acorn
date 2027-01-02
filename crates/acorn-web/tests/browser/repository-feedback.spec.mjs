// Repository loading progress, a complete mid-size graph and browser storage estimates. Pictures go to target/repository-feedback.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { repository } from "./support/inputs.mjs";
import { test } from "./support/test.mjs";

const output = resolve(repository, "target/repository-feedback");
const seed = JSON.parse(
  await readFile(new URL("../../assets/examples/publications.json", import.meta.url), "utf8"),
);
const sha = "a".repeat(40);
const files = Array.from({ length: 32 }, (_, index) => {
  const activity = structuredClone(seed);
  activity.meta.identifier = `feedback-${index}`;
  activity.meta.pid = `10.5072/feedback-${index}`;
  for (const entry of activity.logbook.entries) entry.projectId = activity.meta.identifier;
  return { path: `project-${index}/index.json`, content: JSON.stringify(activity) };
});

test("A repository shows its loading progress, its graph and the storage it takes", async ({
  app: { origin, prefix },
  browser,
  browserName,
}) => {
  test.setTimeout(120_000);
  const page = await browser.newPage({
    viewport: { width: 1440, height: 900 },
    reducedMotion: "reduce",
  });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.addInitScript(() => {
    window.estimateAvailable = true;
    Object.defineProperty(Object.getPrototypeOf(navigator.storage), "estimate", {
      value: async () =>
        window.estimateAvailable ? { usage: 6 * 1024 ** 3, quota: 300 * 1024 ** 3 } : {},
    });
  });
  let releaseFile;
  const blocked = new Promise((resolve) => {
    releaseFile = resolve;
  });
  let requested = 0;
  await page.route("https://gitlab.example.test/api/**", async (route) => {
    const url = route.request().url();
    let body;
    // GraphQL reports no project, so loading falls back to the REST endpoints below.
    if (url.endsWith("/api/graphql")) body = { data: { project: null } };
    else if (url.endsWith("/group%2Ffixture")) body = { id: 42, default_branch: "main" };
    else if (url.includes("/commits/")) body = { id: sha };
    else if (url.includes("/repository/tree?"))
      body = files.map((file) => ({ type: "blob", path: file.path }));
    else {
      // Files download in parallel: answer the first request and hold every other one, so progress stops at one file.
      requested += 1;
      if (requested > 1) await blocked;
      const path = decodeURIComponent(url.split("/repository/files/")[1].split("/raw?")[0]);
      body = files.find((file) => file.path === path).content;
    }
    await route.fulfill({
      contentType: "application/json",
      headers: { "Access-Control-Allow-Origin": "*" },
      body: typeof body === "string" ? body : JSON.stringify(body),
    });
  });
  await test.step("Show the progress of loading a repository", async () => {
    await page.goto(`${origin}${prefix}/`);
    await page.locator(".remote-entry > summary").click();
    await page
      .getByRole("combobox", { name: "Repository or URL", exact: true })
      .fill("https://gitlab.example.test/group/fixture");
    await page.getByRole("button", { name: "Add / refresh bucket", exact: true }).click();
    await page
      .locator(".bucket-progress")
      .getByText("Downloading research files · 1 of 32 files", { exact: true })
      .waitFor();
    assert.equal(
      await page
        .getByRole("progressbar", { name: "Repository files downloaded" })
        .getAttribute("value"),
      "1",
    );
    await page.screenshot({ path: resolve(output, `${browserName}-progress.png`) });
    releaseFile();
    await page
      .locator(".notifications .notification-text")
      .getByText(/32 files/)
      .waitFor({ timeout: 60000 });
  });
  await test.step("Draw all of a mid-size graph", async () => {
    await page.locator('nav a[title="Graph"]').click();
    // This graph fits the 1,500-entity and 3,000-relationship diagram budget, so all of it is drawn. graph.spec.mjs exceeds the budget.
    await page.locator(".graph-node").first().waitFor();
    const [entities, relationships] = (await page.locator(".graph-count").innerText())
      .match(/from (\d+) entities and (\d+) relationships/)
      .slice(1)
      .map(Number);
    assert.ok(
      entities > files.length * 2 && relationships > entities,
      `the fixture is a mid-size graph (${entities} entities, ${relationships} relationships)`,
    );
    assert.equal(await page.locator(".graph-node").count(), entities);
    assert.equal(await page.locator(".graph-edge").count(), relationships);
    await page.getByRole("tab", { name: "Entities", exact: true }).click();
    assert.equal(await page.locator(".graph-item").count(), entities);
    await page.locator(".graph-item button").last().click();
    await page.locator(".graph-node.selected").first().waitFor();
    await page.screenshot({ path: resolve(output, `${browserName}-graph.png`) });
  });
  await test.step("Show storage estimates over 4 GiB and say when there is none", async () => {
    await page.locator('nav a[title="Settings"]').click();
    await page.locator("#browser-storage > summary").click();
    await page
      .getByText("6.0 GiB of about 300.0 GiB", { exact: true })
      .waitFor()
      .catch(async (error) => {
        console.error(
          "Storage state:",
          await page.locator("#browser-storage").innerText(),
          await page.evaluate(async () => ({
            estimate: await navigator.storage.estimate(),
            status: await window.acornWorkspaceStorage.status(),
            errors: window.estimateAvailable,
          })),
        );
        await page.screenshot({ path: resolve(output, `${browserName}-storage-failure.png`) });
        throw error;
      });
    const storageProgress = page.getByRole("progressbar", { name: "Site storage used" });
    assert.equal(await storageProgress.getAttribute("max"), String(300 * 1024 ** 3));
    await page.screenshot({ path: resolve(output, `${browserName}-storage.png`) });
    await page.evaluate(() => {
      window.estimateAvailable = false;
    });
    await page.getByRole("button", { name: /Refresh.*estimate/ }).click();
    await page
      .getByText("Site usage estimate unavailable in this browser.", { exact: true })
      .waitFor();
    assert.equal(await storageProgress.count(), 0);
  });
  assert.deepEqual(errors, []);
});
