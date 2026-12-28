// Creates presentations from the built workspace: opens one in a new tab, and opens each download from disk, offline.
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
    "| Host | Tentative responsibility | Initial model selection | Evidence required |",
    "| --- | --- | --- | --- |",
    "| Dante | Daily interactive endpoint and known-good baseline | Existing `GPT-OSS` 20B | Reproduce accepted completion with measured latency |",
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
const record = JSON.parse(await readFile(new URL("../../../tests/fixtures/data/valid_project/index.json", import.meta.url), "utf8"));
record.sections.approach = ["Collect samples.\n\n```mermaid\nflowchart LR\n  A[Collect] --> B[Measure]\n```\n\nPublish them."];
await writeFile(join(temporary, "wiki/project/index.json"), JSON.stringify(record));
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
        const [download] = await Promise.all([page.waitForEvent("download"), dialog.getByRole("button", { name: "Download HTML" }).click()]);
        const path = join(temporary, `${engine}-${download.suggestedFilename()}`);
        await download.saveAs(path);
        await dialog.locator(".presentation-result li").first().waitFor();
        return { html: await readFile(path, "utf8"), name: download.suggestedFilename(), path };
    };
    // Every line of a list says something the others do not, and names what it is about.
    const distinct = async (list) => {
        const lines = await list.allTextContents();
        assert.ok(lines.some((line) => /^.+: Not shown /.test(line)), `the list names what is left out: ${lines.join(" | ")}`);
        assert.equal(new Set(lines).size, lines.length, `no line repeats: ${lines.join(" | ")}`);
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
    const sources = dialog.locator(".presentation-sources ol > li");
    const count = await sources.count();
    assert.ok(count > 2, "the sample has several projects");
    assert.equal(await dialog.locator(".presentation-sources input").count(), 0, "projects have no checkboxes");
    const paths = await sources.locator("span").allTextContents();
    const ordered = (expected) => page.waitForFunction((paths) => {
        const shown = [...document.querySelectorAll(".presentation-sources ol > li > span")].map((node) => node.textContent);
        return paths.every((path, index) => shown[index] === path);
    }, expected);
    const focused = (id) => page.waitForFunction((id) => document.activeElement?.id === id, id);
    const [handle, remove, row] = await sources.first().evaluate((node) => [".presentation-drag", ".presentation-remove"].map((name) => node.querySelector(name).getBoundingClientRect()).concat(node.getBoundingClientRect()).map(({ left, right }) => ({ left, right })));
    assert.ok(handle.left - row.left < 12 && row.right - remove.right < 12, "the handle is at the far left and the close button at the far right");

    // Rows slide to their new places and new rows fade in; `moving` reads and resets the animations started so far.
    await page.evaluate(() => {
        const animate = Element.prototype.animate;
        window.presentationMoves = [];
        Element.prototype.animate = function (keyframes, options) {
            if (this.matches(".presentation-sources li")) window.presentationMoves.push(Object.keys(keyframes)[0]);
            return animate.call(this, keyframes, options);
        };
    });
    const moving = () => page.evaluate(() => window.presentationMoves.splice(0).sort().join(" "));
    const still = () => page.waitForFunction(() => !document.querySelector(".presentation-sources").getAnimations({ subtree: true }).length);

    // Dragging the first handle below the second row swaps them; Escape during a drag changes nothing and keeps the dialog open.
    const center = async (index) => {
        const box = await sources.nth(index).locator(".presentation-drag").boundingBox();
        return [box.x + box.width / 2, box.y + box.height / 2];
    };
    const [x, top] = await center(0);
    const [, second] = await center(1);
    const [, third] = await center(2);
    await page.mouse.move(x, top);
    await page.mouse.down();
    await page.mouse.move(x, third + 4, { steps: 4 });
    await dialog.locator(".presentation-sources li[data-drop]").waitFor();
    await page.keyboard.press("Escape");
    await page.mouse.up();
    assert.equal(await dialog.locator(".presentation-sources :is([data-drop], [data-dragging])").count(), 0, "Escape ends the drag");
    assert.ok(await dialog.evaluate((node) => node.open), "Escape during a drag keeps the dialog open");
    await ordered(paths);
    await still();
    await page.mouse.move(x, top);
    await page.mouse.down();
    await page.mouse.move(x, second + 4, { steps: 4 });
    const outlined = () => dialog.locator(".presentation-outline").first().innerText();
    const before = await outlined();
    await page.evaluate(() => {
        const text = () => document.querySelector(".presentation-outline").innerText;
        new MutationObserver((_, observer) => { window.outlineAtDrop = text(); observer.disconnect(); }).observe(document.querySelector(".presentation-sources ol"), { childList: true });
    });
    await page.mouse.up();
    await ordered([paths[1], paths[0], paths[2]]);
    assert.equal(await page.evaluate(() => window.outlineAtDrop), before, "a dropped project lands before the outline and previews are made again");
    await page.waitForFunction((before) => document.querySelector(".presentation-outline").innerText !== before, before);

    // The handle also takes arrow keys, and focus stays with the project it moved.
    await sources.nth(1).locator(".presentation-drag").press("ArrowDown");
    await ordered([paths[1], paths[2], paths[0]]);
    await focused("presentation-drag-2");
    await page.keyboard.press("ArrowUp");
    await ordered([paths[1], paths[0], paths[2]]);
    await focused("presentation-drag-1");

    // A key or a focus change that comes before the next frame is not undone by the one before it.
    const [quick, moved] = await page.evaluate(async () => {
        const handle = (index) => document.getElementById(`presentation-drag-${index}`);
        const path = () => document.activeElement.closest("li")?.dataset.source;
        const frames = () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
        const press = (key) => new Promise((done) => {
            new MutationObserver((_, observer) => { observer.disconnect(); done(); }).observe(document.querySelector(".presentation-sources ol"), { childList: true });
            document.activeElement.dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, cancelable: true, key }));
        });
        handle(0).focus();
        const first = path();
        await press("ArrowDown");
        await press("ArrowDown");
        await frames();
        const quick = [document.activeElement.id, path() === first];
        await press("ArrowUp");
        handle(0).focus();
        const chosen = path();
        await frames();
        const moved = [document.activeElement.id, path() === chosen];
        handle(1).focus();
        await press("ArrowUp");
        await frames();
        return [quick, moved];
    });
    assert.deepEqual([quick, moved], [["presentation-drag-2", true], ["presentation-drag-0", true]]);
    await ordered([paths[1], paths[0], paths[2]]);
    await focused("presentation-drag-0");

    // The up and down buttons move a project one place, stop at the ends, and keep the focus with it.
    await dialog.getByRole("button", { name: `Move ${paths[0]} up`, exact: true }).click();
    await ordered(paths);
    await focused("presentation-down-0");
    assert.ok(await dialog.locator("#presentation-up-0").isDisabled(), "the first project cannot move up");
    await still();
    await moving();
    assert.ok(await dialog.locator(`#presentation-down-${count - 1}`).isDisabled(), "the last project cannot move down");
    await dialog.getByRole("button", { name: `Move ${paths[0]} down`, exact: true }).click();
    await ordered([paths[1], paths[0], paths[2]]);
    await focused("presentation-down-1");
    assert.equal(await moving(), "transform transform", "the two projects that trade places slide");

    // A project moved past the visible rows stays in view, with the keyboard faster than the rows slide.
    const inView = () => page.waitForFunction(() => {
        const [list, row] = [document.querySelector(".presentation-sources ol"), document.activeElement.closest("li")].map((node) => node.getBoundingClientRect());
        return row.top >= list.top - 1 && row.bottom <= list.bottom + 1;
    });
    await sources.nth(1).locator(".presentation-drag").focus();
    for (let index = 2; index < count; index += 1) {
        await page.keyboard.press("ArrowDown");
        await focused(`presentation-drag-${index}`);
    }
    await still();
    await inView();
    await page.keyboard.press("Home");
    await focused("presentation-drag-0");
    await still();
    await inView();
    await page.keyboard.press("ArrowDown");
    await ordered([paths[1], paths[0], paths[2]]);
    await focused("presentation-drag-1");
    await still();
    await moving();

    // A project left out returns to its place.
    await dialog.getByRole("button", { name: `Leave out ${paths[0]}` }).click();
    await ordered([paths[1], paths[2]]);
    await focused("presentation-remove-1");
    assert.match(await moving(), /^opacity( transform)+$/, "the rows below close the gap and the project appears in the list left out");
    await dialog.getByText("Left out: 1 project", { exact: true }).click();
    await dialog.getByRole("button", { name: `Add back ${paths[0]}` }).click();
    await ordered([paths[1], paths[0], paths[2]]);
    await focused("presentation-drag-1");
    assert.match(await moving(), /^opacity( transform)+$/, "the rows below make room and the project appears");
    assert.equal(await sources.count(), count);
    await page.emulateMedia({ reducedMotion: "reduce" });
    await dialog.getByRole("button", { name: `Move ${paths[0]} up`, exact: true }).click();
    await ordered(paths);
    await focused("presentation-down-0");
    assert.equal(await moving(), "", "nothing slides for a reader who asks for reduced motion");
    await dialog.getByRole("button", { name: `Move ${paths[0]} down`, exact: true }).click();
    await ordered([paths[1], paths[0], paths[2]]);
    await page.emulateMedia({ reducedMotion: null });
    for (let index = count; index > 2; index -= 1) {
        await sources.nth(2).locator(".presentation-remove").click();
        await dialog.getByText(`Left out: ${count - index + 1} project${index === count ? "" : "s"}`, { exact: true }).waitFor();
    }
    // The outline follows once the list settles: opening, their ASPECT levels, two projects, contacts and the publications they name.
    await page.waitForFunction(() => document.querySelectorAll(".presentation-outline > ol > li").length === 6);
    assert.deepEqual((await dialog.locator(".presentation-outline > ol > li").allInnerTexts()).slice(-2).map((text) => text.trim().split("\n")[0]), ["Contacts", "References"]);
    assert.match((await dialog.locator(".presentation-outline > ol > li").allInnerTexts())[1], /^\s*ASPECT of the portfolio/);
    // Each choice shows the first slide it gives, in a frame that runs no script and takes no focus.
    const card = (name, value) => dialog.locator(".presentation-preview").filter({ has: page.locator(`input[name="${name}"][value="${value}"]`) });
    const slide = (name, value) => card(name, value).frameLocator("iframe").locator("section");
    const choose = async (name, value) => {
        await card(name, value).locator(".presentation-slide").click({ force: true });
        assert.ok(await card(name, value).getByRole("radio").isChecked(), `a click on the ${value} picture chooses it`);
    };
    const background = (value) => slide("presentation-theme", value).evaluate((node) => getComputedStyle(node.ownerDocument.body).backgroundColor);
    assert.equal(await dialog.locator('input[name="presentation-template"]:checked').inputValue(), "portfolio-review");
    assert.equal(await dialog.locator('input[name="presentation-theme"]:checked').inputValue(), "acorn-dark");
    await slide("presentation-template", "portfolio-review").getByRole("heading", { name: "Research portfolio", includeHidden: true }).waitFor();
    await slide("presentation-template", "project-highlights").locator("figure img").waitFor();
    await card("presentation-template", "project-highlights").getByText("2 slides", { exact: true }).waitFor();
    assert.notEqual(await background("acorn-dark"), await background("uswds"), "each theme shows its own colours");
    const framed = await dialog.locator(".presentation-slide").evaluateAll((nodes) => nodes.every((node) => node.inert && node.querySelector("iframe")?.getAttribute("sandbox") === ""));
    assert.ok(framed, "previews are pictures only");
    const place = await card("presentation-theme", "ornl").locator(".presentation-slide").boundingBox();
    const frame = await card("presentation-theme", "ornl").locator("iframe").boundingBox();
    assert.ok(Math.abs(place.width - frame.width) < 1 && Math.abs(place.height - frame.height) < 1, "a slide fills its thumbnail");
    await choose("presentation-theme", "uswds");
    await page.waitForFunction(() => document.querySelector('.presentation-preview input[value="project-highlights"]').closest("label").querySelector("iframe").srcdoc.includes("--deck-accent: #005ea2"));
    await dialog.locator('input[name="presentation-theme"]:checked').press("ArrowLeft");
    assert.equal(await dialog.locator('input[name="presentation-theme"]:checked').inputValue(), "ornl", "arrow keys move between themes");
    await choose("presentation-theme", "uswds");
    await dialog.getByLabel("Include speaker notes").uncheck();
    const template = (id) => JSON.stringify({ version: 1, id, title: "Our template", description: "Ours.", sources: ["projects"], slides: [{ layout: "title" }] });
    const supply = (text) => dialog.getByLabel("Use your own slide template").setInputFiles({ name: "ours.json", mimeType: "application/json", buffer: Buffer.from(text) });
    await supply(template("project-brief"));
    await dialog.locator("#presentation-file-error").getByText(/built-in slide template/).waitFor();
    assert.equal(await dialog.locator("#presentation-file").inputValue(), "", "the same file can be chosen again");
    await supply(template("ours"));
    await dialog.locator(".presentation-outline summary").getByText("1 slide", { exact: true }).waitFor();
    assert.equal(await dialog.locator('input[name="presentation-template"]:checked').inputValue(), "ours");
    await choose("presentation-theme", "uswds");
    await choose("presentation-template", "project-highlights");
    assert.equal(await dialog.locator('input[name="presentation-theme"]:checked').inputValue(), "uswds", "a chosen theme stays with another template");
    const outline = await dialog.locator(".presentation-outline").first().locator("li > span").allTextContents();
    await distinct(dialog.locator(".presentation-outline").filter({ hasText: "Not shown on slides" }).locator("li"));
    const combined = await create();
    await distinct(dialog.locator(".presentation-result li"));
    assert.equal(combined.name, "acorn-combined.html");
    assert.ok(!combined.html.includes(`Source: ${paths[1]}`), "source paths leave with the speaker notes");
    assert.deepEqual((await present(combined)).map((title) => title.trim()), outline.map((title) => title.trim()), "the outline names the slides");
    const [shown] = await Promise.all([context.waitForEvent("page"), dialog.getByRole("button", { name: "Open presentation" }).click()]);
    shown.on("pageerror", (error) => errors.push(`Tab: ${error.message}`));
    shown.on("console", (message) => message.type() === "error" && errors.push(`Tab: ${message.text()}`));
    const presented = () => shown.waitForFunction(() => window.Reveal?.isReady());
    await presented();
    const address = new URL(shown.url());
    assert.equal(address.pathname, `${prefix}/presentation.html`);
    assert.ok(address.searchParams.get("deck"), "the address names the deck");
    const titles = async () => (await shown.locator(".slides section :is(h1, h2)").allTextContents()).map((title) => title.trim());
    assert.deepEqual(await titles(), outline.map((title) => title.trim()), "the new tab shows the deck");
    assert.equal(await shown.evaluate(() => window.opener), null, "the deck cannot reach the workspace tab");
    await shown.keyboard.press("ArrowRight");
    // Reveal writes the slide to the address a moment after it shows it.
    await shown.waitForFunction(() => window.Reveal.getIndices().h === 1 && location.hash === "#/1");
    await shown.reload();
    await presented();
    assert.deepEqual(await titles(), outline.map((title) => title.trim()), "reloading the tab keeps the deck");
    assert.equal(await shown.evaluate(() => window.Reveal.getIndices().h), 1, "reloading the tab keeps the slide");
    const again = dialog.getByRole("link", { name: /Open the presentation again/ });
    assert.equal(new URL(await again.getAttribute("href"), page.url()).href, address.href.replace(address.hash, ""));
    await shown.goto(`${origin}${prefix}/presentation.html?deck=missing`);
    await shown.getByText(/no longer stored in this browser/).waitFor();
    await shown.close();
    // Built-in plugins can be left out, and files that are not a plugin are refused with a reason.
    const plugins = dialog.locator(".presentation-plugins");
    const tally = (text) => plugins.locator("header .presentation-count").getByText(text, { exact: true }).waitFor();
    await tally("4 of 4 on");
    assert.deepEqual(await plugins.getByRole("checkbox").evaluateAll((nodes) => nodes.map((node) => node.value)), ["menu", "simplemenu", "verticator", "search", "pointer", "zoom", "copycode", "glossary", "references", "sequence", "tablechart", "math", "highlight", "markdown"]);
    assert.match(await plugins.locator(".presentation-option", { hasText: "Math" }).innerText(), /Not needed/, "a plugin these slides have no use for says so");
    const chosen = () => plugins.getByRole("checkbox", { checked: true }).evaluateAll((nodes) => nodes.map((node) => node.value));
    assert.deepEqual(await chosen(), ["menu", "search", "pointer", "zoom"], "plugins these slides do not need are off");
    assert.ok(await plugins.getByRole("checkbox", { name: /^Math/ }).isDisabled(), "and cannot be turned on");
    await plugins.getByRole("checkbox", { name: /^Search/ }).uncheck();
    await tally("3 of 4 on");
    // Other slides need more, which comes on by itself; what was turned off stays off.
    const simpler = await dialog.locator('input[name="presentation-template"]:checked').inputValue();
    await choose("presentation-template", "portfolio-review");
    await plugins.getByRole("checkbox", { name: /^References/, checked: true }).waitFor();
    assert.ok((await chosen()).includes("verticator") && !(await chosen()).includes("search"));
    const topics = plugins.getByRole("checkbox", { name: /^Topic bar/ });
    assert.ok(await topics.isEnabled() && !await topics.isChecked(), "the topic bar is offered, and off until it is chosen");
    await topics.check();
    await choose("presentation-template", simpler);
    await tally("3 of 4 on");
    assert.ok(await topics.isDisabled() && !await topics.isChecked());
    const fixtures = new URL("../../acorn-export/examples/fixtures/", import.meta.url);
    const supplied = await Promise.all(["clock.js", "clock.css", "clock.json"].map(async (name) => ({ name, mimeType: "text/plain", buffer: await readFile(new URL(name, fixtures)) })));
    const add = (files) => plugins.getByLabel(/Add plugin files/).setInputFiles(files);
    await add([{ name: "menu.esm.js", mimeType: "text/plain", buffer: Buffer.from("export default {};") }]);
    await plugins.getByRole("alert").getByText(/menu\.esm\.js is an ES module/).waitFor();
    await add(supplied.slice(0, 1));
    await tally("3 of 4 on, 1 file added");
    // Files chosen later join the ones added before.
    await add(supplied.slice(1));
    await tally("3 of 4 on, 3 files added");
    assert.deepEqual(await plugins.getByRole("list", { name: "Added files" }).getByRole("listitem").allTextContents(), ["clock.js", "clock.css", "clock.json"]);
    assert.ok(await plugins.getByRole("alert").isHidden(), "a usable choice clears the reason");
    // An added plugin runs in its tab, where it cannot read what this workspace stores.
    const [extended] = await Promise.all([context.waitForEvent("page"), dialog.getByRole("button", { name: "Open presentation" }).click()]);
    const slides = extended.frameLocator("iframe");
    await slides.locator(".clock").getByText("00:00").waitFor();
    await slides.locator(".reveal.ready").waitFor();
    const inside = await slides.locator("body").evaluate(() => {
        const reach = (read) => { try { read(); return "reached"; } catch (error) { return error.name; } };
        return { page: reach(() => parent.document.title), plugins: Object.keys(window.Reveal.getPlugins()), storage: reach(() => localStorage.length) };
    });
    assert.deepEqual([inside.page, inside.storage], ["SecurityError", "SecurityError"], "added plugins cannot reach the workspace");
    assert.ok(inside.plugins.includes("clock") && inside.plugins.includes("menu") && inside.plugins.includes("zoom") && !inside.plugins.includes("search"), `${inside.plugins}`);
    await extended.keyboard.press("ArrowRight");
    await slides.locator("body").evaluate(() => new Promise((resolve) => { const wait = () => (window.Reveal.getIndices().h === 1 ? resolve() : setTimeout(wait, 50)); wait(); }));
    await extended.close();
    await dialog.getByText(/apart from your workspace/).waitFor();
    await plugins.getByRole("button", { name: "Remove", exact: true }).click();
    await tally("3 of 4 on");
    await page.setViewportSize({ width: 390, height: 800 });
    const box = await dialog.boundingBox();
    assert.ok(box.x >= 0 && box.x + box.width <= 390 && (await dialog.evaluate((node) => node.scrollWidth <= node.clientWidth + 1)), "the dialog fits a phone");
    await page.setViewportSize({ width: 1280, height: 900 });
    // The close button stays at the top right while the dialog scrolls, and gives the focus back like Escape does.
    const close = dialog.getByRole("button", { name: "Close presentation dialog" });
    await dialog.evaluate((node) => { node.scrollTop = node.scrollHeight; });
    const [corner, edge] = [await close.boundingBox(), await dialog.boundingBox()];
    assert.ok(corner.y - edge.y < 24 && edge.x + edge.width - corner.x - corner.width < 40, "the close button is at the top right of a scrolled dialog");
    await close.click();
    await dialog.waitFor({ state: "detached" });
    await page.waitForFunction(() => document.activeElement?.id === "create-portfolio-presentation");
    await page.locator("#create-portfolio-presentation").click();
    await dialog.waitFor();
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
    await page.locator(".load-status").getByText(/2 files loaded/).waitFor();
    await nav("Planning");
    await page.getByRole("tab", { name: "Overview", exact: true }).click();
    await page.locator(".planning-plans li").filter({ hasText: "Drawn plan" }).getByRole("button").first().click();
    const drawer = page.locator(".details-drawer");
    // Both fences are drawn in the panel, by the step that draws them for a presentation.
    await drawer.locator('.plan-detail-pikchr[data-pikchr-state="ready"] img').waitFor();
    await drawer.locator('.plan-detail-mermaid[data-mermaid-state="ready"] img').waitFor();
    const backgrounds = await drawer.locator(":is(.plan-detail-pikchr-canvas, .plan-detail-mermaid-canvas) img").evaluateAll((images) => images.map((image) => getComputedStyle(image).backgroundColor));
    assert.deepEqual(backgrounds, ["rgba(0, 0, 0, 0)", "rgba(0, 0, 0, 0)"], "drawings show on the theme's own background");
    // Each drawing opens alone in a window-filling view, beside the page and where the panel covers it. Escape and the close
    // button leave the panel open and return to the button.
    const expand = async (scope, name, leave) => {
        const button = scope.getByRole("button", { name: `Open ${name} full screen`, exact: true });
        const small = await scope.locator(`.diagram-frame img[alt="${name}"]`).evaluate((image) => {
            const picture = image.getBoundingClientRect();
            const corner = image.closest(".diagram-frame").querySelector(".full-screen-button").getBoundingClientRect();
            return { clear: corner.bottom <= picture.top || corner.left >= picture.right, width: picture.width };
        });
        assert.ok(small.clear, `the button does not cover the ${name}`);
        await button.click();
        const view = page.getByRole("dialog", { name: /^Diagrams of this / });
        await view.locator('[data-pikchr-state="ready"] img, [data-mermaid-state="ready"] img').waitFor();
        assert.equal(await view.getByRole("button", { name: /full screen/ }).count(), 0, "the view offers no second one");
        const large = await view.evaluate((node) => {
            const edges = (element) => { const { bottom, left, right, top } = element.getBoundingClientRect(); return [left, top, right, bottom].map(Math.round); };
            // What a full-window element covers: the window without the strip kept for a classic scrollbar.
            const screen = document.body.appendChild(document.createElement("div"));
            screen.style.cssText = "position:fixed;inset:0";
            const [covered, whole] = [edges(node), edges(screen)];
            screen.remove();
            const image = node.querySelector("img").getBoundingClientRect();
            const inside = image.left >= 0 && image.top >= 0 && image.right <= innerWidth && image.bottom <= innerHeight;
            return { covered, fills: covered.join() === whole.join(), inside, whole, width: image.width };
        });
        assert.ok(large.fills && large.inside && large.width > small.width, `the ${name} grows to the window: ${JSON.stringify({ large, small })}`);
        if (process.env.DIAGRAM_SHOTS) await page.screenshot({ path: join(process.env.DIAGRAM_SHOTS, `${engine}-${name.split(" ")[0]}-${page.viewportSize().width}.png`) });
        await leave(view);
        await view.waitFor({ state: "detached" });
        assert.ok(await drawer.isVisible(), "leaving the view keeps the panel open");
        await page.waitForFunction((label) => document.activeElement?.getAttribute("aria-label") === label, `Open ${name} full screen`);
        return button;
    };
    const escape = () => page.keyboard.press("Escape");
    const shut = (view) => view.getByRole("button", { name: "Close diagrams", exact: true }).click();
    const opener = await expand(drawer, "Pikchr diagram in this document", escape);
    await expand(drawer, "Mermaid diagram in this document", shut);
    if (process.env.DIAGRAM_SHOTS) await page.screenshot({ path: join(process.env.DIAGRAM_SHOTS, `${engine}-panel.png`) });
    const failed = (state) => drawer.locator(".plan-detail-pikchr").first().evaluate((host, value) => { host.dataset.pikchrState = value; }, state);
    await failed("error");
    assert.ok(await opener.isHidden(), "a diagram that could not be drawn has nothing to enlarge");
    await failed("ready");
    const roomy = page.viewportSize();
    await page.setViewportSize({ width: 375, height: 812 });
    await expand(drawer, "Mermaid diagram in this document", escape);
    await page.setViewportSize(roomy);
    // The panel is never too narrow to read beside the page, and takes the whole of a smaller screen.
    const table = drawer.locator(".plan-markdown-table");
    const layout = async (width, height, stacked) => {
        await page.setViewportSize({ width, height });
        await page.waitForFunction((expected) => {
            const row = document.querySelector(".details-drawer .plan-markdown-table tbody tr");
            return (getComputedStyle(row).display === "block") === expected;
        }, stacked);
        // The panel takes its new width when the window reports the resize, which WebKit can do a frame after the styles change.
        await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
        return table.evaluate((node) => {
            const lines = (cell) => {
                const range = document.createRange();
                range.selectNodeContents(cell);
                return new Set([...range.getClientRects()].map((box) => Math.round(box.top))).size;
            };
            const [host] = node.querySelectorAll("tbody td");
            // What a full-screen element covers: the window without the strip kept for a classic scrollbar.
            const screen = document.body.appendChild(document.createElement("div"));
            screen.style.cssText = "position:fixed;inset:0";
            const { width: page } = screen.getBoundingClientRect();
            screen.remove();
            return {
                host: lines(host),
                label: getComputedStyle(host, "::before").content,
                page: Math.round(page),
                left: node.closest(".details-drawer").getBoundingClientRect().left,
                overflow: node.scrollWidth - node.clientWidth,
                panel: Math.round(node.closest(".details-drawer").getBoundingClientRect().width),
            };
        });
    };
    for (const [width, height, stacked, panel] of [[2560, 1300, false, 760], [375, 812, true, null], [720, 1000, false, null], [810, 1080, false, 560], [1280, 900, false, 576]]) {
        const shown = await layout(width, height, stacked);
        assert.equal(shown.panel, panel ?? shown.page, `panel width in a ${width}px window`);
        assert.ok(shown.left >= 0, `the panel stays on screen in a ${width}px window`);
        assert.equal(shown.host, 1, `"Dante" stays on one line in a ${width}px window`);
        assert.ok(shown.overflow <= 0, `the table fits its panel in a ${width}px window`);
        assert.equal(shown.label.includes("Host"), stacked, `a stacked value names its column in a ${width}px window`);
    }
    assert.equal(await table.getByRole("columnheader", { name: "Host", exact: true }).count(), 1);
    const grip = drawer.locator(".details-resize");
    await grip.focus();
    await page.keyboard.press("ArrowRight");
    assert.equal(await grip.getAttribute("aria-valuenow"), "560", "resizing stops at the narrowest width");
    await drawer.locator("#create-plan-presentation").click();
    await dialog.locator(".presentation-outline summary", { hasText: "Diagram files to save in the workspace" }).locator(".presentation-count").getByText("2", { exact: true }).waitFor();
    const drawn = await create();
    assert.equal(drawn.name, "drawn.html");
    assert.equal(drawn.html.split('src="data:image/svg+xml;base64,').length - 1, 2, "both diagrams are in the file");
    assert.ok((await present(drawn)).some((title) => title.includes("Drawn plan")));
    assert.match(await dialog.locator(".presentation-result").innerText(), /2 diagrams added to the workspace/);
    await dialog.getByText(/Diagram files to save/).waitFor({ state: "detached" });
    const repeated = await create();
    assert.equal(repeated.html, drawn.html, "saved drawings give the same file");
    await page.keyboard.press("Escape");
    await dialog.waitFor({ state: "detached" });
    assert.ok(await drawer.isVisible(), "Escape closes only the dialog");
    await drawer.getByText("outcome-1.svg").first().waitFor();
    // A project's own text draws its diagrams too, with the prose around them kept.
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    await nav("Portfolio");
    await page.locator('[data-path$="project/index.json"]').first().click();
    await drawer.locator(".activity-more > summary").click();
    const approach = drawer.locator('.details-narrative-section[data-section="approach"]');
    await approach.locator('.plan-detail-mermaid[data-mermaid-state="ready"] img').waitFor();
    assert.deepEqual(await approach.locator(".details-description").allTextContents(), ["Collect samples.", "Publish them."]);
    await expand(approach, "Mermaid diagram in this section", escape);

    // Formulas and code in the text of a sample project are typeset and highlighted beside its prose.
    const visitor = await browser.newContext({ viewport: { height: 900, width: 1280 } });
    const sampled = await visitor.newPage();
    sampled.setDefaultTimeout(20000);
    sampled.on("pageerror", (error) => error.message === benign || errors.push(error.message));
    await sampled.goto(`${origin}${prefix}/`);
    await sampled.getByRole("button", { name: "Try Sample Data" }).click();
    for (const [name, width, inline, display, code] of [["jade-hare-observatory", 1280, 2, 0, "def change"], ["kaguya-bamboo-signal", 390, 0, 1, "def height"]]) {
        await sampled.setViewportSize({ height: 900, width });
        await sampled.locator(`[data-path$="${name}/index.json"]`).first().click();
        const details = sampled.locator(".details-drawer");
        const aspect = details.locator(".aspect-profile");
        await aspect.waitFor();
        assert.equal(await aspect.locator(".aspect-quarter").count(), 4, `${name}: the rose has a quarter for each level`);
        assert.match(await aspect.innerText(), /Autonomy\s+\S.*\s+\d of 5[^]*Maturity\s+\S.*\s*TRL \d\s+\d of 5/, `${name}: the levels are named beside it`);
        assert.ok(await aspect.evaluate((node) => node.scrollWidth <= node.clientWidth), `${name}: the ASPECT profile fits`);
        if (process.env.PORTFOLIO_SHOTS) await aspect.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/aspect-${engine}-${name}.png` });
        // A quarter explains its level and marks its row, by pointer and by keyboard; Escape closes only the explanation.
        const [motivity, popup, row] = [aspect.locator(".aspect-sector").nth(1), aspect.locator(".aspect-popup"), aspect.locator(".aspect-levels > div").nth(1)];
        const colors = () => row.evaluate((node) => getComputedStyle(node).outlineColor);
        const plain = await colors();
        for (const open of [() => motivity.hover({ position: { x: 20, y: 20 } }), () => motivity.focus()]) {
            await open();
            await popup.getByText("How the technology interacts with its environment").waitFor();
            await sampled.waitForTimeout(250);
            assert.notEqual(await colors(), plain, `${name}: the legend row is marked`);
            assert.equal(await aspect.locator(".aspect-levels [data-marked=true]").count(), 1);
            const [shown, marked, panel] = [await popup.boundingBox(), await row.boundingBox(), await details.boundingBox()];
            assert.ok(shown.x >= panel.x && shown.x + shown.width <= panel.x + panel.width, `${name}: the popup stays in the panel`);
            const area = await details.locator(".details-body").boundingBox();
            assert.ok(shown.y >= area.y && shown.y + shown.height <= area.y + area.height, `${name}: the whole popup shows`);
            assert.ok(width < 600 || shown.y >= marked.y + marked.height || shown.y + shown.height <= marked.y || shown.x + shown.width <= marked.x, `${name}: the popup leaves the marked row free`);
            if (process.env.PORTFOLIO_SHOTS) await details.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/popup-${engine}-${name}.png` });
            await sampled.keyboard.press("Escape");
            await popup.waitFor({ state: "detached" });
            assert.ok(await details.isVisible(), `${name}: the details stay open`);
        }
        // With the chart at the foot of the panel, the popup of a lower quarter opens above it.
        await aspect.locator(".aspect-figure").evaluate((node) => {
            const body = node.closest(".details-body");
            body.scrollTop += node.getBoundingClientRect().bottom + 24 - body.getBoundingClientRect().bottom;
        });
        await sampled.mouse.move(0, 0);
        await motivity.hover({ position: { x: 20, y: 20 } });
        await popup.waitFor();
        const [raised, chart] = [await popup.boundingBox(), await aspect.locator(".aspect-figure").boundingBox()];
        assert.ok(raised.y + raised.height <= chart.y, `${name}: the popup opens where there is room`);
        await row.hover();
        assert.equal(await motivity.getAttribute("data-marked"), "true", `${name}: a legend row marks its quarter`);
        assert.equal(await popup.count(), 0);
        await details.locator(".activity-more > summary").click();
        const steps = details.locator('.details-narrative-section[data-section="approach"]');
        await steps.locator(".complexity-math math").first().waitFor();
        await steps.locator("code .token").first().waitFor();
        assert.deepEqual([await steps.locator(".details-math math").count(), await steps.locator(".details-formula math").count()], [inline, display], `${name}: every formula is typeset`);
        assert.ok((await steps.locator("code").innerText()).includes(code), `${name}: the code is shown`);
        assert.ok(!/[$`]/.test(await steps.innerText()), `${name}: no marks of formulas or fences are left`);
        assert.equal(await steps.locator("li:has(> .code-block)").evaluate((node) => getComputedStyle(node, "::before").content), "none", `${name}: code has no bullet`);
        const [outer, inner] = [await details.boundingBox(), await steps.boundingBox()];
        assert.ok(inner.x >= outer.x && inner.x + inner.width <= outer.x + outer.width, `${name}: the text stays in the panel`);
        if (process.env.PORTFOLIO_SHOTS) await steps.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/narrative-${engine}-${name}.png` });
        await sampled.keyboard.press("Escape");
        await details.waitFor({ state: "hidden" });
    }
    // Level 0 leaves its quarter empty, and the list still names it. The mouse moves off the chart, whose popup would take the Escape.
    await sampled.locator('[data-path$="chang-e-moon-ledger/index.json"]').first().click();
    const unproven = sampled.locator(".details-drawer .aspect-profile");
    await sampled.mouse.move(0, 0);
    await unproven.getByText("Manual", { exact: true }).waitFor();
    assert.equal(await unproven.locator(".aspect-quarter").count(), 3, "level 0 draws nothing");
    const worn = await sampled.locator(".workspace").first().getAttribute("data-theme");
    for (const [theme, corners] of [["light", ["4px", "5px", "2px"]], ["uswds", ["0px", "0px", "0px"]], ["grid", ["0px", "0px", "0px"]]]) {
        await sampled.locator(".workspace").first().evaluate((node, value) => node.setAttribute("data-theme", value), theme);
        assert.deepEqual(await unproven.locator(".aspect-levels > div").first().evaluate((row) => [".aspect-key", ".aspect-meter", ".aspect-meter i"].map((part) => getComputedStyle(row.querySelector(part)).borderTopLeftRadius)), corners, `${theme}: the corners of a color key and a meter`);
        if (process.env.PORTFOLIO_SHOTS) { await sampled.waitForTimeout(300); await unproven.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/meter-${engine}-${theme}.png` }); }
    }
    await sampled.locator(".workspace").first().evaluate((node, value) => node.setAttribute("data-theme", value), worn);
    const step = await unproven.locator(".aspect-meter i").first().boundingBox();
    assert.ok(Math.abs(step.width - step.height) < 0.1, `the steps of a meter are square: ${step.width} by ${step.height}`);
    if (process.env.PORTFOLIO_SHOTS) await unproven.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/aspect-${engine}-chang-e-moon-ledger.png` });
    await sampled.keyboard.press("Escape");
    await unproven.waitFor({ state: "hidden" });
    await visitor.close();

    // By touch, a finger on the handle moves a project, one on its name scrolls the list, and the buttons are big enough to tap.
    if (engine === "chromium") {
        const phone = await browser.newContext({ hasTouch: true, isMobile: true, viewport: { width: 390, height: 844 } });
        const touched = await phone.newPage();
        touched.setDefaultTimeout(20000);
        touched.on("pageerror", (error) => error.message === benign || errors.push(error.message));
        await touched.goto(`${origin}${prefix}/`);
        await touched.getByRole("button", { name: "Try Sample Data" }).tap();
        await touched.locator("#create-portfolio-presentation").tap();
        const list = touched.locator(".presentation-sources ol");
        const items = list.locator("> li");
        await items.nth(2).waitFor();
        await list.scrollIntoViewIfNeeded();
        const names = () => items.locator("span").allTextContents();
        const settled = () => touched.waitForFunction(() => !document.querySelector(".presentation-sources").getAnimations({ subtree: true }).length);
        const shown = (expected) => touched.waitForFunction((paths) => {
            const now = [...document.querySelectorAll(".presentation-sources ol > li > span")].map((node) => node.textContent);
            return now.length === paths.length && paths.every((path, index) => now[index] === path);
        }, expected);
        const sizes = await items.first().locator("button").evaluateAll((nodes) => nodes.map((node) => node.getBoundingClientRect()).map(({ height, width }) => ({ height, width })));
        assert.ok(sizes.every(({ height, width }) => height >= 44 && width >= 34), `controls are easy to tap: ${JSON.stringify(sizes)}`);
        const session = await phone.newCDPSession(touched);
        const finger = (type, x, y) => session.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x, y }] });
        const slide = async (x, from, to) => {
            await finger("touchStart", x, from);
            for (let step = 1; step <= 8; step += 1) await finger("touchMove", x, from + ((to - from) * step) / 8);
        };
        const spot = async (index, name) => {
            const { height, width, x, y } = await items.nth(index).locator(name).boundingBox();
            return [x + width / 2, y + height / 2];
        };
        const [first, next, ...rest] = await names();
        const [x, y] = await spot(0, ".presentation-drag");
        const [, below] = await spot(1, ".presentation-drag");
        await slide(x, y, below + 6);
        await finger("touchEnd");
        await shown([next, first, ...rest]);
        await settled();
        assert.equal(await list.evaluate((node) => node.scrollTop), 0, "dragging a handle does not scroll the list");
        // A quick drag must not cost the tap that follows it.
        await touched.getByRole("button", { name: `Move ${first} up`, exact: true }).tap();
        await shown([first, next, ...rest]);
        await settled();

        // Held at the bottom edge, the list scrolls to its end and no further, and the project lands last.
        const end = await list.evaluate((node) => node.scrollHeight - node.clientHeight);
        const edge = await list.boundingBox();
        await slide(x, y, edge.y + edge.height - 6);
        await touched.waitForFunction((end) => document.querySelector(".presentation-sources ol").scrollTop >= end - 1, end);
        assert.ok(await list.evaluate((node) => node.scrollHeight - node.clientHeight) <= end + 1, "a held row does not make the list longer");
        await finger("touchEnd");
        await shown([next, ...rest, first]);
        await settled();
        await list.evaluate((node) => { node.scrollTop = 0; });
        const [name, line] = await spot(2, "span");
        await slide(name, line, line - 90);
        await finger("touchEnd");
        await touched.waitForFunction(() => document.querySelector(".presentation-sources ol").scrollTop > 40);
        await shown([next, ...rest, first]);
        await phone.close();
    }
    assert.deepEqual(errors, []);
    console.log(`Presentation checks passed in ${engine}: ${count} sample projects, ${outline.length} slides, 2 diagrams`);
} finally {
    await browser.close();
    server.close();
    await rm(temporary, { recursive: true, force: true });
}
