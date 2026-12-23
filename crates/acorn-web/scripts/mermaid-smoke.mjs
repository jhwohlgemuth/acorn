import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import playwright from "playwright";
// Draws Mermaid fences through assets/mermaid.js and checks that each image decodes. Pass engine names to test others.
const engines = process.argv.length > 2 ? process.argv.slice(2) : ["chromium"];
const ORIGIN = "http://mermaid.test";
const assets = {
    "/mermaid.js": new URL("../assets/mermaid.js", import.meta.url),
    "/vendor/mermaid.min.js": new URL("../assets/vendor/mermaid/mermaid.min.js", import.meta.url),
};
const sources = {
    plain: "flowchart LR\n  A[Draft] --> B[Review]",
    breaks: "flowchart LR\n  A[USER<br/>Submit] --> B[DEVELOPER<br>Review &amp; apply]",
    sequence: "sequenceDiagram\n  Author->>Reviewer: First line<br/>Second line",
    invalid: "flowchart LR\n  A[Draft --> B",
};
const escape = (text) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
const figures = Object.entries(sources).map(([name, source]) => `<figure id="${name}" class="plan-detail-mermaid">
    <div class="plan-detail-mermaid-canvas" aria-label="Mermaid diagram ${name}"></div><p class="plan-detail-mermaid-error"></p>
    <details class="plan-detail-mermaid-source"><pre><code>${escape(source)}</code></pre></details></figure>`);
const html = `<!doctype html><html lang="en"><body>${figures.join("")}<script src="/mermaid.js" data-mermaid="/vendor"></script></body></html>`;
for (const engine of engines) {
    const browser = await playwright[engine].launch();
    try {
        const page = await browser.newPage();
        await page.route(`${ORIGIN}/**`, async (route) => {
            const file = assets[new URL(route.request().url()).pathname];
            await route.fulfill(file ? { body: await readFile(file), contentType: "text/javascript" } : { body: html, contentType: "text/html" });
        });
        await page.goto(ORIGIN);
        await page.waitForFunction(() => [...document.querySelectorAll("figure")].every(({ dataset }) => ["ready", "error"].includes(dataset.mermaidState)));
        for (const name of ["plain", "breaks", "sequence"]) {
            const figure = page.locator(`#${name}`);
            assert.equal(await figure.getAttribute("data-mermaid-state"), "ready", `${engine}: ${name} is drawn`);
            const size = await figure.locator("img").evaluate(async (image) => {
                await image.decode().catch(() => {});
                return [image.naturalWidth, image.naturalHeight];
            });
            assert.ok(size.every((length) => length > 20), `${engine}: ${name} loads as an image with its own size, not ${size}`);
        }
        const invalid = page.locator("#invalid");
        assert.equal(await invalid.getAttribute("data-mermaid-state"), "error", `${engine}: an invalid source is reported`);
        assert.equal(await invalid.locator("img").count(), 0);
        assert.equal(await invalid.locator("details").evaluate((node) => node.open), true);
    } finally {
        await browser.close();
    }
}
console.log(`Mermaid smoke passed: ${engines.join(", ")}`);
