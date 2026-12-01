import assert from "node:assert/strict";
import test from "node:test";
import { viewport } from "./compare-macos-probes.mjs";
import { comparePixels } from "../../../acorn-web/scripts/theme-visual-compare.mjs";

test("viewport comparison includes every application pixel and excludes only specified native chrome", () => {
  const image = { width: 3, height: 4, data: Buffer.alloc(48, 255) };
  const rectangle = { x: 0, y: 1, width: 3, height: 3 };
  const chromeChange = { ...image, data: Buffer.from(image.data) };
  chromeChange.data[0] = 0;
  assert.equal(comparePixels(viewport(image, rectangle), viewport(chromeChange, rectangle)).pass, true);
  for (const offset of [12, 20, 36, 44]) {
    const applicationChange = { ...image, data: Buffer.from(image.data) };
    applicationChange.data[offset] = 0;
    const result = comparePixels(viewport(image, rectangle), viewport(applicationChange, rectangle));
    assert.equal(result.pass, false);
    assert.equal(result.changedPixels, 1);
  }
});
test("viewport rejects partial pixels and rectangles outside the original capture", () => {
  const image = { width: 3, height: 4, data: Buffer.alloc(48) };
  for (const rectangle of [{ x: 0, y: 1.5, width: 3, height: 2 }, { x: 0, y: 1, width: 3, height: 4 }, { x: -1, y: 1, width: 3, height: 2 }]) {
    assert.throws(() => viewport(image, rectangle));
  }
});
