// Repository loading progress, a complete mid-size graph and browser storage estimates, in Chromium and Playwright WebKit.
// Arguments: public directory, deployment base path, screenshot directory. ACORN_BROWSER_ENGINE limits the run to one engine.
import assert from "node:assert/strict";
import { mkdir, readFile, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium, webkit } from "playwright";

const root = resolve(process.argv[2] || "target/dx/acorn-web/release/web/public");
const prefix = (process.argv[3] || "").replace(/\/$/, "");
const output = resolve(process.argv[4] || "target/repository-feedback");
const seed = JSON.parse(await readFile(new URL("../assets/examples/publications.json", import.meta.url), "utf8"));
const sha = "a".repeat(40);
const files = Array.from({ length: 32 }, (_, index) => {
    const activity = structuredClone(seed);
    activity.meta.identifier = `feedback-${index}`;
    activity.meta.doi = `10.5072/feedback-${index}`;
    for (const entry of activity.logbook.entries) entry.projectId = activity.meta.identifier;
    return { path: `project-${index}/activity.json`, content: JSON.stringify(activity) };
});
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
    const { pathname } = new URL(request.url, "http://localhost");
    const path = resolve(root, `.${pathname.startsWith(`${prefix}/`) ? pathname.slice(prefix.length) : pathname}`);
    if (path !== root && !path.startsWith(root + sep)) { response.writeHead(403).end(); return; }
    const file = await stat(path).then(info => info.isDirectory() ? resolve(path, "index.html") : path).catch(() => path);
    const bytes = await readFile(file).catch(() => null);
    response.writeHead(200, { "Content-Type": bytes ? types[extname(file)] || "application/octet-stream" : "text/html" });
    response.end(bytes || await readFile(resolve(root, "index.html")));
});
await mkdir(output, { recursive: true });
await new Promise(ready => server.listen(0, "127.0.0.1", ready));
try {
    for (const [engine, launcher] of [["chromium", chromium], ["webkit", webkit]].filter(([engine]) => !process.env.ACORN_BROWSER_ENGINE || process.env.ACORN_BROWSER_ENGINE === engine)) {
        const browser = await launcher.launch();
        try {
            const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: "reduce" });
            const errors = [];
            page.on("pageerror", error => errors.push(error.message));
            await page.addInitScript(() => {
                window.estimateAvailable = true;
                Object.defineProperty(Object.getPrototypeOf(navigator.storage), "estimate", { value: async () => window.estimateAvailable ? { usage: 6 * 1024 ** 3, quota: 300 * 1024 ** 3 } : {} });
            });
            let releaseFile;
            const blocked = new Promise(resolve => { releaseFile = resolve; });
            let requested = 0;
            await page.route("https://gitlab.example.test/api/**", async route => {
                const url = route.request().url();
                let body;
                // GraphQL reports no project, so loading falls back to the REST endpoints below.
                if (url.endsWith("/api/graphql")) body = { data: { project: null } };
                else if (url.endsWith("/group%2Ffixture")) body = { id: 42, default_branch: "main" };
                else if (url.includes("/commits/")) body = { id: sha };
                else if (url.includes("/repository/tree?")) body = files.map(file => ({ type: "blob", path: file.path }));
                else {
                    // Files download in parallel: answer the first request and hold every other one, so progress stops at one file.
                    requested += 1;
                    if (requested > 1) await blocked;
                    const path = decodeURIComponent(url.split("/repository/files/")[1].split("/raw?")[0]);
                    body = files.find(file => file.path === path).content;
                }
                await route.fulfill({ contentType: "application/json", headers: { "Access-Control-Allow-Origin": "*" }, body: typeof body === "string" ? body : JSON.stringify(body) });
            });
            await page.goto(`http://127.0.0.1:${server.address().port}${prefix}/`);
            await page.locator(".remote-entry > summary").click();
            await page.getByRole("combobox", { name: "Repository or URL", exact: true }).fill("https://gitlab.example.test/group/fixture");
            await page.getByRole("button", { name: "Add / refresh bucket", exact: true }).click();
            await page.locator(".bucket-progress").getByText("Downloading research files · 1 of 32 files", { exact: true }).waitFor();
            assert.equal(await page.getByRole("progressbar", { name: "Repository files downloaded" }).getAttribute("value"), "1");
            await page.screenshot({ path: resolve(output, `${engine}-progress.png`) });
            releaseFile();
            await page.locator(".notifications .notification-text").getByText(/32 files/).waitFor({ timeout: 60000 });
            await page.locator('nav a[title="Graph"]').click();
            // This graph fits the 1,500-entity and 3,000-relationship diagram budget, so all of it is drawn. graph-smoke.mjs exceeds the budget.
            await page.locator(".graph-node").first().waitFor();
            const [entities, relationships] = (await page.locator(".graph-count").innerText()).match(/from (\d+) entities and (\d+) relationships/).slice(1).map(Number);
            assert.ok(entities > files.length * 2 && relationships > entities, `the fixture is a mid-size graph (${entities} entities, ${relationships} relationships)`);
            assert.equal(await page.locator(".graph-node").count(), entities);
            assert.equal(await page.locator(".graph-edge").count(), relationships);
            await page.getByRole("tab", { name: "Entities", exact: true }).click();
            assert.equal(await page.locator(".graph-item").count(), entities);
            await page.locator(".graph-item button").last().click();
            await page.locator(".graph-node.selected").first().waitFor();
            await page.screenshot({ path: resolve(output, `${engine}-graph.png`) });
            await page.locator('nav a[title="Settings"]').click();
            await page.locator("#browser-storage > summary").click();
            await page.getByText("6.0 GiB of about 300.0 GiB", { exact: true }).waitFor().catch(async error => {
                console.error("Storage state:", await page.locator("#browser-storage").innerText(), await page.evaluate(async () => ({ estimate: await navigator.storage.estimate(), status: await window.acornWorkspaceStorage.status(), errors: window.estimateAvailable })));
                await page.screenshot({ path: resolve(output, `${engine}-storage-failure.png`) });
                throw error;
            });
            const storageProgress = page.getByRole("progressbar", { name: "Site storage used" });
            assert.equal(await storageProgress.getAttribute("max"), String(300 * 1024 ** 3));
            await page.screenshot({ path: resolve(output, `${engine}-storage.png`) });
            await page.evaluate(() => { window.estimateAvailable = false; });
            await page.getByRole("button", { name: /Refresh.*estimate/ }).click();
            await page.getByText("Site usage estimate unavailable in this browser.", { exact: true }).waitFor();
            assert.equal(await storageProgress.count(), 0);
            assert.deepEqual(errors, []);
            console.log(`${engine}: repository progress, complete graph, entity selection and 64-bit/unavailable storage estimates passed`);
        } finally { await browser.close(); }
    }
} finally {
    server.close();
    server.closeAllConnections();
}
