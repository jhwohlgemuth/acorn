import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { crc32, deflateSync, inflateSync } from "node:zlib";
import test from "node:test";
import { createModelResolver, cropRender, decodePng, encodePng, imageViews, modelId, pngFacts, previewFile, renderCrop, runtimeManifest, validManifest } from "../src/models.ts";

const library = new URL("../../assets/models/", import.meta.url);
const catalog = JSON.parse(readFileSync(new URL("catalog.json", library), "utf8"));
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
const digest = (file) => hash(readFileSync(new URL(file, library)));
const codec = { inflate: inflateSync, deflate: deflateSync, crc32 };
const staged = (id, view) => existsSync(new URL(previewFile(id, view), library)) ? cropRender(readFileSync(new URL(previewFile(id, view), library)), codec, view.startsWith("small")) : null;
const preview = (id, view) => { const bytes = staged(id, view); return bytes ? pngFacts(bytes, hash) : null; };
const stub = () => ({ sha256: "c".repeat(64), bytes: 5, width: 2, height: 2 });
const asset = (overrides = {}) => ({ id: "drone/test-craft", label: "Test craft", category: "drone", file: "drones/test-craft.glb", sha256: "a".repeat(64), bytes: 10, nodes: ["body", "pedestal"], license: "MIT", provenance: "Fixture", ...overrides });
const base = "https://example.test/acorn/assets/geospatial-dxh0123/cesium/";

test("the manifest stages every drone with its catalog metadata, in id order", () => {
    const manifest = runtimeManifest(catalog, digest, preview);
    const drones = catalog.assets.filter((item) => item.category === "drone");
    assert.equal(manifest.version, 1);
    assert.equal(manifest.models.length, drones.length);
    assert.equal(manifest.models.reduce((total, model) => total + model.bytes, 0), drones.reduce((total, item) => total + item.bytes, 0));
    assert.deepEqual(manifest.models.map((model) => model.id), drones.map((item) => item.id).sort((left, right) => left.localeCompare(right)));
    const matrice = manifest.models.find((model) => model.id === "drone/dji-matrice-350-rtk");
    const source = drones.find((item) => item.id === "drone/dji-matrice-350-rtk");
    const { images, ...model } = matrice;
    assert.deepEqual(model, { id: source.id, label: source.label, path: source.file, sha256: source.sha256, bytes: source.bytes, pedestal: source.nodes.includes("pedestal"), license: source.license, provenance: source.provenance });
    assert.deepEqual(images.map(({ view, path, width, height }) => ({ view, path, width, height })), [
        { view: "small", path: "drones/previews/dji-matrice-350-rtk-small.png.bin", width: 220, height: 220 },
        { view: "small-top", path: "drones/previews/dji-matrice-350-rtk-small-top.png.bin", width: 220, height: 220 },
        { view: "front", path: "drones/previews/dji-matrice-350-rtk-front.png.bin", width: 440, height: 440 },
        { view: "top", path: "drones/previews/dji-matrice-350-rtk-top.png.bin", width: 440, height: 440 },
    ]);
    assert.equal(images[2].sha256, hash(staged("drone/dji-matrice-350-rtk", "front")));
    assert.ok(manifest.models.every((item) => item.images.length === imageViews.length && item.images.every((image) => image.bytes > 0 && !image.path.includes(".."))));
    assert.ok(manifest.models.every((model) => !model.path.includes("..")));
    assert.ok(validManifest(manifest));
});
test("other categories are not staged", () => {
    const manifest = runtimeManifest({ assets: [asset(), asset({ id: "research/ornl-marker", category: "research", file: "research/ornl-marker.glb" })] }, () => "a".repeat(64), stub);
    assert.deepEqual(manifest.models.map((model) => model.id), ["drone/test-craft"]);
    assert.equal(runtimeManifest({ assets: [asset({ nodes: ["body"] })] }, () => "a".repeat(64), stub).models[0].pedestal, false);
});
test("a hash mismatch or an unsafe file path refuses the manifest", () => {
    assert.throws(() => runtimeManifest({ assets: [asset()] }, () => "b".repeat(64), stub), /drone\/test-craft: drones\/test-craft\.glb has SHA-256 b+, but the catalog records a+/);
    for (const file of ["../secrets.glb", "/drones/x.glb", "drones/x.gltf", "https://example.test/x.glb"]) {
        assert.throws(() => runtimeManifest({ assets: [asset({ file })] }, () => "a".repeat(64), stub), /invalid id, file or hash/, file);
    }
});
test("a missing or non-PNG preview refuses the manifest", () => {
    assert.throws(() => runtimeManifest({ assets: [asset()] }, () => "a".repeat(64), (_id, view) => view === "top" ? null : stub()), /drone\/test-craft has no usable top render from previews\/drone-test-craft-top\.png/);
    assert.equal(previewFile("drone/test-craft", "small"), "previews/drone-test-craft-front.png", "the thumbnail is cut from the front render");
    assert.equal(previewFile("drone/test-craft", "small-top"), "previews/drone-test-craft-top.png", "and the top thumbnail from the top render");
    assert.equal(pngFacts(new TextEncoder().encode("not a png at all, really not"), hash), null);
    const png = readFileSync(new URL("previews/drone-dji-matrice-350-rtk-small.png", library));
    assert.deepEqual(pngFacts(png, hash), { sha256: hash(png), bytes: png.length, width: 220, height: 220 });
    const manifest = runtimeManifest({ assets: [asset()] }, () => "a".repeat(64), stub);
    for (const images of [undefined, [], manifest.models[0].images.slice(1), manifest.models[0].images.map((image) => ({ ...image, path: "../x.png" })), manifest.models[0].images.map((image) => ({ ...image, width: 0 }))]) {
        assert.equal(validManifest({ version: 1, models: [{ ...manifest.models[0], images }] }), false);
    }
    assert.ok(validManifest(manifest));
});
test("renders are cropped to the drone, leaving out the viewer credit, and halved for thumbnails", () => {
    const source = readFileSync(new URL("previews/drone-dji-matrice-350-rtk-front.png", library));
    const original = decodePng(source, codec);
    assert.deepEqual([original.width, original.height], [760, 760]);
    assert.ok(renderCrop.y + renderCrop.size <= 720 && renderCrop.x + renderCrop.size <= 760, "the crop stays above the credit band");
    const front = decodePng(cropRender(source, codec), codec);
    assert.deepEqual([front.width, front.height], [440, 440]);
    const at = (image, x, y) => Array.from(image.pixels.subarray((y * image.width + x) * 3, (y * image.width + x) * 3 + 3));
    assert.deepEqual(at(front, 0, 0), at(original, renderCrop.x, renderCrop.y));
    assert.deepEqual(at(front, 439, 439), at(original, renderCrop.x + 439, renderCrop.y + 439));
    const small = decodePng(cropRender(source, codec, true), codec);
    assert.deepEqual([small.width, small.height], [220, 220]);
    const block = [0, 1, 2].map((channel) => Math.round([[0, 0], [1, 0], [0, 1], [1, 1]].reduce((total, [dx, dy]) => total + at(front, 200 + dx, 200 + dy)[channel], 0) / 4));
    assert.deepEqual(at(small, 100, 100), block, "each thumbnail pixel averages a 2×2 block");
    const tiny = encodePng({ width: 2, height: 1, pixels: Uint8Array.of(1, 2, 3, 4, 5, 6) }, codec);
    assert.deepEqual(Array.from(decodePng(tiny, codec).pixels), [1, 2, 3, 4, 5, 6], "encoding round-trips");
    assert.equal(cropRender(tiny, codec), null, "only 760 px renders are cropped");
    assert.equal(cropRender(new TextEncoder().encode("not a png at all, really not"), codec), null);
});
test("only well-formed acorn: references name a catalog id", () => {
    assert.equal(modelId("acorn:drone/dji-matrice-350-rtk"), "drone/dji-matrice-350-rtk");
    for (const value of ["drone/dji-matrice-350-rtk", "acorn:drone", "acorn:drone/../x", "acorn:Drone/X", "acorn:drone/x.glb", " acorn:drone/x", "acorn:drone/x?y", "https://example.test/x.glb", null, 7, {}]) assert.equal(modelId(value), null, String(value));
});
test("lookups resolve staged models under the base path and report unknown and malformed ids", async () => {
    const manifest = runtimeManifest(catalog, digest, preview);
    const requests = [];
    const resolver = createModelResolver(base, async (url) => { requests.push(url); return manifest; });
    assert.equal(resolver.manifestUrl, `${base}Assets/Models/runtime.json`);
    assert.deepEqual(requests, [], "nothing is fetched before a lookup");
    const found = await resolver.lookup("acorn:drone/dji-matrice-350-rtk");
    assert.equal(found.ok, true);
    assert.equal(found.url, `${base}Assets/Models/drones/dji-matrice-350-rtk.glb`);
    assert.equal(found.model.label, "DJI Matrice 350 RTK");
    assert.deepEqual(await resolver.lookup("acorn:drone/not-staged"), { ok: false, reason: "unknown", message: "acorn:drone/not-staged is not a staged catalog model" });
    assert.equal((await resolver.lookup("acorn:research/ornl-marker")).reason, "unknown", "unstaged categories do not resolve");
    assert.equal((await resolver.lookup("https://example.test/x.glb")).reason, "malformed");
    const listed = await resolver.list();
    assert.equal(listed.length, 35);
    assert.deepEqual(listed.map((model) => model.id), listed.map((model) => model.id).toSorted(), "listed in id order");
    assert.equal(requests.length, 1, "the manifest loads once");
    const root = await createModelResolver("http://127.0.0.1:8080/cesium/", async () => manifest).lookup("acorn:drone/dji-matrice-350-rtk");
    assert.equal(root.url, "http://127.0.0.1:8080/cesium/Assets/Models/drones/dji-matrice-350-rtk.glb");
});
test("a missing or corrupt manifest reports models as unavailable", async () => {
    const missing = createModelResolver(base, async () => { throw new Error("HTTP 404"); });
    assert.deepEqual(await missing.lookup("acorn:drone/x"), { ok: false, reason: "unavailable", message: "The model manifest could not load: HTTP 404" });
    assert.equal((await missing.list()).message, "The model manifest could not load: HTTP 404");
    for (const value of [null, { version: 2, models: [] }, { version: 1, models: [{ id: "drone/x", label: "X", path: "../x.glb", sha256: "a".repeat(64), bytes: 1, pedestal: true, images: [] }] }]) {
        assert.equal((await createModelResolver(base, async () => value).lookup("acorn:drone/x")).reason, "unavailable");
    }
});
test("a failed manifest load is tried again, and a loaded one is kept", async () => {
    const manifest = runtimeManifest(catalog, digest, preview);
    const answers = [() => { throw new Error("offline"); }, () => null, () => manifest];
    const requests = [];
    const resolver = createModelResolver(base, async (url) => { requests.push(url); return answers[requests.length - 1](); });
    assert.equal((await resolver.lookup("acorn:drone/dji-matrice-350-rtk")).reason, "unavailable");
    assert.ok(await resolver.list() instanceof Error, "a malformed manifest is not kept either");
    assert.equal((await resolver.lookup("acorn:drone/dji-matrice-350-rtk")).ok, true);
    assert.equal((await resolver.list()).length, 35);
    assert.equal(requests.length, 3);
});
