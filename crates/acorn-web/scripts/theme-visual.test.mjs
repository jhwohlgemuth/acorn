import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { compareFiles, comparePixels, decodePng, encodePng, sha256, verifyPair } from "./theme-visual-compare.mjs";

const image = (width = 100, height = 100) => ({ width, height, data: Buffer.alloc(width * height * 4, 255) });
const paint = (source, x, y, width, height, color) => {
  const result = { ...source, data: Buffer.from(source.data) };
  for (let row = y; row < y + height; row += 1) {
    for (let column = x; column < x + width; column += 1) result.data.set(color, (row * source.width + column) * 4);
  }
  return result;
};
const sourceHash = "a".repeat(64);
const metadata = { scene: "dark/settings/focus/1280/chromium", environmentSha256: "b".repeat(64), fixtureSha256: "c".repeat(64), protocolSha256: "d".repeat(64), sourceSha256: sourceHash, imageSha256: "e".repeat(64) };
const candidate = { ...metadata, sourceSha256: "f".repeat(64), baselineSourceSha256: sourceHash, baselineImageSha256: metadata.imageSha256, baselineMetadataSha256: "9".repeat(64) };

test("all five deliberate visual regressions fail, including small control crops", () => {
  const background = image();
  const control = paint(background, 10, 10, 30, 10, [44, 54, 24, 255]);
  const focus = paint(control, 8, 8, 1, 14, [36, 80, 107, 255]);
  const variants = {
    "color change": paint(control, 10, 10, 30, 10, [45, 54, 24, 255]),
    "missing control": background,
    "missing focus": control,
    "one pixel shift": paint(background, 11, 10, 30, 10, [44, 54, 24, 255]),
    "text wrapping": paint(paint(background, 10, 10, 15, 10, [44, 54, 24, 255]), 10, 21, 15, 10, [44, 54, 24, 255]),
  };
  for (const [name, actual] of Object.entries(variants)) {
    const result = comparePixels(name === "missing focus" ? focus : control, actual);
    assert.equal(result.pass, false, name);
    assert.ok(result.changedPixels > 0, name);
  }
  assert.equal(comparePixels(image(1, 1), paint(image(1, 1), 0, 0, 1, 1, [254, 255, 255, 255])).pass, false);
});
test("dimension changes and incomplete RGBA fail closed", () => {
  assert.throws(() => comparePixels(image(), image(99, 100)), /widths/);
  assert.throws(() => comparePixels(image(), image(100, 99)), /heights/);
  assert.throws(() => comparePixels({ ...image(), data: Buffer.alloc(4) }, image()), /incomplete/);
});
test("files retain lossless evidence and reject modified baselines", async () => {
  const directory = await mkdtemp(join(tmpdir(), "mth-compare-"));
  try {
    const expectedPath = join(directory, "before.png");
    const actualPath = join(directory, "after.png");
    const bytes = encodePng(image());
    const before = { ...metadata, imageSha256: sha256(bytes) };
    const after = { ...candidate, imageSha256: sha256(bytes), baselineImageSha256: before.imageSha256, baselineMetadataSha256: sha256(JSON.stringify(before)) };
    await Promise.all([writeFile(expectedPath, bytes), writeFile(actualPath, bytes), writeFile(`${expectedPath}.json`, JSON.stringify(before)), writeFile(`${actualPath}.json`, JSON.stringify(after))]);
    const report = await compareFiles(expectedPath, actualPath, join(directory, "report"));
    assert.equal(report.pass, true);
    assert.equal(decodePng(await readFile(join(directory, "report/side-by-side.png"))).width, 200);
    await writeFile(`${expectedPath}.json`, JSON.stringify({ ...before, exception: { maxPixels: 1, maxChannelDelta: 2, repeatabilityReport: "1".repeat(64) } }));
    await assert.rejects(compareFiles(expectedPath, actualPath, join(directory, "widened")), /Baseline metadata changed/);
    await writeFile(`${expectedPath}.json`, JSON.stringify(before));
    await writeFile(expectedPath, encodePng(paint(image(), 0, 0, 1, 1, [0, 0, 0, 255])));
    await assert.rejects(compareFiles(expectedPath, actualPath, join(directory, "tampered")), /Baseline image changed/);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});
test("identical repeated captures have zero differences and round-trip losslessly", () => {
  const before = paint(image(), 10, 10, 30, 10, [44, 54, 24, 255]);
  const after = decodePng(encodePng(before));
  assert.deepEqual(after.data, before.data);
  assert.equal(comparePixels(before, after).changedPixels, 0);
  assert.equal(comparePixels(before, after).pass, true);
});
test("lossy images cannot masquerade as PNG evidence", () => {
  assert.throws(() => decodePng(Buffer.from([255, 216, 255, 224, 0, 16, 74, 70])), /original lossless PNG/);
  assert.throws(() => decodePng(Buffer.alloc(0)), /original lossless PNG/);
});
test("noise exceptions are frozen, bounded and never hide alpha changes", () => {
  const before = image();
  const noise = paint(before, 0, 0, 1, 1, [253, 255, 255, 255]);
  const exception = { maxPixels: 1, maxChannelDelta: 2, repeatabilityReport: "1".repeat(64) };
  assert.equal(comparePixels(before, noise).pass, false);
  assert.equal(comparePixels(before, noise, exception).pass, true);
  assert.equal(comparePixels(before, paint(noise, 1, 0, 1, 1, [253, 255, 255, 255]), exception).pass, false);
  assert.equal(comparePixels(before, paint(before, 0, 0, 1, 1, [255, 255, 255, 254]), exception).pass, false);
  assert.throws(() => comparePixels(before, noise, { ...exception, maxPixels: 2 }), /exceeds/);
  assert.throws(() => comparePixels(before, noise, { ...exception, maxChannelDelta: 3 }), /exceeds/);
  assert.throws(() => comparePixels(before, noise, { ...exception, repeatabilityReport: "" }), /frozen/);
});
test("pairing rejects environment, fixture, protocol, source and scene substitution", () => {
  verifyPair(metadata, candidate);
  for (const key of ["scene", "environmentSha256", "fixtureSha256", "protocolSha256", "baselineSourceSha256", "baselineImageSha256"]) {
    assert.throws(() => verifyPair(metadata, { ...candidate, [key]: "wrong" }), undefined, key);
  }
});
