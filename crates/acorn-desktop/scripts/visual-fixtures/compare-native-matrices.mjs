import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { comparePixels, decodePng, sha256 } from "../../../acorn-web/scripts/theme-visual-compare.mjs";
import { viewport } from "./compare-macos-probes.mjs";

const [beforePath, afterPath, output, kind] = process.argv.slice(2);
assert.ok(beforePath && afterPath && output && ["macos", "linux"].includes(kind), "Usage: compare-native-matrices.mjs before after output.json macos|linux");
const readJson = async (path) => JSON.parse(await readFile(path));
const reportName = kind === "macos" ? "viewport-repeatability.json" : "repeatability.json";
const before = resolve(beforePath);
const after = resolve(afterPath);
const configurations = await Promise.all([before, after].map((directory) => readJson(resolve(directory, "configuration.json"))));
assert.deepEqual(configurations[0].scenes, configurations[1].scenes, "Native scene definitions changed");
assert.deepEqual(configurations[0].workspace, configurations[1].workspace, "Native workspace fixture changed");
const reports = await Promise.all([before, after].map((directory) => readJson(resolve(directory, reportName))));
assert.ok(reports.every((report) => report.pass), "Unstable native captures cannot be accepted");
for (const [index, directory] of [before, after].entries()) {
    assert.equal(reports[index].configurationSha256, sha256(await readFile(resolve(directory, "configuration.json"))));
}
const script = kind === "macos" ? "macos-probe.py" : "linux-probe.py";
assert.equal(sha256(await readFile(resolve(before, script))), sha256(await readFile(resolve(after, script))), "Capture protocol changed");
if (kind === "linux") {
    const environments = await Promise.all([before, after].map((directory) => readJson(resolve(directory, "environment.json"))));
    for (const field of ["platform", "display", "driverSha256", "nativeDriverSha256", "protocolSha256", "renderer", "responseProtocolSha256"]) {
        assert.deepEqual(environments[0][field], environments[1][field], `Native environment changed: ${field}`);
    }
}
const scenes = [];
for (const scene of configurations[0].scenes) {
    const paired = reports.map((report) => report.scenes.find(({ id }) => id === scene.id));
    assert.ok(paired.every(Boolean), `Missing native scene ${scene.id}`);
    if (kind === "macos") assert.deepEqual(paired[0].rectangle, paired[1].rectangle, "Application viewport changed");
    for (const repetition of [0, 1, 2]) {
        const bytes = await Promise.all([before, after].map((directory) => readFile(resolve(directory, scene.id, String(repetition), "capture.png"))));
        const hashes = bytes.map(sha256);
        hashes.forEach((hash, index) => assert.equal(hash, paired[index].images[repetition], "Native image changed after repeatability verification"));
        const images = bytes.map(decodePng);
        const regions = kind === "macos" ? images.map((image) => viewport(image, paired[0].rectangle)) : images;
        const { diff: _diff, sideBySide: _sideBySide, ...comparison } = comparePixels(...regions);
        scenes.push({ id: scene.id, repetition, beforeImage: hashes[0], afterImage: hashes[1], ...comparison });
    }
}
const result = {
    kind,
    sourceHashes: configurations.map((configuration) => configuration.sourceSha256),
    repeatabilityHashes: await Promise.all([before, after].map(async (directory) => sha256(await readFile(resolve(directory, reportName))))),
    protocolSha256: sha256(await readFile(new URL(import.meta.url))),
    scope: kind === "macos" ? "entire application viewport; only OS title bar excluded" : "entire native WebDriver viewport",
    scenes,
    pass: scenes.every(({ pass }) => pass),
};
await writeFile(output, JSON.stringify(result, null, 2) + "\n", { flag: "wx" });
console.log(JSON.stringify({ kind, compared: scenes.length, passed: scenes.filter(({ pass }) => pass).length, failed: scenes.filter(({ pass }) => !pass).map(({ id, repetition, changedPixels }) => ({ id, repetition, changedPixels })) }));
process.exitCode = result.pass ? 0 : 1;
