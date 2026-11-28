import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { chromium } from "playwright";

const root = resolve(process.argv[2] || "target/dx/acorn-web/release/web/public");
const output = resolve(process.argv[3] || "target/scu-component-parity");
const baselinePath = process.argv[4];
const prefix = process.argv[5] || "";
const screenshots = [
    "home-dark.png",
    "home-light.png",
    "home-390-844.png",
    "portfolio-dark.png",
    "portfolio-index-mobile.png",
    "drawer-overview-dark.png",
    "drawer-overview-light.png",
    "drawer-mobile.png",
];

await mkdir(output, { recursive: true });
const child = spawn(process.execPath, [new URL("parity-smoke.mjs", import.meta.url).pathname, root, output, prefix], {
    env: { ...process.env, ACORN_PARITY_SCOPE: "components" },
    stdio: "inherit",
});
const exitCode = await new Promise((done) => child.on("exit", (code) => done(code)));
assert.equal(exitCode, 0, "Browser parity fixture must pass before comparing captures");
const hashes = Object.fromEntries(await Promise.all(screenshots.map(async (name) => [
    name,
    createHash("sha256").update(await readFile(resolve(output, name))).digest("hex"),
])));
const checks = JSON.parse(await readFile(resolve(output, "checks.json"), "utf8"));
const manifest = { browser: checks.browser, viewport: "1440×900 and 390×844", colorSchemes: ["dark", "light"], reducedMotion: "reduce", fixture: "Try Sample Data", prefix, screenshots: hashes };
await writeFile(resolve(output, "component-manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
if (baselinePath) {
    const baseline = JSON.parse(await readFile(resolve(baselinePath), "utf8"));
    assert.equal(manifest.browser, baseline.browser, "Browser version changed");
    assert.equal(manifest.prefix, baseline.prefix, "Route prefix changed");
    const browser = await chromium.launch();
    try {
        const page = await browser.newPage();
        const comparisons = Object.fromEntries(await Promise.all(screenshots.map(async (name) => {
            if (manifest.screenshots[name] === baseline.screenshots[name]) return [name, { exact: true, changedPixels: 0, maxChannelDelta: 0 }];
            const before = (await readFile(resolve(dirname(baselinePath), name))).toString("base64");
            const after = (await readFile(resolve(output, name))).toString("base64");
            const difference = await page.evaluate(async ([first, second]) => {
                const decode = async (encoded) => createImageBitmap(new Blob([Uint8Array.from(atob(encoded), (char) => char.charCodeAt(0))], { type: "image/png" }));
                const [left, right] = await Promise.all([decode(first), decode(second)]);
                if (left.width !== right.width || left.height !== right.height) return { sameSize: false };
                const pixels = (image) => {
                    const canvas = document.createElement("canvas");
                    canvas.width = image.width; canvas.height = image.height;
                    const context = canvas.getContext("2d");
                    context.drawImage(image, 0, 0);
                    return context.getImageData(0, 0, image.width, image.height).data;
                };
                const a = pixels(left); const b = pixels(right);
                let changedPixels = 0; let maxChannelDelta = 0;
                for (let index = 0; index < a.length; index += 4) {
                    const delta = Math.max(Math.abs(a[index] - b[index]), Math.abs(a[index + 1] - b[index + 1]), Math.abs(a[index + 2] - b[index + 2]));
                    if (delta) changedPixels += 1;
                    maxChannelDelta = Math.max(maxChannelDelta, delta);
                }
                return { sameSize: true, changedPixels, totalPixels: left.width * left.height, maxChannelDelta };
            }, [before, after]);
            return [name, { exact: false, ...difference }];
        })));
        await writeFile(resolve(output, "comparison.json"), `${JSON.stringify(comparisons, null, 2)}\n`);
        for (const [name, result] of Object.entries(comparisons)) {
            assert.ok(result.exact || result.sameSize && result.changedPixels / result.totalPixels <= 0.01 && result.maxChannelDelta <= 32, `Material screenshot difference: ${name}`);
        }
        console.log(`Screenshot comparison: ${resolve(output, "comparison.json")}`);
    } finally { await browser.close(); }
}
console.log(`Component captures: ${output}`);
