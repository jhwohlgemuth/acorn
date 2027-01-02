// Browser storage of the built app: sample data is saved to IndexedDB, survives a reload and can be deleted.
import assert from "node:assert/strict";
import { test } from "./support/test.mjs";

test.use({ missingStatus: 404 });
test("Sample data is saved to IndexedDB, restored and deleted", async ({
  app: { origin, prefix },
  browser,
}) => {
  test.setTimeout(120_000);
  const page = await browser.newPage();
  page.setDefaultTimeout(20000);
  const session = page.locator(".sidebar-session");
  const label = await test.step("Save the sample", async () => {
    await page.goto(`${origin}${prefix}/`);
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    const summary = session.getByText(/[1-9]\d* activities · [1-9]\d* files/);
    await summary.waitFor();
    const label = await summary.innerText();
    const fileCount = Number(label.match(/(\d+) files/)?.[1]);
    await page.waitForFunction(
      async (count) => (await window.acornWorkspaceStorage.restore())?.files?.length === count,
      fileCount,
    );
    const saved = await page.evaluate(async () => ({
      status: await window.acornWorkspaceStorage.status(),
      legacy: localStorage.getItem("acorn.workspace.v1"),
    }));
    assert.ok(saved.status.bytes > 0);
    assert.equal(saved.legacy, null);
    return label;
  });
  await test.step("Keep every file in the overlay of schema 3", async () => {
    // Sample data has no repository bucket, so no body is stored by blob id.
    const schema = await page.evaluate(async () => {
      const settled = (request) =>
        new Promise((resolve, reject) => {
          request.onsuccess = () => resolve(request.result);
          request.onerror = () => reject(request.error);
        });
      const db = await settled(indexedDB.open("acorn.workspace"));
      const count = (store) => settled(db.transaction(store).objectStore(store).count());
      const result = {
        version: db.version,
        stores: Array.from(db.objectStoreNames).sort(),
        blobs: await count("blobs"),
        manifests: await count("manifests"),
      };
      db.close();
      return result;
    });
    assert.deepEqual(schema, {
      version: 3,
      stores: ["blobs", "files", "manifests", "state"],
      blobs: 0,
      manifests: 0,
    });
  });
  await test.step("Restore the sample after a reload", async () => {
    await page.reload();
    await session.getByText(label, { exact: true }).waitFor();
  });
  await test.step("Delete all data", async () => {
    await page.locator('nav a[title="Settings"]').click();
    await page.getByRole("button", { name: "Delete all data" }).click();
    await page.waitForFunction(async () => (await window.acornWorkspaceStorage.restore()) === null);
  });
});
