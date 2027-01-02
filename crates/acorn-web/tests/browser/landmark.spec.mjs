// The ORNL landmark of the offline globe: its model, credit and removal at both base paths, without external requests.
// Needs the built map in geospatial/dist (`make web-map`). Pictures go to target/ornl-landmark.
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { repository } from "./support/inputs.mjs";
import { pageResponder } from "./support/server.mjs";
import { test } from "./support/test.mjs";

const map = resolve(repository, "crates/acorn-web/geospatial/dist");
const output = resolve(repository, "target/ornl-landmark");
const html = `<!doctype html><html lang="en"><meta charset="utf-8"><title>ORNL landmark</title>
<link rel="stylesheet" href="./map.css"><style>html,body,#geospatial-map{margin:0;width:100%;height:100%;position:relative}</style>
<div id="geospatial-map"></div><script type="module">
import {mount} from './map.js';
window.events=[];
window.bridge=mount(document.getElementById('geospatial-map'),{version:1,projects:[],markers:[],selected:null,theme:'dark'},event=>window.events.push(event));
</script></html>`;
const emptyState = {
  version: 1,
  projects: [],
  markers: [],
  sites: [],
  selected: null,
  theme: "dark",
};
const project = { id: "project", title: "Fixture project", activity_count: 1 };
const marker = {
  id: "https://ror.org/01qz5mb56",
  name: "Fixture",
  references: 1,
  project_ids: [],
  location: { latitude: 47, longitude: 8, country: "Switzerland" },
};
const site = { id: "site:fixture", title: "Fixture site", latitude: 47, longitude: 8 };
const overlay = [
  { id: "document", version: "1.0" },
  { id: "point", position: { cartographicDegrees: [8, 47, 0] }, point: { pixelSize: 9 } },
];

test("The empty globe shows the ORNL landmark until anything is added", async ({
  browser,
  startServer,
}) => {
  test.setTimeout(240_000);
  await mkdir(output, { recursive: true });
  const origin = await startServer(
    pageResponder(html, { "/acorn/": map, "/": map }, ["/", "/acorn/"]),
  );
  for (const prefix of ["/", "/acorn/"]) {
    const picture = (suffix) =>
      resolve(output, `${prefix === "/" ? "root" : "subpath"}${suffix}.png`);
    const page = await browser.newPage({ viewport: { width: 1200, height: 900 } });
    const failures = [],
      external = [];
    page.on("pageerror", (error) => failures.push(error.message));
    page.on("response", (response) => {
      if (response.status() >= 400) failures.push(`${response.status()} ${response.url()}`);
    });
    await page.route("**/*", (route) => {
      if (route.request().url().startsWith(origin)) void route.continue();
      else {
        external.push(route.request().url());
        void route.abort();
      }
    });
    await test.step(`Load the landmark at ${prefix}`, async () => {
      const model = page.waitForResponse(
        (response) => response.url() === `${origin}${prefix}cesium/Assets/Models/ornl-marker.glb`,
      );
      const imagery = page.waitForResponse(
        (response) =>
          response.url().includes("/NaturalEarthII/") && response.url().endsWith(".jpg"),
      );
      await page.goto(`${origin}${prefix}`);
      assert.equal((await model).status(), 200);
      assert.equal((await imagery).status(), 200);
      assert.equal(
        await page
          .locator('.map-layer-widget > summary[aria-label^="Map layers"]')
          .getAttribute("aria-label"),
        "Map layers: Natural Earth II",
      );
      await page.locator("canvas").waitFor();
      await page.locator(".cesium-sceneModePicker-buttonColumbusView").waitFor();
      await page.getByText("ORNL landmark", { exact: false }).waitFor();
      await page.waitForTimeout(1500);
      await page.screenshot({ path: picture("") });
    });
    const credit = page.locator(".map-landmark-credit");
    await test.step(`Remove it once anything is added at ${prefix}`, async () => {
      for (const added of [{ projects: [project] }, { markers: [marker] }, { sites: [site] }]) {
        await page.evaluate((state) => window.bridge.update(state), { ...emptyState, ...added });
        await credit.waitFor({ state: "detached" });
        await page.evaluate((state) => window.bridge.update(state), emptyState);
        await credit.waitFor();
      }
    });
    await test.step(`Remove it under a CZML overlay at ${prefix}`, async () => {
      await page.locator(".map-czml input[type=file]").setInputFiles({
        name: "site.czml",
        mimeType: "application/json",
        buffer: Buffer.from(JSON.stringify(overlay)),
      });
      await credit.waitFor({ state: "detached" });
      await page.screenshot({ path: picture("-overlay") });
      await page.locator(".map-czml").getByRole("button", { name: "Clear overlay" }).click();
      await credit.waitFor();
    });
    await test.step(`Dispose of the map at ${prefix}`, async () => {
      assert.deepEqual(await page.evaluate(() => window.events), []);
      await page.evaluate(() => window.bridge.dispose());
      assert.equal(await page.locator("canvas").count(), 0);
    });
    assert.deepEqual(failures, []);
    assert.deepEqual(external, []);
    await page.close();
  }
});
