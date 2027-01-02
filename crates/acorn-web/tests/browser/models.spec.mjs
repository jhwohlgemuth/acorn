// SPDX-License-Identifier: MIT
// The checked-in supercomputer model in the installed Cesium, without external requests. Saves its front and rear as pictures.
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { repository } from "./support/inputs.mjs";
import { pageResponder } from "./support/server.mjs";
import { test } from "./support/test.mjs";

const web = resolve(repository, "crates/acorn-web");
const picture = resolve(
  repository,
  process.env.MODEL_PICTURE || "output/designs/cesium-objects/supercomputer-preview.png",
);
const html = `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>ACORN supercomputer model inspection</title>
<script>window.CESIUM_BASE_URL='/cesium/';</script><script src="/cesium/Cesium.js"></script>
<link rel="stylesheet" href="/cesium/Widgets/widgets.css"><style>
html,body,#view{width:100%;height:100%;margin:0;background:#101923}header{position:absolute;top:36px;left:44px;color:#f4eddd;font:18px system-ui;pointer-events:none}h1{font-size:30px;margin:0 0 8px}p{color:#9daebc;margin:0}
</style></head><body><div id="view"></div><header><h1>ACORN / SUPERCOMPUTER</h1><p>Three-rack research miniature · actual GLB rendered in Cesium</p></header><script>
window.modelReady=false;
const C=Cesium;
C.Ion.defaultAccessToken='';
const viewer=new C.Viewer('view',{baseLayer:false,globe:false,skyBox:false,skyAtmosphere:false,sun:false,moon:false,animation:false,timeline:false,baseLayerPicker:false,geocoder:false,homeButton:false,sceneModePicker:false,navigationHelpButton:false,fullscreenButton:false,infoBox:false});
viewer.scene.backgroundColor=C.Color.fromCssColorString('#101923');
viewer.scene.highDynamicRange=false;
viewer.scene.light=new C.DirectionalLight({direction:new C.Cartesian3(-0.4,-0.6,-1),intensity:3});
const frame=C.Transforms.eastNorthUpToFixedFrame(C.Cartesian3.fromDegrees(-84.3,35.9));
C.Model.fromGltfAsync({url:'/models/research/supercomputer.glb',modelMatrix:frame}).then(model=>{
 viewer.scene.primitives.add(model);
 model.readyEvent.addEventListener(()=>{
   window.inspectView=(heading)=>viewer.camera.lookAtTransform(frame,new C.HeadingPitchRange(heading,-0.38,8.6));
   window.inspectView(Math.PI+0.55);
   window.modelReady=true;
 });
 model.errorEvent.addEventListener(error=>{window.modelFailure=String(error)});
}).catch(error=>{window.modelFailure=String(error)});
</script></body></html>`;

test("The supercomputer model loads and renders from both sides", async ({
  browser,
  startServer,
}) => {
  test.setTimeout(120_000);
  const origin = await startServer(
    pageResponder(html, {
      "/cesium/": resolve(web, "geospatial/node_modules/cesium/Build/Cesium"),
      "/models/": resolve(web, "assets/models"),
    }),
  );
  const page = await browser.newPage({
    viewport: { width: 1200, height: 900 },
    deviceScaleFactor: 1,
  });
  const failures = [];
  const external = [];
  page.on("pageerror", (error) => failures.push(String(error)));
  page.on("response", (response) => {
    if (response.status() >= 400) failures.push(`${response.status()} ${response.url()}`);
  });
  await page.route("**/*", (route) => {
    if (route.request().url().startsWith(`${origin}/`)) void route.continue();
    else {
      external.push(route.request().url());
      void route.abort();
    }
  });
  await test.step("Load the model", async () => {
    await page.goto(origin);
    await page.waitForFunction(() => window.modelReady || window.modelFailure, undefined, {
      timeout: 30000,
    });
    assert.equal(await page.evaluate(() => window.modelFailure), undefined);
  });
  await test.step("Picture its front and rear", async () => {
    await mkdir(dirname(picture), { recursive: true });
    for (const [name, heading] of [
      ["front", Math.PI + 0.55],
      ["rear", 0.55],
    ]) {
      await page.evaluate((angle) => window.inspectView(angle), heading);
      await page.evaluate(
        () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))),
      );
      await page.screenshot({
        path: name === "front" ? picture : picture.replace(/\.png$/, "-rear.png"),
      });
    }
  });
  assert.deepEqual(external, [], "Model inspection requested external resources");
  assert.deepEqual(failures, [], "Model inspection reported browser errors");
});
