import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { comparePixels, decodePng, sha256 } from "../../../acorn-web/scripts/theme-visual-compare.mjs";

const directory = resolve(process.argv[2]);
const configuration = JSON.parse(await readFile(resolve(directory, "configuration.json")));
const environment = JSON.parse(await readFile(resolve(directory, "environment.json")));
assert.equal(sha256(await readFile(resolve(directory, "linux-probe.py"))), environment.protocolSha256);
if (environment.responseProtocolSha256) assert.equal(sha256(await readFile(resolve(directory, "native-responses.js"))), environment.responseProtocolSha256);
const scenes = [];
for (const scene of configuration.scenes) {
  const captures = await Promise.all([0, 1, 2].map(async (repetition) => {
    const file = resolve(directory, scene.id, String(repetition), "capture.png");
    const bytes = await readFile(file);
    const metadata = JSON.parse(await readFile(file + ".json"));
    assert.equal(metadata.imageSha256, sha256(bytes));
    assert.equal(metadata.scene, scene.id);
    assert.equal(metadata.repetition, repetition);
    assert.equal(metadata.sourceSha256, configuration.sourceSha256);
    assert.deepEqual(metadata.environment, environment);
    assert.equal(metadata.observed.native, true);
    assert.equal(metadata.observed.theme, scene.theme);
    if (scene.responses) {
      const responses = JSON.parse(await readFile(resolve(directory, scene.id, String(repetition), "native-responses.json")));
      assert.deepEqual(responses.blocked, []);
      assert.deepEqual(responses.calls.map(({ command }) => command), scene.expectedCalls);
    }
    return { bytes, metadata };
  }));
  const comparisons = [[0, 1], [0, 2], [1, 2]].map(([a, b]) => {
    const { diff: _diff, sideBySide: _sideBySide, ...result } = comparePixels(decodePng(captures[a].bytes), decodePng(captures[b].bytes));
    return { a, b, ...result };
  });
  scenes.push({ id: scene.id, images: captures.map(({ metadata }) => metadata.imageSha256), comparisons, pass: comparisons.every(({ pass }) => pass) });
}
const report = { status: "native-repeatability-probe-not-accepted-baseline", configurationSha256: sha256(await readFile(resolve(directory, "configuration.json"))), environmentSha256: sha256(await readFile(resolve(directory, "environment.json"))), scenes, pass: scenes.every(({ pass }) => pass) };
await writeFile(resolve(directory, "repeatability.json"), JSON.stringify(report, null, 2) + "\n", { flag: "wx" });
console.log(JSON.stringify({ scenes: scenes.length, pass: report.pass, failed: scenes.filter(({ pass }) => !pass) }));
process.exitCode = report.pass ? 0 : 1;
