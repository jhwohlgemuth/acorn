import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, resolve, sep } from "node:path";
import { firefox, webkit } from "playwright";
import { checkPlanAssets } from "./asset-checks.mjs";
import { checkDashboardAppearance, checkDashboardTab, checkEveryTile, checkFreeDragging, checkKeyboardEditing, checkMouseDragging, checkTilePicker, checkTilePopups, checkTileSizes } from "./dashboard-checks.mjs";
import { checkDetailsSize, checkFullScreenImages } from "./details-checks.mjs";

const engine = process.argv[2];
const browserType = { firefox, webkit }[engine];
assert.ok(browserType, "Choose firefox or webkit");
const root = resolve(process.argv[3] ?? "target/dx/acorn-web/release/web/public");
const prefix = `/${(process.argv[4] ?? "").replace(/^\/+|\/+$/g, "")}`.replace(/\/$/, "");
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
    const requested = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
    if (!requested.startsWith(`${prefix}/`)) { response.writeHead(404); response.end(); return; }
    const path = resolve(root, `.${requested.slice(prefix.length)}`);
    if (path !== root && !path.startsWith(`${root}${sep}`)) { response.writeHead(404); response.end(); return; }
    const file = await stat(path).then((info) => info.isDirectory() ? resolve(path, "index.html") : path).catch(() => path);
    const bytes = await readFile(file).catch(() => null);
    response.writeHead(bytes ? 200 : 404, { "Content-Type": types[extname(file)] ?? (bytes ? "application/octet-stream" : "text/html") });
    response.end(bytes ?? await readFile(resolve(root, "index.html")));
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const origin = `http://127.0.0.1:${server.address().port}`;
const temporary = await mkdtemp(resolve(tmpdir(), `acorn-${engine}-effects-`));
// Playwright WebKit on Windows often cannot read a picked file whose modified time is a whole second, as in a checkout.
const publications = resolve(temporary, "index.json");
await writeFile(publications, await readFile("crates/acorn-web/assets/examples/publications.json"));
/** Arrange the sample dashboard. A normal profile is used, because WebKit forgets loaded files in a private one when the page reloads. */
async function checkDashboard() {
    // Firefox saves a WebP and also opens it in a tab, which Playwright then does not report as a download.
    const firefoxUserPrefs = engine === "firefox" ? { "browser.download.viewableInternally.enabledTypes": "" } : undefined;
    const context = await browserType.launchPersistentContext(resolve(temporary, "profile"), { viewport: { width: 1440, height: 1000 }, firefoxUserPrefs });
    try {
        const page = await context.newPage();
        page.setDefaultTimeout(20000);
        const errors = [];
        page.on("pageerror", (error) => errors.push(error.message));
        await page.goto(`${origin}${prefix}/`);
        await page.getByRole("button", { name: "Try Sample Data" }).click();
        await page.locator("[data-tile-id]").first().waitFor();
        await checkDetailsSize(page);
        await checkFullScreenImages(page);
        await checkMouseDragging(page);
        await checkFreeDragging(page);
        await checkKeyboardEditing(page);
        await checkTilePicker(page);
        await checkTileSizes(page);
        await checkTilePopups(page);
        const layouts = await checkEveryTile(page);
        const forced = await checkDashboardAppearance(page);
        await checkDashboardTab(page);
        // Last, because its copy notification would cover the tile corners the dashboard checks press.
        await checkPlanAssets(page);
        assert.deepEqual(errors, []);
        return `details panel sizes, full-screen images, dashboard editing by mouse and keyboard, tile sizes and popups, ${layouts} layouts of every tile, five themes, 200% text${forced ? ", forced colors" : ""}, the dashboard tab, and plan asset cards and downloads`;
    } finally {
        await context.close();
    }
}
const browser = await browserType.launch();
try {
    const context = await browser.newContext({ acceptDownloads: true });
    const page = await context.newPage();
    page.setDefaultTimeout(20000);
    const failures = [];
    page.on("pageerror", (error) => failures.push(error.message));
    page.on("request", (request) => { if (request.url().startsWith("http") && !request.url().startsWith(`${origin}${prefix}/`)) failures.push(`External request: ${request.url()}`); });
    await page.goto(`${origin}${prefix}/`);
    await page.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    await page.waitForFunction(() => Boolean(window.acornWorkspace && window.acornDownload));
    // Playwright Firefox intermittently cancels native dialogs before setFiles; inject files into the same input.
    if (engine === "firefox") await page.evaluate(() => {
        const click = HTMLInputElement.prototype.click;
        HTMLInputElement.prototype.click = function () { if (this.type !== "file") click.call(this); };
    });
    await page.evaluate(() => { window.__fileEvents = []; for (const type of ["change", "cancel"]) document.addEventListener(type, (event) => { if (event.target.type === "file") window.__fileEvents.push({ type, names: Array.from(event.target.files).map(file => file.name) }); }, true); });
    const choose = async (kind, files) => {
        const before = await page.evaluate(() => window.__fileEvents.length);
        await page.getByRole("button", { name: "Open file or folder", exact: false }).click();
        if (engine === "firefox") {
            await page.getByRole("button", { name: kind, exact: true }).click();
            await page.locator('input[type="file"]').setInputFiles(files);
        } else {
            const selection = page.waitForEvent("filechooser").then((chooser) => chooser.setFiles(files));
            await Promise.all([page.getByRole("button", { name: kind, exact: true }).click(), selection]);
        }
        await page.waitForFunction((count) => window.__fileEvents.length > count, before);
        return page.evaluate((count) => window.__fileEvents[count], before);
    };
    const fileSelection = await choose("Files", publications);
    assert.equal(fileSelection.type, "change", `Automated ${engine} file selection was cancelled`);
    await page.locator(".sidebar-session").getByText("1 activity · 1 file", { exact: true }).waitFor();
    await page.locator('nav a[title="Review"]').click();
    await page.getByRole("heading", { name: "Review", exact: true }).waitFor();
    await page.getByRole("button", { name: "Use example", exact: true }).click();
    await page.getByRole("button", { name: "Validate", exact: true }).click();
    await page.getByRole("button", { name: "Download result", exact: true }).waitFor();
    await page.getByText("Raw result JSON", { exact: true }).click();
    const nativeClipboard = await page.evaluate(() => Boolean(navigator.clipboard?.writeText));
    await page.evaluate(() => {
        window.__copied = null;
        Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText: async (value) => { window.__copied = value; } } });
    });
    await page.getByRole("button", { name: "Copy JSON", exact: true }).click();
    await page.waitForFunction(() => Boolean(window.__copied));
    assert.ok(JSON.parse(await page.evaluate(() => window.__copied)).diagnostics, "Copy emits the structured result");
    await page.evaluate(() => Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText: async () => { throw Error("denied"); } } }));
    await page.getByRole("button", { name: "Copy JSON", exact: true }).click();
    await page.locator(".notifications .notification-text").getByText("Clipboard unavailable. Select and copy the code manually.", { exact: true }).waitFor();
    await page.evaluate(() => {
        window.__download = { created: [], revoked: [] };
        const create = URL.createObjectURL.bind(URL);
        const revoke = URL.revokeObjectURL.bind(URL);
        URL.createObjectURL = (blob) => { window.__download.created.push(blob.type); return create(blob); };
        URL.revokeObjectURL = (url) => { window.__download.revoked.push(url); return revoke(url); };
    });
    const downloading = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download result", exact: true }).click();
    const download = await downloading;
    assert.match(download.suggestedFilename(), /\.json$/);
    assert.ok(JSON.parse(await readFile(await download.path(), "utf8")).diagnostics);
    await page.waitForFunction(() => window.__download.revoked.length > 0);
    assert.ok((await page.evaluate(() => window.__download.created)).some((mime) => mime.startsWith("application/json")));
    await page.locator('nav a[title="Compare"]').click();
    await page.getByRole("heading", { name: "Compare", exact: true }).waitFor();
    await page.locator("#content-editor").fill("before\n");
    await page.locator("#after-editor").fill("after\n");
    await page.getByRole("button", { name: "Compare", exact: true }).click();
    const unifiedDownload = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download result", exact: true }).click();
    const unified = await unifiedDownload;
    assert.equal(unified.suggestedFilename(), "acorn-changes.diff");
    assert.match(await readFile(await unified.path(), "utf8"), /\+after/);
    assert.ok((await page.evaluate(() => window.__download.created)).includes("text/plain;charset=utf-8"));
    await page.locator(".tool-settings > summary").click();
    await page.getByRole("group", { name: "Diff format", exact: true }).getByRole("button", { name: "JSON Patch", exact: true }).click();
    await page.locator("#content-editor").fill('{"title":"Before"}');
    await page.locator("#after-editor").fill('{"title":"After"}');
    await page.getByRole("button", { name: "Compare", exact: true }).click();
    const patchDownload = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download result", exact: true }).click();
    const patch = await patchDownload;
    assert.equal(patch.suggestedFilename(), "acorn-changes.json");
    assert.equal(JSON.parse(await readFile(await patch.path(), "utf8"))[0].op, "replace");
    assert.ok((await page.evaluate(() => window.__download.created)).includes("application/json-patch+json;charset=utf-8"));
    await page.waitForFunction(() => window.__download.created.length === window.__download.revoked.length);
    await page.evaluate(() => {
        window.__downloadCreate = URL.createObjectURL;
        URL.createObjectURL = () => { throw Error("denied"); };
    });
    await page.getByRole("button", { name: "Download result", exact: true }).click();
    await page.locator(".notifications .notification-text").getByText("Download unavailable. Copy the result instead.", { exact: true }).waitFor();
    await page.evaluate(() => { URL.createObjectURL = window.__downloadCreate; });
    await page.locator('nav a[title="Home"]').click();
    await page.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    const supportsFolder = await page.evaluate(() => "webkitdirectory" in document.createElement("input"));
    let folderResult = "browser fallback";
    let maximumSession = "folder API unavailable";
    if (supportsFolder) {
        await mkdir(resolve(temporary, "folder/nested"), { recursive: true });
        await writeFile(resolve(temporary, "folder/nested/activity.json"), await readFile("crates/acorn-web/assets/examples/publications.json"));
        await writeFile(resolve(temporary, "folder/readme.txt"), "Cross-engine folder text");
        await writeFile(resolve(temporary, "folder/ignored.bin"), "unsupported");
        const selection = await choose("Folder", resolve(temporary, "folder"));
        if (selection.type === "change") {
            await page.getByText(/2 files loaded; 1 entries skipped/).first().waitFor();
            await page.locator(".loaded-tree > summary").click();
            await page.locator(".loaded-tree summary").filter({ hasText: /^\s*folder\s*$/ }).click();
            await page.getByRole("button", { name: "readme.txt", exact: true }).focus();
            await page.keyboard.press("Enter");
            const drawer = page.getByRole("dialog");
            await drawer.waitFor();
            await drawer.getByRole("tab", { name: "Source", exact: true }).click();
            assert.equal(await drawer.locator("#drawer-source").inputValue(), "Cross-engine folder text");
            await page.keyboard.press("Escape");
            await drawer.waitFor({ state: "hidden" });
            folderResult = "nested folder and keyboard tree";
        } else {
            folderResult = "directory picker cancelled by automation; manual selection unverified";
        }
        await mkdir(resolve(temporary, "maximum/a"), { recursive: true });
        await mkdir(resolve(temporary, "maximum/b"), { recursive: true });
        await Promise.all(Array.from({ length: 500 }, (_, index) => writeFile(resolve(temporary, `maximum/${index < 250 ? "a" : "b"}/file-${String(index).padStart(3, "0")}.txt`), `Folder item ${index}`)));
        const loadStarted = Date.now();
        const maximumSelection = await choose("Folder", resolve(temporary, "maximum"));
        assert.equal(maximumSelection.type, "change", `Automated ${engine} maximum folder selection was cancelled`);
        await page.locator(".sidebar-session").getByText("0 activities · 500 files", { exact: true }).waitFor();
        const loadMs = Date.now() - loadStarted;
        const treeStarted = Date.now();
        if (await page.locator(".loaded-tree").getAttribute("open") === null) await page.locator(".loaded-tree > summary").click();
        await page.locator(".loaded-tree summary").filter({ hasText: /^\s*b\s*$/ }).click();
        await page.getByRole("button", { name: "file-499.txt", exact: true }).click();
        const maximumDrawer = page.getByRole("dialog");
        await maximumDrawer.waitFor();
        await maximumDrawer.getByRole("tab", { name: "Source", exact: true }).click();
        assert.equal(await maximumDrawer.locator("#drawer-source").inputValue(), "Folder item 499");
        const inspectMs = Date.now() - treeStarted;
        await page.keyboard.press("Escape");
        await maximumDrawer.waitFor({ state: "hidden" });
        maximumSession = `500-file load ${loadMs} ms and last-file inspection ${inspectMs} ms`;
        await page.evaluate(() => {
            const leaf = (name, content) => ({ name, isFile: true, file(resolve) { resolve(new File([content], name, { type: "text/plain" })); } });
            const directory = (name, batches) => ({ name, isDirectory: true, createReader() { let index = 0; return { readEntries(resolve) { resolve(batches[index++] ?? []); } }; } });
            const nested = directory("nested", [[leaf("a.txt", "Nested drop")], []]);
            const root = directory("dropped", [[nested], [leaf("b.txt", "Root drop"), leaf("ignored.bin", "unsupported")], []]);
            const event = new Event("drop", { bubbles: true, cancelable: true });
            Object.defineProperty(event, "dataTransfer", { value: { items: [{ webkitGetAsEntry: () => root }], files: [] } });
            document.querySelector("[data-workspace-drop]").dispatchEvent(event);
        });
        await page.locator(".sidebar-session").getByText("0 activities · 2 files", { exact: true }).waitFor();
        await page.getByText(/2 files loaded; 1 entries skipped/).first().waitFor();
        if (await page.locator(".loaded-tree").getAttribute("open") === null) await page.locator(".loaded-tree > summary").click();
        for (const name of ["dropped", "nested"]) {
            const summary = page.locator(".loaded-tree summary").filter({ hasText: new RegExp(`^\\s*${name}\\s*$`) });
            if (await summary.locator("..").getAttribute("open") === null) await summary.click();
        }
        await page.getByRole("button", { name: "a.txt", exact: true }).click();
        const droppedDrawer = page.getByRole("dialog");
        await droppedDrawer.waitFor();
        await droppedDrawer.getByRole("tab", { name: "Source", exact: true }).click();
        assert.equal(await droppedDrawer.locator("#drawer-source").inputValue(), "Nested drop");
        await page.keyboard.press("Escape");
        await droppedDrawer.waitFor({ state: "hidden" });
        folderResult += ", batched nested drop with unsupported-file rejection";
        await page.evaluate(() => {
            window.__createElement = document.createElement;
            document.createElement = function (tag, ...args) {
                return tag === "input" ? { type: "", multiple: false, accept: "" } : window.__createElement.call(this, tag, ...args);
            };
        });
        await page.getByRole("button", { name: "Open file or folder", exact: false }).click();
        await page.getByRole("button", { name: "Folder", exact: true }).click();
        await page.locator(".notifications .notification-text").getByText(/Folder selection is unavailable in this browser/).waitFor();
        await page.evaluate(() => { document.createElement = window.__createElement; });
        const fallbackSelection = await choose("Files", publications);
        assert.equal(fallbackSelection.type, "change");
        await page.locator(".sidebar-session").getByText("1 activity · 1 file", { exact: true }).waitFor();
        folderResult += ", unavailable-directory fallback with file recovery";
    } else {
        await page.getByRole("button", { name: "Open file or folder", exact: false }).click();
        await page.getByRole("button", { name: "Folder", exact: true }).click();
        await page.locator(".notifications .notification-text").getByText(/Folder selection is unavailable/).waitFor();
        await choose("Files", publications);
        await page.locator(".sidebar-session").getByText("1 activity · 1 file", { exact: true }).waitFor();
    }
    const planningPage = await context.newPage();
    await planningPage.setViewportSize({ width: 1500, height: 900 });
    await planningPage.goto(`${origin}${prefix}/`);
    await planningPage.getByRole("button", { name: "Try Sample Data" }).click();
    await planningPage.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await planningPage.locator('nav a[title="Planning"]').click();
    await planningPage.getByText("Phase Tracker", { exact: true }).first().click();
    await planningPage.locator(".planning-panel > .planning-settings > summary").click();
    // Engines size shrink-to-fit boxes differently; a box narrower than its options makes the bar page, or flip in and out of paging.
    for (const width of [390, 1000, 1500]) {
        await planningPage.setViewportSize({ width, height: 900 });
        await planningPage.waitForTimeout(500);
        const layouts = await planningPage.locator(".planning-settings").evaluate(async (settings) => {
            const seen = new Set();
            for (let frame = 0; frame < 30; frame += 1) {
                seen.add([...settings.querySelectorAll(".choice-control")].map((control) => `${control.dataset.overflow} ${Math.round(control.getBoundingClientRect().width)}`).join(", "));
                await new Promise(requestAnimationFrame);
            }
            return [...seen];
        });
        assert.equal(layouts.length, 1, `Phase Tracker filters hold still at ${width}px: ${layouts.join(" | ")}`);
        const paged = await planningPage.getByRole("group", { name: "Needs attention", exact: true }).locator(".choice-control").getAttribute("data-overflow");
        assert.equal(paged, "false", `The two Needs attention options fit without paging at ${width}px`);
    }
    await planningPage.close();
    await page.locator('nav a[title="Settings"]').click();
    await page.locator("#appearance-settings > summary").click();
    await page.locator('[data-theme-choice="uswds"]').click();
    await page.locator('.workspace[data-theme=uswds]').waitFor();
    await page.reload();
    await page.locator('.workspace[data-theme=uswds]').waitFor();
    assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), 'uswds');
    await page.emulateMedia({ colorScheme: 'dark' });
    assert.equal(await page.locator('.workspace').getAttribute('data-theme'), 'uswds');
    assert.equal(await page.locator('#theme-toggle').isVisible(), false);
    assert.equal(await page.locator('.theme-static').isVisible(), true);
    if (await page.locator("#appearance-settings").getAttribute("open") === null) await page.locator("#appearance-settings > summary").click();
    await page.locator('[data-theme-choice="dark"]').click();
    assert.equal(await page.locator('.workspace').getAttribute('data-theme'), 'dark');
    assert.equal(await page.locator('#theme-toggle').isVisible(), true);
    assert.equal(await page.locator('.theme-static').isVisible(), false);
    assert.deepEqual(failures, []);
    const cancelPage = await context.newPage();
    await cancelPage.goto(`${origin}${prefix}/`);
    await cancelPage.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    if (engine === "firefox") await cancelPage.evaluate(() => {
        const click = HTMLInputElement.prototype.click;
        HTMLInputElement.prototype.click = function () { if (this.type !== "file") click.call(this); };
    });
    const beforeCancel = await cancelPage.locator(".sidebar-session").innerText();
    await cancelPage.getByRole("button", { name: "Open file or folder", exact: false }).click();
    if (engine === "firefox") {
        await cancelPage.getByRole("button", { name: "Files", exact: true }).click();
        await cancelPage.locator('input[type="file"]').dispatchEvent("cancel");
    } else {
        const cancellation = cancelPage.waitForEvent("filechooser").then((chooser) => chooser.setFiles([]));
        await Promise.all([cancelPage.getByRole("button", { name: "Files", exact: true }).click(), cancellation]);
    }
    await cancelPage.waitForFunction(() => !document.querySelector('input[type="file"]'));
    assert.equal(await cancelPage.locator(".sidebar-session").innerText(), beforeCancel, "Cancelling the picker preserves the prior session");
    await cancelPage.close();
    const dashboard = await checkDashboard();
    console.log(`${engine} ${browser.version()}: ${engine === "firefox" ? "synthetic chooser cancellation and file selection" : "native chooser cancellation and file selection"}, ${folderResult}, ${maximumSession}, copy feedback, JSON/diff/Patch downloads, denied-download feedback, URL cleanup, USWDS persistence and flag label, ${dashboard}, and no external requests passed; native clipboard API ${nativeClipboard ? "present" : "unavailable"}.`);
} finally {
    await browser.close();
    await new Promise((closed) => server.close(closed));
    await rm(temporary, { recursive: true, force: true });
}
