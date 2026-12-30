import assert from "node:assert/strict";
import { mkdir, readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium, firefox, webkit } from "playwright";

const root = resolve(process.argv[2]);
const prefix = process.argv[4] ?? "";
assert.ok(prefix === "" || /^\/[a-z0-9-]+$/.test(prefix));
const output = resolve(process.argv[3] ?? "target/retro-validation");
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".png": "image/png", ".svg": "image/svg+xml", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
    try {
        const pathname = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
        assert.ok(pathname.startsWith(`${prefix}/`));
        const path = pathname.slice(prefix.length);
        const file = resolve(root, `.${path === "/" ? "/index.html" : path}`);
        assert.ok(file.startsWith(`${root}${sep}`));
        const bytes = await readFile(file).catch(() => null);
        response.writeHead(bytes || !extname(file) ? 200 : 404, { "Content-Type": bytes ? types[extname(file)] ?? "application/octet-stream" : "text/html" });
        response.end(bytes ?? await readFile(resolve(root, "index.html")));
    } catch {
        response.writeHead(404);
        response.end();
    }
});
await mkdir(output, { recursive: true });
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const origin = `http://127.0.0.1:${server.address().port}${prefix}`;
try {
    for (const [engine, type] of Object.entries({ chromium, firefox, webkit })) {
        const browser = await type.launch();
        try {
            const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, reducedMotion: "reduce", colorScheme: "dark" });
            await context.addInitScript(() => {
                localStorage.setItem("acorn.v1.state.tour.completed", "true");
            });
            await context.route("**/*", (route) => route.request().url().startsWith(origin) || /^(data|blob):/.test(route.request().url()) ? route.continue() : route.abort());
            const page = await context.newPage();
            const errors = [];
            page.on("pageerror", (error) => errors.push(error.message));
            const visit = async (path) => {
                await page.goto(origin + path);
                await page.waitForFunction(() => Boolean(window.acornChrome && document.querySelector(".workspace")));
                await page.evaluate(() => document.fonts.ready);
            };
            await visit("/settings");
            await page.locator("#appearance-settings > summary").click();
            await page.locator('[data-theme-choice="retro"]').click();
            await page.waitForFunction(() => document.querySelector(".workspace").dataset.theme === "retro");
            assert.equal(await page.locator('[data-theme-choice="retro"]').getAttribute("aria-pressed"), "true");
            assert.equal(await page.evaluate(() => localStorage.getItem("acorn.v1.appearance.theme")), "retro");
            assert.equal(await page.locator(".workspace").evaluate((node) => getComputedStyle(node).backgroundColor), "rgb(199, 209, 164)");
            assert.match(await page.locator(".workspace").evaluate((node) => getComputedStyle(node).fontFamily), /monospace/);
            await visit("/settings?theme=dark");
            assert.equal(await page.locator(".workspace").getAttribute("data-theme"), "dark");
            assert.equal(await page.evaluate(() => localStorage.getItem("acorn.v1.appearance.theme")), "retro");
            for (const width of [320, 390, 768, 1280]) {
                await page.setViewportSize({ width, height: 900 });
                await visit("/settings");
                assert.equal(await page.locator(".workspace").getAttribute("data-theme"), "retro");
                await page.locator("#appearance-settings > summary").click();
                assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1), `${engine}: overflow at ${width}`);
                await page.screenshot({ path: resolve(output, `${engine}-settings-${width}.png`) });
            }
            await visit("/settings?preview-loader=1&theme=retro");
            assert.equal(await page.locator("#boot").evaluate((node) => getComputedStyle(node).backgroundColor), "rgb(199, 209, 164)");
            await visit("/");
            const sample = page.getByRole("button", { name: "Try Sample Data", exact: true });
            assert.notEqual(await sample.evaluate((node) => getComputedStyle(node).boxShadow), "none");
            await sample.click();
            await page.waitForURL("**/portfolio");
            await page.evaluate(() => window.acornWorkspaceStorage.status());
            await visit("/review");
            await page.locator(".tool-settings > summary").click();
            const choice = page.locator('.tool-settings .choice-bar').first().locator('button').nth(1);
            await choice.click();
            assert.equal(await choice.getAttribute("aria-pressed"), "true");
            const bar = choice.locator("..");
            assert.equal(await bar.evaluate((node) => getComputedStyle(node, "::before").backgroundColor), "rgb(44, 54, 24)");
            await page.screenshot({ path: resolve(output, `${engine}-review.png`) });
            const opened = context.waitForEvent("page");
            await page.locator(".code-editor:has(#content)").getByRole("button", { name: "Open code editor in new tab" }).click();
            const popup = await opened;
            await popup.waitForFunction(() => document.querySelector(".workspace")?.dataset.theme === "retro" && Boolean(document.querySelector(".cm-editor")));
            await page.evaluate(() => window.acornChrome.theme.choose("light"));
            await popup.waitForFunction(() => document.querySelector(".workspace")?.dataset.theme === "light");
            await page.evaluate(() => window.acornChrome.theme.choose("retro"));
            await popup.waitForFunction(() => document.querySelector(".workspace")?.dataset.theme === "retro");
            await popup.close();
            await visit("/graph");
            await page.locator(".graph-settings > summary").click();
            const search = page.locator(".search-input").first();
            await search.waitFor();
            const input = search.locator("input");
            const regex = search.getByRole("button", { name: "Regular expression", exact: true });
            const sensitive = search.getByRole("button", { name: "Match case", exact: true });
            const word = search.getByRole("button", { name: "Whole word", exact: true });
            await regex.click();
            assert.equal(await regex.getAttribute("aria-pressed"), "true");
            await sensitive.click();
            assert.equal(await regex.getAttribute("aria-pressed"), "true");
            assert.equal(await sensitive.getAttribute("aria-pressed"), "true");
            const inputBounds = await input.boundingBox();
            for (const button of [sensitive, regex, word]) {
                const bounds = await button.boundingBox();
                assert.ok(bounds.x >= inputBounds.x && bounds.x + bounds.width <= inputBounds.x + inputBounds.width);
                assert.ok(bounds.y >= inputBounds.y && bounds.y + bounds.height <= inputBounds.y + inputBounds.height);
            }
            await sensitive.focus();
            await page.keyboard.press("Tab");
            assert.equal(await regex.evaluate((node) => getComputedStyle(node).outlineWidth), "3px");
            await page.screenshot({ path: resolve(output, `${engine}-search.png`) });
            await visit("/geospatial");
            await page.locator(".cesium-widget canvas").waitFor();
            assert.equal(await page.locator(".workspace").getAttribute("data-theme"), "retro");
            await page.screenshot({ path: resolve(output, `${engine}-map.png`) });
            assert.deepEqual(errors, [], `${engine}: uncaught application errors`);
            console.log(`${engine}: Retro selection, persistence, URL override, four widths, button shadows, sliding choices, inline search modifiers, focus, editor popout and map bridge passed`);
        } finally {
            await browser.close();
        }
    }
} finally {
    await new Promise((done) => server.close(done));
}
