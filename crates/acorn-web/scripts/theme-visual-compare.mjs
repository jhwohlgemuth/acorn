import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// Playwright 1.65.0 already bundles this lossless PNG codec; no extra dependency.
const require = createRequire(import.meta.url);
const { PNG } = require(resolve(dirname(require.resolve("playwright-core/package.json")), "lib/utilsBundle.js"));
export function decodePng(bytes) {
  assert.ok([137, 80, 78, 71, 13, 10, 26, 10].every((value, index) => bytes[index] === value), "Visual evidence must be an original lossless PNG, regardless of filename");
  return PNG.sync.read(bytes);
}
export const encodePng = (image) => PNG.sync.write(image);
export const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");

export function comparePixels(expected, actual, exception = null) {
  assert.equal(actual.width, expected.width, "Image widths differ");
  assert.equal(actual.height, expected.height, "Image heights differ");
  assert.equal(expected.data.length, expected.width * expected.height * 4, "Expected RGBA data is incomplete");
  assert.equal(actual.data.length, expected.data.length, "Actual RGBA data is incomplete");
  const area = expected.width * expected.height;
  if (exception !== null) {
    assert.equal(typeof exception.repeatabilityReport, "string");
    assert.match(exception.repeatabilityReport, /^[a-f0-9]{64}$/, "Noise exception requires a frozen repeatability report hash");
    assert.ok(Number.isInteger(exception.maxPixels) && exception.maxPixels >= 0 && exception.maxPixels <= Math.min(25, Math.floor(area * 0.0001)), "Noise pixel exception exceeds the visual contract");
    assert.ok(Number.isInteger(exception.maxChannelDelta) && exception.maxChannelDelta >= 0 && exception.maxChannelDelta <= 2, "Noise channel exception exceeds the visual contract");
  }
  const diff = { width: expected.width, height: expected.height, data: Buffer.alloc(expected.data.length) };
  const sideBySide = { width: expected.width * 2, height: expected.height, data: Buffer.alloc(expected.data.length * 2) };
  let changedPixels = 0;
  let maxChannelDelta = 0;
  let alphaChanged = false;
  for (let pixel = 0; pixel < area; pixel += 1) {
    const offset = pixel * 4;
    const deltas = [0, 1, 2, 3].map((channel) => Math.abs(expected.data[offset + channel] - actual.data[offset + channel]));
    const changed = deltas.some((delta) => delta !== 0);
    changedPixels += Number(changed);
    maxChannelDelta = Math.max(maxChannelDelta, ...deltas);
    alphaChanged ||= deltas[3] !== 0;
    // Magnify every nonzero absolute difference, including single-channel noise.
    diff.data.set(changed ? [255, Math.min(255, Math.max(...deltas) * 8), 0, 255] : [0, 0, 0, 255], offset);
    const row = Math.floor(pixel / expected.width);
    const column = pixel % expected.width;
    sideBySide.data.set(expected.data.subarray(offset, offset + 4), (row * sideBySide.width + column) * 4);
    sideBySide.data.set(actual.data.subarray(offset, offset + 4), (row * sideBySide.width + column + expected.width) * 4);
  }
  const pass = changedPixels === 0 || (exception !== null && !alphaChanged && changedPixels <= exception.maxPixels && maxChannelDelta <= exception.maxChannelDelta);
  return { alphaChanged, changedPixels, changedRatio: changedPixels / area, diff, height: expected.height, maxChannelDelta, pass, sideBySide, width: expected.width };
}

export function verifyPair(expected, actual) {
  for (const key of ["scene", "environmentSha256", "fixtureSha256", "protocolSha256"]) {
    assert.match(expected[key] ?? "", key === "scene" ? /\S/ : /^[a-f0-9]{64}$/, `Missing ${key}`);
    assert.equal(actual[key], expected[key], `Comparison ${key} differs`);
  }
  assert.match(expected.sourceSha256 ?? "", /^[a-f0-9]{64}$/, "Missing baseline source hash");
  assert.match(actual.sourceSha256 ?? "", /^[a-f0-9]{64}$/, "Missing candidate source hash");
  assert.equal(actual.baselineSourceSha256, expected.sourceSha256, "Candidate identifies another baseline");
  assert.equal(actual.baselineImageSha256, expected.imageSha256, "Candidate identifies another baseline image");
  assert.match(actual.baselineMetadataSha256 ?? "", /^[a-f0-9]{64}$/, "Missing frozen baseline metadata hash");
}

export async function compareFiles(expectedPath, actualPath, directory) {
  const [expectedBytes, actualBytes, expectedMetadata, actualMetadata] = await Promise.all([
    readFile(expectedPath), readFile(actualPath), readFile(`${expectedPath}.json`, "utf8"), readFile(`${actualPath}.json`, "utf8"),
  ]);
  const expected = JSON.parse(expectedMetadata);
  const actual = JSON.parse(actualMetadata);
  verifyPair(expected, actual);
  assert.equal(actual.baselineMetadataSha256, sha256(expectedMetadata), "Baseline metadata changed after pairing");
  assert.equal(expected.imageSha256, sha256(expectedBytes), "Baseline image changed after capture");
  assert.equal(actual.imageSha256, sha256(actualBytes), "Candidate image changed after capture");
  const result = comparePixels(decodePng(expectedBytes), decodePng(actualBytes), expected.exception ?? null);
  const report = { scene: expected.scene, baseline: expected, candidate: actual, changedPixels: result.changedPixels, changedRatio: result.changedRatio, height: result.height, maxChannelDelta: result.maxChannelDelta, pass: result.pass, width: result.width, review: result.changedPixels === 0 ? "exact-match" : "human-difference-review-required" };
  await mkdir(directory, { recursive: true });
  await Promise.all([
    writeFile(resolve(directory, "actual.png"), actualBytes),
    writeFile(resolve(directory, "expected.png"), expectedBytes),
    writeFile(resolve(directory, "difference.png"), encodePng(result.diff)),
    writeFile(resolve(directory, "side-by-side.png"), encodePng(result.sideBySide)),
    writeFile(resolve(directory, "report.json"), `${JSON.stringify(report, null, 2)}\n`),
  ]);
  return report;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  assert.equal(process.argv.length, 5, "Usage: node theme-visual-compare.mjs expected.png actual.png output-directory");
  const report = await compareFiles(...process.argv.slice(2));
  console.log(JSON.stringify(report));
  process.exitCode = report.pass ? 0 : 1;
}
