// Creates presentations from the built workspace, then opens each downloaded file as a person would: from disk, offline.
//
// node crates/acorn-web/scripts/presentation-smoke.mjs [public directory] [base path] [chromium|firefox|webkit]
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import * as playwright from "playwright";

const root = resolve(process.argv[2] || "target/dx/acorn-web/release/web/public");
const prefix = (process.argv[3] || "").replace(/\/$/, "");
const engine = process.argv[4] || "chromium";
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
    try {
        const pathname = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
        assert.ok(pathname.startsWith(`${prefix}/`));
        const path = resolve(root, `.${pathname.slice(prefix.length)}`);
        assert.ok(path === root || path.startsWith(root + sep));
        const file = await stat(path).then((info) => (info.isDirectory() ? resolve(path, "index.html") : path)).catch(() => path);
        const bytes = await readFile(file).catch(() => null);
        response.writeHead(200, { "Content-Type": bytes ? types[extname(file)] || "application/octet-stream" : "text/html" });
        response.end(bytes || (await readFile(resolve(root, "index.html"))));
    } catch {
        response.writeHead(404).end();
    }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const origin = `http://127.0.0.1:${server.address().port}`;
const temporary = await mkdtemp(join(tmpdir(), "acorn-presentation-"));
const plan = [
    "---",
    "type: Plan",
    "title: Drawn plan",
    "status: ready",
    "---",
    "# Outcome",
    "",
    "```pikchr",
    'box "First"; arrow; box "Last"',
    "```",
    "",
    "```mermaid",
    "flowchart LR",
    "  A[Draft] --> B[Review]",
    "```",
    "",
    "# Execution phases",
    "",
    "## DRW-01 — Draw it",
    "",
    "- Status: ready",
    "",
].join("\n");
await mkdir(join(temporary, "wiki/project/.wiki"), { recursive: true });
await writeFile(join(temporary, "wiki/project/.wiki/drawn.md"), plan);
const browser = await playwright[engine].launch();
const errors = [];
try {
    const context = await browser.newContext({ acceptDownloads: true, viewport: { width: 1280, height: 900 } });
    // Chromium's own folder picker cannot be automated; without it the app uses a file input.
    await context.addInitScript(() => { delete window.showDirectoryPicker; });
    const page = await context.newPage();
    page.setDefaultTimeout(20000);
    const benign = "ResizeObserver loop completed with undelivered notifications.";
    page.on("pageerror", (error) => error.message === benign || errors.push(error.message));
    page.on("request", (request) => {
        if (request.url().startsWith("http") && !request.url().startsWith(`${origin}${prefix}/`)) errors.push(`External request: ${request.url()}`);
    });
    const nav = (name) => page.locator(`nav a[title="${name}"]`).click();
    const dialog = page.locator("#presentation-dialog");
    const create = async () => {
        const [download] = await Promise.all([page.waitForEvent("download"), dialog.getByRole("button", { name: "Download presentation" }).click()]);
        const path = join(temporary, `${engine}-${download.suggestedFilename()}`);
        await download.saveAs(path);
        await dialog.locator(".presentation-result li").first().waitFor();
        return { html: await readFile(path, "utf8"), name: download.suggestedFilename(), path };
    };
    // The saved file presents by itself: no server, no network and nothing its policy refuses.
    const present = async ({ path }) => {
        const viewer = await browser.newContext({ offline: true });
        const deck = await viewer.newPage();
        deck.on("pageerror", (error) => errors.push(`Deck: ${error.message}`));
        deck.on("console", (message) => message.type() === "error" && errors.push(`Deck: ${message.text()}`));
        await deck.goto(pathToFileURL(path).href);
        await deck.waitForFunction(() => window.Reveal?.isReady());
        const titles = await deck.locator(".slides section :is(h1, h2)").allTextContents();
        await viewer.close();
        return titles;
    };

    await page.goto(`${origin}${prefix}/`);
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.waitForURL(/\/portfolio/);
    const open = page.locator("#create-portfolio-presentation");
    await open.click();
    await dialog.getByRole("heading", { name: "Create a presentation of this portfolio" }).waitFor();
    const sources = dialog.locator(".presentation-sources li");
    const count = await sources.count();
    assert.ok(count > 2, "the sample has several projects");
    const paths = await sources.locator("label span").allTextContents();
    await dialog.getByRole("button", { name: `Move ${paths[1]} up` }).click();
    await page.waitForFunction((path) => document.querySelector(".presentation-sources li span")?.textContent === path, paths[1]);
    for (let index = 2; index < count; index += 1) await sources.nth(index).getByRole("checkbox").uncheck();
    assert.equal(await dialog.locator("#presentation-theme").inputValue(), await dialog.locator("#presentation-theme option:checked").getAttribute("value"));
    await dialog.locator("#presentation-theme").selectOption("uswds");
    await dialog.getByLabel("Include speaker notes").uncheck();
    const template = (id) => JSON.stringify({ version: 1, id, title: "Our template", description: "Ours.", sources: ["projects"], slides: [{ layout: "title" }] });
    const supply = (text) => dialog.getByLabel("Use your own slide template").setInputFiles({ name: "ours.json", mimeType: "application/json", buffer: Buffer.from(text) });
    await supply(template("project-brief"));
    await dialog.locator("#presentation-file-error").getByText(/built-in slide template/).waitFor();
    assert.equal(await dialog.locator("#presentation-file").inputValue(), "", "the same file can be chosen again");
    await supply(template("ours"));
    await dialog.locator(".presentation-outline summary").getByText("1 slide", { exact: true }).waitFor();
    assert.equal(await dialog.locator("#presentation-template").inputValue(), "ours");
    await dialog.locator("#presentation-template").selectOption("project-highlights");
    await dialog.locator("#presentation-theme").selectOption("uswds");
    const outline = await dialog.locator(".presentation-outline").first().locator("li").allTextContents();
    const combined = await create();
    assert.equal(combined.name, "acorn-combined.html");
    assert.ok(!combined.html.includes(`Source: ${paths[1]}`), "source paths leave with the speaker notes");
    assert.deepEqual((await present(combined)).map((title) => title.trim()), outline.map((title) => title.trim()), "the outline names the slides");
    await page.setViewportSize({ width: 390, height: 800 });
    const box = await dialog.boundingBox();
    assert.ok(box.x >= 0 && box.x + box.width <= 390 && (await dialog.evaluate((node) => node.scrollWidth <= node.clientWidth + 1)), "the dialog fits a phone");
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.keyboard.press("Escape");
    await dialog.waitFor({ state: "detached" });
    await page.waitForFunction(() => document.activeElement?.id === "create-portfolio-presentation");

    await nav("Home");
    await page.waitForFunction(() => Boolean(window.acornWorkspace && window.acornDownload));
    // Playwright Firefox intermittently cancels native dialogs before setFiles; inject files into the same input.
    if (engine === "firefox") {
        await page.evaluate(() => {
            const click = HTMLInputElement.prototype.click;
            HTMLInputElement.prototype.click = function () { if (this.type !== "file") click.call(this); };
        });
    }
    await page.getByRole("button", { name: "Open file or folder", exact: false }).click();
    const folder = page.getByRole("button", { name: "Folder", exact: true });
    if (engine === "firefox") {
        await folder.click();
        await page.locator('input[type="file"]').setInputFiles(join(temporary, "wiki"));
    } else {
        const selection = page.waitForEvent("filechooser").then((chooser) => chooser.setFiles(join(temporary, "wiki")));
        await Promise.all([folder.click(), selection]);
    }
    await page.locator(".load-status").getByText(/1 files? loaded/).waitFor();
    await nav("Planning");
    await page.getByRole("tab", { name: "Overview", exact: true }).click();
    await page.locator(".planning-plans li").filter({ hasText: "Drawn plan" }).getByRole("button").first().click();
    const drawer = page.locator(".details-drawer");
    await drawer.locator("#create-plan-presentation").click();
    await dialog.getByText("Diagram files to save in the workspace: 2").waitFor();
    const drawn = await create();
    assert.equal(drawn.name, "drawn.html");
    assert.equal(drawn.html.split('src="data:image/svg+xml;base64,').length - 1, 2, "both diagrams are in the file");
    assert.ok((await present(drawn)).some((title) => title.includes("Drawn plan")));
    assert.match(await dialog.locator(".presentation-result").innerText(), /2 diagrams added to the workspace/);
    await dialog.getByText(/Diagram files to save/).waitFor({ state: "detached" });
    const again = await create();
    assert.equal(again.html, drawn.html, "saved drawings give the same file");
    await page.keyboard.press("Escape");
    await dialog.waitFor({ state: "detached" });
    assert.ok(await drawer.isVisible(), "Escape closes only the dialog");
    await drawer.getByText("outcome-1.svg").first().waitFor();
    assert.deepEqual(errors, []);
    console.log(`Presentation checks passed in ${engine}: ${count} sample projects, ${outline.length} slides, 2 diagrams`);
} finally {
    await browser.close();
    server.close();
    await rm(temporary, { recursive: true, force: true });
}
