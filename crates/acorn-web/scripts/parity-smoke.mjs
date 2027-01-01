import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, resolve, sep } from "node:path";
import { chromium } from "playwright";
import { openSampleFolder, todayFolder } from "./source-name.mjs";

const actionLabels = {
    "Big-O comparison": "Compare",
    "Compare": "Compare",
    "Convert": "Convert",
    "Discover identifiers": "Discover identifiers",
    "FAIR assessment": "Assess FAIR",
    "Format metadata": "Format",
    "Inspect identifier": "Inspect identifier",
    "Metadata standard": "Validate",
    "Readability": "Analyze readability",
    "Research Activity": "Validate",
};

const root = resolve(process.argv[2] || "target/dx/acorn-web/release/web/public");
const normalizeNewlines = (text) => text.replaceAll("\r\n", "\n");
const waitForContent = (page, expected) => page.waitForFunction(
    (value) => document.querySelector("#content")?.value.replaceAll("\r\n", "\n") === value.replaceAll("\r\n", "\n"),
    expected,
);
// Replacing a large selection with a large insert in one native edit stalls Chromium layout, so clear the editor first.
const replaceEditorContent = async (page, text, options) => {
    const editor = page.locator("#content-editor");
    await editor.fill("");
    await editor.fill(text, options);
};
const openClosedDisclosure = async (details, name) => {
    assert.equal(await details.evaluate((node) => node.open), false, `${name} starts collapsed`);
    await details.locator(":scope > summary").click();
};
// Settings sections remember whether they were left open, also in new pages of the same browser.
const openToolSettings = async (page) => {
    const settings = page.locator(".tool-settings");
    if (!await settings.evaluate((node) => node.open)) await settings.locator(":scope > summary").click();
};
// Files opened on their own go into a folder for the current date, which starts closed.
const openDateFolder = async (page) => {
    const folder = page.locator(".loaded-tree .file-tree details").filter({ has: page.locator(":scope > summary", { hasText: await todayFolder(page) }) }).first();
    if (!await folder.evaluate((node) => node.open)) await folder.locator(":scope > summary").click();
};
// Results start with errors and warnings only. Show suggestions and information too, and leave Settings closed again.
const showEverySeverity = async (panel) => {
    const settings = panel.locator(".result-settings").first();
    await openClosedDisclosure(settings, "Result settings");
    const all = settings.getByRole("group", { name: /^Show (diagnostics|FAIR findings) by severity$/ }).getByRole("button", { name: /^All/ });
    if (await all.getAttribute("aria-pressed") !== "true") await all.click();
    assert.equal(await all.getAttribute("aria-pressed"), "true", "All shows every severity");
    await settings.locator(":scope > summary").click();
};
const validActivity = normalizeNewlines(await readFile(new URL("../assets/examples/publications.json", import.meta.url), "utf8"));
const formatCff = await readFile(new URL("../../../tests/fixtures/CITATION.cff", import.meta.url), "utf8");
const formatDatacite = JSON.stringify(JSON.parse(await readFile(new URL("../../../tests/fixtures/schema/datacite.json", import.meta.url), "utf8"))[0]);
const formatDublinCore = await readFile(new URL("../../../tests/fixtures/schema/dublin-core-format.json", import.meta.url), "utf8");
const formatDublinCoreJsonLd = JSON.stringify({ "@context": { dcterms: "http://purl.org/dc/terms/" }, "@id": "https://example.org/work", "dcterms:title": { "@value": "A title", "@language": "en" } });
const formatDublinCoreRdfXml = '<?xml version="1.0"?><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" xmlns:dcterms="http://purl.org/dc/terms/"><rdf:Description rdf:about="https://example.org/work"><dcterms:title xml:lang="en">A title</dcterms:title></rdf:Description></rdf:RDF>';
const formatDublinCoreTurtle = '@prefix dcterms: <http://purl.org/dc/terms/> . <https://example.org/work> dcterms:title "A title"@en .';
const formatInvenio = await readFile(new URL("../../../tests/fixtures/schema/invenio-format.json", import.meta.url), "utf8");
const formatMarkdown = await readFile(new URL("../../../tests/fixtures/data/invalid_project_c/index.md", import.meta.url), "utf8");
const formatZon = await readFile(new URL("../../../tests/fixtures/data/format/rad.zonf", import.meta.url), "utf8");
const fairRules = JSON.parse(await readFile(new URL("../../acorn-analysis/assets/fair.json", import.meta.url), "utf8"));
const output = resolve(process.argv[3] || "target/abw-parity");
const prefix = (process.argv[4] || "").replace(/\/$/, "");
await mkdir(output, { recursive: true });
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".jpg": "image/jpeg", ".json": "application/json", ".png": "image/png", ".svg": "image/svg+xml", ".wasm": "application/wasm", ".xml": "application/xml" };
const server = createServer(async (request, response) => {
    try {
        const requested = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
        assert.ok(requested.startsWith(prefix + "/"));
        const path = resolve(root, "." + requested.slice(prefix.length));
        assert.ok(path === root || path.startsWith(root + sep));
        const file = await stat(path).then((info) => info.isDirectory() ? resolve(path, "index.html") : path).catch(() => path);
        const bytes = await readFile(file).catch(() => null);
        response.writeHead(bytes ? 200 : 404, { "Content-Type": bytes ? types[extname(file)] || "application/octet-stream" : "text/html" });
        response.end(bytes || await readFile(resolve(root, "index.html")));
    } catch { response.writeHead(404); response.end(); }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const origin = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] }).catch((error) => { server.close(); throw error; });
const failures = [];
const checks = [];
const temporary = await mkdtemp(resolve(tmpdir(), "acorn-parity-"));
try {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: "dark", reducedMotion: "reduce", acceptDownloads: true });
    // Playwright cannot answer the directory-handle picker, so folder loads use the file-input fallback.
    await context.addInitScript(() => { delete window.showDirectoryPicker; });
    const page = await context.newPage();
    await context.grantPermissions(["clipboard-read", "clipboard-write"]);
    page.setDefaultTimeout(20000);
    if (process.env.ACORN_REVIEW_CSS) await page.route(/\/app[^/]*\.css$/, async (route) => route.fulfill({ contentType: "text/css", body: await readFile(process.env.ACORN_REVIEW_CSS, "utf8") }));
    page.on("pageerror", (error) => failures.push(error.message));
    const mockedRemote = (url) => url.startsWith("https://raw.githubusercontent.com/acorn-test/bucket/") || url.startsWith("https://api.github.com/repos/acorn-test/bucket") || url.startsWith("https://gitlab.com/api/v4/projects/acorn-test%2Fbucket") || url === "https://gitlab.com/api/graphql";
    const mockedFile = (url) => url.startsWith("https://files.acorn.test/") || url.startsWith("https://raw.githubusercontent.com/acorn-test/files/");
    let fileContent = "";
    let releaseFile;
    await page.route(url => mockedFile(url.href), async route => {
        const url = route.request().url();
        assert.equal(route.request().headers().cookie, undefined);
        assert.equal(route.request().headers().referer, undefined);
        if (url.endsWith("/blocked.txt")) return route.abort();
        if (url.endsWith("/slow.txt")) await new Promise(resolve => { releaseFile = resolve; });
        await route.fulfill({ status: url.endsWith("/missing.txt") ? 404 : 200, contentType: "text/plain", headers: { "Access-Control-Allow-Origin": "*" }, body: url.endsWith("/large.txt") ? "x".repeat(262145) : fileContent }).catch(() => {});
    });
    page.on("request", (request) => { if (/^https?:/.test(request.url()) && !request.url().startsWith(origin + "/") && !mockedRemote(request.url()) && !mockedFile(request.url())) failures.push(`External request: ${request.url()}`); });
    page.on("response", (response) => { if (response.status() >= 400 && response.request().resourceType() !== "document" && !mockedFile(response.url())) failures.push(`${response.status()} ${response.url()}`); });
    const tiles = new Set();
    page.on("response", (response) => { if (response.ok() && /BlackMarble\/.+\.png/.test(response.url())) tiles.add(response.url()); });
    const nav = async (name) => {
        if (await page.locator("#nav-toggle").isVisible() && await page.locator("#nav-toggle").getAttribute("aria-expanded") !== "true") await page.locator("#nav-toggle").click();
        const reviewTab = { "Research Activity": "Metadata", "Metadata standard": "Metadata", "FAIR assessment": "FAIR assessment", "Readability": "Readability" }[name];
        const softwareTab = { "Big-O comparison": "Big-O" }[name];
        const title = reviewTab ? "Review" : softwareTab ? "Code" : name;
        await page.locator(`nav a[title="${title}"]`).click();
        if (reviewTab) await page.getByRole("tablist", { name: "Review type" }).getByRole("tab", { name: reviewTab, exact: true }).click();
        if (softwareTab) await page.getByRole("tablist", { name: "Code view" }).getByRole("tab", { name: softwareTab, exact: true }).click();
        if (name === "Settings" && await page.locator("#appearance-settings").getAttribute("open") === null) {
            await page.locator("#appearance-settings > summary").click();
        }
    };
    const shot = async (name) => page.screenshot({ path: resolve(output, `${name}.png`), fullPage: true });
    // Crossing the narrow breakpoint slides the sidebar away; measure after its transitions finish.
    const settled = (target) => target.waitForFunction(() => document.getAnimations().filter((animation) => animation instanceof CSSTransition).every((animation) => animation.playState !== "running"));
    const noOverflow = async (name) => {
        await settled(page);
        assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1), `Horizontal overflow: ${name}`);
        assert.deepEqual(await page.locator("main h1,main h2,main h3").allTextContents().then((headings) => headings.filter((heading) => /^\s*\d+[.)\s]|^\s*\d+(Input|Results)/.test(heading))), [], `Numbered section on ${name}`);
    };
    const openFileUrl = async () => {
        const source = page.locator("details.loaded-tree");
        if (await source.getAttribute("open") === null) await source.locator(":scope > summary").click();
        await source.getByRole("button", { name: "From URL", exact: false }).click();
        await page.waitForFunction(() => document.activeElement === document.querySelector(".url-file-loader input"));
    };
    const copyCodes = async () => {
        for (const button of await page.locator("main .copy-code:visible").all()) {
            const expected = await button.evaluate((node) => node.closest(".code-block")?.querySelector("code")?.textContent ?? (node.textContent.trim() === "Copy code" && node.closest(".code-editor") ? node.closest(".code-editor").querySelector("textarea").value : node.previousElementSibling?.matches("code") ? node.previousElementSibling.textContent : null));
            if (expected === null) continue;
            await page.evaluate(() => navigator.clipboard.writeText("clipboard sentinel"));
            await button.click();
            await page.waitForFunction(async (text) => await navigator.clipboard.readText() === text, expected);
        }
    };
    await page.goto(origin + prefix + "/");
    await page.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    await page.waitForFunction(() => Boolean(window.acornChrome));
    const favicon = page.locator('#app-favicon');
    await favicon.waitFor({ state: "attached" });
    assert.ok((await page.request.get(new URL(await favicon.getAttribute("href"), page.url()).href)).ok(), "Dark ACORN SVG favicon loads");
    assert.equal(await favicon.getAttribute("href"), await favicon.getAttribute("data-dark-icon"));
    await page.locator(".sidebar-session").getByText("0 activities · 0 files", { exact: true }).waitFor();
    if (process.env.ACORN_PARITY_SCOPE !== "index") {
        await shot("home-dark");
        assert.ok(await page.locator("#sample-data").evaluate((node) => { const sample = node.getBoundingClientRect(); const tour = document.getElementById("tour-start").getBoundingClientRect(); const docs = document.querySelector("#home-actions a.home-docs").getBoundingClientRect(); return Math.abs(sample.top - tour.top) < 2 && Math.abs(docs.top - tour.top) < 2 && tour.right < sample.left && sample.right < docs.left && Math.abs(sample.width - tour.width) < 2 && Math.abs(docs.width - tour.width) < 2 && Math.abs(docs.height - tour.height) < 2; }), "Tour, sample and docs actions sit left to right at equal size");
        assert.equal(await page.locator(".sidebar-brand .brand-icon-dark").isVisible(), true);
        assert.equal(await page.locator(".sidebar-brand .brand-icon-light").isVisible(), false);
        assert.equal(await page.locator(".nav-item.active").evaluate((node) => getComputedStyle(node).boxShadow), "none");
        for (const viewport of [{ width: 1440, height: 900 }, { width: 1280, height: 720 }, { width: 1024, height: 768 }, { width: 390, height: 844 }, { width: 390, height: 667 }, { width: 844, height: 390 }]) {
            await page.setViewportSize(viewport);
            await noOverflow(`Empty Home ${viewport.width}×${viewport.height}`);
            assert.ok(await page.locator(".credit-line").evaluate((node) => Math.abs(node.getBoundingClientRect().bottom - innerHeight) < 1), "Credit stays at bottom edge");
            await shot(`home-${viewport.width}-${viewport.height}`);
        }
        await page.setViewportSize({ width: 1440, height: 900 });
        checks.push("Home avoids horizontal overflow at six viewports, with adjacent primary actions and bottom credit");
        await page.goto(origin + prefix + "/home");
        await page.getByRole("heading", { name: "Research Intelligence", exact: true }).waitFor();
        const closedIcon = await page.locator(".collapse svg").innerHTML();
        await page.getByRole("button", { name: "Collapse sidebar", exact: true }).click();
        assert.notEqual(await page.locator(".collapse svg").innerHTML(), closedIcon);
        await shot("home-collapsed");
        await page.getByRole("button", { name: "Expand sidebar", exact: true }).click();
        checks.push("Home deep link, reference action order and sidebar toggle labels");
        await page.getByRole("button", { name: "Take a tour" }).click();
        await page.locator(".driver-popover").waitFor();
        await page.keyboard.press("Escape");
        await page.locator(".driver-popover").waitFor({ state: "hidden" });
        assert.equal(await page.locator("#tour-start").evaluate((node) => document.activeElement === node), true);
        checks.push("Reduced-motion tour closes and restores focus");
    }
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await nav("Research Activity");
    const sampleInput = await page.locator("#content").inputValue();
    assert.ok(JSON.parse(sampleInput).meta.identifier, "Sample input selects a RAD record");
    const sampleSelection = await page.locator(".sidebar-session").getAttribute("title");
    assert.match(sampleSelection, /Selected: .*\/index\.json/);
    await page.getByRole("button", { name: "Validate", exact: true }).click();
    await page.getByText(/Valid ·/).waitFor();
    await nav("Home");
    await page.locator(".loaded-tree > summary").click();
    await openSampleFolder(page.locator(".loaded-tree"));
    await page.locator(".loaded-tree summary").filter({ hasText: "amaterasu-mirror-garden" }).click();
    await page.locator(".loaded-tree .file-leaf").filter({ hasText: "00.svg" }).first().click();
    await page.getByRole("dialog").locator("img.details-standalone-image").waitFor();
    await page.keyboard.press("Escape");
    await nav("Research Activity");
    assert.match(await page.locator(".sidebar-session").getAttribute("title"), /Selected: acorn-sample\/amaterasu-mirror-garden\/index\.json/);
    assert.equal(await page.locator("#content").inputValue(), sampleInput);
    await page.getByRole("button", { name: "Validate", exact: true }).click();
    await page.getByText(/Valid ·/).waitFor();
    await nav("Portfolio");
    checks.push("Sample RAD input validates; SVG preview preserves its selected source and text input");
    assert.equal(await page.locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)").count(), 11);
    assert.equal(await page.getByRole("status").filter({ hasText: "11 activities in" }).count(), 1);
    await page.getByRole("button", { name: "Sort by relevance" }).click();
    assert.equal(await page.locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)").count(), 11);
    await page.getByRole("button", { name: "Cards", exact: true }).click();
    assert.equal(await page.locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)").count(), 11);
    await page.getByRole("button", { name: "List", exact: true }).click();
    await page.getByRole("button", { name: "Sort by title" }).click();
    if (await page.getByRole("button", { name: "Dismiss", exact: true }).isVisible()) await page.getByRole("button", { name: "Dismiss", exact: true }).click();
    await page.setViewportSize({ width: 390, height: 844 });
    assert.equal(await page.getByRole("button", { name: "List", exact: true }).getAttribute("aria-pressed"), "true");
    await noOverflow("Portfolio index at 390px");
    await shot("portfolio-index-mobile");
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.locator(".catalog-activity-row").first().click();
    const projectDrawer = page.getByRole("dialog");
    await projectDrawer.getByRole("heading", { name: "Research focus", exact: true }).waitFor();
    assert.equal(await projectDrawer.getByRole("button", { name: /View project:/ }).count(), 0);
    await page.keyboard.press("Escape");
    await page.getByRole("dialog").waitFor({ state: "hidden" });
    checks.push("Index activity details, result count, relevance sort and card/list layouts work with validated sample data");
    await page.locator(".sidebar-session").getByText("11 activities · 70 files", { exact: true }).waitFor();
    await page.getByRole("button", { name: "Collapse sidebar", exact: true }).click();
    assert.equal(await page.locator(".session-count").innerText(), "11 · 70");
    assert.equal(await page.locator(".session-stats").isVisible(), false);
    await page.getByRole("button", { name: "Expand sidebar", exact: true }).click();
    await shot("portfolio-dark");
    checks.push("Brown SVG favicon loads; loaded RAD summary reflects samples and collapses to a count");
    await page.getByRole("searchbox", { name: "Search activities" }).fill("no-matching-activity-xyz");
    await page.getByRole("heading", { name: "No matching activities", exact: true }).waitFor();
    await page.getByRole("button", { name: "Reset filters", exact: true }).click();
    assert.equal(await page.locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)").count(), 11);
    checks.push("Empty search has a working filter reset");
    const activityButton = page.locator(".catalog-activity-section :is(.catalog-activity-title,.catalog-activity-card-title)").first();
    const activityQuery = await activityButton.innerText();
    await page.getByRole("searchbox", { name: "Search activities" }).fill(activityQuery);
    await activityButton.scrollIntoViewIfNeeded();
    const portfolioScroll = await page.evaluate(() => scrollY);
    await activityButton.click();
    const drawer = page.getByRole("dialog");
    await drawer.waitFor();
    assert.ok(await drawer.getByRole("heading", { name: "Contributors", exact: false }).isVisible());
    await drawer.getByRole("heading", { name: "Research focus", exact: true }).waitFor();
    assert.equal(Math.round((await drawer.boundingBox()).width), 648);
    const drawerGrip = drawer.getByRole("separator", { name: "Resize details drawer" });
    await drawerGrip.press("ArrowLeft");
    assert.equal(Math.round((await drawer.boundingBox()).width), 672);
    const gripBox = await drawerGrip.boundingBox();
    await page.mouse.move(gripBox.x + 4, gripBox.y + 200);
    await page.mouse.down(); await page.mouse.move(gripBox.x - 44, gripBox.y + 200, { steps: 6 }); await page.mouse.up();
    assert.equal(Math.round((await drawer.boundingBox()).width), 720);
    await drawer.screenshot({ path: resolve(output, "drawer-overview-dark.png") });
    await drawer.getByRole("tab", { name: "Source", exact: true }).click();
    await drawer.locator("#drawer-source-editor").waitFor();
    const previewText = await drawer.locator("#drawer-source").inputValue();
    assert.equal(await drawer.locator("#drawer-source-editor").getAttribute("aria-readonly"), "true");
    await drawer.locator("#drawer-source-editor").press("ControlOrMeta+Home");
    await page.keyboard.insertText("changed");
    assert.equal(await drawer.locator("#drawer-source").inputValue(), previewText);
    await drawer.getByRole("button", { name: "Fold all", exact: true }).click();
    await drawer.locator(".cm-foldPlaceholder").first().click();
    assert.ok(await drawer.locator(".cm-foldPlaceholder").count() > 0);
    await drawer.getByRole("button", { name: "Copy code", exact: true }).click();
    assert.equal(normalizeNewlines(await page.evaluate(() => navigator.clipboard.readText())), normalizeNewlines(previewText));
    const previewDownload = page.waitForEvent("download");
    await drawer.getByRole("button", { name: "Download source" }).click();
    assert.equal(normalizeNewlines(await readFile(await (await previewDownload).path(), "utf8")), normalizeNewlines(previewText));
    await drawer.getByRole("tab", { name: "Checks", exact: true }).click();
    await drawer.getByRole("button", { name: "Download result", exact: true }).waitFor();
    await showEverySeverity(drawer);
    await drawer.locator(".diagnostic-location").first().click();
    await drawer.locator("#drawer-source-editor").waitFor();
    assert.equal(await drawer.getByRole("tab", { name: "Source", exact: true }).getAttribute("aria-selected"), "true");
    assert.ok((await page.evaluate(() => window.getSelection().toString())).length > 0, "check location selects source text");
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    assert.equal(await activityButton.evaluate(node => node.closest("button") === document.activeElement), true, "closing the drawer returns focus to the activity that opened it");
    assert.equal(await page.getByRole("searchbox", { name: "Search activities" }).inputValue(), activityQuery);
    assert.ok(Math.abs(await page.evaluate(() => scrollY) - portfolioScroll) < 2, "closing the drawer preserves the Portfolio scroll position");
    await page.locator("#theme-toggle").click();
    assert.equal(await page.locator(".sidebar-brand .brand-icon-dark").isVisible(), false);
    assert.equal(await page.locator(".sidebar-brand .brand-icon-light").isVisible(), true);
    assert.equal(await favicon.getAttribute("href"), await favicon.getAttribute("data-light-icon"));
    assert.ok((await page.request.get(new URL(await favicon.getAttribute("href"), page.url()).href)).ok(), "Light ACORN SVG favicon loads");
    await activityButton.click();
    await drawer.screenshot({ path: resolve(output, "drawer-overview-light.png") });
    await page.setViewportSize({ width: 390, height: 844 });
    // The page always reserves room for its scrollbar, so a drawer that covers the page is as wide as its body.
    const drawerSpan = async () => { const box = await drawer.boundingBox(); return [Math.round(box.x), Math.round(box.width)]; };
    const wholePage = [0, await page.evaluate(() => document.body.clientWidth)];
    assert.ok(wholePage[1] >= 370, `The page fills a 390px window: ${wholePage[1]}`);
    assert.deepEqual(await drawerSpan(), wholePage, "a drawer opened beside the page covers it once the window is narrow");
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    await activityButton.click();
    await drawer.waitFor();
    assert.deepEqual(await drawerSpan(), [0, 390], "a drawer opened on a narrow window covers it, with the room of the page's scrollbar");
    assert.ok(await drawer.evaluate(node => node.scrollWidth <= node.clientWidth));
    await drawer.screenshot({ path: resolve(output, "drawer-mobile.png") });
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    await page.waitForFunction(() => document.body.style.overflow === "");
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.locator("#theme-toggle").click();
    assert.equal(await favicon.getAttribute("href"), await favicon.getAttribute("data-dark-icon"));
    await activityButton.click();
    await drawer.getByRole("button", { name: "Open in Review", exact: true }).click();
    await drawer.waitFor({ state: "hidden" });
    assert.equal(await page.locator("#content").inputValue(), previewText);
    checks.push("RAD drawer previews, folds, copies and downloads read-only source; resizing, mobile layout, checks and focus return work");
    if (process.env.ACORN_PARITY_SCOPE === "components") {
        await nav("Home");
        await page.locator("#theme-toggle").click();
        await shot("home-light");
        checks.push("Component baseline covers loaded Portfolio, drawer, mobile and both ACORN color modes");
        const pages = ["Home", "Portfolio", "Research Activity", "Metadata standard", "FAIR assessment", "Readability", "Format metadata", "Convert", "Compare", "Big-O comparison", "Discover identifiers", "Inspect identifier", "Geospatial", "Graph", "Planning", "Settings", "Install", "Skills", "About"];
        const gridTheme = await page.locator('[data-theme-choice="gridcn"]').count() ? "gridcn" : "grid";
        for (const theme of ["dark", "light", "uswds", gridTheme]) {
            await page.evaluate((choice) => window.acornChrome.theme.choose(choice), theme);
            await page.locator(`.workspace[data-theme="${theme}"]`).waitFor();
            for (const name of pages) {
                await nav(name);
                await page.evaluate(() => document.fonts.ready);
                await shot(`matrix-${theme === gridTheme ? "gridcn" : theme}-${name.toLowerCase().replaceAll(/[^a-z0-9]+/g, "-")}`);
            }
        }
        checks.push("All browser page and review surfaces captured in Dark, Light, USWDS, and Grid");
        const motionPage = await browser.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: "no-preference" });
        try {
            for (const theme of ["dark", "light", "uswds", "grid"]) {
                await motionPage.goto(`${origin}${prefix}/?theme=${theme}`);
                const motionNav = motionPage.locator("#workspace-navigation nav");
                await motionNav.locator('[data-nav-section="0"].is-active').waitFor();
                const slide = motionPage.evaluate(() => new Promise((done) => {
                    const marker = document.querySelector('[data-nav-section="0"]');
                    marker.addEventListener("transitionrun", (event) => { if (event.propertyName === "transform") done(true); }, { once: true });
                    setTimeout(() => done(false), 600);
                }));
                await motionNav.getByRole("link", { name: "Portfolio" }).click();
                assert.equal(await slide, true, `${theme} nav highlight slides within Workspace`);
                await motionNav.getByRole("link", { name: "Geospatial" }).click();
                await motionNav.locator('[data-nav-section="2"].is-active').waitFor();
                assert.equal(await motionNav.locator(".nav-slide-highlight.is-active").count(), 1, `${theme} nav highlight jumps between sections`);
                assert.equal(await motionNav.locator('[data-nav-section="2"]').evaluate((node) => node.getAnimations().some((animation) => animation.playState === "running")), false);
                const resumedSlide = motionPage.evaluate(() => new Promise((done) => {
                    const marker = document.querySelector('[data-nav-section="2"]');
                    marker.addEventListener("transitionrun", (event) => { if (event.propertyName === "transform") done(true); }, { once: true });
                    setTimeout(() => done(false), 600);
                }));
                await motionNav.getByRole("link", { name: "Graph" }).click();
                assert.equal(await resumedSlide, true, `${theme} nav highlight resumes sliding within Analyze`);
                await motionNav.getByRole("link", { name: "Settings" }).click();
                await motionNav.locator('[data-nav-section="3"].is-active').waitFor();
                const applicationSlide = motionPage.evaluate(() => new Promise((done) => {
                    const marker = document.querySelector('[data-nav-section="3"]');
                    marker.addEventListener("transitionrun", (event) => { if (event.propertyName === "transform") done(true); }, { once: true });
                    setTimeout(() => done(false), 600);
                }));
                await motionNav.getByRole("link", { name: "About" }).click();
                assert.equal(await applicationSlide, true, `${theme} nav highlight resumes sliding within Application`);
                await motionNav.getByRole("link", { name: "Home" }).click();
                await motionNav.locator('[data-nav-section="0"].is-active').waitFor();
                const returnedSlide = motionPage.evaluate(() => new Promise((done) => {
                    const marker = document.querySelector('[data-nav-section="0"]');
                    marker.addEventListener("transitionrun", (event) => { if (event.propertyName === "transform") done(true); }, { once: true });
                    setTimeout(() => done(false), 600);
                }));
                await motionNav.getByRole("link", { name: "Portfolio" }).click();
                assert.equal(await returnedSlide, true, `${theme} nav highlight resumes sliding when returning to Workspace`);
                await motionNav.locator('[data-nav-section="0"]').evaluate((node) => Promise.all(node.getAnimations().map((animation) => animation.finished)));
                const replacementSlide = motionPage.evaluate(() => new Promise((done) => {
                    document.addEventListener("transitionrun", (event) => {
                        if (event.target.isConnected && event.target.classList?.contains("nav-slide-highlight") && event.propertyName === "transform") done(true);
                    });
                    setTimeout(() => done(false), 600);
                }));
                await motionPage.evaluate(() => {
                    const workspace = document.querySelector(".workspace");
                    const replacement = workspace.cloneNode(true);
                    replacement.querySelectorAll(".nav-slide-highlight").forEach((marker) => { marker.classList.remove("is-active"); marker.removeAttribute("style"); });
                    replacement.querySelector("#workspace-navigation nav").removeAttribute("data-nav-highlight-ready");
                    replacement.querySelector('.nav-item.active').classList.remove("active");
                    replacement.querySelector('a[aria-label="Planning"]').classList.add("active");
                    workspace.replaceWith(replacement);
                });
                await motionNav.locator('[data-nav-section="0"].is-active').waitFor();
                assert.equal(await replacementSlide, true, `${theme} nav highlight slides across sidebar replacement`);
            }
        } finally { await motionPage.close(); }
        assert.equal(await page.locator(".nav-slide-highlight.is-active").evaluate((node) => getComputedStyle(node).transitionDuration), "0s", "Reduced motion disables nav sliding");
        checks.push("Sidebar highlight slides within sections and jumps between them in all four themes, with reduced-motion support");
    } else {
    if (process.env.ACORN_PARITY_SCOPE !== "index") {
    const tools = ["Research Activity", "Metadata standard", "Convert", "FAIR assessment", "Readability", "Compare", "Big-O comparison", "Discover identifiers", "Inspect identifier"];
    for (const name of tools) {
        await nav(name);
        if (name === "Research Activity" || name === "Convert") {
            await page.getByRole("button", { name: "Clear", exact: true }).click();
            if (name === "Convert") await replaceEditorContent(page, "{");
            await page.getByRole("button", { name: actionLabels[name], exact: true }).click();
            const error = page.locator(".operation-error");
            await error.waitFor();
            assert.equal(await error.getAttribute("data-tone"), name === "Research Activity" ? "warning" : "danger");
            assert.equal(await page.locator("#content").inputValue(), name === "Research Activity" ? "" : "{");
            await error.screenshot({ path: resolve(output, `operation-error-${name === "Research Activity" ? "empty" : "invalid"}-dark.png`) });
            await page.locator("#theme-toggle").click();
            await error.screenshot({ path: resolve(output, `operation-error-${name === "Research Activity" ? "empty" : "invalid"}-light.png`) });
            await page.locator("#theme-toggle").click();
            await error.getByRole("button", { name: "Back to input" }).click();
            assert.equal(await page.locator("#content-editor").evaluate(node => node === document.activeElement), true);
        }
        const exampleButton = page.getByRole("button", { name: "Use example", exact: true });
        assert.ok(await exampleButton.evaluate((node) => node.classList.contains("sample-action") && node.closest(".input-heading")), "Examples use the Home sample style in the Input header");
        await exampleButton.click();
        assert.equal(await exampleButton.count(), 0, "The example action hides while its content is loaded");
        fileContent = await page.locator("#content").inputValue();
        await replaceEditorContent(page, "Replace this from the URL");
        await openFileUrl();
        await page.getByLabel("File URL", { exact: true }).fill("https://files.acorn.test/example.txt");
        await page.getByRole("button", { name: "Load URL", exact: true }).click();
        await page.waitForFunction(content => document.getElementById("content").value === content, fileContent);
        assert.equal(await page.locator(".url-file-loader").count(), 0, `${name} closes URL input after loading`);
        if (name === "Research Activity") {
            await page.locator(".file-picker").screenshot({ path: resolve(output, "source-choices-dark.png") });
            await openFileUrl();
            assert.equal(await page.locator(".source-tips").getAttribute("open"), null);
            await page.locator(".file-picker").screenshot({ path: resolve(output, "source-url-dark.png") });
            await page.locator("#theme-toggle").click();
            await page.locator(".file-picker").screenshot({ path: resolve(output, "source-url-light.png") });
            await page.setViewportSize({ width: 390, height: 844 });
            await noOverflow("Mobile content loader");
            await page.locator(".file-picker").screenshot({ path: resolve(output, "source-url-mobile.png") });
            await page.setViewportSize({ width: 1440, height: 900 });
            await page.locator("#theme-toggle").click();
            for (const [url, error] of [["http://files.acorn.test/file.txt", /HTTPS/], ["https://files.acorn.test/missing.txt", /HTTP 404/], ["https://files.acorn.test/large.txt", /size limit/], ["https://files.acorn.test/blocked.txt", /CORS/]]) {
                await page.getByLabel("File URL", { exact: true }).fill(url);
                await page.getByRole("button", { name: "Load URL", exact: true }).click();
                await page.locator(".url-file-loader").getByRole("alert").filter({ hasText: error }).waitFor();
                assert.equal(await page.locator("#content").inputValue(), fileContent);
            }
            await page.getByLabel("File URL", { exact: true }).fill("https://files.acorn.test/slow.txt");
            const requested = page.waitForRequest("https://files.acorn.test/slow.txt");
            await page.getByRole("button", { name: "Load URL", exact: true }).click();
            await requested;
            await page.locator(".url-file-loader").getByRole("button", { name: "Cancel", exact: true }).click();
            await page.locator(".url-file-loader").getByRole("status").filter({ hasText: /cancelled/ }).waitFor();
            releaseFile?.();
            assert.equal(await page.locator("#content").inputValue(), fileContent);
            const localContent = fileContent;
            fileContent = "stale remote content";
            const pendingLocal = page.waitForRequest("https://files.acorn.test/slow.txt");
            await page.getByRole("button", { name: "Load URL", exact: true }).click();
            await pendingLocal;
            await page.locator('.file-picker input[type="file"]').setInputFiles({ name: "local.json", mimeType: "application/json", buffer: Buffer.from(localContent) });
            releaseFile?.();
            await page.locator(".url-file-loader").waitFor({ state: "detached" });
            assert.equal(await page.locator("#content").inputValue(), localContent);
            await openFileUrl();
            await page.getByLabel("File URL", { exact: true }).fill("https://files.acorn.test/slow.txt");
            const pendingEdit = page.waitForRequest("https://files.acorn.test/slow.txt");
            await page.getByRole("button", { name: "Load URL", exact: true }).click();
            await pendingEdit;
            await replaceEditorContent(page, "Newer user input");
            await page.locator(".url-file-loader").getByRole("status").filter({ hasText: /cancelled/ }).waitFor();
            releaseFile?.();
            assert.equal(await page.locator("#content").inputValue(), "Newer user input");
            await page.locator('.file-picker input[type="file"]').setInputFiles({ name: "reselected.json", mimeType: "application/json", buffer: Buffer.from(localContent) });
            await page.waitForFunction(content => document.getElementById("content").value === content, localContent);
            checks.push("Inline file and URL controls handle mobile layout, error feedback, cancellation, and native selection without losing newer input");
            fileContent = localContent;
            const editor = page.locator("#content-editor");
            const controls = page.getByRole("group", { name: "Content editor controls", exact: true });
            const source = await page.locator("#content").inputValue();
            const surface = page.locator(".editor-surface").first();
            const beforeResize = await surface.boundingBox();
            const handle = page.locator(".editor-resize-handle").first();
            await handle.scrollIntoViewIfNeeded();
            const grip = await handle.boundingBox();
            await page.mouse.move(grip.x + grip.width / 2, grip.y + grip.height / 2);
            await page.mouse.down();
            await page.mouse.move(grip.x + grip.width / 2, grip.y + grip.height / 2 - 60, { steps: 8 });
            await page.mouse.up();
            const resizedHeight = (await surface.boundingBox()).height;
            assert.ok(Math.abs(resizedHeight - beforeResize.height + 60) < 5, "Code editors resize by dragging the bottom handle");
            await controls.getByRole("button", { name: "Fold all", exact: true }).click();
            await page.locator(".cm-foldPlaceholder").first().waitFor();
            assert.ok(await editor.locator(".cm-line").count() <= 2, "Fold all includes offscreen parts of the loaded RAD example");
            await page.locator('.cm-foldGutter [title="Unfold line"]:visible').first().click();
            assert.ok(await page.locator(".cm-foldPlaceholder").count() > 1, "opening the RAD root retains nested folds");
            assert.equal(await editor.innerText().then(text => text.includes('"archive"')), false, "RAD metadata stays folded");
            await page.locator('.cm-foldGutter [title="Unfold line"]:visible').first().click();
            assert.ok(await page.locator(".cm-foldPlaceholder").count() > 1, "opening RAD metadata retains its nested arrays and objects");
            assert.equal(await page.locator("#content").inputValue(), source);
            await controls.getByRole("button", { name: "Fold all", exact: true }).click();
            await page.locator(".code-editor").first().screenshot({ path: resolve(output, "editor-folded-dark.png") });
            await page.locator("#theme-toggle").click();
            await page.locator(".code-editor").first().screenshot({ path: resolve(output, "editor-folded-light.png") });
            await page.locator("#theme-toggle").click();
            await editor.press("ControlOrMeta+Home");
            await page.keyboard.insertText(" ");
            await page.waitForFunction(text => document.getElementById("content").value === " " + text, source);
            assert.ok(await page.locator(".cm-foldPlaceholder").count() > 0, "Dioxus input echoes preserve folding");
            await editor.press("ControlOrMeta+z");
            await page.waitForFunction(text => document.getElementById("content").value === text, source);
            assert.equal((await surface.boundingBox()).height, resizedHeight, "Dioxus updates preserve the resized height");
            await controls.getByRole("button", { name: "Copy code", exact: true }).click();
            assert.equal(
                normalizeNewlines(await page.evaluate(() => navigator.clipboard.readText())),
                normalizeNewlines(source),
                "folded editor copy includes the full source",
            );
            await controls.getByRole("button", { name: "Expand all", exact: true }).click();
            assert.equal(await page.locator(".cm-foldPlaceholder").count(), 0);
            await page.locator(".tool-settings > summary").click();
            const vocabulary = page.getByRole("group", { name: "Vocabulary matching" });
            const content = await page.locator("#content").inputValue();
            assert.equal(await vocabulary.getByRole("button", { pressed: true }).innerText(), "Off");
            for (const mode of ["Relaxed", "Strict", "Off"]) {
                await vocabulary.getByRole("button", { name: mode, exact: true }).click();
                assert.equal(await vocabulary.getByRole("button", { pressed: true }).innerText(), mode);
                assert.equal(await page.locator("#content").inputValue(), content);
            }
        }
        if (!["Readability", "Compare", "Discover identifiers"].includes(name)) await page.locator('#content-editor [class^="tok-"]').first().waitFor();
        assert.equal(await page.locator("#content-editor").getAttribute("aria-label"), name === "Compare" ? "Before" : name === "Big-O comparison" ? "Left expression" : "Content");
        await page.getByRole("button", { name: actionLabels[name], exact: true }).click();
        await page.getByRole("button", { name: "Download result", exact: true }).waitFor();
        await page.waitForFunction(() => document.getElementById("result-heading") === document.activeElement);
        if (name === "Research Activity") {
            const beforeInspection = await page.locator("#content").inputValue();
            const inspect = page.locator(".inspect-diagnostic").first();
            await inspect.click();
            await drawer.getByRole("heading", { name: "Affected value", exact: true }).waitFor();
            await drawer.getByRole("heading", { name: "Surrounding data", exact: true }).waitFor();
            await drawer.screenshot({ path: resolve(output, "drawer-diagnostic.png") });
            await drawer.getByRole("tab", { name: "Source", exact: true }).click();
            assert.equal(await drawer.locator("#drawer-source").inputValue(), beforeInspection);
            await page.keyboard.press("Escape");
            await drawer.waitFor({ state: "hidden" });
            assert.equal(await page.locator("#content").inputValue(), beforeInspection);
            assert.equal(await inspect.evaluate(node => node === document.activeElement), true);
            checks.push("Diagnostic inspection locates values and context without changing the editor");
        }
        if (["Research Activity", "Metadata standard", "FAIR assessment"].includes(name)) await showEverySeverity(page.locator(".results"));
        if (["Research Activity", "Metadata standard"].includes(name)) {
            const errors = await page.locator('.diagnostic-group[data-category="schema"] .diagnostic').count();
            assert.ok(errors >= 15 && errors <= 25, "Validation example keeps a focused selection of schema errors");
            for (const tone of ["info", "suggestion"]) assert.ok(await page.locator(`.diagnostic-group[data-category="fair"] .diagnostic[data-tone="${tone}"]`).count() > 0, `RAD validation includes ${tone}`);
        }
        if (["Research Activity", "Metadata standard", "FAIR assessment"].includes(name)) {
            const findings = page.locator('.diagnostic-group[data-category="fair"] .diagnostic');
            assert.equal(await findings.count(), name === "FAIR assessment" ? fairRules.length : 22);
            const descriptions = await findings.allTextContents();
            for (const description of descriptions) assert.ok(fairRules.some(rule => description.includes(rule.id) && description.includes(rule.description)), `Unknown FAIR rule description: ${description}`);
            const first = findings.first();
            const rule = fairRules.find(rule => descriptions[0].includes(rule.id));
            await first.getByRole("button", { name: "Inspect", exact: true }).click();
            await drawer.waitFor({ state: "visible" });
            assert.ok((await drawer.innerText()).includes(rule.description), "Inspector retains the RDA rule description");
            await page.keyboard.press("Escape");
            await drawer.waitFor({ state: "hidden" });
            checks.push(`${name} includes RDA descriptions for every FAIR finding and in the inspector`);
        }
        if (name === "Discover identifiers") {
            const kinds = await page.locator(".identifier-row .badge").allTextContents();
            for (const kind of ["ark", "arxiv", "doi", "handle", "isbn", "isni", "orcid", "patent", "raid", "ror", "rrid", "swhid", "urn"]) assert.ok(kinds.filter((value) => value === kind).length >= 2, `Missing multiple ${kind} examples`);
            await page.locator(".results .result-settings > summary").first().click();
            const filters = page.getByRole("group", { name: "Filter identifiers by type", exact: true });
            const originalInput = await page.locator("#content").inputValue();
            const all = filters.getByRole("button", { name: /^All/ });
            assert.equal(await all.getAttribute("aria-pressed"), "true");
            await all.click();
            assert.equal(await all.getAttribute("aria-pressed"), "false");
            assert.equal(await page.locator(".identifier-row").count(), 0);
            await page.getByText("No PID types selected. Choose a type or All to show results.", { exact: true }).waitFor();
            const selected = new Set();
            const types = [...new Set(kinds)].sort();
            for (const kind of types) {
                const filter = filters.locator(`[data-pid="${kind}"]`);
                const count = kinds.filter(value => value === kind).length;
                assert.equal(await filter.locator(".pid-filter-count").innerText(), String(count));
                await filter.click();
                selected.add(kind);
                const expected = kinds.filter(value => selected.has(value));
                assert.equal(await filter.getAttribute("aria-pressed"), "true");
                assert.equal(await filters.locator('[data-pid][aria-pressed="true"]').count(), selected.size);
                assert.equal(await all.getAttribute("aria-pressed"), selected.size === types.length ? "true" : "mixed");
                assert.deepEqual(await page.locator(".identifier-row .badge").allTextContents(), expected);
                assert.equal(await page.locator(".pid-filter-summary").innerText(), `Showing ${expected.length} of ${kinds.length} identifiers`);
            }
            const first = filters.locator(`[data-pid="${types[0]}"]`);
            await first.focus();
            await page.keyboard.press("Space");
            assert.equal(await first.getAttribute("aria-pressed"), "false");
            assert.equal(await all.getAttribute("aria-pressed"), "mixed");
            assert.deepEqual(await page.locator(".identifier-row .badge").allTextContents(), kinds.filter(kind => kind !== types[0]));
            const rawResult = page.getByText("Raw result JSON", { exact: true });
            await rawResult.click();
            await page.getByRole("button", { name: "Copy JSON", exact: true }).click();
            assert.equal(JSON.parse(await page.evaluate(() => navigator.clipboard.readText())).identifiers.length, kinds.length);
            await rawResult.click();
            await all.click();
            assert.deepEqual(await page.locator(".identifier-row .badge").allTextContents(), kinds);
            await all.click();
            assert.equal(await page.locator(".identifier-row").count(), 0);
            await page.keyboard.press("Enter");
            assert.deepEqual(await page.locator(".identifier-row .badge").allTextContents(), kinds);
            assert.equal(await page.locator("#content").inputValue(), originalInput);
            checks.push("PID toggles combine types, support keyboard removal and All show/hide, and preserve source and full exports");
            for (const theme of ["dark", "light"]) {
                if (await page.locator(".workspace").getAttribute("data-theme") !== theme) await page.locator("#theme-toggle").click();
                const badges = await page.locator(".identifier-row .pid-badge").evaluateAll(nodes => {
                    const canvas = document.createElement("canvas");
                    canvas.width = canvas.height = 1;
                    const context = canvas.getContext("2d");
                    const luminance = color => {
                        context.fillStyle = color;
                        context.fillRect(0, 0, 1, 1);
                        const linear = Array.from(context.getImageData(0, 0, 1, 1).data).slice(0, 3).map(channel => {
                            const value = channel / 255;
                            return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
                        });
                        return linear[0] * 0.2126 + linear[1] * 0.7152 + linear[2] * 0.0722;
                    };
                    return nodes.map(node => {
                        const style = getComputedStyle(node);
                        const foreground = luminance(style.color);
                        const background = luminance(style.backgroundColor);
                        return { kind: node.dataset.pid, brand: style.getPropertyValue("--pid-brand").trim(), contrast: (Math.max(foreground, background) + 0.05) / (Math.min(foreground, background) + 0.05) };
                    });
                });
                assert.equal(badges.length, kinds.length);
                assert.equal(new Set(badges.map(badge => badge.brand)).size, 12);
                for (const badge of badges) assert.ok(badge.contrast >= 4.5, `${theme} ${badge.kind} contrast: ${badge.contrast}`);
                await page.locator(".results").screenshot({ path: resolve(output, `pid-labels-${theme}.png`) });
            }
            await page.locator("#theme-toggle").click();
            checks.push("All PID labels have distinct accents and readable text contrast in both themes");
        }
        if (name === "Compare") {
            const settings = page.locator(".tool-settings");
            await openClosedDisclosure(settings, "Compare settings");
            assert.equal(await settings.getByRole("button", { name: "JSON Patch", exact: true }).getAttribute("aria-pressed"), "true");
            await settings.locator(":scope > summary").click();
        }
        if (["Research Activity", "Metadata standard", "Convert", "FAIR assessment"].includes(name)) {
            await page.locator(".results .result-settings > summary").first().click();
            const controls = page.getByRole("group", { name: "Sort diagnostics", exact: true });
            const defaultOrder = name === "Convert" ? "Original" : "Severity";
            assert.equal(await controls.getByRole("button", { name: defaultOrder, exact: true }).getAttribute("aria-pressed"), "true");
            const initial = await page.locator(".diagnostics").allTextContents();
            const field = name === "FAIR assessment" ? "Indicator" : "Field";
            await controls.getByRole("button", { name: field, exact: true }).click();
            assert.equal(await controls.getByRole("button", { name: field, exact: true }).getAttribute("aria-pressed"), "true");
            const orderedFields = () => page.locator(".diagnostics").evaluateAll(lists => lists.map(list => Array.from(list.querySelectorAll(".diagnostic-heading strong"), node => node.textContent.toLowerCase())));
            for (const values of await orderedFields()) assert.deepEqual(values, [...values].sort());
            await controls.getByRole("button", { name: "Sort direction: A–Z", exact: true }).click();
            for (const values of await orderedFields()) assert.deepEqual(values, [...values].sort().reverse());
            if (name !== "Convert") {
                await controls.getByRole("button", { name: "Severity", exact: true }).click();
                const severities = () => page.locator(".diagnostics").evaluateAll(lists => lists.map(list => Array.from(list.querySelectorAll(".diagnostic"), node => ({ danger: 0, warning: 1, suggestion: 2, info: 3 })[node.dataset.tone])));
                for (const values of await severities()) assert.deepEqual(values, [...values].sort((a,b) => a-b));
                await controls.getByRole("button", { name: "Sort direction: Highest first", exact: true }).click();
                for (const values of await severities()) assert.deepEqual(values, [...values].sort((a,b) => b-a));
            }
            const rule = name === "Convert" ? "Loss type" : name === "FAIR assessment" ? "State" : "Rule";
            await controls.getByRole("button", { name: rule, exact: true }).click();
            assert.equal(await controls.getByRole("button", { name: rule, exact: true }).getAttribute("aria-pressed"), "true");
            await controls.getByRole("button", { name: "Original", exact: true }).click();
            if (name !== "Convert") await controls.getByRole("button", { name: "Severity", exact: true }).click();
            assert.deepEqual(await page.locator(".diagnostics").allTextContents(), initial);
            assert.ok(await page.locator("details.diagnostic-group").count() > 0);
            for (const category of await page.locator("details.diagnostic-group").all()) {
                const header = category.locator(":scope > summary");
                const count = await header.locator(".badge").innerText();
                assert.ok(await category.evaluate(node => node.open));
                await header.click();
                assert.equal(await category.evaluate(node => node.open), false);
                assert.equal(await category.locator(".diagnostic").first().isVisible(), false);
                assert.equal(await header.locator(".badge").innerText(), count);
                if (["Research Activity", "Metadata standard"].includes(name)) {
                    await controls.getByRole("button", { name: "Severity", exact: true }).click();
                    assert.equal(await category.evaluate(node => node.open), false, "Sorting preserves collapsed categories");
                    await controls.getByRole("button", { name: "Original", exact: true }).click();
                }
                await header.focus();
                await page.keyboard.press("Enter");
                assert.ok(await category.evaluate(node => node.open));
                assert.ok(await category.locator(".diagnostic").first().isVisible());
            }
            // The app remembers these settings, so put them back for the next tool that shares them.
            const settings = page.locator(".results .result-settings").first();
            const reset = settings.getByRole("button", { name: "Reset result settings", exact: true });
            if (await reset.isEnabled()) await reset.click();
            await settings.locator(":scope > summary").click();
        }
        assert.equal(await page.locator(".credit-line,.acronym-note").count(), 0);
        await page.getByText("Raw result JSON", { exact: true }).click();
        await copyCodes();
        await page.getByText("Raw result JSON", { exact: true }).click();
        await noOverflow(name);
        await shot(name.toLowerCase().replaceAll(" ", "-"));
        checks.push(`${name}: example operation, unnumbered sections, code copying and focus`);
    }
    await nav("Format metadata");
    assert.equal(new URL(page.url()).pathname, prefix + "/format");
    assert.equal(await page.getByRole("region", { name: "Desktop formatting" }).count(), 0, "The browser only renders portable Format controls");
    await replaceEditorContent(page, "{");
    await page.getByRole("button", { name: "Format", exact: true }).press("Enter");
    await page.locator(".operation-error").waitFor();
    assert.equal(await page.locator("#content").inputValue(), "{");
    const formatInput = JSON.stringify(JSON.parse(validActivity));
    await replaceEditorContent(page, formatInput);
    await page.getByRole("button", { name: "Format", exact: true }).click();
    await page.getByText("Formatted", { exact: true }).waitFor();
    const formattedContent = await page.locator(".results .code-block code").first().textContent();
    assert.equal(JSON.parse(formattedContent).meta.identifier, JSON.parse(validActivity).meta.identifier);
    const formattedTitle = page.getByRole("heading", { name: "Formatted JSON", exact: true });
    const changesTitle = page.getByRole("heading", { name: "Changes", exact: true });
    await changesTitle.waitFor();
    assert.equal(await formattedTitle.locator("svg").count(), 1, "Formatted heading has an icon");
    assert.equal(await changesTitle.locator("svg").count(), 1, "Changes heading has an icon");
    assert.ok(await page.locator(".format-changes").evaluate((node) => parseFloat(getComputedStyle(node).paddingTop) >= 16), "Changes section has top padding");
    const formatDiff = await page.locator(".results .code-block code").nth(1).textContent();
    assert.match(formatDiff, /^--- before\n\+\+\+ after\n/);
    assert.ok(formatDiff.includes(`-${formatInput}`));
    assert.equal(await page.locator("#content").inputValue(), formattedContent, "Format applies its output to the editor");
    await page.getByRole("button", { name: "Copy diff", exact: true }).click();
    assert.equal(normalizeNewlines(await page.evaluate(() => navigator.clipboard.readText())), normalizeNewlines(formatDiff));
    const formatDiffActions = page.getByRole("group", { name: "Diff actions" });
    assert.equal(await formatDiffActions.getByRole("button", { name: "Undo" }).locator("svg").count(), 1, "Undo has an icon");
    assert.equal(await formatDiffActions.getByRole("button", { name: "Undo" }).isDisabled(), true, "pasted text cannot be undone as a loaded file");
    await formatDiffActions.getByRole("button", { name: "Open in Compare" }).click();
    assert.equal(new URL(page.url()).pathname, prefix + "/diff");
    assert.equal(await page.locator("#content").inputValue(), formatInput, "Compare receives the original text");
    assert.equal(await page.locator("#after").inputValue(), formattedContent, "Compare receives the formatted text");
    await page.getByRole("button", { name: "Compare", exact: true }).click();
    await page.getByText("Changes found", { exact: true }).waitFor();
    await nav("Format metadata");
    await page.getByText("Formatted", { exact: true }).waitFor();
    await replaceEditorContent(page, formatInput);
    assert.equal(await page.locator("#content").inputValue(), formatInput, "Editing restores the source text");
    assert.equal(await page.locator(".results .empty").count(), 1);
    await page.getByRole("button", { name: "Format", exact: true }).click();
    await page.getByText("Formatted", { exact: true }).waitFor();
    await page.locator(".format-section").first().getByRole("button", { name: "Copy code", exact: true }).click();
    assert.equal(normalizeNewlines(await page.evaluate(() => navigator.clipboard.readText())), normalizeNewlines(formattedContent));
    const formatDownload = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download result", exact: true }).click();
    assert.equal((await formatDownload).suggestedFilename(), "acorn-formatted.json");
    assert.equal(normalizeNewlines(await readFile(await (await formatDownload).path(), "utf8")), normalizeNewlines(formattedContent));
    await page.locator("#content-editor").focus();
    await page.keyboard.press("ControlOrMeta+A");
    await page.keyboard.insertText(formattedContent);
    await waitForContent(page, formattedContent);
    await page.getByRole("button", { name: "Format", exact: true }).click();
    await page.getByText("Already formatted", { exact: true }).waitFor();
    assert.equal(await page.getByRole("button", { name: "Undo", exact: true }).isDisabled(), true);
    assert.equal(await page.getByText("No changes from the input.", { exact: true }).count(), 1);
    assert.equal(await page.getByRole("button", { name: "Copy diff", exact: true }).count(), 0);
    const formatSettings = page.locator(".tool-settings");
    if (await formatSettings.getAttribute("open") === null) await formatSettings.locator(":scope > summary").click();
    const formatChoices = formatSettings.getByRole("group", { name: "Format", exact: true });
    await formatChoices.getByRole("button", { name: "JSONC", exact: true }).click();
    await page.waitForFunction(() => [...document.querySelectorAll(".tool-settings [role=group] button")].some((button) => button.textContent.trim() === "JSONC" && button.getAttribute("aria-pressed") === "true"));
    const jsoncSource = `// Browser comment\n${formatInput}`;
    await page.locator("#content-editor").focus();
    await page.keyboard.press("ControlOrMeta+A");
    await page.keyboard.insertText(jsoncSource);
    await waitForContent(page, jsoncSource).catch(async (error) => {
        const observed = await page.evaluate(() => ({ editorLength: document.querySelector("#content-editor")?.textContent?.length, editorStart: document.querySelector("#content-editor")?.textContent?.slice(0, 40), inputLength: document.querySelector("#content")?.value.length, inputStart: document.querySelector("#content")?.value.slice(0, 40) }));
        throw new Error(`JSONC editor input did not synchronize: ${JSON.stringify(observed)}`, { cause: error });
    });
    await page.getByRole("button", { name: "Format", exact: true }).click();
    await page.waitForFunction(() => document.querySelector(".results h3")?.textContent === "Formatted JSONC" || Boolean(document.querySelector(".operation-error")));
    assert.equal(await page.locator(".operation-error").count(), 0, await page.locator(".operation-error").allTextContents().then((messages) => messages.join(" ")));
    await page.getByRole("heading", { name: "Formatted JSONC", exact: true }).waitFor();
    assert.ok(!(await page.locator(".results .code-block code").first().textContent()).includes("Browser comment"));
    await formatChoices.getByRole("button", { name: "YAML", exact: true }).click();
    await page.waitForFunction(() => [...document.querySelectorAll(".tool-settings [role=group] button")].some((button) => button.textContent.trim() === "YAML" && button.getAttribute("aria-pressed") === "true"));
    await page.locator("#content-editor").focus();
    await page.keyboard.press("ControlOrMeta+A");
    await page.keyboard.insertText(formatInput);
    await waitForContent(page, formatInput);
    await page.getByRole("button", { name: "Format", exact: true }).click();
    await page.getByRole("heading", { name: "Formatted YAML", exact: true }).waitFor();
    assert.match(await page.locator(".results .code-block code").first().textContent(), /^meta:/);
    const yamlDownload = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download result", exact: true }).click();
    assert.equal((await yamlDownload).suggestedFilename(), "acorn-formatted.yaml");
    for (const [label, source, heading, filename] of [["MD", formatMarkdown, "Formatted MARKDOWN", "acorn-formatted.md"], ["ZON", formatZon, "Formatted ZON", "acorn-formatted.zonf"]]) {
        await formatChoices.getByRole("button", { name: label, exact: true }).click();
        await page.locator("#content-editor").focus();
        await page.keyboard.press("ControlOrMeta+A");
        await page.keyboard.insertText(source);
        await waitForContent(page, source);
        await page.getByRole("button", { name: "Format", exact: true }).click();
        await page.getByRole("heading", { name: heading, exact: true }).waitFor();
        const formatted = await page.locator(".results .code-block code").first().textContent();
        assert.ok(formatted.length > 0);
        const download = page.waitForEvent("download");
        await page.getByRole("button", { name: "Download result", exact: true }).click();
        assert.equal((await download).suggestedFilename(), filename);
        assert.equal(normalizeNewlines(await readFile(await (await download).path(), "utf8")), normalizeNewlines(formatted));
    }
    const formatStandards = formatSettings.getByRole("group", { name: "Standard", exact: true });
    await formatStandards.getByRole("button", { name: "CFF", exact: true }).click();
    assert.equal(await formatChoices.getByRole("button", { name: "MD", exact: true }).count(), 0);
    assert.equal(await formatChoices.getByRole("button", { name: "CFF", exact: true }).getAttribute("aria-pressed"), "true");
    await page.locator("#content-editor").focus();
    await page.keyboard.press("ControlOrMeta+A");
    await page.keyboard.insertText(formatCff);
    await waitForContent(page, formatCff);
    await page.getByRole("button", { name: "Format", exact: true }).click();
    await page.getByRole("heading", { name: "Formatted CFF", exact: true }).waitFor();
    const cffResult = await page.locator(".results .code-block code").first().textContent();
    assert.match(cffResult, /cff-version: 1\.2\.0/);
    const cffDownload = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download result", exact: true }).click();
    assert.equal((await cffDownload).suggestedFilename(), "acorn-formatted.cff");
    assert.equal(normalizeNewlines(await readFile(await (await cffDownload).path(), "utf8")), normalizeNewlines(cffResult));
    await formatChoices.getByRole("button", { name: "YAML", exact: true }).click();
    await page.getByRole("button", { name: "Format", exact: true }).click();
    await page.getByRole("heading", { name: "Formatted YAML", exact: true }).waitFor();
    await formatStandards.getByRole("button", { name: "DCITE", exact: true }).click();
    assert.equal(await formatChoices.getByRole("button", { name: "CFF", exact: true }).count(), 0);
    assert.equal(await formatChoices.getByRole("button", { name: "MD", exact: true }).count(), 0);
    await formatChoices.getByRole("button", { name: "JSON", exact: true }).click();
    await page.locator("#content-editor").focus();
    await page.keyboard.press("ControlOrMeta+A");
    await page.keyboard.insertText(formatDatacite);
    await waitForContent(page, formatDatacite);
    await page.getByRole("button", { name: "Format", exact: true }).click();
    await page.getByRole("heading", { name: "Formatted JSON", exact: true }).waitFor();
    const dataciteResult = await page.locator(".results .code-block code").first().textContent();
    assert.equal(JSON.parse(dataciteResult).attributes.doi, JSON.parse(formatDatacite).attributes.doi);
    const dataciteDownload = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download result", exact: true }).click();
    assert.equal((await dataciteDownload).suggestedFilename(), "acorn-formatted.json");
    assert.equal(normalizeNewlines(await readFile(await (await dataciteDownload).path(), "utf8")), normalizeNewlines(dataciteResult));
    await replaceEditorContent(page, dataciteResult);
    await page.getByRole("button", { name: "Format", exact: true }).click();
    await page.getByText("Already formatted", { exact: true }).waitFor();
    await formatStandards.getByRole("button", { name: "INV", exact: true }).click();
    assert.equal(await formatChoices.getByRole("button", { name: "MD", exact: true }).count(), 0);
    await page.locator("#content-editor").focus();
    await page.keyboard.press("ControlOrMeta+A");
    await page.keyboard.insertText(formatInvenio);
    await waitForContent(page, formatInvenio);
    await page.getByRole("button", { name: "Format", exact: true }).click();
    await page.getByRole("heading", { name: "Formatted JSON", exact: true }).waitFor();
    const invenioResult = await page.locator(".results .code-block code").first().textContent();
    assert.equal(JSON.parse(invenioResult).id, JSON.parse(formatInvenio).id);
    const invenioDownload = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download result", exact: true }).click();
    assert.equal((await invenioDownload).suggestedFilename(), "acorn-formatted.json");
    assert.equal(normalizeNewlines(await readFile(await (await invenioDownload).path(), "utf8")), normalizeNewlines(invenioResult));
    await formatStandards.getByRole("button", { name: "DCMI", exact: true }).click();
    assert.equal(await formatChoices.getByRole("button", { name: "JSON-LD", exact: true }).count(), 1);
    assert.equal(await formatChoices.getByRole("button", { name: "RDF", exact: true }).count(), 1);
    assert.equal(await formatChoices.getByRole("button", { name: "TTL", exact: true }).count(), 1);
    assert.equal(await formatChoices.getByRole("button", { name: "MD", exact: true }).count(), 0);
    await page.locator("#content-editor").focus();
    await page.keyboard.press("ControlOrMeta+A");
    await page.keyboard.insertText(formatDublinCore);
    await waitForContent(page, formatDublinCore);
    await page.getByRole("button", { name: "Format", exact: true }).click();
    await page.getByRole("heading", { name: "Formatted JSON", exact: true }).waitFor();
    const dublinCoreResult = await page.locator(".results .code-block code").first().textContent();
    assert.equal(JSON.parse(dublinCoreResult).descriptions[0].subject.value, "https://example.org/work");
    const dublinCoreDownload = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download result", exact: true }).click();
    assert.equal((await dublinCoreDownload).suggestedFilename(), "acorn-formatted.json");
    assert.equal(normalizeNewlines(await readFile(await (await dublinCoreDownload).path(), "utf8")), normalizeNewlines(dublinCoreResult));
    let lastFormatOutput;
    for (const [label, source, heading, filename] of [
        ["JSON-LD", formatDublinCoreJsonLd, "Formatted JSON-LD", "acorn-formatted.jsonld"],
        ["RDF", formatDublinCoreRdfXml, "Formatted RDF-XML", "acorn-formatted.rdf"],
        ["TTL", formatDublinCoreTurtle, "Formatted TURTLE", "acorn-formatted.ttl"],
    ]) {
        await formatChoices.getByRole("button", { name: label, exact: true }).click();
        await page.locator("#content-editor").focus();
        await page.keyboard.press("ControlOrMeta+A");
        await page.keyboard.insertText(source);
        await waitForContent(page, source);
        await page.getByRole("button", { name: "Format", exact: true }).click();
        await page.getByRole("heading", { name: heading, exact: true }).waitFor();
        const formatted = await page.locator(".results .code-block code").first().textContent();
        lastFormatOutput = formatted;
        const download = page.waitForEvent("download");
        await page.getByRole("button", { name: "Download result", exact: true }).click();
        assert.equal((await download).suggestedFilename(), filename);
        assert.equal(normalizeNewlines(await readFile(await (await download).path(), "utf8")), normalizeNewlines(formatted));
    }
    await nav("Readability");
    await nav("Format metadata");
    assert.equal(await page.locator("#content").inputValue(), lastFormatOutput);
    // Returning remounts the tool, so Settings starts collapsed again while its selections persist.
    if (await formatSettings.getAttribute("open") === null) await formatSettings.locator(":scope > summary").click();
    assert.equal(await formatStandards.getByRole("button", { name: "DCMI", exact: true }).getAttribute("aria-pressed"), "true");
    assert.equal(await formatChoices.getByRole("button", { name: "TTL", exact: true }).getAttribute("aria-pressed"), "true");
    await page.setViewportSize({ width: 390, height: 844 });
    await noOverflow("Format metadata 390px");
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto(origin + prefix + "/format");
    await page.getByRole("heading", { name: "Format metadata", exact: true }).waitFor();
    checks.push("Format metadata handles CFF, DataCite, Dublin Core, Invenio and RAD standard selection, JSON/JSONC/JSON-LD/Markdown/RDF/XML/Turtle/YAML/ZON formatting, exact copy/download, idempotence, draft navigation, mobile layout and direct-route reload");
    await nav("Research Activity");
    await replaceEditorContent(page, '{"title":1}');
    await page.getByRole("button", { name: "Validate", exact: true }).click();
    await page.getByText(/Review needed ·/).waitFor();
    assert.ok(await page.locator(".diagnostics li").count() > 0);
    assert.equal(await page.locator("#content").inputValue(), '{"title":1}');
    await shot("validation-invalid");
    await nav("Readability");
    await openToolSettings(page);
    const scoreColors = new Map();
    for (const metric of ["fres", "ari"]) {
        for (const [expected, content] of [["pass", "The cat sat. The dog ran. We had fun."], ["review", "Interdisciplinary institutionalization of epistemological methodologies necessitates comprehensive contextualization, operationalization, and methodological reconceptualization of extraordinarily heterogeneous organizational infrastructures."]]) {
            await page.getByRole("group", { name: "Metric", exact: true }).getByRole("button", { name: metric.toUpperCase(), exact: true }).click();
            await replaceEditorContent(page, content);
            await page.getByRole("button", { name: "Analyze readability", exact: true }).click();
            await page.locator(`.readability-result[data-status="${expected}"]`).waitFor();
            await page.getByText("Raw result JSON", { exact: true }).click();
            const check = JSON.parse(await page.locator(".results .code-block code").textContent()).checks[0];
            assert.equal(check.success, metric === "fres" ? check.score >= check.threshold : check.score <= check.threshold);
            const colors = await page.locator(".readability-result").evaluate((node) => [getComputedStyle(node.querySelector(".score")).color, getComputedStyle(node.querySelector(".score-marker")).borderLeftColor]);
            assert.equal(colors[0], colors[1]);
            scoreColors.set(expected, colors[0]);
            await page.getByText("Raw result JSON", { exact: true }).click();
        }
    }
    assert.notEqual(scoreColors.get("pass"), scoreColors.get("review"));
    await shot("readability-threshold");
    checks.push("Readability colors score and marker for both threshold directions");
    const readableText = "The research team collected clear observations. They published the methods and shared the results with colleagues. Readers can inspect the data and repeat the analysis.";
    await replaceEditorContent(page, readableText);
    for (const [metric, title] of [["ARI", "Automated Readability Index"], ["CLI", "Coleman–Liau Index"], ["FKGL", "Flesch–Kincaid Grade Level"], ["FRES", "Flesch Reading Ease"], ["GFI", "Gunning Fog Index"], ["LIX", "LIX"], ["SMOG", "SMOG"]]) {
        await page.getByRole("group", { name: "Metric", exact: true }).getByRole("button", { name: metric, exact: true }).click();
        await page.getByRole("button", { name: "Analyze readability", exact: true }).click();
        await page.locator(".readability-result").getByRole("heading", { name: title, exact: true }).waitFor();
        await page.getByText("Raw result JSON", { exact: true }).click();
        const check = JSON.parse(await page.locator(".results .code-block code").textContent()).checks[0];
        assert.equal(check.metric, metric.toLowerCase());
        assert.ok(Number.isFinite(check.score));
        assert.equal(await page.locator(".readability-result .score").innerText(), check.score.toFixed(1));
        await page.getByText("Raw result JSON", { exact: true }).click();
    }
    assert.equal(await page.locator("#content").inputValue(), readableText);
    checks.push("Every readability metric presents the portable score and preserves source text");
    await nav("Compare");
    await openClosedDisclosure(page.locator(".tool-settings"), "Compare settings");
    await page.getByRole("group", { name: "Diff format" }).getByRole("button", { name: "Unified", exact: true }).click();
    await replaceEditorContent(page, "before\n"); await page.locator("#after-editor").fill("<script>literal</script>\n");
    await page.getByRole("button", { name: "Compare", exact: true }).click();
    const downloaded = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download result", exact: true }).click();
    const diff = await downloaded;
    assert.equal(diff.suggestedFilename(), "acorn-changes.diff");
    const diffText = await readFile(await diff.path(), "utf8");
    assert.match(diffText, /\+<script>literal<\/script>/);
    await page.getByRole("button", { name: "Copy diff", exact: true }).click();
    await page.waitForFunction(async (text) => await navigator.clipboard.readText() === text, diffText);
    await page.evaluate(async () => {
        const clipboard = navigator.clipboard;
        Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText: async () => { throw new Error("denied"); } } });
        await window.acornCopy("denied copy");
        Object.defineProperty(navigator, "clipboard", { configurable: true, value: clipboard });
    });
    await page.locator(".notifications .notification-text").getByText("Clipboard unavailable. Select and copy the code manually.", { exact: true }).waitFor();
    checks.push("Invalid metadata preserves input; unified export preserves literal bytes");
    await replaceEditorContent(page, '{"title":"Before"}');
    await page.locator("#after-editor").fill('{"title":"After"}');
    const diffFormats = page.getByRole("group", { name: "Diff format", exact: true });
    await diffFormats.getByRole("button", { name: "JSON Patch", exact: true }).click();
    assert.equal(await diffFormats.getByRole("button", { name: "JSON Patch", exact: true }).getAttribute("aria-pressed"), "true");
    assert.equal(await diffFormats.getByRole("button", { pressed: true }).count(), 1);
    await page.getByRole("button", { name: "Compare", exact: true }).click();
    await page.getByText("1 JSON Patch operations", { exact: true }).waitFor();
    await shot("diff-json-patch");
    await page.locator("#after-editor").fill('{"title":"Before"}');
    await page.getByRole("button", { name: "Compare", exact: true }).click();
    await page.getByText("Documents are equal", { exact: true }).waitFor();
    await page.getByText("0 JSON Patch operations", { exact: true }).waitFor();
    await replaceEditorContent(page, "{invalid");
    await page.getByRole("button", { name: "Compare", exact: true }).click();
    await page.locator(".operation-error").waitFor();
    assert.equal(await page.locator("#content").inputValue(), "{invalid");
    assert.equal(await page.locator("#after").inputValue(), '{"title":"Before"}');
    await replaceEditorContent(page, '{"title":"Before"}');
    await page.locator("#after-editor").fill('{"title":"After"}');
    await diffFormats.getByRole("button", { name: "Unified", exact: true }).click();
    assert.equal(await diffFormats.getByRole("button", { pressed: true }).count(), 1);
    assert.equal(await page.locator("#after").inputValue(), '{"title":"After"}');
    checks.push("Icon diff buttons switch formats exclusively and preserve both inputs");
    checks.push("JSON Patch distinguishes equal, changed, and invalid documents without clearing inputs");
    await nav("Settings");
    const themeSelectors = page.getByRole("group", { name: "Themes" });
    const acornTheme = themeSelectors.getByRole("group", { name: "ACORN theme" });
    assert.equal(await acornTheme.getByRole("group", { name: "ACORN color mode" }).getByRole("button").count(), 3);
    assert.equal(await acornTheme.locator(".theme-thumbnail").count(), 1);
    assert.equal(await themeSelectors.locator(".theme-selector-uswds .theme-thumbnail").count(), 1);
    assert.equal(await themeSelectors.locator(".theme-selector-uswds .theme-selector-note").innerText(), "Light only");
    const gridTheme = themeSelectors.getByRole("group", { name: "Grid theme" });
    const gridAccents = gridTheme.getByRole("group", { name: "Grid accent color" });
    assert.equal(await gridTheme.locator(".theme-selector-note").innerText(), "Dark only");
    assert.equal(await gridAccents.getByRole("button").count(), 5);
    await gridTheme.getByRole("button", { name: "Use Grid theme" }).click();
    assert.equal(await page.locator(".workspace").getAttribute("data-theme"), "grid");
    assert.equal(await gridTheme.getByRole("button", { name: "Use Grid theme" }).getAttribute("aria-pressed"), "true");
    await gridAccents.getByRole("button", { name: "Clu accent" }).click();
    assert.equal(await page.locator(".workspace").getAttribute("data-grid-accent"), "clu");
    assert.equal(await page.locator(".workspace").evaluate((node) => getComputedStyle(node).getPropertyValue("--grid-accent").trim()), "#ffb454");
    assert.equal(await page.evaluate(() => localStorage.getItem("acorn.v1.appearance.grid-accent")), "clu");
    assert.equal(await page.locator(".theme-static-grid").isVisible(), true);
    await page.locator('[data-theme-choice="light"]').click();
    assert.equal(await page.locator(".workspace").getAttribute("data-theme"), "light");
    await page.emulateMedia({ colorScheme: "dark" });
    assert.equal(await page.locator(".workspace").getAttribute("data-theme"), "light");
    await page.locator('[data-theme-choice="system"]').click();
    assert.equal(await page.locator(".workspace").getAttribute("data-theme"), "dark");
    await page.emulateMedia({ colorScheme: "light" });
    await page.waitForFunction(() => document.querySelector(".workspace").dataset.theme === "light");
    await page.locator("#release-settings > summary").click();
    await page.getByText(/App and bundled ACORN skill match/).waitFor();
    assert.ok(await page.locator(".theme-sun").isVisible());
    assert.equal(await page.locator(".theme-moon").isVisible(), false);
    assert.equal(await page.locator(".credit-line,.acronym-note").count(), 0);
    assert.equal(await page.evaluate(() => localStorage.getItem("acorn.workspace.v1")), null);
    const homeIcon = page.getByRole("link", { name: "Home", exact: true }).locator(".nav-icon");
    assert.equal(await homeIcon.count(), 1);
    assert.equal(await homeIcon.locator(".usa-icon").evaluate((node) => getComputedStyle(node).display), "none");
    await shot("settings-light");
    await page.locator('[data-theme-choice="uswds"]').click();
    assert.equal(await page.locator(".workspace").getAttribute("data-theme"), "uswds");
    assert.equal(await page.locator(".sidebar-brand .brand-icon-uswds").isVisible(), true);
    assert.equal(await page.locator(".sidebar-brand .brand-icon-light").isVisible(), false);
    assert.equal(await favicon.getAttribute("href"), await favicon.getAttribute("data-uswds-icon"));
    assert.ok((await page.request.get(new URL(await favicon.getAttribute("href"), page.url()).href)).ok(), "USWDS ACORN SVG favicon loads");
    assert.equal(await page.locator('[data-theme-choice="uswds"]').getAttribute("aria-pressed"), "true");
    assert.equal(await page.locator("#theme-toggle").isVisible(), false);
    assert.equal(await page.locator(".theme-static").isVisible(), true);
    assert.equal(await page.locator(".theme-static").innerText(), "USWDS");
    const uswdsLink = page.getByRole("link", { name: "USWDS", exact: true });
    assert.equal(await uswdsLink.innerText(), "USWDS");
    assert.equal(await uswdsLink.getAttribute("href"), "https://designsystem.digital.gov/");
    assert.equal(await uswdsLink.getAttribute("target"), "_blank");
    assert.equal(await uswdsLink.getAttribute("rel"), "noopener noreferrer");
    assert.equal(await page.locator(".theme-flag").evaluate((flag) => flag.closest("a")), null);
    assert.equal(await page.locator(".theme-flag").getAttribute("alt"), "");
    const themeFlag = await page.locator(".theme-flag").getAttribute("src");
    assert.ok((await page.request.get(new URL(themeFlag, page.url()).href)).ok(), "bundled USWDS flag loads beside the theme name");
    assert.equal(await homeIcon.locator(".legacy-icon").evaluate((node) => getComputedStyle(node).display), "none");
    assert.equal(await homeIcon.locator(".usa-icon").evaluate((node) => getComputedStyle(node).display), "inline");
    const homeSprite = await homeIcon.locator("use").getAttribute("href");
    assert.match(homeSprite, /#home$/);
    assert.ok((await page.request.get(new URL(homeSprite.split("#")[0], page.url()).href)).ok(), "bundled USWDS icon sprite loads");
    const planningIcon = page.locator("#workspace-navigation").getByRole("link", { name: "Planning", exact: true }).locator(".usa-icon use");
    await planningIcon.waitFor({ state: "visible" });
    assert.match(await planningIcon.getAttribute("href"), /#topic$/);
    await page.evaluate(() => window.acornChrome.notifications.dismiss());
    await page.locator(".notifications button").evaluateAll((buttons) => buttons.forEach((button) => button.click()));
    await nav("Home");
    assert.equal(await page.locator(".banner-mark #flag").count(), 0);
    for (const part of ["acorn", "leaf"]) assert.ok((await page.request.get(new URL(await page.locator(`.banner-mark #${part}`).getAttribute("href"), page.url()).href)).ok(), `USWDS banner ${part} loads`);
    // The artwork may end right above the subtitle, but its lettering stays clear of it.
    const bannerClears = () => page.evaluate(() => {
        const subtitle = document.querySelector(".home-subtitle").getBoundingClientRect().top;
        const bottom = (selector) => Math.max(...Array.from(document.querySelectorAll(selector), (part) => part.getBoundingClientRect().bottom));
        return subtitle >= bottom(".banner-mark") && subtitle - bottom(".banner-mark .banner-text") >= 4;
    });
    assert.ok(await bannerClears(), "USWDS Home banner does not overlap its subtitle at desktop width");
    await shot("home-uswds");
    await page.setViewportSize({ width: 390, height: 667 });
    assert.ok(await bannerClears(), "USWDS Home banner does not overlap its subtitle on a short phone");
    await shot("home-uswds-mobile");
    await page.setViewportSize({ width: 1440, height: 900 });
    await nav("Settings");
    await shot("settings-uswds");
    await page.setViewportSize({ width: 390, height: 844 });
    await noOverflow("USWDS Settings 390px");
    await page.locator('[data-theme-choice="system"]').focus();
    await page.keyboard.press("Tab");
    assert.equal(await page.locator('[data-theme-choice="uswds"]').evaluate((node) => document.activeElement === node), true);
    assert.equal(await page.locator('[data-theme-choice="uswds"]').evaluate((node) => getComputedStyle(node).outlineStyle), "solid");
    await shot("settings-uswds-mobile");
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.evaluate(() => { document.documentElement.style.zoom = "2"; });
    await noOverflow("USWDS Settings 200%");
    await page.evaluate(() => { document.documentElement.style.zoom = ""; });
    for (const [route, name] of [["Home", "home"], ["Portfolio", "portfolio"], ["Review", "review"], ["Compare", "diff"], ["Geospatial", "geospatial"]]) {
        await nav(route);
        if (name === "diff") {
            const example = page.locator(".input-heading .sample-action").first();
            assert.equal(await example.evaluate((button) => getComputedStyle(button).backgroundColor), "rgba(0, 0, 0, 0)");
            assert.equal(await example.evaluate((button) => getComputedStyle(button).borderColor), "rgb(173, 173, 173)");
            await example.hover();
            await page.waitForFunction(() => getComputedStyle(document.querySelector(".input-heading .sample-action")).backgroundColor === "rgb(230, 230, 230)");
        }
        if (name === "geospatial") {
            await page.locator("#geospatial-map canvas").waitFor({ timeout: 60000 });
            assert.equal(await page.getByText("Map unavailable. Organization data remains available in the table.").count(), 0);
        }
        await shot(`${name}-uswds`);
    }
    await nav("Settings");
    await page.emulateMedia({ colorScheme: "dark" });
    assert.equal(await page.locator(".workspace").getAttribute("data-theme"), "uswds");
    await page.reload();
    await page.locator(".workspace[data-theme=uswds]").waitFor();
    assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), "uswds");
    assert.equal(await page.locator("#theme-toggle").isVisible(), false);
    assert.equal(await page.locator(".theme-static").isVisible(), true);
    await page.locator("#appearance-settings[open]").waitFor();
    await page.locator('[data-theme-choice="dark"]').click();
    assert.equal(await page.locator(".workspace").getAttribute("data-theme"), "dark");
    assert.equal(await page.locator("#theme-toggle").isVisible(), true);
    assert.equal(await page.locator(".theme-static").isVisible(), false);
    await page.locator('[data-theme-choice="light"]').click();
    await page.emulateMedia({ colorScheme: "light" });
    await page.goto(`${origin}${prefix}/settings?theme=uswds`);
    await page.locator(".workspace[data-theme=uswds]").waitFor();
    assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), "uswds");
    assert.equal(await page.locator("#theme-toggle").isVisible(), false);
    assert.equal(await page.locator(".theme-static").isVisible(), true);
    assert.equal(await page.evaluate(() => localStorage.getItem("acorn.v1.appearance.theme")), "light");
    await page.goto(`${origin}${prefix}/settings`);
    await page.locator(".workspace[data-theme=light]").waitFor();
    assert.equal(await page.locator("#theme-toggle").isVisible(), true);
    assert.equal(await page.locator(".theme-static").isVisible(), false);
    checks.push("USWDS persists before paint, shows a flag label instead of the light/dark toggle, and uses a solid blue example action");
    checks.push("Explicit and system themes, live preference changes, session metrics and matching skill");
    await nav("Skills");
    const install = page.getByRole("tabpanel").locator(".skill-install");
    await install.waitFor();
    assert.equal(await install.evaluate((details) => details.open), false, "Install and start starts closed");
    await install.locator(":scope > summary").click();
    await page.getByRole("button", { name: "Download skill folder", exact: true }).waitFor();
    const archiveEvent = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download skill folder", exact: true }).click();
    const archive = await archiveEvent;
    const archiveHash = createHash("sha256").update(await readFile(await archive.path())).digest("hex");
    assert.ok(await page.locator("main").textContent().then((text) => text.includes(archiveHash)));
    const bundledSkill = page.getByRole("tabpanel").getByText("Read bundled SKILL.md", { exact: true });
    await bundledSkill.click();
    await copyCodes();
    await bundledSkill.click();
    const filters = page.getByRole("group", { name: "Filter workflow examples" });
    const showsWorkflows = (count, reason) => page.waitForFunction((expected) => document.querySelectorAll("#acorn-workflows .workflow-example").length === expected, count).catch(() => assert.fail(reason));
    await filters.getByRole("button", { name: "Review3", exact: true }).click();
    await showsWorkflows(14, "toggling a category hides only its workflows");
    await filters.getByRole("button", { name: "All17", exact: true }).click();
    await showsWorkflows(17, "All shows every workflow when some are hidden");
    await filters.getByRole("button", { name: "All17", exact: true }).click();
    await showsWorkflows(0, "All hides every workflow when all are shown");
    await filters.getByRole("button", { name: "Review3", exact: true }).click();
    await showsWorkflows(3, "one category shows only its workflows");
    const workflow = page.getByRole("article", { name: "Review research text", exact: true });
    const menu = workflow.getByLabel("Actions for Review research text");
    await menu.click();
    await page.keyboard.press("Escape");
    assert.equal(await workflow.locator("details").getAttribute("open"), null);
    await menu.click();
    const promptDownload = page.waitForEvent("download");
    await workflow.getByRole("button", { name: "Download prompt" }).click();
    const promptFile = await promptDownload;
    assert.equal(await readFile(await promptFile.path(), "utf8"), await workflow.locator("code").textContent());
    await menu.click();
    await workflow.getByRole("link", { name: "Open related tool" }).click();
    await page.getByRole("heading", { name: "Review", exact: true }).waitFor();
    await page.getByRole("tablist", { name: "Review type" }).getByRole("tab", { name: "Readability", exact: true, selected: true }).waitFor();
    await nav("Skills");
    await page.locator("#acorn-workflows .workflow-example").last().waitFor();
    assert.equal(await page.locator("#acorn-workflows .workflow-example").count(), 17);
    // Each prompt's code block is as tall as its text, and the cards of a column follow each other without gaps.
    const fit = await page.locator("#acorn-workflows .card-column").evaluateAll((columns) => columns.map((column) => {
        const cards = [...column.children];
        const box = (node) => node.getBoundingClientRect();
        const spare = cards.map((card) => box(card.querySelector(".code-block")).height - box(card.querySelector(".code-block code")).height);
        const gaps = cards.slice(1).map((card, index) => Math.round(box(card).top - box(cards[index]).bottom));
        return { bottom: box(cards.at(-1)).bottom, gaps: [...new Set(gaps)], spare: Math.max(...spare) };
    }));
    assert.equal(fit.length, 2);
    for (const { gaps, spare } of fit) assert.ok(spare < 45 && gaps.length === 1 && gaps[0] === 16, JSON.stringify(fit));
    assert.ok(Math.abs(fit[0].bottom - fit[1].bottom) < 250, `Both columns end at about the same height: ${JSON.stringify(fit)}`);
    checks.push("Workflow categories toggle cards on and off; menus support Escape, prompt download and related tools");
    await shot("skill-light");
    await page.locator("#theme-toggle").click();
    await shot("skill-dark");
    await page.locator("#theme-toggle").click();
    checks.push("Skill archive bytes match the displayed manifest digest");
    await nav("Install"); await shot("install-light");
    assert.equal(await page.locator(".channel-row").count(), 5);
    await nav("Geospatial");
    await page.getByText(/ROR 2.15/).waitFor({ timeout: 60000 });
    await page.locator(".organization-table tbody tr").first().waitFor();
    await page.locator("#geospatial-map canvas").waitFor({ timeout: 60000 });
    const layerButton = page.locator(".map-layer-widget:not(.map-czml) > summary");
    const layerButtonBox = await layerButton.boundingBox();
    assert.ok(layerButtonBox && layerButtonBox.width <= 32 && layerButtonBox.height <= 36, "Layer selector matches the compact Cesium controls");
    const layerIconBox = await layerButton.locator("svg").boundingBox();
    assert.ok(layerIconBox && layerIconBox.width >= 23 && layerIconBox.height >= 23, "Layer icon matches the visual scale of the Cesium controls");
    assert.ok(layerIconBox && Math.abs(layerIconBox.x + layerIconBox.width / 2 - layerButtonBox.x - layerButtonBox.width / 2) <= 1 && Math.abs(layerIconBox.y + layerIconBox.height / 2 - layerButtonBox.y - layerButtonBox.height / 2) <= 1, "Layer icon is centered within its control");
    const homeButtonBox = await page.locator(".cesium-home-button").boundingBox();
    const perspectiveButtonBox = await page.locator(".cesium-sceneModePicker-wrapper > button").first().boundingBox();
    assert.ok(homeButtonBox && perspectiveButtonBox && layerButtonBox.height === homeButtonBox.height && layerButtonBox.height === perspectiveButtonBox.height, `Layers, Home and Perspective controls have equal rendered heights (${layerButtonBox.height}, ${homeButtonBox?.height}, ${perspectiveButtonBox?.height})`);
    assert.ok(homeButtonBox && homeButtonBox.x - (layerButtonBox.x + layerButtonBox.width) >= 6, "Layer selector is separated from the Home control");
    const controls = await page.locator("#geospatial-map").evaluate((map) => [".map-layer-widget:not(.map-czml) > summary", ".map-czml > summary", ".acorn-reset-view-button", ".cesium-sceneModePicker-wrapper > button", ".cesium-fullscreenButton", ".cesium-home-button"].map((selector) => { const box = map.querySelector(selector).getBoundingClientRect(); return { left: Math.round(box.left), right: Math.round(box.right), top: Math.round(box.top), bottom: Math.round(box.bottom) }; }));
    assert.ok(controls.every((box, index) => box.top === controls[0].top && box.bottom === controls[0].bottom && (index === 0 || box.left - controls[index - 1].right === controls[1].left - controls[0].right)), `Globe controls line up evenly with full screen left of a right-most Home: ${JSON.stringify(controls)}`);
    const czmlControl = page.getByLabel("Load CZML", { exact: true });
    const czmlBox = await czmlControl.boundingBox();
    assert.equal(czmlBox.height, layerButtonBox.height, "CZML matches the other icon controls");
    await czmlControl.click();
    const czmlPanel = page.locator(".map-czml-panel");
    const czmlPicker = czmlPanel.getByLabel("Choose CZML or GPX", { exact: true });
    const scene = JSON.parse(await readFile(new URL("../../../tests/fixtures/schema/czml/acorn/scene.czml", import.meta.url), "utf8"));
    const geometry = scene.map(({ billboard: _billboard, ...packet }) => packet);
    const rowsBeforeOverlay = await page.locator(".organization-table tbody tr").count();
    await czmlPicker.setInputFiles({ name: "scene.czml", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(geometry)) });
    await czmlPanel.getByRole("status").filter({ hasText: "scene.czml · 2 entities" }).waitFor();
    await czmlPanel.getByRole("button", { name: "Play", exact: true }).click();
    await czmlPanel.getByRole("button", { name: "Pause", exact: true }).click();
    await czmlPanel.getByLabel("Timeline", { exact: true }).press("End");
    assert.equal(await czmlPanel.getByLabel("Timeline", { exact: true }).inputValue(), "1000");
    await czmlPicker.setInputFiles({ name: "resources.czml", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(scene)) });
    await czmlPanel.getByRole("alert").filter({ hasText: "external resources are not supported" }).waitFor();
    assert.equal(await czmlPanel.getByRole("status").filter({ hasText: "scene.czml · 2 entities" }).count(), 1, "Rejected replacement preserves the existing overlay");
    await czmlPicker.setInputFiles({ name: "oversized.czml", mimeType: "application/json", buffer: Buffer.alloc(2 * 1024 * 1024 + 1, 32) });
    await czmlPanel.getByRole("alert").filter({ hasText: "at most 2 MiB" }).waitFor();
    await czmlPanel.getByRole("button", { name: "Clear overlay", exact: true }).click();
    assert.equal(await czmlPanel.getByRole("status").count(), 0);
    assert.equal(await page.locator(".organization-table tbody tr").count(), rowsBeforeOverlay, "Overlay changes preserve the project table");
    await page.waitForFunction(() => document.activeElement === document.querySelector('.map-czml input[type="file"]'));
    await page.keyboard.press("Escape");
    assert.equal(await czmlControl.evaluate(node => node === document.activeElement), true);
    checks.push("Local CZML loads geometry and playback, preserves an overlay after rejected replacements, and clears without changing project rows");
    assert.equal(await layerButton.getAttribute("aria-label"), "Map layers: Natural Earth II");
    await layerButton.click();
    await page.locator(".map-basemap [role=radio]").first().waitFor();
    assert.equal(await page.locator(".map-basemap [role=radio]").count(), 4, "Every basemap is directly discoverable");
    await shot("geospatial-layers");
    await page.getByRole("radio", { name: "Black Marble", exact: true }).click();
    assert.equal(await layerButton.getAttribute("aria-label"), "Map layers: Black Marble");
    await layerButton.click();
    const mapHeight = await page.locator("#geospatial-map").evaluate((node) => node.clientHeight);
    await page.locator(".cesium-fullscreenButton").click();
    await page.waitForFunction(() => document.fullscreenElement?.id === "geospatial-map");
    await page.waitForFunction(() => { const canvas = document.querySelector("#geospatial-map canvas"); const viewport = document.documentElement; return Math.abs(canvas.clientWidth - viewport.clientWidth) < 2 && Math.abs(canvas.clientHeight - viewport.clientHeight) < 2; }).catch(async (error) => {
        const observed = await page.evaluate(() => { const map = document.querySelector("#geospatial-map"); const canvas = map?.querySelector("canvas"); return { viewport: [document.documentElement.clientWidth, document.documentElement.clientHeight], screen: [screen.width, screen.height], map: [map?.clientWidth, map?.clientHeight], canvas: [canvas?.clientWidth, canvas?.clientHeight] }; });
        throw new Error(`Cesium fullscreen did not fill the viewport: ${JSON.stringify(observed)}`, { cause: error });
    });
    await shot("geospatial-fullscreen");
    await page.locator(".cesium-fullscreenButton").click();
    await page.waitForFunction(() => document.fullscreenElement === null);
    await page.waitForFunction((height) => document.querySelector("#geospatial-map").clientHeight === height, mapHeight);
    await page.waitForFunction(() => performance.getEntriesByType("resource").some((entry) => /BlackMarble\/.+\.png/.test(entry.name)));
    await page.locator(".organization-table tbody button").first().click();
    await drawer.getByRole("heading", { name: "Activities referencing this organization", exact: true }).waitFor();
    await drawer.screenshot({ path: resolve(output, "drawer-organization.png") });
    await drawer.locator(".details-related").first().click();
    await drawer.getByRole("button", { name: "Open in Review", exact: true }).waitFor();
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    await page.getByTitle("Center on ORNL", { exact: true }).click();
    await page.waitForTimeout(2000);
    checks.push("Organization rows open the shared drawer with related activities; the map Home control centers on ORNL");
    assert.ok(tiles.size > 0, "Local NASA Black Marble tiles loaded");
    await shot("geospatial-light");
    checks.push("Pinned local ROR table and WebGL globe render");
    checks.push("Layer selector matches the compact Cesium toolbar controls and exposes an accessible label");
    checks.push("Cesium fullscreen resizes and restores the map; Home centers on ORNL");
    await nav("Settings");
    await openClosedDisclosure(page.locator("#browser-storage"), "Browser storage");
    await page.getByRole("button", { name: "Delete all data", exact: true }).click();
    await nav("Discover identifiers");
    await replaceEditorContent(page, "ROR: https://ror.org/01qz5mb56 DOI: 10.5281/zenodo.10000001");
    await page.getByRole("button", { name: "Discover identifiers", exact: true }).click();
    const rorRow = page.locator(".identifier-row").filter({ has: page.locator('[data-pid="ror"]') });
    for (const name of ["Copy identifier", "Inspect identifier", "View on map"]) {
        const action = rorRow.getByRole("button", { name, exact: true });
        assert.equal((await action.textContent()).trim(), "", `${name} uses an icon without visible text`);
        assert.ok((await action.boundingBox()).width <= 32, `${name} fits the compact action row`);
    }
    await page.getByRole("button", { name: "View on map", exact: true }).waitFor();
    assert.equal(await page.getByRole("button", { name: "View on map", exact: true }).count(), 1);
    await rorRow.getByRole("button", { name: "View on map", exact: true }).click();
    await page.locator(".map-focus").getByText("Oak Ridge National Laboratory", { exact: true }).waitFor({ timeout: 60000 });
    await page.locator("#geospatial-map canvas").waitFor({ timeout: 60000 });
    assert.equal(await page.locator(".organization-table tbody tr").count(), 1);
    assert.equal(await page.locator(".organization-table tbody tr td").last().innerText(), "0");
    assert.equal(await page.getByRole("heading", { name: "No validated activities", exact: true }).count(), 0);
    await page.locator(".map-focus").getByRole("button", { name: "Inspect", exact: true }).click();
    await drawer.getByRole("heading", { name: "Oak Ridge National Laboratory", exact: true }).waitFor();
    await drawer.getByRole("tab", { name: "Source", exact: true }).click();
    const mappedRor = JSON.parse(await drawer.locator("#drawer-source").inputValue());
    assert.equal(mappedRor.id, "https://ror.org/01qz5mb56");
    assert.equal(mappedRor.references, 0);
    assert.deepEqual(mappedRor.activities, []);
    assert.ok(Number.isFinite(mappedRor.location.latitude));
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    await page.waitForTimeout(1500);
    const pinCanvas = page.locator("#geospatial-map canvas");
    const pinBox = await pinCanvas.boundingBox();
    await pinCanvas.click({ position: { x: pinBox.width / 2, y: pinBox.height / 2 } });
    await drawer.getByRole("heading", { name: "Oak Ridge National Laboratory", exact: true }).waitFor();
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    await shot("ror-map-pin");
    await nav("Inspect identifier");
    await replaceEditorContent(page, "01qz5mb56");
    await page.getByRole("button", { name: "Inspect identifier", exact: true }).click();
    await page.getByRole("button", { name: "View on map", exact: true }).click();
    await page.locator(".map-focus").getByText("Oak Ridge National Laboratory", { exact: true }).waitFor();
    assert.equal(await page.locator(".organization-table tbody tr").count(), 1);
    const localRors = JSON.parse(await readFile(new URL("../assets/geospatial/ror-shards/01q.json", import.meta.url), "utf8"));
    const locationless = Object.entries(localRors).find(([id]) => id !== "https://ror.org/01qz5mb56");
    assert.ok(locationless);
    const mapFixture = {
        "https://ror.org/01qz5mb56": localRors["https://ror.org/01qz5mb56"],
        [locationless[0]]: { ...locationless[1], locations: [] }
    };
    await page.route("**/ror-shards/01q.json", route => route.fulfill({ json: mapFixture }));
    await page.reload();
    await nav("Inspect identifier");
    await replaceEditorContent(page, locationless[0]);
    await page.getByRole("button", { name: "Inspect identifier", exact: true }).click();
    await page.getByRole("button", { name: "View on map", exact: true }).click();
    await page.locator(".map-focus").getByText(/no usable coordinates/).waitFor();
    assert.equal(await page.locator(".organization-table tbody tr").count(), 1);
    const unresolved = Object.keys(localRors).find(id => !mapFixture[id]);
    await nav("Inspect identifier");
    await replaceEditorContent(page, unresolved);
    await page.getByRole("button", { name: "Inspect identifier", exact: true }).click();
    await page.getByRole("button", { name: "View on map", exact: true }).click();
    await page.locator(".map-focus").getByText(/not in the local index/).waitFor();
    assert.equal(await page.locator(".organization-table tbody tr").count(), 2);
    await page.unroute("**/ror-shards/01q.json");
    await page.getByRole("button", { name: "Clear added locations", exact: true }).click();
    await page.getByRole("heading", { name: "No validated activities", exact: true }).waitFor();
    assert.equal(await page.locator(".organization-table tbody tr").count(), 0);
    await nav("Inspect identifier");
    await replaceEditorContent(page, "https://ror.org/01qz5mb56xxx");
    await page.getByRole("button", { name: "Inspect identifier", exact: true }).click();
    assert.equal(await page.getByRole("button", { name: "View on map", exact: true }).count(), 0);
    checks.push("ROR discovery and inspection map standalone organizations, focus selectable Cesium entities, deduplicate pins, and explain missing coordinates without changing RAD");

    await nav("Home");
    fileContent = validActivity;
    await page.getByRole("button", { name: "Open file or folder", exact: false }).click();
    await page.getByRole("button", { name: "URL", exact: true }).click();
    await page.locator(".home-source-tray").screenshot({ path: resolve(output, "home-source-tray.png") });
    await page.getByRole("button", { name: "Close content loader", exact: true }).click();
    await page.locator(".home-source-tray").waitFor({ state: "hidden" });
    assert.equal(await page.locator("#home-source-trigger").evaluate(node => node === document.activeElement), true);
    await page.getByRole("button", { name: "Open file or folder", exact: false }).click();
    await page.getByRole("button", { name: "URL", exact: true }).click();
    await page.getByLabel("File URL", { exact: true }).fill("https://github.com/acorn-test/files/blob/main/activity.json");
    await page.getByRole("button", { name: "Load URL", exact: true }).click();
    await page.getByRole("status").filter({ hasText: "1 files loaded; 0 entries skipped" }).waitFor();
    await page.locator(".home-source-tray").waitFor({ state: "hidden" });
    await page.waitForFunction(() => document.activeElement === document.getElementById("home-source-trigger"));
    assert.match(await page.locator(".loaded-tree > summary").textContent(), /1 loaded files/);
    checks.push("Home loads GitHub file URLs into the workspace; the original nine tools load direct file URLs");
    await page.getByRole("button", { name: "Open file or folder", exact: false }).click();
    const pickerEvent = page.waitForEvent("filechooser");
    await page.getByRole("button", { name: "Files", exact: true }).click();
    const picker = await pickerEvent;
    // Portfolio lists only index files.
    await picker.setFiles([{ name: "index.json", mimeType: "application/json", buffer: Buffer.from(validActivity) }]);
    await page.locator(".load-status").getByText(/1 files loaded/).waitFor();
    await page.locator(".loaded-tree > summary").click();
    await openDateFolder(page);
    await page.locator(".loaded-tree .file-leaf").first().click();
    await drawer.getByRole("tab", { name: "Checks", exact: true }).click();
    assert.ok(await drawer.locator(".diagnostic").count() > 0, "Local picker validation is visible in file details");
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    assert.ok(page.url().endsWith("/"));
    checks.push("Loaded file inspection preserves the page and shows automatic local-picker validation");
    await page.locator(".load-status").getByText(/1 files loaded/).waitFor();
    await page.locator(".sidebar-session").getByText("1 activity · 1 file", { exact: true }).waitFor();
    await nav("Portfolio");
    await page.locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)").first().waitFor();
    assert.equal(await page.getByRole("button", { name: "Validate", exact: true }).isDisabled(), true, "Loading a file validates it, so Validate has nothing to do");
    assert.equal(await page.locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)").count(), 1);
    await page.locator(".sidebar-session").getByText("1 activity · 1 file", { exact: true }).waitFor();
    checks.push("User-mediated file picker, bounded reader and Portfolio revalidation");
    await nav("Home");
    await mkdir(resolve(temporary, "folder/nested"), { recursive: true });
    await writeFile(resolve(temporary, "folder/nested/activity.json"), await readFile("crates/acorn-web/assets/examples/publications.json"));
    await writeFile(resolve(temporary, "folder/readme.txt"), "Local folder text");
    await writeFile(resolve(temporary, "folder/ignored.bin"), "unsupported");
    const choose = async (kind, files) => {
        await page.getByRole("button", { name: "Open file or folder", exact: false }).click();
        const event = page.waitForEvent("filechooser");
        await page.getByRole("button", { name: kind, exact: true }).click();
        await (await event).setFiles(files);
    };
    await choose("Folder", resolve(temporary, "folder"));
    await page.locator(".load-status").getByText(/2 files loaded; 1 entries skipped/).waitFor();
    await page.locator(".loaded-tree > summary").click();
    await page.locator(".loaded-tree summary").filter({ hasText: /^\s*folder\s*$/ }).click();
    await page.getByRole("button", { name: "readme.txt", exact: true }).click();
    await drawer.getByRole("tab", { name: "Source", exact: true }).click();
    assert.equal(await drawer.locator("#drawer-source").inputValue(), "Local folder text");
    assert.match(await page.locator(".sidebar-session").getAttribute("title"), /Selected: folder\/readme\.txt/);
    await drawer.getByRole("button", { name: "Open in Review", exact: true }).click();
    await drawer.waitFor({ state: "hidden" });
    assert.match(await page.locator(".sidebar-session").getAttribute("title"), /Selected: folder\/readme\.txt/);
    assert.equal(await page.locator("#content").inputValue(), "Local folder text");
    const pageGutters = (selector) => page.locator(selector).evaluate((element) => {
        const { left, right } = element.getBoundingClientRect();
        return [left, right];
    });
    const reviewGutters = await pageGutters(".review-page");
    await nav("Planning");
    await page.getByRole("tab", { name: "Overview", exact: true, selected: true }).waitFor();
    assert.deepEqual(await pageGutters(".planning-page"), reviewGutters, "Planning aligns with both edges of Review");
    const emptyPlanning = page.locator(".planning-page .page-empty");
    for (const tab of ["Phase Tracker", "Graph", "Overview"]) {
        await page.getByRole("tab", { name: tab, exact: true }).click();
        await page.getByRole("tab", { name: tab, exact: true, selected: true }).waitFor();
        await emptyPlanning.locator(":scope > .nav-icon").waitFor();
        await emptyPlanning.getByRole("heading", { name: "No planning wiki loaded", exact: true }).waitFor();
        assert.equal(await emptyPlanning.evaluate((card) => getComputedStyle(card).textAlign), "center");
        await emptyPlanning.getByRole("link", { name: "Home", exact: true }).waitFor();
        assert.equal(await emptyPlanning.getByRole("button").count(), 0, "Planning offers no separate sample loader");
    }
    await nav("Home");
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.waitForURL(/\/portfolio/);
    await nav("Planning");
    await page.getByRole("tab", { name: "Overview", exact: true }).click();
    await page.locator(".planning-top").first().waitFor();
    assert.equal(await page.locator(".planning-top").count(), 6, "Top three plans for the bucket wiki and the standalone wiki");
    const sampleModes = await page.locator(".planning-modes").textContent();
    assert.match(sampleModes, /Project with planning wiki/);
    assert.match(sampleModes, /Standalone planning wiki/);
    await page.locator(".planning-plans li").filter({ hasText: "Lunar observation ledger" }).waitFor();
    await page.locator(".planning-plans li").filter({ hasText: "Field notebook sync" }).waitFor();
    checks.push("Home sample loads the bucket's project wiki and a standalone planning wiki; Planning has no separate sample loader");
    await mkdir(resolve(temporary, "planning/project/.wiki/_assets"), { recursive: true });
    await mkdir(resolve(temporary, "planning/project/data"), { recursive: true });
    await mkdir(resolve(temporary, "planning/project/.wiki-backup"), { recursive: true });
    await writeFile(resolve(temporary, "planning/project/.wiki/plan.md"), "---\ntype: Plan\ntitle: Smoke plan\n---\n# Goal\n");
    await writeFile(resolve(temporary, "planning/project/.wiki/_assets/brief.pdf"), "%PDF-1.4\n%%EOF\n");
    await writeFile(resolve(temporary, "planning/project/.wiki/_assets/flow.pikchr"), 'box "Plan"');
    await writeFile(resolve(temporary, "planning/project/.wiki-backup/brief.pdf"), "%PDF-1.4\n%%EOF\n");
    await writeFile(resolve(temporary, "planning/project/data/index.json"), "{}");
    await nav("Home");
    await choose("Folder", resolve(temporary, "planning"));
    await page.locator(".load-status").getByText(/4 files loaded; 1 entries skipped/).waitFor();
    await page.locator(".loaded-tree > summary").click();
    assert.match(await page.locator(".planning-sources").textContent(), /1 planning wiki · 1 project with planning wiki/);
    await page.locator(".loaded-tree summary").filter({ hasText: /^\s*planning\s*$/ }).click();
    const project = page.locator(".loaded-tree details[data-source-mode=project-with-wiki] > summary");
    assert.match(await project.textContent(), /project\s*Project with planning wiki/);
    await project.click();
    const wiki = page.locator(".loaded-tree details.wiki-folder > summary");
    assert.equal(await wiki.count(), 1);
    assert.match(await wiki.textContent(), /\.wiki\s*Planning wiki/);
    await wiki.click();
    await page.locator(".loaded-tree summary").filter({ hasText: /^\s*_assets\s*$/ }).click();
    await page.getByRole("button", { name: "flow.pikchr", exact: true }).waitFor();
    assert.equal(await page.getByRole("button", { name: "brief.pdf", exact: true }).isDisabled(), true);
    await nav("Planning");
    // A plan without phases is listed with the Epics, whose group starts closed.
    await openClosedDisclosure(page.locator(".planning-epic-group"), "Epics");
    const smokePlan = page.locator(".planning-plans li").filter({ hasText: "Smoke plan" });
    await smokePlan.waitFor();
    assert.match(await smokePlan.textContent(), /Project with planning wiki/);
    await smokePlan.getByRole("button").first().click();
    await drawer.locator("#details-title").getByText("Smoke plan", { exact: true }).waitFor();
    assert.match(page.url(), /\/planning\?ptab=overview&pplan=/);
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    checks.push("Planning Overview lists a loaded project wiki with its source mode and opens the selected plan's drawer");
    await context.setOffline(true);
    await nav("Home");
    await choose("Folder", resolve("tests/fixtures/planning/project-with-wiki"));
    await page.locator(".load-status").getByText(/files loaded/).waitFor();
    await nav("Planning");
    const planRow = (title) => page.locator(".planning-plans li").filter({ hasText: title }).getByRole("button").first();
    const drawerTitle = (title) => drawer.locator("#details-title").getByText(title, { exact: true }).waitFor();
    await planRow("Beta folder plan").waitFor();
    await context.setOffline(false);
    await openClosedDisclosure(page.locator(".planning-epic-group"), "Epics");
    await planRow("Sample Epic").click();
    await drawerTitle("Sample Epic");
    await drawer.getByRole("tab", { name: "Plan", exact: true, selected: true }).waitFor();
    await drawer.locator(".plan-markdown").getByRole("button", { name: "Alpha plan", exact: true }).click();
    await drawerTitle("Alpha plan");
    await drawer.locator(".plan-markdown").getByRole("button", { name: "Beta folder plan", exact: true }).click();
    await drawerTitle("Beta folder plan");
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    assert.equal(await planRow("Sample Epic").evaluate((node) => node === document.activeElement), true, "Escape returns focus to the opening row");
    await planRow("Beta folder plan").click();
    await drawerTitle("Beta folder plan");
    const betaLink = page.url();
    assert.match(betaLink, /\/planning\?ptab=overview&pplan=/);
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    await page.goto(betaLink);
    await drawerTitle("Beta folder plan");
    await drawer.getByRole("button", { name: /^Jump to phase BET-02:/ }).click();
    await page.waitForFunction(() => document.activeElement?.id?.startsWith("plan-anchor-bet-02"));
    await drawer.getByRole("button", { name: "notes", exact: true }).click();
    await drawer.locator(".plan-markdown h3").getByText("Context", { exact: true }).waitFor();
    assert.match(await drawer.locator(".plan-detail-document-select select").inputValue(), /notes\.md$/);
    await drawer.getByRole("tab", { name: "Source", exact: true }).click();
    await page.waitForFunction(() => document.querySelector("#plan-source")?.value.includes("Adjacent Markdown document"));
    await drawer.getByRole("tab", { name: "Plan", exact: true }).click();
    await drawer.locator(".plan-detail-document-select select").selectOption({ index: 0 });
    await drawer.locator(".plan-markdown").getByRole("img", { name: "flow" }).waitFor();
    const assets = drawer.locator(".plan-detail-assets");
    assert.match(await assets.locator("img.plan-detail-image").getAttribute("src"), /^data:image\/svg\+xml/);
    await assets.locator('.plan-detail-pikchr[data-pikchr-state="ready"]').getByRole("img", { name: /diagram\.pikchr$/ }).first().waitFor();
    assert.match(await assets.locator("pre").textContent(), /box "Inputs"; arrow; box "Outputs"/);
    assert.equal(await assets.getByRole("button", { name: /^Download / }).count(), 3, "Every asset can be downloaded");
    const showPdf = assets.getByRole("button", { name: "Show PDF", exact: true });
    await showPdf.click();
    await assets.locator("object.plan-detail-pdf[type='application/pdf']").waitFor();
    assert.equal(await assets.getByRole("button", { name: "Hide PDF", exact: true }).getAttribute("aria-expanded"), "true");
    await assets.getByRole("button", { name: "Hide PDF", exact: true }).click();
    assert.equal(await assets.locator("object.plan-detail-pdf").count(), 0);
    const pdfDownload = page.waitForEvent("download");
    await assets.getByRole("button", { name: "Download brief.pdf", exact: true }).click();
    assert.equal((await pdfDownload).suggestedFilename(), "brief.pdf");
    await shot("plan-detail-dark");
    await page.emulateMedia({ forcedColors: "active" });
    await page.setViewportSize({ width: 375, height: 812 });
    await settled(page);
    assert.ok(await drawer.evaluate((node) => node.scrollWidth <= node.clientWidth + 1), "Plan drawer fits 375px in forced colors");
    await shot("plan-detail-forced-colors-375");
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.emulateMedia({ forcedColors: "none" });
    await page.evaluate(() => { document.documentElement.style.zoom = "2"; });
    await settled(page);
    assert.ok(await drawer.evaluate((node) => node.scrollWidth <= node.clientWidth + 1), "Plan drawer reflows at 200% zoom");
    await shot("plan-detail-200-percent");
    await page.evaluate(() => { document.documentElement.style.zoom = ""; });
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    checks.push("Offline fixture wiki: plan drawer from Overview and deep link, plan and phase links, adjacent document, source tab, SVG/Pikchr/PDF assets, Escape focus, forced colors at 375px and 200% zoom");
    await nav("Home");
    const loadedFiles = page.locator(".loaded-tree > summary").getByText(/\d+ loaded files/);
    const loadedBefore = await loadedFiles.textContent();
    await choose("Files", [
        { name: "large.txt", mimeType: "text/plain", buffer: Buffer.alloc(16 * 1024 * 1024 + 1) },
        { name: "invalid.txt", mimeType: "text/plain", buffer: Buffer.from([0xff]) },
    ]);
    await page.locator(".load-status").getByText(/No files loaded; 2 entries skipped/).waitFor({ timeout: 60000 });
    assert.equal(await loadedFiles.textContent(), loadedBefore, "Rejected files leave the loaded ones alone");
    await choose("Files", []);
    assert.equal(await loadedFiles.textContent(), loadedBefore, "Choosing no files leaves the loaded ones alone");
    await page.locator("[data-workspace-drop]").evaluate((node) => {
        const transfer = new DataTransfer();
        transfer.items.add(new File(["Dropped local text"], "dropped.txt", { type: "text/plain" }));
        node.dispatchEvent(new DragEvent("drop", { bubbles: true, cancelable: true, dataTransfer: transfer }));
    });
    await page.locator(".load-status").getByText(/1 files loaded; 0 entries skipped/).waitFor();
    checks.push("Nested folder picker, skipped extension, leaf selection, rejected UTF-8/size, cancellation and file drop");
    await nav("Home");
    await page.getByRole("button", { name: "Take a tour" }).click();
    await page.locator(".driver-popover").waitFor();
    await page.keyboard.press("Escape");
    await page.locator(".driver-popover").waitFor({ state: "hidden" });
    await page.evaluate(() => { document.documentElement.style.zoom = "2"; });
    for (const name of ["Home", "Portfolio", "Settings", "About"]) { await nav(name); await noOverflow(`${name} 200%`); }
    await shot("about-200-percent");
    await page.evaluate(() => { document.documentElement.style.zoom = ""; });
    checks.push("Light tour and 200% CSS zoom reflow");
    for (const viewport of [{ width: 390, height: 844 }, { width: 844, height: 390 }]) {
        await page.setViewportSize(viewport);
        for (const name of ["Home", "Portfolio", "Research Activity", "Compare", "Readability", "Geospatial", "Skills", "Install", "Settings", "About"]) {
            await nav(name); await noOverflow(`${name} ${viewport.width}x${viewport.height}`);
        }
        await shot(`about-${viewport.width}`);
        await page.locator("#nav-toggle").click();
        assert.equal(await page.locator("main").evaluate((node) => node.inert), true);
        await page.setViewportSize({ width: 1440, height: 900 });
        await page.waitForFunction(() => !document.querySelector("main").inert);
        assert.equal(await page.locator("#nav-toggle").getAttribute("aria-expanded"), "false");
    }
    checks.push("Portrait and landscape routes avoid horizontal overflow; desktop resize clears drawer inertness");
    await nav("Settings");
    await page.locator("#browser-storage[open]").waitFor();
    await page.getByRole("button", { name: "Delete all data", exact: true }).click();
    await nav("Graph");
    const emptyPage = page.locator("main .page-empty");
    await emptyPage.getByRole("heading", { name: "No validated research activities loaded" }).waitFor();
    await emptyPage.getByRole("link", { name: /Open Portfolio/ }).click();
    await emptyPage.getByRole("heading", { name: "No research activities loaded" }).waitFor();
    await page.locator(".sidebar-session").getByText("0 activities · 0 files", { exact: true }).waitFor();
    checks.push("Deleting app data removes loaded files and validated records");
    await emptyPage.getByRole("link", { name: /Open Home/ }).click();
    await page.locator(".banner-mark").waitFor({ state: "visible" });
    assert.deepEqual(
        await page.locator(".banner-mark .banner-text").evaluateAll((paths) => paths.map((path) => getComputedStyle(path).fill)),
        Array(4).fill("rgb(38, 38, 38)"),
        "Light Home banner letters use the light ink",
    );
    assert.equal(await page.locator(".banner-mark #flag").count(), 0);
    await shot("home-light");
    const sha = "a".repeat(40);
    const remoteContent = await readFile("crates/acorn-web/assets/examples/publications.json", "utf8");
    let pendingRemote;
    const observedRemote = [];
    const observedHeaders = [];
    const observedGraphql = [];
    // GitLab discovery and batched downloads both POST to /api/graphql; the query text selects the response shape.
    const gitlabGraphql = ({ query, variables }) => query.includes("tree(")
        ? { data: { project: { id: "gid://gitlab/Project/42", repository: { rootRef: "main", commit: { sha }, tree: { blobs: { pageInfo: { hasNextPage: false, endCursor: null }, nodes: [{ path: "index.json", mode: "100644", type: "blob" }] } } } } } }
        : { data: { project: { repository: { text: { nodes: variables.text.map((path) => ({ path, rawSize: String(Buffer.byteLength(remoteContent)), rawTextBlob: remoteContent })) }, images: { nodes: [] } } } } };
    await page.route((url) => mockedRemote(url.href), async (route) => {
        const url = route.request().url(); observedRemote.push(url);
        observedHeaders.push({ url, method: route.request().method(), headers: route.request().headers() });
        const cors = { "Access-Control-Allow-Origin": origin, "Access-Control-Allow-Headers": "authorization,accept,content-type", "Access-Control-Allow-Methods": "GET,POST,OPTIONS" };
        if (route.request().method() === "OPTIONS") { await route.fulfill({ status: 204, headers: cors }); return; }
        if (url.endsWith("/api/graphql")) {
            const request = { body: route.request().postData() || "", payload: route.request().postDataJSON() };
            observedGraphql.push(request);
            await route.fulfill({ status: 200, contentType: "application/json", headers: cors, body: JSON.stringify(gitlabGraphql(request.payload)) });
            return;
        }
        if (url.includes("/commits/pending")) { pendingRemote = route; return; }
        const body = url.endsWith("/bucket") || url.endsWith("%2Fbucket") ? { default_branch: "main" }
            : url.includes("/commits/") ? { sha, id: sha }
            : url.includes("/git/trees/") ? { tree: [{ type: "blob", path: "index.json", sha: createHash("sha1").update(`blob ${Buffer.byteLength(remoteContent)}\0`).update(remoteContent).digest("hex"), size: remoteContent.length }] }
            : url.includes("/git/blobs/") ? { encoding: "base64", content: Buffer.from(remoteContent).toString("base64") }
            : url.includes("/repository/tree?") ? [{ type: "blob", path: "index.json" }]
            : remoteContent;
        await route.fulfill({ status: 200, contentType: "application/json", headers: cors, body: typeof body === "string" ? body : JSON.stringify(body) });
    });
    await openClosedDisclosure(page.locator(".remote-entry"), "Remote entry");
    await openClosedDisclosure(page.locator(".repository-options"), "Repository options");
    await openClosedDisclosure(page.locator(".repository-credential"), "Repository credential");
    for (const [index, source, host] of [[0, "acorn-test/bucket", "github.com"], [1, "https://gitlab.com/acorn-test/bucket", "gitlab.com"]]) {
        await page.getByRole("combobox", { name: "Repository or URL", exact: true }).fill(source);
        await page.locator("#repository-token").fill("browser-test-secret");
        await page.getByRole("button", { name: `Save token for ${host}`, exact: true }).click();
        await page.getByText(`Token •••••••• stored for ${host}.`).waitFor();
        await page.getByRole("combobox", { name: "Reference (optional)", exact: true }).fill(source.startsWith("https") ? "release/v1" : "main");
        await page.getByRole("button", { name: "Add / refresh bucket", exact: true }).click();
        await page.locator(".notifications .notification-text").getByText(`${index + 1} buckets · ${index + 1} files · 0 entries skipped · 0 downloads unavailable.`, { exact: true }).waitFor();
        await page.getByRole("button", { name: "Add / refresh bucket", exact: true }).waitFor();
    }
    await page.locator(".sidebar-session").getByText("2 activities · 2 files", { exact: true }).waitFor();
    await page.locator(".sidebar-session").click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await nav("Home");
    await openClosedDisclosure(page.locator(".remote-entry"), "Remote entry");
    await openClosedDisclosure(page.locator(".repository-options"), "Repository options");
    await openClosedDisclosure(page.locator(".repository-credential"), "Repository credential");
    await page.waitForFunction(() => document.querySelectorAll("#bucket-repositories option").length === 2);
    assert.deepEqual(await page.locator("#bucket-refs option").evaluateAll((options) => options.map((option) => option.value)), ["release/v1", "main"]);
    assert.equal(await page.getByRole("combobox", { name: "Repository or URL", exact: true }).getAttribute("list"), "bucket-repositories");
    await shot("remote-loader");
    assert.ok(observedRemote.some((url) => url.includes("/git/trees/" + sha)));
    assert.ok(observedGraphql.some(({ payload }) => payload.query.includes("tree(") && payload.variables.project === "acorn-test/bucket" && payload.variables.ref === "release/v1"), "GitLab discovery resolves the requested reference");
    assert.ok(observedGraphql.some(({ payload }) => payload.query.includes("blobs(ref:") && payload.variables.ref === sha && payload.variables.text.includes("index.json")), "GitLab downloads are pinned to the discovered commit");
    assert.ok(observedGraphql.every(({ body }) => !body.includes("browser-test-secret")), "GitLab request bodies never contain the token");
    assert.ok(observedHeaders.filter(({ url, method }) => url.includes("api.github.com") && method === "GET").every(({ headers }) => headers.authorization === "Bearer browser-test-secret"));
    assert.ok(observedHeaders.filter(({ url, method }) => url.includes("gitlab.com") && method !== "OPTIONS").every(({ headers }) => headers.authorization === "Bearer browser-test-secret"));
    assert.ok(observedRemote.every((url) => !url.includes("browser-test-secret")));
    await page.getByRole("combobox", { name: "Repository or URL", exact: true }).fill("https://gitlab.com/acorn-test/bucket");
    await page.getByRole("button", { name: "Remove token" }).click();
    assert.equal(await page.evaluate(() => window.acornRemote.credentialStatus()), "github.com");
    await page.getByRole("combobox", { name: "Repository or URL", exact: true }).fill("acorn-test/bucket");
    await page.getByRole("button", { name: "Remove token" }).click();
    assert.equal(await page.evaluate(() => window.acornRemote.credentialStatus()), "");
    await page.getByRole("combobox", { name: "Reference (optional)", exact: true }).fill("pending");
    await page.getByRole("button", { name: "Add / refresh bucket", exact: true }).click();
    await page.getByRole("button", { name: "Cancel", exact: true }).click();
    await page.getByRole("alert").filter({ hasText: /cancelled/ }).waitFor();
    if (pendingRemote) await pendingRemote.abort().catch(() => {});
    await page.getByRole("combobox", { name: "Repository or URL", exact: true }).fill("http://github.com/acorn-test/bucket");
    await page.getByRole("button", { name: "Add / refresh bucket", exact: true }).click();
    await page.getByRole("alert").filter({ hasText: /public HTTPS/ }).waitFor();
    assert.ok(await page.locator(".loaded-tree > summary").textContent().then((text) => text.includes("2 loaded files")));
    await nav("Research Activity");
    assert.equal(normalizeNewlines(await page.locator("#content").inputValue()), normalizeNewlines(remoteContent));
    await page.locator("#content-editor .tok-propertyName").first().waitFor();
    await replaceEditorContent(page, '{"safe":"<img src=x onerror=alert(1)>"}');
    await page.waitForFunction(() => document.getElementById("content-editor").textContent.includes("onerror=alert(1)"));
    assert.equal(await page.locator("#content-editor img").count(), 0);
    const longCode = JSON.stringify({ lines: Array.from({ length: 70 }, (_, index) => `line-${index}`) }, null, 2);
    await replaceEditorContent(page, longCode);
    await page.locator("#content-editor").press("ControlOrMeta+End");
    await page.waitForFunction(() => document.getElementById("content-editor").textContent.includes("line-69"));
    assert.ok(await page.locator(".code-editor .cm-scroller").evaluate(node => node.scrollTop > 0));
    assert.equal(await page.locator("#content").inputValue(), longCode);
    checks.push("Mocked GitHub/GitLab loading pins revisions, cancellation and invalid URLs preserve data, editable syntax escapes markup");
    const remembered = await context.newPage();
    await remembered.goto(origin + prefix + "/home");
    await openClosedDisclosure(remembered.locator(".remote-entry"), "Remote entry");
    await remembered.waitForFunction(() => document.querySelectorAll("#bucket-repositories option").length === 2);
    assert.deepEqual(await remembered.locator("#bucket-refs option").evaluateAll((options) => options.map((option) => option.value)), ["pending", "release/v1", "main"]);
    assert.equal(await remembered.locator("#bucket-repositories option").evaluateAll((options) => options.some((option) => option.value.startsWith("http:"))), false);
    await remembered.getByRole("button", { name: "Clear suggestions", exact: true }).click();
    await remembered.reload();
    await openClosedDisclosure(remembered.locator(".remote-entry"), "Remote entry");
    await remembered.waitForFunction(() => Boolean(window.acornRemote));
    assert.equal(await remembered.locator("#bucket-repositories option,#bucket-refs option").count(), 0);
    assert.equal(await remembered.evaluate(() => localStorage.getItem("acorn.v1.history.bucket")), null);
    await remembered.close();
    checks.push("Bucket suggestions persist across pages and reloads, exclude rejected URLs, and can be cleared");
    const fallback = await context.newPage();
    await fallback.addInitScript(() => {
        const original = HTMLCanvasElement.prototype.getContext;
        HTMLCanvasElement.prototype.getContext = function (kind, ...args) { return /webgl/.test(kind) ? null : original.call(this, kind, ...args); };
    });
    await fallback.goto(origin + prefix + "/");
    await fallback.getByRole("button", { name: "Try Sample Data" }).click();
    await fallback.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await fallback.locator('nav a[title="Geospatial"]').click();
    await fallback.getByText(/map is unavailable/i).waitFor({ timeout: 60000 });
    await fallback.locator(".organization-table tbody button").first().click();
    await fallback.getByRole("dialog").getByRole("heading", { name: "Activities referencing this organization", exact: true }).waitFor();
    await fallback.keyboard.press("Escape");
    await fallback.screenshot({ path: resolve(output, "geospatial-no-webgl.png"), fullPage: true });
    checks.push("Forced WebGL failure retains the selectable organization table");
    for (const tool of ["Research Activity", "Metadata standard"]) {
        const identifiers = await context.newPage();
        await identifiers.goto(origin + prefix + (tool === "Research Activity" ? "/review" : "/metadata-standard"));
        const content = JSON.parse(validActivity);
        const invalid = structuredClone(content);
        invalid.meta.organizations[0].identifiers[0].value = "https://ror.org/01qz5mb56xxx";
        invalid.meta.organizations[0].roles[0].organization.value = "01qz5mb55";
        await replaceEditorContent(identifiers, JSON.stringify(invalid));
        await identifiers.getByRole("button", { name: actionLabels[tool], exact: true }).click();
        await identifiers.locator(".results .status.invalid").waitFor();
        assert.deepEqual(await identifiers.locator('.diagnostic-group[data-category="schema"] .diagnostics strong').allTextContents(), [
            "meta.organizations[0].identifiers[0].value",
            "meta.organizations[0].roles[0].organization.value",
        ]);
        assert.equal(await identifiers.locator(".acorn-celebration").count(), 0, `${tool} does not celebrate invalid identifiers`);
        await replaceEditorContent(identifiers, JSON.stringify(content));
        await identifiers.getByRole("button", { name: actionLabels[tool], exact: true }).click();
        await identifiers.locator(".results .status:not(.invalid)").waitFor();
        await identifiers.close();
    }
    checks.push("Canonical Review and legacy metadata routes reject malformed RORs and bad checksums with exact nested paths, then accept corrected values");
    for (const tool of ["Research Activity", "Metadata standard"]) {
        const validation = await context.newPage();
        await validation.goto(origin + prefix + (tool === "Research Activity" ? "/review" : "/metadata-standard"));
        const content = JSON.parse(validActivity);
        const invalid = structuredClone(content);
        invalid.aspect = { data: [{ Real: { license: " " } }] };
        invalid.contact.givenName = " ";
        invalid.contact.url = "https://:8080/";
        invalid.meta.languages = [{ id: "zzz" }];
        Object.assign(invalid.meta.organizations[0].roles[0], { startDate: "2026-01-02T00:00:00Z", endDate: "2026-01-01T00:00:00Z" });
        invalid.meta.infrastructure = [0, 1].map(() => ({ identifier: "duplicate", name: "Environment", platforms: [] }));
        invalid.sections.impact = [" "];
        invalid.logbook = { entries: [{ identifier: "entry", projectId: "other-project", timestamp: "2026-01-01T00:00:00Z", category: "research", state: "completed", summary: "Research complete" }] };
        await replaceEditorContent(validation, JSON.stringify(invalid));
        await validation.getByRole("button", { name: actionLabels[tool], exact: true }).click();
        await validation.locator(".results .status.invalid").waitFor();
        const paths = await validation.locator(".diagnostics strong").allTextContents();
        for (const expected of ["aspect.data[0].Real.license", "contact.givenName", "contact.url", "meta.languages[0].id", "meta.organizations[0].roles[0].endDate", "meta.infrastructure.environments[1].identifier", "sections.impact[0]", "logbook.entries[0].projectId"]) {
            assert.ok(paths.includes(expected), `${tool}: missing ${expected} in ${paths.join(", ")}`);
        }
        assert.equal(await validation.locator(".acorn-celebration").count(), 0);
        content.sections.impact = ["É".repeat(150)];
        await replaceEditorContent(validation, JSON.stringify(content));
        await validation.getByRole("button", { name: actionLabels[tool], exact: true }).click();
        await validation.locator(".results .status:not(.invalid)").waitFor();
        await validation.close();
    }
    checks.push("Canonical Review and legacy metadata routes enforce nested data, required text, language registry, URLs, chronology, scoped IDs and logbook ownership; Unicode prose remains valid");
    const metadataBoundaries = await context.newPage();
    await metadataBoundaries.goto(origin + prefix + "/review");
    await replaceEditorContent(metadataBoundaries, validActivity);
    await openToolSettings(metadataBoundaries);
    const matching = metadataBoundaries.getByRole("group", { name: "Vocabulary matching" });
    for (const mode of ["Relaxed", "Strict", "Off"]) {
        await matching.getByRole("button", { name: mode, exact: true }).click();
        await metadataBoundaries.getByRole("button", { name: "Validate", exact: true }).click();
        await metadataBoundaries.locator(".results .diagnostic-status").waitFor();
        assert.equal(normalizeNewlines(await metadataBoundaries.locator("#content").inputValue()), normalizeNewlines(validActivity));
        assert.equal(await matching.getByRole("button", { name: mode, exact: true }).getAttribute("aria-pressed"), "true");
    }
    await metadataBoundaries.goto(origin + prefix + "/crosswalk");
    // A selected file gives its name to the converted one, so start without a selection.
    await metadataBoundaries.getByRole("button", { name: "Clear", exact: true }).click();
    await openToolSettings(metadataBoundaries);
    const inputStandard = metadataBoundaries.getByRole("group", { name: "Input standard", exact: true });
    const inputFormat = metadataBoundaries.getByRole("group", { name: "Input format", exact: true });
    const outputStandard = metadataBoundaries.getByRole("group", { name: "Output standard", exact: true });
    const outputFormat = metadataBoundaries.getByRole("group", { name: "Output format", exact: true });
    // Settings reveals its options as it opens, so wait for the last one before counting them.
    await inputFormat.getByRole("button", { name: "TXT", exact: true }).waitFor();
    assert.equal(await metadataBoundaries.locator(".tool-settings .conversion-options .choice-field").count(), 4);
    assert.deepEqual(await metadataBoundaries.locator(".conversion-side h3").allTextContents(), ["IN", "OUT"]);
    assert.equal(await metadataBoundaries.locator(".conversion-side h3 .nav-icon").count(), 2);
    assert.deepEqual(await metadataBoundaries.locator(".conversion-side legend").allTextContents(), ["Standard", "Format", "Standard", "Format"]);
    assert.equal(await outputStandard.getByRole("button", { name: "SAME", exact: true }).count(), 0);
    assert.equal(await outputFormat.getByRole("button", { name: "SAME", exact: true }).count(), 0);
    for (const format of ["CFF", "TXT"]) {
        assert.equal(await inputFormat.getByRole("button", { name: format, exact: true }).count(), 1);
        assert.equal(await outputFormat.getByRole("button", { name: format, exact: true }).count(), 0);
    }
    assert.equal(await inputStandard.getByRole("button", { name: "AUTO", exact: true }).getAttribute("aria-pressed"), "true");
    assert.equal(await outputFormat.getByRole("button", { name: "AUTO", exact: true }).getAttribute("aria-pressed"), "true");
    assert.doesNotMatch(await metadataBoundaries.locator(".conversion-overview").textContent(), /AUTO/);
    await inputStandard.getByRole("button", { name: "DC", exact: true }).click();
    await inputFormat.getByRole("button", { name: "TTL", exact: true }).click();
    await outputStandard.getByRole("button", { name: "RADS", exact: true }).click();
    assert.match(await metadataBoundaries.locator(".conversion-overview").textContent(), /DC\s+TTL.*RADS/);
    assert.doesNotMatch(await metadataBoundaries.locator(".conversion-overview").textContent(), /AUTO/);
    const turtle = '@prefix dcterms: <http://purl.org/dc/terms/> .\n<https://example.org/dataset> dcterms:title "Imported dataset" .\n';
    await replaceEditorContent(metadataBoundaries, turtle);
    await metadataBoundaries.getByRole("button", { name: "Convert", exact: true }).click();
    await metadataBoundaries.locator(".operation-error-message").getByText(/contact seed/i).waitFor();
    assert.equal(await metadataBoundaries.locator("#content").inputValue(), turtle);
    await inputStandard.getByRole("button", { name: "DCITE", exact: true }).click();
    await inputFormat.getByRole("button", { name: "JSON", exact: true }).click();
    await outputStandard.getByRole("button", { name: "RAiD", exact: true }).click();
    await replaceEditorContent(metadataBoundaries, "{}");
    await metadataBoundaries.getByRole("button", { name: "Convert", exact: true }).click();
    await metadataBoundaries.locator(".operation-error-message").getByText(/Unsupported metadata crosswalk/i).waitFor();
    assert.equal(await metadataBoundaries.locator("#content").inputValue(), "{}");
    await inputStandard.getByRole("button", { name: "AUTO", exact: true }).click();
    await inputFormat.getByRole("button", { name: "AUTO", exact: true }).click();
    await outputStandard.getByRole("button", { name: "DCITE", exact: true }).click();
    await outputFormat.getByRole("button", { name: "YAML", exact: true }).click();
    await replaceEditorContent(metadataBoundaries, validActivity);
    await metadataBoundaries.getByRole("button", { name: "Convert", exact: true }).click();
    await metadataBoundaries.locator(".results .diagnostic-status").waitFor();
    assert.match(await metadataBoundaries.locator(".conversion-overview").textContent(), /RADS\s+JSON.*DCITE\s+YAML/);
    await outputStandard.getByRole("button", { name: "RADS", exact: true }).click();
    await outputFormat.getByRole("button", { name: "JSON", exact: true }).click();
    await metadataBoundaries.getByRole("button", { name: "Convert", exact: true }).click();
    await metadataBoundaries.locator(".results .diagnostic-status").waitFor();
    assert.match(await metadataBoundaries.locator(".conversion-overview").textContent(), /JSON.*JSON/);
    await outputStandard.getByRole("button", { name: "ANY", exact: true }).click();
    assert.equal(await inputStandard.getByRole("button", { name: "ANY", exact: true }).getAttribute("aria-pressed"), "true", "Converting without a standard applies to both sides");
    assert.deepEqual(await inputFormat.getByRole("button").allTextContents(), ["AUTO", "JSON", "JSONC", "JSON-LD", "YAML", "TOML", "ZON", "CFF"]);
    assert.deepEqual(await outputFormat.getByRole("button").allTextContents(), ["AUTO", "JSON", "JSONC", "YAML", "TOML", "ZON"]);
    await outputFormat.getByRole("button", { name: "YAML", exact: true }).click();
    await replaceEditorContent(metadataBoundaries, '{"name": "Site", "depth": 3}');
    await metadataBoundaries.getByRole("button", { name: "Convert", exact: true }).click();
    await metadataBoundaries.locator(".results").getByText("No metadata standard was applied or checked.", { exact: true }).waitFor();
    assert.match(await metadataBoundaries.locator(".results pre").first().textContent(), /name: Site\s+depth: 3/);
    assert.match(await metadataBoundaries.locator(".conversion-overview").textContent(), /JSON.*YAML/);
    await outputFormat.getByRole("button", { name: "TOML", exact: true }).click();
    await metadataBoundaries.getByRole("button", { name: "Convert", exact: true }).click();
    await metadataBoundaries.getByText(`Added ${await todayFolder(metadataBoundaries)}/converted.toml in workspace.`, { exact: true }).waitFor();
    await inputStandard.getByRole("button", { name: "RADS", exact: true }).click();
    assert.equal(await outputStandard.getByRole("button", { name: "AUTO", exact: true }).getAttribute("aria-pressed"), "true", "Choosing a standard again leaves the other side automatic");
    await metadataBoundaries.close();
    checks.push("Metadata vocabulary controls, typed and standard-free conversion formats, and crosswalk failures work in the built browser");
    const complexityBoundary = await context.newPage();
    await complexityBoundary.goto(origin + prefix + "/big-o");
    for (const [left, right, dominance, explanation] of [
        ["O(2*n+1)", "O(n)", "equivalent", "Both expressions have equivalent asymptotic growth."],
        ["O(n)", "O(m)", "incomparable", "Independent growth directions prevent a single ordering."],
        ["O(polylog(n))", "O(log(n)^2)", "undetermined", "The available assumptions do not prove an ordering."],
    ]) {
        await replaceEditorContent(complexityBoundary, left);
        await complexityBoundary.locator("#after-editor").fill(right);
        await complexityBoundary.getByRole("button", { name: "Compare", exact: true }).click();
        const verdict = complexityBoundary.locator(`.complexity-verdict[data-dominance="${dominance}"]`);
        await verdict.getByRole("heading", { name: explanation, exact: true }).waitFor();
        assert.equal(await complexityBoundary.locator("#content").inputValue(), left);
        assert.equal(await complexityBoundary.locator("#after").inputValue(), right);
        assert.match(await verdict.innerText(), /symbolic comparison/i);
        assert.equal(await verdict.evaluate(element => getComputedStyle(element, "::after").content), "none", `${dominance} has no winner pointer`);
    }
    for (const [left, right, dominance] of [
        ["O(n^2)", "O(n)", "left"],
        ["O(n)", "O(n^2)", "right"],
    ]) {
        await replaceEditorContent(complexityBoundary, left);
        await complexityBoundary.locator("#after-editor").fill(right);
        await complexityBoundary.getByRole("button", { name: "Compare", exact: true }).click();
        const verdict = complexityBoundary.locator(`.complexity-verdict[data-dominance="${dominance}"]`);
        await verdict.waitFor();
        const pointerX = await verdict.evaluate(element => element.getBoundingClientRect().left + parseFloat(getComputedStyle(element, "::after").left));
        const winner = complexityBoundary.locator(`.complexity-expression[data-side="${dominance}"]`);
        const winnerBox = await winner.boundingBox();
        assert.ok(Math.abs(pointerX - (winnerBox.x + winnerBox.width / 2)) < 10, `${dominance} pointer targets its value box`);
        const wideViewport = complexityBoundary.viewportSize();
        await complexityBoundary.setViewportSize({ width: 600, height: wideViewport.height });
        assert.equal(await verdict.evaluate(element => getComputedStyle(element, "::after").content), "none", `${dominance} pointer is hidden when the expressions stack`);
        await complexityBoundary.setViewportSize(wideViewport);
        for (const side of ["left", "right"]) {
            const box = complexityBoundary.locator(`.complexity-expression[data-side="${side}"]`);
            const copy = box.getByRole("button", { name: `Copy ${side} expression` });
            const boxBounds = await box.boundingBox();
            const copyBounds = await copy.boundingBox();
            assert.equal((await copy.innerText()).trim(), "", `${side} copy button shows only an icon`);
            assert.ok(copyBounds.x > boxBounds.x + boxBounds.width / 2 && copyBounds.y < boxBounds.y + 12, `${side} copy button sits in the top right`);
        }
    }
    assert.equal(await complexityBoundary.locator(".tool-settings .big-o-input-mode").count(), 1, "input mode belongs to Settings");
    assert.equal(await complexityBoundary.getByRole("group", { name: "Input mode" }).isVisible(), false, "input mode is hidden with Settings closed");
    await openToolSettings(complexityBoundary);
    await complexityBoundary.locator("#assumptions-editor").fill('{"n":"invalid"}');
    await complexityBoundary.getByRole("button", { name: "Compare", exact: true }).click();
    await complexityBoundary.locator(".operation-error").waitFor();
    assert.equal(await complexityBoundary.locator("#assumptions").inputValue(), '{"n":"invalid"}');
    await complexityBoundary.locator("#assumptions-editor").fill("{}");
    const maximumExpression = "O(n)" + " ".repeat(252);
    await replaceEditorContent(complexityBoundary, maximumExpression);
    await complexityBoundary.locator("#after-editor").fill("O(1)");
    await complexityBoundary.getByRole("button", { name: "Compare", exact: true }).click();
    await complexityBoundary.locator('.complexity-verdict[data-dominance="left"]').waitFor();
    await replaceEditorContent(complexityBoundary, maximumExpression + " ");
    await complexityBoundary.getByRole("button", { name: "Compare", exact: true }).click();
    await complexityBoundary.locator(".operation-error-message").getByText(/256 UTF-8 bytes/).waitFor();
    assert.equal(await complexityBoundary.locator("#content").inputValue(), maximumExpression + " ");
    await complexityBoundary.getByRole("group", { name: "Input mode" }).getByRole("button", { name: "Discover pairs" }).click();
    assert.equal(await complexityBoundary.locator("#after-editor").count(), 0, "discovery mode uses one text editor");
    await replaceEditorContent(complexityBoundary, "First: O(n) vs O(n^2). Second: O(n^2) vs O(n).");
    await complexityBoundary.getByRole("button", { name: "Compare pairs" }).click();
    await complexityBoundary.locator(".complexity-pair").first().waitFor();
    assert.equal(await complexityBoundary.locator(".complexity-pair").count(), 2);
    assert.equal(await complexityBoundary.locator(".complexity-pair").first().locator(".complexity-verdict").getAttribute("data-dominance"), "right");
    assert.equal(await complexityBoundary.locator(".complexity-pair").nth(1).locator(".complexity-verdict").getAttribute("data-dominance"), "left");
    await complexityBoundary.locator(".complexity-pair").nth(1).locator("summary").first().click();
    assert.equal(await complexityBoundary.locator(".complexity-pair").nth(1).evaluate(element => element.open), true);
    await complexityBoundary.screenshot({ path: resolve(output, "big-o-discovery.png"), fullPage: true });
    await replaceEditorContent(complexityBoundary, "O(n) O(n^2) O(log n)");
    await complexityBoundary.getByRole("button", { name: "Compare pairs" }).click();
    await complexityBoundary.locator(".operation-error-message").getByText(/Add one more/).waitFor();
    await complexityBoundary.close();
    checks.push("Big-O manual and discovered pairs preserve symbolic verdicts, ordered results, input bounds, and unmatched-pair errors");
    const fairMatrix = await context.newPage();
    await fairMatrix.goto(origin + prefix + "/review");
    await fairMatrix.getByRole("tablist", { name: "Review type" }).getByRole("tab", { name: "FAIR assessment", exact: true }).click();
    await openToolSettings(fairMatrix);
    for (const [standard, content] of [
        ["RADS", validActivity],
        ["DCITE", '{"title":"Example dataset","doi":"10.1000/182","license":"https://spdx.org/licenses/MIT.html"}'],
    ]) {
        await fairMatrix.getByRole("group", { name: "Standard", exact: true }).getByRole("button", { name: standard, exact: true }).click();
        await replaceEditorContent(fairMatrix, content);
        await fairMatrix.getByRole("button", { name: "Assess FAIR", exact: true }).click();
        await showEverySeverity(fairMatrix.locator(".results"));
        assert.equal(await fairMatrix.locator('.diagnostic-group[data-category="fair"] .diagnostic').count(), fairRules.length);
        assert.equal(await fairMatrix.locator("#content").inputValue(), content);
    }
    await replaceEditorContent(fairMatrix, "{invalid");
    await fairMatrix.getByRole("button", { name: "Assess FAIR", exact: true }).click();
    await fairMatrix.locator(".operation-error").waitFor();
    assert.equal(await fairMatrix.locator("#content").inputValue(), "{invalid");
    // Review remembers the standard for its next visit, so put it back.
    const resetReview = fairMatrix.locator(".tool-settings").getByRole("button", { name: "Reset input settings", exact: true });
    await resetReview.click();
    await fairMatrix.waitForFunction(() => !JSON.parse(localStorage.getItem("acorn.v1.settings.pages") ?? "{}")["tool.review"]?.values);
    await fairMatrix.close();
    checks.push("RAD and DataCite FAIR assessments expose all 41 findings and preserve invalid input");
    const identifierMatrix = await context.newPage();
    await identifierMatrix.goto(origin + prefix + "/inspect");
    const identifierInput = identifierMatrix.locator("#content-editor");
    const inspectIdentifier = identifierMatrix.getByRole("button", { name: "Inspect identifier", exact: true });
    await identifierInput.fill("0000-0002-2057-9115");
    await inspectIdentifier.click();
    await identifierMatrix.locator(".results .status.invalid").waitFor();
    assert.equal((await identifierMatrix.locator(".results .status.invalid").innerText()).trim(), "ambiguous");
    assert.deepEqual(await identifierMatrix.locator(".results ul .pid-badge").allTextContents(), ["isni", "orcid"]);
    assert.equal(await identifierMatrix.locator("#content").inputValue(), "0000-0002-2057-9115");
    await openToolSettings(identifierMatrix);
    await identifierMatrix.getByRole("group", { name: "Identifier", exact: true }).getByRole("button", { name: "URN", exact: true }).click();
    await identifierInput.fill("URN:ACORN:graph:node:activity:616263");
    await inspectIdentifier.click();
    await identifierMatrix.locator(".results .status:not(.invalid)").waitFor();
    assert.equal((await identifierMatrix.locator(".results .status:not(.invalid)").innerText()).trim(), "valid · urn");
    assert.equal((await identifierMatrix.locator(".identifier-value code").innerText()).trim(), "urn:acorn:graph:node:activity:616263");
    assert.match(await identifierMatrix.locator(".results").innerText(), /Local syntax inspection only/);
    await identifierMatrix.getByRole("group", { name: "Identifier", exact: true }).getByRole("button", { name: "DOI", exact: true }).click();
    await identifierInput.fill("https://ror.org/01qz5mb56");
    await inspectIdentifier.click();
    await identifierMatrix.locator(".results .status.invalid").waitFor();
    assert.equal((await identifierMatrix.locator(".results .status.invalid").innerText()).trim(), "invalid");
    assert.match(await identifierMatrix.locator(".results").innerText(), /does not match the selected or recognized identifier syntax/);
    assert.match(await identifierMatrix.locator(".results").innerText(), /does not establish that the identifier exists or resolves/);
    assert.equal(await identifierMatrix.locator("#content").inputValue(), "https://ror.org/01qz5mb56");
    await identifierMatrix.close();
    checks.push("Identifier inspection offers local-only URNs, preserves ambiguous candidate order, and rejects an explicit kind mismatch without resolving it");
    const discoveryMatrix = await context.newPage();
    await discoveryMatrix.goto(origin + prefix + "/discover");
    const discoveryInput = discoveryMatrix.locator("#content-editor");
    const discoverIdentifiers = discoveryMatrix.getByRole("button", { name: "Discover identifiers", exact: true });
    await discoveryInput.fill("doi:10.1000/182 doi:10.1000/182");
    await discoverIdentifiers.click();
    await discoveryMatrix.locator(".results .status:not(.invalid)").waitFor();
    assert.match(await discoveryMatrix.locator(".results .status:not(.invalid)").innerText(), /^1 unique identifier/);
    assert.equal(await discoveryMatrix.locator(".identifier-row").count(), 1);
    await discoveryMatrix.locator(".identifier-row").getByRole("button", { name: "Inspect identifier" }).click();
    await discoveryMatrix.getByRole("heading", { name: "Inspect identifier", exact: true }).waitFor();
    assert.match(await discoveryMatrix.locator("#content").inputValue(), /10\.1000\/182/);
    await discoveryMatrix.goto(origin + prefix + "/discover");
    const urnInput = "urn:nbn:de:bvb:19-146642 urn:acorn:graph:node:activity:616263 urn:acorn:graph:node:activity:616263";
    await discoveryInput.fill(urnInput);
    await discoverIdentifiers.click();
    await discoveryMatrix.locator(".results .status:not(.invalid)").waitFor();
    assert.equal(await discoveryMatrix.locator('.identifier-row .pid-badge[data-pid="urn"]').count(), 2);
    const graphUrn = discoveryMatrix.locator(".identifier-row").filter({ hasText: "urn:acorn:graph:node:activity:616263" });
    await graphUrn.getByRole("button", { name: "Inspect identifier" }).click();
    await discoveryMatrix.getByRole("heading", { name: "Inspect identifier", exact: true }).waitFor();
    assert.equal(await discoveryMatrix.locator("#content").inputValue(), "urn:acorn:graph:node:activity:616263");
    await discoveryMatrix.getByRole("button", { name: "Inspect identifier", exact: true }).click();
    assert.equal((await discoveryMatrix.locator(".results .status:not(.invalid)").innerText()).trim(), "valid · urn");
    await discoveryMatrix.goto(origin + prefix + "/discover");
    const manyIdentifiers = Array.from({ length: 101 }, (_, index) => `doi:10.1000/${index + 1}`).join(" ");
    await discoveryInput.fill(manyIdentifiers);
    await discoverIdentifiers.click();
    await discoveryMatrix.locator(".results .status:not(.invalid)").waitFor();
    assert.match(await discoveryMatrix.locator(".results .status:not(.invalid)").innerText(), /^101 unique identifiers/);
    assert.equal(await discoveryMatrix.locator(".identifier-row").count(), 100);
    assert.equal(await discoveryMatrix.locator(".pid-filter-summary").innerText(), "Showing 100 of 100 identifiers");
    assert.match(await discoveryMatrix.locator(".results .status.invalid").innerText(), /truncated at the 100-identifier limit/);
    assert.equal(await discoveryMatrix.locator("#content").inputValue(), manyIdentifiers);
    await discoveryMatrix.close();
    checks.push("Identifier discovery deduplicates generic and graph URNs, drills into inspection, and reports the 100-card limit with the full count");
    for (const reducedMotion of ["no-preference", "reduce"]) {
        const celebration = await context.newPage();
        await celebration.emulateMedia({ reducedMotion, colorScheme: reducedMotion === "reduce" ? "light" : "dark" });
        await celebration.goto(origin + prefix + "/review");
        await celebration.waitForFunction(() => Boolean(window.acornCelebrate));
        // Review reopens on the tab that was used last.
        await celebration.getByRole("tablist", { name: "Review type" }).getByRole("tab", { name: "Metadata", exact: true }).click();
        await replaceEditorContent(celebration, '{"title":1}');
        await celebration.getByRole("button", { name: "Validate", exact: true }).click();
        await celebration.locator(".results .status.invalid").waitFor();
        assert.equal(await celebration.locator(".acorn-celebration").count(), 0, "Invalid data does not celebrate");
        await celebration.locator("#content-editor").click();
        await celebration.keyboard.press("ControlOrMeta+a");
        await celebration.keyboard.insertText(validActivity);
        await waitForContent(celebration, validActivity);
        await celebration.getByRole("button", { name: "Validate", exact: true }).click();
        await celebration.locator(".results .status:not(.invalid)").waitFor();
        const burst = celebration.locator(".acorn-celebration");
        await burst.waitFor({ state: "attached" });
        assert.equal(await burst.getAttribute("aria-hidden"), "true");
        assert.equal(await burst.evaluate((node) => getComputedStyle(node).pointerEvents), "none");
        const pieces = burst.locator(".celebration-piece");
        assert.equal(await pieces.count(), reducedMotion === "reduce" ? 4 : 48);
        assert.equal(await pieces.evaluateAll((nodes) => new Set(nodes.map((node) => node.dataset.shape)).size), 4);
        assert.equal(await pieces.evaluateAll((nodes) => new Set(nodes.map((node) => getComputedStyle(node).color)).size), reducedMotion === "reduce" ? 4 : 6);
        assert.equal(await pieces.first().evaluate((node) => getComputedStyle(node).animationName), reducedMotion === "reduce" ? "none" : "confetti-burst");
        await celebration.waitForTimeout(300);
        await celebration.screenshot({ path: resolve(output, `celebration-${reducedMotion}.png`) });
        await burst.waitFor({ state: "detached" });
        await celebration.getByRole("button", { name: "Validate", exact: true }).click();
        await celebration.getByRole("tablist", { name: "Review type" }).getByRole("tab", { name: "FAIR assessment", exact: true }).click();
        await celebration.getByRole("tablist", { name: "Review type" }).getByRole("tab", { name: "Metadata", exact: true }).click();
        await replaceEditorContent(celebration, validActivity);
        await celebration.getByRole("button", { name: "Validate", exact: true }).click();
        await celebration.locator(".results .status:not(.invalid)").waitFor();
        await celebration.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
        assert.equal(await burst.count(), 0, "Celebration does not repeat across tools");
        await celebration.close();
    }
    checks.push("First valid validation celebrates once per visit, cleans up, and respects reduced motion");
    }
    const formatDraftInput = JSON.stringify(JSON.parse(validActivity));
    const formatSelection = await context.newPage();
    await formatSelection.goto(origin + prefix + "/");
    await formatSelection.getByRole("button", { name: "Open file or folder", exact: false }).click();
    const formatPickerEvent = formatSelection.waitForEvent("filechooser");
    await formatSelection.getByRole("button", { name: "Files", exact: true }).click();
    await (await formatPickerEvent).setFiles([
        { name: "CITATION.cff", mimeType: "text/yaml", buffer: Buffer.from(formatCff) },
        { name: "format-draft.json", mimeType: "application/json", buffer: Buffer.from(formatDraftInput) },
        { name: "record.jsonld", mimeType: "application/ld+json", buffer: Buffer.from(formatDublinCoreJsonLd) },
        { name: "record.rdf", mimeType: "application/rdf+xml", buffer: Buffer.from(formatDublinCoreRdfXml) },
        { name: "record.ttl", mimeType: "text/turtle", buffer: Buffer.from(formatDublinCoreTurtle) },
    ]);
    await formatSelection.locator(".load-status").getByText(/5 files loaded/).waitFor();
    await formatSelection.locator('nav a[title="Format metadata"]').click();
    const selectionSettings = formatSelection.locator(".tool-settings");
    await openToolSettings(formatSelection);
    const selectionStandards = selectionSettings.getByRole("group", { name: "Standard", exact: true });
    const selectionFormats = selectionSettings.getByRole("group", { name: "Format", exact: true });
    await formatSelection.locator(".loaded-tree > summary").click();
    await openDateFolder(formatSelection);
    for (const [file, standard, syntax, heading] of [
        ["CITATION.cff", "CFF", "CFF", "Formatted CFF"],
        ["record.jsonld", "DCMI", "JSON-LD", "Formatted JSON-LD"],
        ["record.rdf", "DCMI", "RDF", "Formatted RDF-XML"],
        ["record.ttl", "DCMI", "TTL", "Formatted TURTLE"],
    ]) {
        await formatSelection.locator(".loaded-tree .file-leaf").filter({ hasText: file }).click();
        assert.equal(await selectionStandards.getByRole("button", { name: standard, exact: true }).getAttribute("aria-pressed"), "true");
        assert.equal(await selectionFormats.getByRole("button", { name: syntax, exact: true }).getAttribute("aria-pressed"), "true");
        await formatSelection.getByRole("button", { name: "Format", exact: true }).click();
        await formatSelection.getByRole("heading", { name: heading, exact: true }).waitFor();
        assert.equal(await formatSelection.locator(".operation-error").count(), 0);
    }
    await formatSelection.locator(".loaded-tree .file-leaf").filter({ hasText: "format-draft.json" }).click();
    await selectionStandards.getByRole("button", { name: "RAD", exact: true }).click();
    await formatSelection.getByRole("button", { name: "Format", exact: true }).click();
    await formatSelection.getByRole("heading", { name: "Formatted JSON", exact: true }).waitFor();
    assert.equal(await formatSelection.getByRole("button", { name: "Undo", exact: true }).isEnabled(), true, "loaded file can be undone");
    await formatSelection.getByRole("button", { name: "Undo", exact: true }).click();
    assert.equal(await formatSelection.locator("#content").inputValue(), formatDraftInput, "Undo restores the loaded file text");
    await formatSelection.getByRole("button", { name: "Clear", exact: true }).click();
    await formatSelection.getByRole("button", { name: "Use example", exact: true }).click();
    await formatSelection.getByRole("button", { name: "Format", exact: true }).click();
    await formatSelection.getByRole("heading", { name: "Changes", exact: true }).waitFor();
    assert.equal(await formatSelection.getByRole("button", { name: "Undo", exact: true }).isDisabled(), true, "example content cannot be undone as a loaded file");
    const vocabulary = selectionSettings.getByRole("group", { name: "Vocabulary matching" });
    assert.equal(await vocabulary.getByRole("button", { name: "Strict", exact: true }).getAttribute("aria-pressed"), "true");
    await formatSelection.close();
    checks.push("Format workspace file selection pairs CFF and Dublin Core syntaxes with their standards and keeps the strict reset policy");
    const reviewSave = await context.newPage();
    await reviewSave.goto(origin + prefix + "/");
    await reviewSave.getByRole("button", { name: "Open file or folder", exact: false }).click();
    const reviewPickerEvent = reviewSave.waitForEvent("filechooser");
    await reviewSave.getByRole("button", { name: "Files", exact: true }).click();
    await (await reviewPickerEvent).setFiles([{ name: "review.json", mimeType: "application/json", buffer: Buffer.from(validActivity) }]);
    await reviewSave.locator(".load-status").getByText(/1 files loaded/).waitFor();
    await reviewSave.locator('nav a[title="Review"]').click();
    await reviewSave.locator("#content-editor").waitFor();
    const reviewSaveButton = reviewSave.locator(".save-action");
    assert.equal(await reviewSaveButton.isDisabled(), true, "unchanged Review content cannot be saved");
    await reviewSave.locator("#content-editor").fill("");
    assert.equal(await reviewSaveButton.isDisabled(), true, "empty Review content cannot be saved");
    const firstSaved = `${validActivity} `;
    await replaceEditorContent(reviewSave, firstSaved);
    await reviewSave.locator("#tool-save:not([disabled])").waitFor();
    await reviewSave.locator(".code-editor:has(#content)").getByRole("button", { name: "Full screen" }).click();
    const fullscreenSave = reviewSave.locator(".code-editor.is-fullscreen .editor-save-action");
    assert.equal(await fullscreenSave.isVisible(), true);
    assert.ok((await fullscreenSave.boundingBox()).x > (await reviewSave.locator(".code-editor.is-fullscreen .editor-run-action").boundingBox()).x, "fullscreen Save follows Run");
    await reviewSave.locator("#content-editor").press("ControlOrMeta+s");
    await reviewSave.waitForFunction(() => document.querySelector(".editor-save-action")?.disabled === true);
    await reviewSave.waitForFunction(async expected => (await window.acornWorkspaceStorage.restore())?.files?.some(file => file.path.endsWith("/review.json") && file.content === expected), firstSaved);
    const reviewPopupEvent = context.waitForEvent("page");
    await reviewSave.locator(".code-editor:has(#content)").getByRole("button", { name: "Open code editor in new tab" }).click();
    const reviewPopup = await reviewPopupEvent;
    await reviewPopup.locator("#content-editor").waitFor();
    const popupSave = reviewPopup.locator(".editor-save-action");
    assert.equal(await popupSave.isDisabled(), true, "popout Save starts disabled for unchanged content");
    const secondSaved = `${firstSaved} `;
    await replaceEditorContent(reviewPopup, secondSaved);
    await reviewPopup.waitForFunction(() => document.querySelector(".editor-save-action")?.disabled === false);
    assert.ok((await popupSave.boundingBox()).x > (await reviewPopup.locator(".editor-run-action").boundingBox()).x, "popout Save follows Run");
    await reviewPopup.locator("#content-editor").press("ControlOrMeta+s");
    await reviewPopup.waitForFunction(() => document.querySelector(".editor-save-action")?.disabled === true);
    await reviewPopup.waitForFunction(async expected => (await window.acornWorkspaceStorage.restore())?.files?.some(file => file.path.endsWith("/review.json") && file.content === expected), secondSaved);
    await reviewPopup.close();
    await reviewSave.close();
    checks.push("Review Save overwrites loaded workspace content with Ctrl+S in fullscreen and a popped-out editor, and stays disabled for empty or unchanged content");
    }
    {
    // A separate context keeps this workspace file out of the main page's session counts.
    const narrowContext = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: "dark" });
    try {
        const narrow = await narrowContext.newPage();
        await narrow.goto(origin + prefix + "/format");
        await narrow.getByRole("heading", { name: "Format metadata", exact: true }).waitFor();
        // Save appears only for a selected workspace file; publish one through the live workspace channel.
        await narrow.evaluate((content) => {
            const channel = new BroadcastChannel("acorn.v1.message.workspace");
            channel.postMessage({ sender: "parity-smoke", payload: { files: [{ path: "narrow.json", content }], selected: "narrow.json", validations: {}, skipped: 0 } });
            channel.close();
        }, validActivity);
        const runActions = narrow.locator(".run-actions");
        await runActions.locator(".save-action").waitFor();
        await narrow.setViewportSize({ width: 390, height: 844 });
        await settled(narrow);
        const overflow = await narrow.evaluate(() => ({ page: document.documentElement.scrollWidth, viewport: innerWidth, actions: Math.ceil(document.querySelector(".run-actions").getBoundingClientRect().right) }));
        assert.ok(overflow.page <= overflow.viewport + 1 && overflow.actions <= overflow.viewport, `Format run actions overflow at 390px: ${JSON.stringify(overflow)}`);
        assert.deepEqual(await runActions.getByRole("button").allTextContents().then((labels) => labels.map((label) => label.trim())), ["Format", "Save", "Clear"]);
    } finally { await narrowContext.close(); }
    checks.push("Format Run, Save and Clear fit a 390px viewport with a workspace file selected");
    }
    assert.deepEqual(failures, []);
    await writeFile(resolve(output, "checks.json"), JSON.stringify({ browser: browser.version(), checks, failures }, null, 2) + "\n");
    console.log(`Browser parity smoke passed: ${checks.length} checks. Screenshots: ${output}`);
} catch (error) {
    await writeFile(resolve(output, "failure.json"), JSON.stringify({ error: String(error), checks, failures }, null, 2));
    for (const page of browser.contexts().flatMap((context) => context.pages())) await page.screenshot({ path: resolve(output, "failure.png"), fullPage: true }).catch(() => {});
    throw error;
} finally {
    await browser.close(); await new Promise((closed) => server.close(closed)); await rm(temporary, { recursive: true, force: true });
}
