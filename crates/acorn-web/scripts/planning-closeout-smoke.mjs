import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium } from "playwright";

const root = resolve(process.argv[2] || "target/dx/acorn-web/release/web/public");
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm", ".zip": "application/zip" };
const server = createServer(async (request, response) => {
    const pathname = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
    const path = resolve(root, "." + pathname);
    if (path !== root && !path.startsWith(root + sep)) {
        response.writeHead(404).end();
    } else {
        const file = await stat(path).then((info) => info.isDirectory() ? resolve(path, "index.html") : path).catch(() => path);
        const bytes = await readFile(file).catch(() => readFile(resolve(root, "index.html")));
        response.writeHead(200, { "Content-Type": types[extname(file)] || "application/octet-stream" }).end(bytes);
    }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const browser = await chromium.launch();
try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, acceptDownloads: true });
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.goto(`http://127.0.0.1:${server.address().port}/`);
    await page.getByRole("link", { name: "About", exact: true }).click();
    for (const heading of ["Research and planning in one workspace", "Skills and releases", "AI-use disclosure"]) {
        await page.getByRole("heading", { name: heading }).waitFor();
    }
    await page.getByRole("link", { name: "View Skills" }).click();
    for (const name of ["ACORN", "Planning", "Praxis", "Diagrams"]) {
        await page.getByRole("tab", { name, exact: true }).click();
        const install = page.getByRole("tabpanel").locator(".skill-install");
        if (!(await install.evaluate((details) => details.open))) await install.locator(":scope > summary").click();
        const downloadButton = page.getByRole("tabpanel").getByRole("button", { name: "Download skill folder" });
        await downloadButton.waitFor();
        const pending = page.waitForEvent("download");
        await downloadButton.click();
        const archive = await pending;
        const digest = createHash("sha256").update(await readFile(await archive.path())).digest("hex");
        assert.ok((await page.locator("main").textContent()).includes(digest));
    }
    await page.getByRole("link", { name: "Home", exact: true }).click();
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await page.getByRole("link", { name: "Planning", exact: true }).click();
    await page.getByRole("tab", { name: "Overview" }).waitFor();
    await page.locator(".planning-plans li").first().waitFor();
    assert.ok(await page.locator(".planning-plans li").count() > 0);
    assert.match(await page.locator(".planning-modes").textContent(), /Project with planning wiki/);
    assert.match(await page.locator(".planning-modes").textContent(), /Standalone planning wiki/);
    assert.equal(await page.locator(".planning-top").count(), 6);
    const plan = page.locator(".planning-plans li").first().getByRole("button");
    await plan.click();
    await page.getByRole("dialog").waitFor();
    await page.keyboard.press("Escape");
    await page.getByRole("dialog").waitFor({ state: "hidden" });
    assert.equal(await plan.evaluate((node) => node === document.activeElement), true);
    for (const name of ["Phase Tracker", "Graph", "Search"]) {
        await page.getByRole("tab", { name, exact: true }).click();
    }
    await page.setViewportSize({ width: 375, height: 812 });
    await page.emulateMedia({ forcedColors: "active", reducedMotion: "reduce" });
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
    assert.deepEqual(errors, []);
    console.log("About, three verified skill downloads, sample source modes, priority plans, drawer focus and four Planning tabs passed in Chromium at desktop and 375px forced colors");
} finally {
    await browser.close();
    server.close();
}
