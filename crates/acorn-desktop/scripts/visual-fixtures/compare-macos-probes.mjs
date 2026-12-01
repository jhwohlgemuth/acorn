import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { comparePixels, decodePng, sha256 } from "../../../acorn-web/scripts/theme-visual-compare.mjs";

export function viewport(image, rectangle) {
  const { x, y, width, height } = rectangle;
  assert.ok([x, y, width, height].every(Number.isInteger));
  assert.ok(x >= 0 && y >= 0 && width > 0 && height > 0 && x + width <= image.width && y + height <= image.height);
  const data = Buffer.alloc(width * height * 4);
  for (let row = 0; row < height; row += 1) image.data.copy(data, row * width * 4, ((y + row) * image.width + x) * 4, ((y + row) * image.width + x + width) * 4);
  return { width, height, data };
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
const directory = resolve(process.argv[2]);
const configuration = JSON.parse(await readFile(resolve(directory, "configuration.json")));
const profiles = new Set();
const scenes = [];
for (const scene of configuration.scenes) {
  const captures = await Promise.all([0, 1, 2].map(async (repetition) => {
    const location = resolve(directory, scene.id, String(repetition));
    const bytes = await readFile(resolve(location, "capture.png"));
    const metadata = JSON.parse(await readFile(resolve(location, "capture.png.json")));
    const observed = JSON.parse(await readFile(resolve(location, "observed.json")));
    assert.equal(metadata.imageSha256, sha256(bytes));
    assert.equal(metadata.protocolSha256, sha256(await readFile(resolve(directory, "macos-capture.py"))));
    assert.equal(observed.protocolSha256, sha256(await readFile(resolve(directory, "macos-probe.py"))));
    assert.equal(observed.sourceSha256, configuration.sourceSha256);
    assert.equal(observed.observed.native, true);
    assert.equal(observed.observed.theme, scene.theme);
    const profile = JSON.stringify(observed.ready.profile);
    assert.equal(profiles.has(profile), false, "A fresh native profile is required per repetition");
    profiles.add(profile);
    if (scene.responses) {
      const calls = JSON.parse(await readFile(resolve(location, "native-responses.json")));
      assert.deepEqual(calls.blocked, []);
      assert.deepEqual(calls.calls.map(({ command }) => command), scene.expectedCalls);
    }
    for (const frame of metadata.settlingCaptures ?? []) assert.equal(sha256(await readFile(resolve(location, frame.path))), frame.sha256);
    return { bytes, image: decodePng(bytes), metadata, observed };
  }));
  const first = captures[0];
  const { width, height, dpr } = first.observed.observed.viewport;
  const rectangle = { x: 0, y: first.image.height - height * dpr, width: width * dpr, height: height * dpr };
  assert.equal(rectangle.width, first.image.width, "Unexpected horizontal native chrome");
  assert.ok(rectangle.y >= 0 && rectangle.y <= 64 * dpr, "Unexpected native title bar height");
  for (const capture of captures) {
    assert.deepEqual(capture.observed.observed.viewport, first.observed.observed.viewport);
    assert.deepEqual(capture.metadata.window.kCGWindowBounds, first.metadata.window.kCGWindowBounds);
    assert.equal(capture.metadata.applicationSha256, first.metadata.applicationSha256);
    assert.equal(capture.image.height, first.image.height);
  }
  const comparisons = [[0, 1], [0, 2], [1, 2]].map(([a, b]) => {
    const { diff: _diff, sideBySide: _sideBySide, ...result } = comparePixels(viewport(captures[a].image, rectangle), viewport(captures[b].image, rectangle));
    const full = comparePixels(captures[a].image, captures[b].image);
    return { a, b, ...result, originalWindowChangedPixels: full.changedPixels };
  });
  scenes.push({ id: scene.id, rectangle, scope: "entire application viewport; native OS title bar is outside the theme contract", images: captures.map(({ metadata }) => metadata.imageSha256), comparisons, pass: comparisons.every(({ pass }) => pass) });
}
const report = { status: "native-application-viewport-probe-not-accepted-baseline", protocolSha256: sha256(await readFile(new URL(import.meta.url))), configurationSha256: sha256(await readFile(resolve(directory, "configuration.json"))), scenes, pass: scenes.every(({ pass }) => pass) };
await writeFile(resolve(directory, "viewport-repeatability.json"), JSON.stringify(report, null, 2) + "\n", { flag: "wx" });
console.log(JSON.stringify(report));
process.exitCode = report.pass ? 0 : 1;
}
