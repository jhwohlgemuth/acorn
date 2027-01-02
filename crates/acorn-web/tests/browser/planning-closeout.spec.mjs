// About, Skills and Planning in the built app: verified skill downloads, the sample's plans and a narrow forced-colors layout.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "./support/test.mjs";

test("About, Skills and Planning open with verified downloads and plans", async ({
  app: { origin, prefix },
  browser,
}) => {
  test.setTimeout(120_000);
  const page = await browser.newPage({
    viewport: { width: 1440, height: 900 },
    acceptDownloads: true,
  });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await test.step("Read About", async () => {
    await page.goto(`${origin}${prefix}/`);
    await page.getByRole("link", { name: "About", exact: true }).click();
    for (const heading of [
      "Research and planning in one workspace",
      "Skills and releases",
      "AI-use disclosure",
    ]) {
      await page.getByRole("heading", { name: heading }).waitFor();
    }
  });
  await test.step("Download each skill and compare its digest", async () => {
    await page.getByRole("link", { name: "View Skills" }).click();
    for (const name of ["ACORN", "Planning", "Praxis", "Diagrams"]) {
      await page.getByRole("tab", { name, exact: true }).click();
      const install = page.getByRole("tabpanel").locator(".skill-install");
      if (!(await install.evaluate((details) => details.open)))
        await install.locator(":scope > summary").click();
      const downloadButton = page
        .getByRole("tabpanel")
        .getByRole("button", { name: "Download skill folder" });
      await downloadButton.waitFor();
      const pending = page.waitForEvent("download");
      await downloadButton.click();
      const archive = await pending;
      const digest = createHash("sha256")
        .update(await readFile(await archive.path()))
        .digest("hex");
      assert.ok((await page.locator("main").textContent()).includes(digest));
    }
  });
  await test.step("Show the plans of the sample", async () => {
    await page.getByRole("link", { name: "Home", exact: true }).click();
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await page.getByRole("link", { name: "Planning", exact: true }).click();
    await page.getByRole("tab", { name: "Overview" }).waitFor();
    await page.locator(".planning-plans li").first().waitFor();
    assert.ok((await page.locator(".planning-plans li").count()) > 0);
    assert.match(await page.locator(".planning-modes").textContent(), /Project with planning wiki/);
    assert.match(await page.locator(".planning-modes").textContent(), /Standalone planning wiki/);
    assert.equal(await page.locator(".planning-top").count(), 6);
  });
  await test.step("Return focus to the plan when its drawer closes", async () => {
    const plan = page.locator(".planning-plans li").first().getByRole("button");
    await plan.click();
    await page.getByRole("dialog").waitFor();
    await page.keyboard.press("Escape");
    await page.getByRole("dialog").waitFor({ state: "hidden" });
    assert.equal(await plan.evaluate((node) => node === document.activeElement), true);
  });
  await test.step("Open the other tabs and fit a phone in forced colors", async () => {
    for (const name of ["Phase Tracker", "Graph", "Search"]) {
      await page.getByRole("tab", { name, exact: true }).click();
    }
    await page.setViewportSize({ width: 375, height: 812 });
    await page.emulateMedia({ forcedColors: "active", reducedMotion: "reduce" });
    assert.equal(
      await page.evaluate(() => document.documentElement.scrollWidth > innerWidth),
      false,
    );
  });
  assert.deepEqual(errors, []);
});
