import assert from "node:assert/strict";
import test from "node:test";
import { viewerConstructionFailed, viewerUnavailable } from "../src/viewer-failure.ts";

const bundle = "http://127.0.0.1:4173/acorn/assets/geospatial-dxh4b1f47e129fe6d3b/map.js";
const thrown = (stack) => Object.assign(new ReferenceError("Can't find variable: OffscreenCanvas"), { stack });

test("a rejection raised from the map bundle counts as a viewer construction failure", () => {
    assert.equal(viewerConstructionFailed(thrown(`ReferenceError: Can't find variable: OffscreenCanvas\n    at unknown (${bundle}:18096:60066)`), `${bundle}?v=1`), true);
    assert.equal(viewerConstructionFailed(thrown(`qr@${bundle}:18096:60066`), bundle), true);
});

test("development builds count Cesium and Resium sources", () => {
    assert.equal(viewerConstructionFailed(thrown("at new CesiumWidget (http://localhost:5173/node_modules/.vite/deps/cesium.js:10:1)"), "http://localhost:5173/src/map.tsx"), true);
    assert.equal(viewerConstructionFailed(thrown("at http://localhost:5173/node_modules/resium/dist/resium.js:1:1"), "http://localhost:5173/src/map.tsx"), true);
});

test("other rejections are left to the page", () => {
    assert.equal(viewerConstructionFailed(thrown("at load (http://127.0.0.1:4173/acorn/assets/acorn-web-dxh1.js:1:1)"), bundle), false);
    assert.equal(viewerConstructionFailed("not an error", bundle), false);
    assert.equal(viewerConstructionFailed(undefined, bundle), false);
    assert.match(viewerUnavailable, /remain in the table/);
});
