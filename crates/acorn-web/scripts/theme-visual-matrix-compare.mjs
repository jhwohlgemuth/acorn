import assert from "node:assert/strict";
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { comparePixels, decodePng, encodePng, sha256, verifyPair } from "./theme-visual-compare.mjs";

const [before, after, output] = process.argv.slice(2, 5).map((path) => resolve(path));
const partial = process.argv.includes("--partial");
const reports = [];
await mkdir(output, { recursive: true });
for (const engine of ["chromium", "firefox", "webkit"]) {
    const scenes = await readdir(resolve(after, engine)).catch(() => []);
    for (const scene of scenes) {
        const baseline = resolve(before, engine, scene, "0.png");
        const candidate = resolve(after, engine, scene, "0.png");
        const paths = [baseline, candidate, `${baseline}.json`, `${candidate}.json`];
        const contents = await Promise.all(paths.map((path) => readFile(path).catch((error) => {
            if (!partial) throw error;
            return null;
        })));
        if (contents.every(Boolean)) {
            const [expectedBytes, actualBytes, expectedJson, actualJson] = contents;
            const expected = JSON.parse(expectedJson);
            const actual = JSON.parse(actualJson);
            verifyPair(expected, { ...actual, baselineSourceSha256: expected.sourceSha256, baselineImageSha256: expected.imageSha256, baselineMetadataSha256: sha256(expectedJson) });
            assert.equal(sha256(expectedBytes), expected.imageSha256);
            assert.equal(sha256(actualBytes), actual.imageSha256);
            const left = decodePng(expectedBytes);
            const right = decodePng(actualBytes);
            const sameSize = left.width === right.width && left.height === right.height;
            const result = sameSize ? comparePixels(left, right) : { pass: false, changedPixels: null, maxChannelDelta: null };
            reports.push({ scene: `${engine}/${scene}`, pass: result.pass, changedPixels: result.changedPixels, maxChannelDelta: result.maxChannelDelta, expectedSize: [left.width, left.height], actualSize: [right.width, right.height], baselineMetadataSha256: sha256(expectedJson), candidateMetadataSha256: sha256(actualJson) });
            if (!result.pass && sameSize) await writeFile(resolve(output, `${engine}-${scene}-difference.png`), encodePng(result.diff));
        }
    }
}
const captures = await Promise.all([before, after].map((root) => readFile(resolve(root, "repeatability.json"), "utf8").then(JSON.parse).catch(() => null)));
const complete = captures.every((capture) => capture?.complete && capture.scenes.every((scene) => scene.stable)) && reports.length === captures[0].scenes.length && reports.length === captures[1].scenes.length;
const report = { complete, compared: reports.length, passed: reports.filter((row) => row.pass).length, scenes: reports };
await writeFile(resolve(output, "comparison.json"), `${JSON.stringify(report, null, 2)}\n`);
console.log(JSON.stringify({ ...report, scenes: reports.filter((row) => !row.pass) }));
process.exitCode = reports.every((row) => row.pass) && (partial || complete) ? 0 : 1;
