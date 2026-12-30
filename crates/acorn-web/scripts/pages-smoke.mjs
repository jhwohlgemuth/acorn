import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join, resolve, sep } from "node:path";
import { setTimeout } from "node:timers/promises";
import { chromium, firefox, webkit } from "playwright";
import { addTiles, checkDashboardAppearance, checkDashboardTab, checkEveryTile, checkFreeDragging, checkKeyboardEditing, checkMouseDragging, checkRestyling, checkTilePicker, checkTilePopups, checkTileSizes, checkTouchDragging, chooseSize, dashboardGeometry, layoutKey, numberTile, openSettings, originalTiles, savedLayout, settledDashboard, showControls, showDashboardLayout, shownOrder, sizeButton, tilePlaces, waitForSavedLayout } from "./dashboard-checks.mjs";
import { checkEveryAbbreviation } from "./abbreviation-checks.mjs";
import { checkLongAsset, checkPlanAssets } from "./asset-checks.mjs";
import { checkBatchDiscovery, checkIdentifierLookup } from "./identifier-checks.mjs";
import { checkDetailsSize, checkFullScreenImages } from "./details-checks.mjs";
import { openSampleFolder, todayFolder } from "./source-name.mjs";

const root = resolve(process.argv[2]);
const prefix = `/${(process.argv[3] ?? "").replace(/^\/+|\/+$/g, "")}`.replace(/\/$/, "");
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm" };
assert.deepEqual(await readFile(`${root}/404.html`), await readFile(`${root}/index.html`), "Pages must serve the application on direct routes");
const server = createServer(async (request, response) => {
    try {
        const path = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
        assert.ok(path.startsWith(`${prefix}/`), `Request escaped deployment prefix: ${path}`);
        const file = resolve(root, `.${path.slice(prefix.length)}`);
        assert.ok(file === root || file.startsWith(`${root}${sep}`));
        const candidate = await stat(file).then((info) => info.isDirectory() ? `${file}/index.html` : file).catch(() => file);
        const bytes = await readFile(candidate).catch(() => null);
        // Expose navigation races with the asynchronously imported WebMCP adapter and the lazily loaded Pikchr renderer.
        if (/[\\/](webmcp-[^\\/]+\.js|pikchr\.wasm)$/.test(candidate)) await setTimeout(750);
        response.writeHead(bytes ? 200 : 404, { "Content-Type": types[extname(candidate)] ?? (bytes ? "application/octet-stream" : "text/html") });
        response.end(bytes ?? await readFile(`${root}/404.html`));
    } catch {
        response.writeHead(404);
        response.end();
    }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const origin = `http://127.0.0.1:${server.address().port}`;
const failures = [];
async function waitForServices(page) {
    // A visible heading does not mean deferred module imports have finished.
    try {
        await page.waitForFunction(() => {
            const status = document.getElementById("webmcp-status")?.textContent;
            const editors = !document.querySelector(".code-editor") || document.querySelector(".cm-content");
            return window.acornSyntax && editors && status && status !== "WebMCP initializing";
        });
    } catch (error) {
        const state = await page.evaluate(() => ({
            title: document.title,
            syntax: Boolean(window.acornSyntax),
            editor: Boolean(document.querySelector(".cm-content")),
            codeEditor: Boolean(document.querySelector(".code-editor")),
            webmcp: document.getElementById("webmcp-status")?.textContent,
        }));
        throw new Error(`Browser services did not initialize: ${JSON.stringify({ state, failures })}`, { cause: error });
    }
    assert.match(await page.locator("#webmcp-status").textContent(), /^WebMCP (✔ installed|❌ unsupported)$/);
    assert.equal(await page.locator("a#webmcp-status").getAttribute("href"), "https://mcpservers.org/learn/what-is-webmcp");
    assert.equal(await page.locator("a#webmcp-status").evaluate(link => getComputedStyle(link).textDecorationLine), "none");
}
const engine = process.env.ACORN_WEB_ENGINE ?? "chromium";
const browserType = { chromium, firefox, webkit }[engine];
assert.ok(browserType, `Unknown browser engine: ${engine}`);
const browser = await browserType.launch().catch((error) => { server.close(); throw error; });
try {
    const failedStylesPage = await browser.newPage();
    await failedStylesPage.route(/\/assets\/app(?:-dxh[^/]+)?\.css$/, (route) => route.abort());
    await failedStylesPage.goto(`${origin}${prefix}/`, { waitUntil: "domcontentloaded" });
    await failedStylesPage.getByRole("button", { name: "Retry" }).waitFor();
    assert.equal(await failedStylesPage.locator("#boot").getAttribute("role"), "alert");
    assert.equal(await failedStylesPage.locator("#boot").getAttribute("aria-label"), null, "The loading label is removed when startup fails");
    assert.equal(await failedStylesPage.locator("#main").getAttribute("data-styles-ready"), null);
    await failedStylesPage.close();
    const page = await browser.newPage({ colorScheme: "light" });
    page.setDefaultTimeout(15000);
    page.on("pageerror", (error) => failures.push(error.message));
    page.on("requestfailed", (request) => {
        const cancelledSprite = request.url().includes("/assets/uswds-sprite-") && request.failure()?.errorText === "net::ERR_ABORTED";
        if (!cancelledSprite) failures.push(`${request.url()}: ${request.failure()?.errorText}`);
    });
    page.on("response", (response) => {
        if (response.status() >= 400 && response.request().resourceType() !== "document") failures.push(`${response.status()} ${response.url()}`);
    });
    page.on("request", (request) => {
        if (request.url().startsWith("http") && !request.url().startsWith(`${origin}${prefix}/`)) failures.push(`Unexpected request: ${request.url()}`);
    });
    await page.goto(`${origin}${prefix}/`);
    await waitForServices(page);
    await page.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    const docs = page.locator(".home-docs");
    assert.deepEqual(await docs.evaluate((link) => [link.href, link.target, link.rel]), ["https://acorn.ornl.gov/docs/", "_blank", "noopener"], "The docs open in a new tab");
    assert.equal(await page.locator(".workspace").getAttribute("data-theme"), "light", "The first rendered workspace follows the system theme");
    assert.equal(await page.locator("#boot").getAttribute("aria-label"), "Loading ACORN Research Intelligence");
    assert.equal(await page.locator("#boot span").textContent(), "Plant an acorn, grow your science 🌱");
    await page.waitForFunction(() => { const image = document.querySelector("#boot img"); return image && image.complete && image.naturalWidth > 0; });
    await page.locator("#boot").waitFor({ state: "hidden" });
    const oakley = page.getByRole("button", { name: "Chat with Oakley" });
    assert.equal(await oakley.count(), 0, "Oakley starts hidden in a fresh browser profile");
    await page.evaluate(() => localStorage.setItem("acorn.v1.state.oakley.hidden", "false"));
    await page.reload();
    await page.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    await oakley.waitFor({ state: "visible" });
    // Pointing at the dock lights up all of it and wakes Oakley, which stays where it is.
    const tab = page.locator(".oakley-tab");
    const surface = () => tab.evaluate((element) => getComputedStyle(element).backgroundColor);
    const dockState = (state) => page.locator(`.oakley-dock[data-oakley-state="${state}"]`).waitFor();
    await dockState("sleeping");
    const [resting, plain] = [await tab.boundingBox(), await surface()];
    assert.ok(resting.width >= 78 + 2 * 18 && resting.x + resting.width >= page.viewportSize().width - 16, `The dock pads the 78px avatar and hugs the right edge: ${JSON.stringify(resting)}`);
    await page.mouse.move(resting.x + 4, resting.y + resting.height / 2);
    await dockState("idle");
    await page.waitForFunction((before) => getComputedStyle(document.querySelector(".oakley-tab")).backgroundColor !== before, plain);
    assert.deepEqual(await tab.boundingBox(), resting, "The dock keeps its place");
    await page.mouse.move(0, 0);
    await page.waitForFunction((before) => getComputedStyle(document.querySelector(".oakley-tab")).backgroundColor === before, plain);
    // Only while the chat is open, Oakley looks around: at what the person does there, at what comes in, and otherwise at one part after another.
    const dock = page.locator(".oakley-dock");
    const lookAt = (target) => target.evaluate((element) => {
        const [eyes, there] = [document.querySelector(".oakley-launcher"), element].map((one) => one.getBoundingClientRect()).map(({ height, width, x, y }) => ({ x: x + width / 2, y: y + height / 2 }));
        return window.acornOakleyGaze.directionTo(eyes, there);
    });
    const directions = await page.evaluate(() => [[1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0], [-1, -1], [0, -1], [1, -1]].map(([x, y]) => window.acornOakleyGaze.directionTo({ x: 0, y: 0 }, { x, y })));
    assert.deepEqual(directions, ["right", "bottom-right", "bottom", "bottom-left", "left", "top-left", "top", "top-right"]);
    // As from the top dock: one part up and to the left, many up and to the right.
    const picks = await page.evaluate(() => {
        const [eyes, points] = [{ x: 0, y: 0 }, [{ x: -9, y: -9 }, ...Array.from({ length: 9 }, () => ({ x: 9, y: -9 }))]];
        const { pick } = window.acornOakleyGaze;
        return {
            alone: pick(eyes, points.slice(0, 1), "top-left"),
            left: Array.from({ length: 2000 }, () => pick(eyes, points)).filter(({ x }) => x < 0).length / 2000,
            next: Array.from({ length: 50 }, () => pick(eyes, points, "top-right")).every(({ x }) => x < 0),
            none: pick(eyes, []) ?? null,
        };
    });
    assert.ok(picks.left > 0.4 && picks.left < 0.6, `Oakley looks each way equally often, however many parts lie there: ${picks.left}`);
    assert.deepEqual([picks.alone, picks.next, picks.none], [{ x: -9, y: -9 }, true, null], "Oakley looks another way next, if it can");
    assert.equal(await dock.getAttribute("data-oakley-look"), null, "Oakley looks ahead while the chat is closed");
    await oakley.click();
    await dockState("idle");
    const [closing, message] = [page.locator(".oakley-chat-controls button").last(), page.locator("#oakley-message")];
    // The chat opens with the focus in the message box. Oakley watches the box until it loses the focus, whatever the pointer does.
    const looksAt = async (target) => page.waitForFunction((look) => document.querySelector(".oakley-dock").dataset.oakleyLook === look, await lookAt(target), { timeout: 1000 });
    await looksAt(message);
    await closing.hover();
    await page.waitForTimeout(3000);
    await looksAt(message);
    // Pointing at a starter question makes it curious, also while the message box has the focus, until the pointer moves on or someone types.
    const curious = (is) => page.waitForFunction((is) => document.querySelector(".oakley-dock").hasAttribute("data-oakley-curious") === is, is, { timeout: 1000 });
    const starter = page.locator(".oakley-starters button").first();
    await curious(false);
    await starter.hover();
    await curious(true);
    await looksAt(starter);
    await page.waitForTimeout(2000);
    await curious(true);
    await page.keyboard.type("a");
    await curious(false);
    await looksAt(message);
    await message.fill("");
    await starter.hover({ position: { x: 5, y: 5 } });
    await curious(true);
    await closing.hover();
    await curious(false);
    await looksAt(message);
    await starter.focus();
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Tab");
    await curious(true);
    await starter.evaluate((button) => button.blur());
    await message.focus();
    await curious(false);
    await message.blur();
    await page.waitForFunction(() => !document.querySelector(".oakley-dock").dataset.oakleyLook, null, { timeout: 1000 });
    const watched = [];
    for (const target of [closing, message]) {
        await target.hover();
        watched.push(await lookAt(target));
        assert.equal(await dock.getAttribute("data-oakley-look"), watched.at(-1), "Oakley looks at what the pointer is on");
    }
    assert.notEqual(watched[0], watched[1], "The chat's top and bottom are in different directions");
    await page.mouse.move(0, 0);
    await page.evaluate(() => document.querySelector(".oakley-chat-controls").append(Object.assign(document.createElement("p"), { id: "look-here", role: "alert", textContent: "New" })));
    await looksAt(page.locator("#look-here"));
    await page.locator("#look-here").evaluate((element) => element.remove());
    await page.waitForFunction(() => !document.querySelector(".oakley-dock").dataset.oakleyLook);
    await page.waitForFunction(() => document.querySelector(".oakley-dock").dataset.oakleyLook, null, { timeout: 10_000 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    await closing.hover();
    assert.equal(await dock.getAttribute("data-oakley-look"), null, "With reduced motion, Oakley keeps looking ahead");
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await closing.hover({ position: { x: 3, y: 3 } });
    assert.equal(await dock.getAttribute("data-oakley-look"), watched[0]);
    await message.focus();
    await page.keyboard.press("Escape");
    await page.locator(".oakley-dock[data-open=false]").waitFor();
    await page.locator(".oakley-dock:not([data-oakley-look])").waitFor();
    await page.mouse.move(0, 0);
    const eye = oakley.locator(".ok-blink").first();
    assert.equal(await eye.evaluate((eye) => getComputedStyle(eye).animationName), "ok-blink", "Oakley blinks in the live UI");
    const blink = await eye.evaluate((eye) => {
        const animation = eye.getAnimations()[0];
        animation.pause();
        animation.currentTime = 0;
        const open = { y: parseFloat(getComputedStyle(eye).y), height: parseFloat(getComputedStyle(eye).height) };
        animation.currentTime = 4800;
        const closed = { y: parseFloat(getComputedStyle(eye).y), height: parseFloat(getComputedStyle(eye).height) };
        animation.cancel();
        return { openCenter: open.y + open.height / 2, closedCenter: closed.y + closed.height / 2, openHeight: open.height, closedHeight: closed.height };
    });
    assert.ok(Math.abs(blink.openCenter - blink.closedCenter) < 0.5, `Oakley's blink stays centered: ${JSON.stringify(blink)}`);
    assert.ok(blink.closedHeight < blink.openHeight / 2, `Oakley's eyes close during a blink: ${JSON.stringify(blink)}`);
    assert.equal(await oakley.evaluate((avatar) => getComputedStyle(avatar).color), "rgb(0, 102, 44)", "Oakley uses the light-theme ink");
    await page.emulateMedia({ reducedMotion: "reduce" });
    assert.equal(await eye.evaluate((eye) => getComputedStyle(eye).animationName), "none", "Oakley respects reduced motion");
    await page.emulateMedia({ reducedMotion: "no-preference" });
    // The rest checks the pages at their full width, as they are while Oakley is hidden.
    await page.evaluate(() => localStorage.removeItem("acorn.v1.state.oakley.hidden"));
    // Reloading while the WebMCP adapter is still on its way would cancel its download.
    await page.waitForFunction(() => window.acornWebMcp);
    await page.reload();
    await page.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    assert.equal(await oakley.count(), 0);
    await page.waitForFunction(() => [...document.querySelectorAll(".home-banner svg")].some((banner) => banner.getBoundingClientRect().width > 0 && banner.querySelector("image")));
    const homeAtDefaultSize = await page.locator(".home-banner").evaluate((banner) => banner.getBoundingClientRect().width);
    await page.setViewportSize({ width: 1920, height: 1080 });
    const homeAtHdSize = await page.locator(".home").evaluate((home) => ({ width: home.getBoundingClientRect().width, banner: home.querySelector(".home-banner").getBoundingClientRect().width, subtitle: parseFloat(getComputedStyle(home.querySelector(".home-subtitle")).fontSize) }));
    assert.ok(homeAtHdSize.width >= 600 && homeAtHdSize.banner > homeAtDefaultSize, "Home and its banner grow on an HD display");
    await page.setViewportSize({ width: 3840, height: 2160 });
    const homeAt4kSize = await page.locator(".home").evaluate((home) => ({ width: home.getBoundingClientRect().width, banner: home.querySelector(".home-banner").getBoundingClientRect().width, subtitle: parseFloat(getComputedStyle(home.querySelector(".home-subtitle")).fontSize) }));
    assert.ok(homeAt4kSize.width > homeAtHdSize.width && homeAt4kSize.banner > homeAtHdSize.banner, "Home and its banner grow again on a 4K display");
    assert.ok(homeAt4kSize.banner < homeAt4kSize.width / 2 && homeAt4kSize.subtitle > homeAtHdSize.subtitle, "The 4K banner stays balanced while the subtitle grows");
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "Home fits the 4K viewport");
    await page.setViewportSize({ width: 1280, height: 720 });
    const touchContext = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, colorScheme: "light" });
    const touchPage = await touchContext.newPage();
    await touchPage.goto(`${origin}${prefix}/`);
    await touchPage.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    assert.ok(await touchPage.evaluate(() => matchMedia("(pointer: coarse)").matches), "The touch viewport uses coarse-pointer styles");
    for (const selector of ["#nav-toggle", "#theme-toggle", ".home .tile-action"]) {
        assert.ok(await touchPage.locator(selector).first().evaluate((control) => control.getBoundingClientRect().height >= 44), `${selector} is touch sized`);
    }
    await touchPage.locator("#nav-toggle").tap();
    assert.equal(await touchPage.locator("#nav-toggle").getAttribute("aria-expanded"), "true", "A tap opens navigation");
    assert.ok(await touchPage.locator(".drawer-open .nav-item").first().evaluate((control) => control.getBoundingClientRect().height >= 44), "Touch navigation has larger targets");
    assert.ok(await touchPage.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "Touch navigation fits the phone viewport");
    await touchPage.locator('#workspace-navigation nav a[title="Home"]').tap();
    assert.equal(await touchPage.locator("#nav-toggle").getAttribute("aria-expanded"), "false", "A navigation tap closes the drawer");
    await touchPage.locator("#theme-toggle").tap();
    assert.equal(await touchPage.locator(".workspace").getAttribute("data-theme"), "dark", "A tap changes the theme");
    await touchPage.locator("#home-source-trigger").tap();
    assert.equal(await touchPage.locator("#home-source-trigger").getAttribute("aria-expanded"), "true", "A tap opens the source choices");
    await touchPage.locator("#loader-choices").getByRole("button", { name: "URL" }).tap();
    await touchPage.getByRole("region", { name: "Load content options" }).waitFor();
    await touchPage.getByRole("button", { name: "Close content loader" }).tap();
    assert.equal(await touchPage.getByRole("region", { name: "Load content options" }).count(), 0, "A tap closes the content loader");
    await touchPage.locator("#nav-toggle").tap();
    await touchPage.locator('#workspace-navigation nav a[title="Settings"]').tap();
    await touchPage.getByRole("heading", { name: "Settings", exact: true }).waitFor();
    await touchPage.locator("#assistant-settings > summary").tap();
    await touchPage.locator("#assistant-settings[open]").waitFor();
    assert.ok(await touchPage.locator("#assistant-settings .oakley-visibility button").evaluateAll((buttons) => buttons.length === 4 && buttons.every((button) => button.getBoundingClientRect().bottom + 2 < document.querySelector("#assistant-settings").getBoundingClientRect().bottom)), "Oakley visibility buttons fit inside the open section on touch screens");
    await touchPage.locator("#nav-toggle").tap();
    await touchPage.locator('#workspace-navigation nav a[title="Review"]').tap();
    await touchPage.getByRole("heading", { name: "Review", exact: true }).waitFor();
    for (const width of [390, 320]) {
        await touchPage.setViewportSize({ width, height: 844 });
        assert.ok(await touchPage.locator(".tool-page .run-actions").evaluate((row) => {
            const bounds = row.getBoundingClientRect();
            const buttons = [...row.querySelectorAll("button")];
            const middle = (rect) => rect.top + rect.height / 2;
            return buttons.length === 3 && buttons.every((button) => {
                const rect = button.getBoundingClientRect();
                return rect.height >= 44 && rect.left >= bounds.left && rect.right <= bounds.right && Math.abs(middle(rect) - middle(buttons[0].getBoundingClientRect())) < 1;
            });
        }), `Run, Save, and Clear fit on one touch row at ${width}px`);
    }
    await touchPage.setViewportSize({ width: 390, height: 844 });
    await touchPage.locator(".tool-settings summary").tap();
    assert.ok(await touchPage.locator(".vocabulary-choices").evaluate((choices) => Math.abs(choices.getBoundingClientRect().width - choices.closest(".options").getBoundingClientRect().width + 24) < 2), "Vocabulary options fill narrow Settings padding");
    await touchPage.goto(`${origin}${prefix}/big-o`);
    await touchPage.locator(".tool-settings summary").tap();
    assert.ok(await touchPage.locator(".big-o-input-mode .choice-bar").evaluate((bar) => Math.abs(bar.getBoundingClientRect().width - bar.closest(".choice-control").getBoundingClientRect().width) < 2), "Two Input mode options fill the narrow control");
    await touchPage.setViewportSize({ width: 820, height: 900 });
    await touchPage.goto(`${origin}${prefix}/review#readability`);
    await touchPage.locator(".tool-settings summary").tap();
    const tabletReadability = await touchPage.locator(".readability-controls").evaluate((controls) => {
        const metric = controls.querySelector(".choice-control").getBoundingClientRect();
        const score = controls.querySelector(".integer-stepper").getBoundingClientRect();
        return { metricRight: metric.right, metricBottom: metric.bottom, scoreLeft: score.left, scoreTop: score.top, stepper: getComputedStyle(controls.querySelector(".integer-stepper")).display };
    });
    assert.equal(tabletReadability.stepper, "grid", "Touch tablets use score chevrons");
    assert.ok(tabletReadability.scoreLeft >= tabletReadability.metricRight && tabletReadability.scoreTop < tabletReadability.metricBottom, "Tablet Metric and Min share a row");
    await touchContext.close();
    await page.waitForFunction(() => getComputedStyle(document.querySelector(".sidebar")).position !== "static");
    await page.getByRole("button", { name: "Collapse sidebar" }).click();
    for (const [title, heading] of [["Review", "Review"], ["Install", "Install ACORN Research Intelligence"], ["Home", "Research Intelligence"]]) {
        await page.locator(`#workspace-navigation nav a[title="${title}"] svg`).click();
        await page.getByRole("heading", { name: heading, exact: true }).waitFor();
        await page.waitForTimeout(200);
        assert.ok(await page.locator(".workspace").evaluate((workspace) => workspace.classList.contains("compact")), `${title} leaves the sidebar collapsed`);
        assert.equal(await page.locator(".sidebar").evaluate((sidebar) => sidebar.getBoundingClientRect().width), 62, `${title} keeps the sidebar narrow`);
        assert.equal(await page.evaluate(() => window.acornInitialSidebarCollapsed), true, `${title} keeps the shared sidebar state collapsed`);
    }
    await page.locator('#workspace-navigation nav a[title="Skills"]').click();
    await page.getByRole("heading", { name: "Skills", exact: true }).waitFor();
    // Skill diagrams appear after the heading and load the Pikchr renderer lazily; let them settle so the reload below cannot
    // abort its fetch.
    await page.waitForFunction(() => {
        const hosts = [...document.querySelectorAll(".plan-detail-pikchr")];
        return hosts.length > 0 && hosts.every((host) => ["ready", "unavailable", "error"].includes(host.dataset.pikchrState));
    });
    assert.equal(await page.locator(".sidebar").evaluate((sidebar) => sidebar.getBoundingClientRect().width), 62, "Skill navigation keeps the sidebar narrow");
    await page.locator('#workspace-navigation nav a[title="Home"]').click();
    await page.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    await page.reload();
    await page.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    assert.ok(await page.locator(".workspace").evaluate((workspace) => workspace.classList.contains("compact")), "Refreshing a page keeps compact navigation available");
    await page.locator('#workspace-navigation nav a[title="Review"] svg').click();
    await page.getByRole("heading", { name: "Review", exact: true }).waitFor();
    assert.equal(await page.locator(".sidebar").evaluate((sidebar) => sidebar.getBoundingClientRect().width), 62, "Icon navigation after reload keeps the sidebar narrow");
    const fullscreenButton = page.locator(".code-editor .editor-fullscreen-toggle").first();
    await fullscreenButton.waitFor();
    assert.equal(await fullscreenButton.locator(".enter-fullscreen-icon").isVisible(), true);
    assert.equal(await fullscreenButton.locator(".exit-fullscreen-icon").isVisible(), false);
    await fullscreenButton.click();
    assert.equal(await fullscreenButton.getAttribute("aria-pressed"), null);
    assert.equal(await fullscreenButton.locator(".enter-fullscreen-icon").isVisible(), false);
    assert.equal(await fullscreenButton.locator(".exit-fullscreen-icon").isVisible(), true);
    await page.keyboard.press("Escape");
    assert.equal(await fullscreenButton.locator(".enter-fullscreen-icon").isVisible(), true);
    await page.locator('#workspace-navigation nav a[title="Home"] svg').click();
    await page.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    await page.getByRole("button", { name: "Expand sidebar" }).click();
    await page.waitForFunction(() => {
        const sidebar = document.querySelector(".sidebar");
        const active = sidebar?.querySelector(".nav-item.active");
        const highlight = sidebar?.querySelector(".nav-slide-highlight.is-active");
        return sidebar && active && highlight && Math.abs(sidebar.getBoundingClientRect().width - 220) < 0.5
            && Math.abs(highlight.getBoundingClientRect().width - active.getBoundingClientRect().width) < 0.5;
    });
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    const portfolioLayout = page.getByRole("group", { name: "Portfolio layout" });
    const listView = portfolioLayout.getByRole("button", { name: "List" });
    const cardView = portfolioLayout.getByRole("button", { name: "Cards" });
    assert.equal(await listView.getAttribute("aria-pressed"), "true");
    assert.equal(await cardView.getAttribute("aria-pressed"), "false");
    assert.match(await listView.evaluate((button) => getComputedStyle(button).boxShadow), /inset/);
    await cardView.click();
    assert.equal(await listView.getAttribute("aria-pressed"), "false");
    assert.equal(await cardView.getAttribute("aria-pressed"), "true");
    assert.match(await cardView.evaluate((button) => getComputedStyle(button).boxShadow), /inset/);
    const raisedShadow = await listView.evaluate((button) => getComputedStyle(button).boxShadow);
    assert.notEqual(raisedShadow, "none");
    assert.doesNotMatch(raisedShadow, /inset/);
    await listView.click();
    const taggedRows = page.locator(".catalog-activity-row:has(.catalog-keywords)");
    assert.ok(await taggedRows.count() > 0, "List view restores project keyword labels");
    assert.ok(await taggedRows.first().evaluate((row) => {
        const children = [...row.children];
        return children.findIndex((child) => child.classList.contains("catalog-activity-body")) < children.findIndex((child) => child.classList.contains("catalog-keywords"))
            && children.findIndex((child) => child.classList.contains("catalog-keywords")) < children.findIndex((child) => child.classList.contains("catalog-activity-meta"));
    }), "List labels sit between the title and status");
    assert.ok(await taggedRows.locator(".catalog-keywords").evaluateAll((groups) => groups.every((group) => {
        const first = group.querySelector(".catalog-keyword")?.getBoundingClientRect();
        return first && group.getBoundingClientRect().height <= first.height + 1 && getComputedStyle(group).maskImage.includes("linear-gradient");
    })), "List labels use one line and a fade mask");
    assert.equal(await page.getByRole("heading", { name: "Activity types" }).count(), 0);
    assert.equal(await page.getByRole("heading", { name: "Top topics" }).count(), 1);
    const topics = page.locator('[data-tile-id="top-topics"]');
    assert.deepEqual(await topics.locator(".count-bars > li").allInnerTexts().then((rows) => rows.slice(0, 3).map((row) => row.split(/\s+/).join(" "))), ["visualization 8", "geospatial 5", "modeling 5"]);
    assert.equal(await topics.locator(".count-bars > li").count(), 8);
    assert.equal(await topics.locator(".count-more").textContent(), "+6 more", "Categories without room are counted");
    const barWidths = await topics.locator(".count-bar").evaluateAll((bars) => bars.map((bar) => bar.getBoundingClientRect().width));
    assert.ok(Math.abs(barWidths[1] / barWidths[0] - 5 / 8) < 0.01, `Bars start at zero: ${barWidths}`);
    const topicTile = await topics.boundingBox();
    const donutTiles = await Promise.all([page.locator('[data-tile-id="statuses"]').boundingBox(), page.locator('[data-tile-id="identifiers"]').boundingBox()]);
    assert.ok(topicTile && donutTiles.every(Boolean) && Math.abs(topicTile.height - (donutTiles[0].height + donutTiles[1].height + 16)) < 1, "Top topics matches the combined donut tile height");
    assert.equal(await page.locator('[data-tile-id="statuses"] .donut-legend-row').count(), 4);
    assert.equal(await page.locator('[data-tile-id="statuses"] .donut-slice').count(), 4, "Each status has a slice");
    assert.equal(await page.locator(".portfolio-dashboard .metric").count(), 3);
    const wideMetric = await numberTile(page, "activities");
    assert.ok(wideMetric.readable && wideMetric.valueSize >= 60, `Number tiles show a large value below a readable title: ${JSON.stringify(wideMetric)}`);
    assert.deepEqual(await page.locator('.portfolio-dashboard [data-tile-id]').evaluateAll((tiles) => tiles.map((tile) => tile.dataset.tileId)),
        ["activities", "organizations", "contributors", "top-topics", "statuses", "identifiers"]);
    assert.equal(await page.evaluate((key) => localStorage.getItem(key), layoutKey), null, "An unchanged dashboard saves nothing");
    const dashboardSettings = page.locator(".dashboard-settings");
    const tileControls = page.getByRole("group", { name: "Tile controls", exact: true });
    const dashboardOpen = page.locator(".dashboard-open");
    const measureDashboardSpacing = () => page.evaluate(() => {
        const dashboard = document.querySelector(".portfolio-dashboard");
        return { actionsBottom: document.querySelector(".dashboard-toolbar").getBoundingClientRect().bottom, tileTop: dashboard.querySelector(".dashboard-slot").getBoundingClientRect().top, tileGap: Number.parseFloat(getComputedStyle(dashboard).rowGap) };
    });
    const dashboardSpacing = await measureDashboardSpacing();
    assert.ok(Math.abs(dashboardSpacing.tileTop - dashboardSpacing.actionsBottom - dashboardSpacing.tileGap) < 1, `Dashboard controls match tile spacing: ${JSON.stringify(dashboardSpacing)}`);
    assert.equal(await dashboardSettings.evaluate((settings) => settings.open), false, "Settings starts closed");
    assert.equal(await dashboardSettings.locator("summary").innerText().then((text) => text.split(/\s+/).join(" ")), "Settings 11 activities");
    assert.equal(await page.locator(".dashboard-tile-controls").count(), 0, "Tiles show their content alone until people ask for their controls");
    const dashboardToolbar = page.getByRole("group", { name: "Dashboard actions" });
    assert.deepEqual(await page.locator(".portfolio-dashboard-section").evaluate((section) => [...section.querySelectorAll("button,a,select,input")].filter((control) => !control.closest(".dashboard-settings,.dashboard-tile")).map((control) => [control.getAttribute("aria-label"), control.textContent, Boolean(control.title)])),
        [["Place freely", "", true], ["Add tile", "", true], ["Open dashboard in new tab", "", true]], "Every other dashboard control is an icon in the bar above the tiles");
    const bar = await dashboardToolbar.evaluate((toolbar) => {
        const box = (node) => node.getBoundingClientRect();
        const [controls, activities] = [toolbar, document.querySelector(".catalog-sort")].map((group) => [...group.querySelectorAll("button,a")].map(box));
        return { sizes: [...new Set([...controls, ...activities].map(({ width, height }) => `${width}x${height}`))], right: box(document.querySelector(".portfolio-dashboard")).right - controls.at(-1).right, below: controls[0].top - box(document.querySelector(".dashboard-settings")).bottom };
    });
    assert.ok(bar.sizes.length === 1 && Math.abs(bar.right) < 1 && bar.below >= 0, `The bar sits between Settings and the tiles, ends at their right edge and has buttons the size of those above the activities: ${JSON.stringify(bar)}`);
    const viewedPlaces = await tilePlaces(page);
    const dashboardSort = page.getByRole("group", { name: "Sort dashboard tiles" });
    assert.equal(await page.getByRole("button", { name: "Reset dashboard", includeHidden: true }).evaluate((button) => `${button.textContent} ${button.querySelectorAll(".nav-icon").length}`), "Reset 1", "Reset is short beside its icon and keeps its full name");
    const addTile = page.getByRole("button", { name: "Add tile", exact: true });
    await dashboardSettings.locator("summary").focus();
    await page.keyboard.press("Enter");
    await tileControls.waitFor();
    assert.deepEqual(await tileControls.getByRole("button").evaluateAll((choices) => choices.map((choice) => [choice.textContent, choice.getAttribute("aria-pressed")])), [["Hide", "true"], ["Show", "false"]]);
    await tileControls.getByRole("button", { name: "Show" }).focus();
    await page.keyboard.press("Enter");
    await page.locator(".dashboard-tile-controls").first().waitFor();
    assert.equal(await tileControls.getByRole("button", { name: "Show" }).evaluate((button) => button === document.activeElement && button.getAttribute("aria-pressed")), "true", "The tile controls appear from the keyboard and focus stays");
    assert.deepEqual(await tilePlaces(page), viewedPlaces, "Tiles keep their place and size while their controls show");
    const editingSpacing = await measureDashboardSpacing();
    assert.ok(Math.abs(editingSpacing.tileTop - editingSpacing.actionsBottom - editingSpacing.tileGap) < 1, `Editing controls match tile spacing: ${JSON.stringify(editingSpacing)}`);
    const newTabStyle = await dashboardOpen.evaluate((link) => ({ color: getComputedStyle(link).color, shadow: getComputedStyle(link).boxShadow, weight: getComputedStyle(link).fontWeight }));
    // The sort is a segmented control with its own muted segments, so the plain "Add tile" button is the reference.
    const unselectedButtonStyle = await addTile.evaluate((button) => ({ color: getComputedStyle(button).color, shadow: getComputedStyle(button).boxShadow, weight: getComputedStyle(button).fontWeight }));
    assert.deepEqual(newTabStyle, unselectedButtonStyle, "The dashboard new-tab link uses the normal button color, weight, and shadow");
    const selectedWeights = await page.locator('.workspace button[aria-pressed="true"]:not(:disabled)').evaluateAll((buttons) => buttons.map((button) => Number(getComputedStyle(button).fontWeight)));
    assert.ok(selectedWeights.length > 0 && selectedWeights.every((weight) => weight <= 500), "Selected buttons use normal-weight labels");
    assert.equal(await page.getByRole("group", { name: "Show dashboard tiles" }).count(), 0, "Dashboard Show toggles are removed");
    assert.equal(await addTile.isEnabled(), true, "Tiles beyond the default ones can be added at once");
    const dashboardControlBounds = await dashboardSettings.evaluate((settings) => {
        const middles = [".dashboard-source", ".dashboard-sort", ".dashboard-controls"].map((name) => settings.querySelector(name).getBoundingClientRect()).map(({ top, bottom }) => (top + bottom) / 2);
        return { choices: Math.max(...middles) - Math.min(...middles), right: settings.getBoundingClientRect().right - settings.querySelector(".dashboard-buttons").getBoundingClientRect().right };
    });
    assert.ok(dashboardControlBounds.choices < 1 && dashboardControlBounds.right <= 13, `The choices share a row and Reset ends at the right edge: ${JSON.stringify(dashboardControlBounds)}`);
    for (const selector of [".catalog-layout", ".catalog-sort"]) {
        const shadow = await page.locator(`${selector} button[aria-pressed="true"]`).first().evaluate((button) => getComputedStyle(button).boxShadow);
        assert.match(shadow, /inset/, `${selector} selected buttons have an inner shadow`);
    }
    assert.equal(await dashboardSort.locator('button[aria-pressed="true"]').evaluate((button) => getComputedStyle(button).boxShadow), "none", "The dashboard sort has no inner shadow, like every segmented control in Settings");
    const controlsHeight = await dashboardSettings.locator(".result-controls").evaluate((controls) => controls.getBoundingClientRect().height);
    assert.ok(controlsHeight < 110, `Dashboard controls fit in two rows on desktop (${controlsHeight}px)`);
    assert.equal(await dashboardSort.getByRole("button", { name: "Original" }).getAttribute("aria-pressed"), "true");
    await dashboardSort.getByRole("button", { name: "A–Z" }).click();
    assert.deepEqual(await page.locator('.portfolio-dashboard [data-tile-id]').evaluateAll((tiles) => tiles.map((tile) => tile.dataset.tileId)),
        ["activities", "contributors", "identifiers", "organizations", "statuses", "top-topics"]);
    await waitForSavedLayout(page, (layout) => layout.order[1] === "contributors");
    await dashboardSort.getByRole("button", { name: "Z–A" }).click();
    assert.deepEqual(await page.locator('.portfolio-dashboard [data-tile-id]').evaluateAll((tiles) => tiles.map((tile) => tile.dataset.tileId)),
        ["top-topics", "statuses", "organizations", "identifiers", "contributors", "activities"]);
    await waitForSavedLayout(page, (layout) => layout.order[0] === "top-topics");
    await dashboardSort.getByRole("button", { name: "Original" }).click();
    assert.deepEqual(await page.locator('.portfolio-dashboard [data-tile-id]').evaluateAll((tiles) => tiles.map((tile) => tile.dataset.tileId)),
        ["activities", "organizations", "contributors", "top-topics", "statuses", "identifiers"]);
    await waitForSavedLayout(page, (layout) => layout.order[1] === "organizations");
    await page.getByRole("button", { name: "Remove Organizations" }).click();
    assert.equal(await page.locator('.portfolio-dashboard [data-tile-id="organizations"]').count(), 0);
    await waitForSavedLayout(page, (layout) => layout.hidden.includes("organizations"));
    const metricWidth = () => page.locator('.metric[data-tile-id="activities"]').evaluate((tile) => tile.getBoundingClientRect().width);
    assert.ok(Math.abs(await metricWidth() - wideMetric.width) < 1, "Hiding a number tile leaves the others at their size");
    await page.getByRole("button", { name: "Remove Contributors" }).click();
    assert.ok(Math.abs(await metricWidth() - wideMetric.width) < 1, "The last number tile keeps its size");
    await addTiles(page, "Organizations", "Contributors");
    assert.equal(await page.locator(".portfolio-dashboard [data-tile-id]").count(), 6);
    await waitForSavedLayout(page, (layout) => layout.hidden.length === 0);
    await page.getByRole("button", { name: "Remove Organizations" }).click();
    await waitForSavedLayout(page, (layout) => layout.hidden.includes("organizations"));
    await dashboardSort.getByRole("button", { name: "A–Z" }).click();
    await waitForSavedLayout(page, (layout) => layout.order[1] === "contributors");
    await dashboardSort.getByRole("button", { name: "Original" }).click();
    assert.equal(await page.locator('.portfolio-dashboard [data-tile-id="organizations"]').count(), 0, "Restoring order preserves tile visibility");
    await waitForSavedLayout(page, (layout) => layout.order[1] === "organizations");
    await addTiles(page, "Organizations");
    assert.equal(await page.locator('.portfolio-dashboard [data-tile-id="organizations"]').count(), 1);
    await waitForSavedLayout(page, (layout) => !layout.hidden.includes("organizations"));
    const projectListing = await page.locator(".catalog-activity-section").boundingBox();
    const dashboardActionsBounds = await dashboardSettings.boundingBox();
    assert.ok(projectListing && dashboardActionsBounds && dashboardActionsBounds.y - (projectListing.y + projectListing.height) >= 24, "Dashboard controls have space above the project listing");
    assert.equal(await page.locator(".dashboard-tile-controls").count(), 6);
    const tileBounds = await page.locator('.dashboard-slot:has([data-tile-id="activities"])').evaluate((slot) => {
        const tile = slot.querySelector(".dashboard-tile").getBoundingClientRect();
        const controls = slot.querySelector(".dashboard-tile-controls").getBoundingClientRect();
        const title = slot.querySelector(".dashboard-tile-title").getBoundingClientRect();
        return { inside: controls.top >= tile.top && controls.left >= tile.left && controls.right <= tile.right, above: controls.bottom <= title.top, top: controls.top - tile.top, right: tile.right - controls.right };
    });
    assert.ok(tileBounds.inside && tileBounds.above && tileBounds.top <= 12 && tileBounds.right <= 12, `Tile controls sit in the top right corner, above the title: ${JSON.stringify(tileBounds)}`);
    await page.evaluate(() => window.acornChrome.notifications.dismiss());
    // Centred, so the drop tile is on screen as well as the handle now that the dashboard sits lower on the page.
    await page.locator('.dashboard-slot:has([data-tile-id="contributors"])').evaluate((slot) => slot.scrollIntoView({ block: "center" }));
    await page.getByRole("button", { name: "Drag Activities to reorder" }).dragTo(page.locator('.dashboard-slot:has([data-tile-id="contributors"])'));
    assert.deepEqual(await page.locator('.portfolio-dashboard [data-tile-id]').evaluateAll((tiles) => tiles.map((tile) => tile.dataset.tileId)),
        ["organizations", "contributors", "activities", "top-topics", "statuses", "identifiers"]);
    await waitForSavedLayout(page, (layout) => layout.order[2] === "activities");
    const newDashboardPage = page.context().waitForEvent("page");
    await page.getByRole("link", { name: "Open dashboard in new tab" }).click();
    const dashboardPage = await newDashboardPage;
    await dashboardPage.getByRole("heading", { name: "Dashboard", exact: true }).waitFor();
    assert.equal(new URL(dashboardPage.url()).pathname, `${prefix}/dashboard`);
    assert.equal(new URL(dashboardPage.url()).search, "?source=portfolio", "The new tab names the current source");
    await dashboardPage.waitForFunction(() => document.querySelectorAll('.portfolio-dashboard [data-tile-id]').length === 6 && document.querySelector('.portfolio-dashboard [data-tile-id]')?.dataset.tileId === "organizations");
    assert.equal(await dashboardPage.locator(".catalog-activity-section,.dashboard-open,.dashboard-tile-controls").count(), 0, "The new tab shows the dashboard without the project listing or any way to change it");
    const activityCount = await page.locator('.metric[data-tile-id="activities"] strong').textContent();
    await dashboardPage.waitForFunction((count) => document.querySelector('.metric[data-tile-id="activities"] strong')?.textContent === count, activityCount);
    await page.getByRole("button", { name: "Remove Organizations" }).click();
    await dashboardPage.locator('.portfolio-dashboard [data-tile-id="organizations"]').waitFor({ state: "detached" });
    await addTiles(page, "Organizations");
    await dashboardPage.locator('.portfolio-dashboard [data-tile-id="organizations"]').waitFor();
    await dashboardPage.close();
    await page.setViewportSize({ width: 800, height: 720 });
    assert.equal(await page.locator(".portfolio-dashboard").evaluate((dashboard) => getComputedStyle(dashboard).gridTemplateColumns.split(" ").length), 2, "The customized dashboard gives drag controls room on a mid-size screen");
    assert.ok((await numberTile(page, "activities")).readable, "Number tiles stay readable while editing on mid-size screens");
    assert.ok(await page.locator(".dashboard-slot").evaluateAll((slots) => slots.every((slot) => {
        const tile = slot.querySelector(".dashboard-tile").getBoundingClientRect();
        const controls = slot.querySelector(".dashboard-tile-controls").getBoundingClientRect();
        return controls.left >= tile.left && controls.right <= tile.right;
    })), "Drag controls stay inside tiles on a mid-size screen");
    // Tall enough to show a tile and the empty rows below the last one together.
    await page.setViewportSize({ width: 1280, height: 1400 });
    await settledDashboard(page);
    const arrange = page.getByRole("button", { name: "Place freely" });
    await arrange.click();
    assert.equal(await arrange.getAttribute("aria-pressed"), "true");
    const activitiesCell = async () => page.locator('.dashboard-slot:has([data-tile-id="activities"])').evaluate((slot) => { const style = getComputedStyle(slot); return [style.gridRowStart, style.gridColumnStart].join(); });
    const emptyCell = page.locator('.dashboard-empty-cell[data-grid-cell="9-5"]');
    await emptyCell.waitFor({ state: "visible" });
    const organizationsPlace = await tilePlaces(page).then((places) => places.organizations);
    await page.getByRole("button", { name: "Drag Activities to place" }).dragTo(emptyCell);
    assert.equal(await activitiesCell(), "9,5", "A tile drops into one column of the grid");
    await waitForSavedLayout(page, (layout) => layout.cells.activities?.row === 9 && layout.cells.activities.column === 5);
    assert.equal(await page.locator('.dashboard-empty-cell[data-grid-cell="1-9"]').count(), 1, "The place a tile leaves stays empty");
    assert.deepEqual((await tilePlaces(page)).organizations, organizationsPlace, "Placing one tile leaves the others where they are");
    await arrange.click();
    assert.equal(await arrange.getAttribute("aria-pressed"), "false");
    assert.equal(await activitiesCell(), "9,5", "Free placement remains after exiting arrange mode");
    const placedFreely = await tilePlaces(page);
    await page.setViewportSize({ width: 800, height: 720 });
    await settledDashboard(page);
    assert.equal(await activitiesCell(), "span 2,span 1", "Narrow dashboards use automatic placement");
    await page.setViewportSize({ width: 1280, height: 1400 });
    await settledDashboard(page);
    assert.deepEqual(await tilePlaces(page), placedFreely, "Free placement returns after visiting a narrower width");
    await page.reload();
    await waitForServices(page);
    await page.locator('.portfolio-dashboard[data-positioned=true] [data-tile-id="activities"]').waitFor();
    await settledDashboard(page);
    assert.deepEqual(await tilePlaces(page), placedFreely, "Free placement survives a reload");
    assert.ok(await page.locator(".dashboard-tile-controls").count() > 0, "A reload keeps the tile controls that Settings shows");
    await showControls(page);
    await showDashboardLayout(page, { order: originalTiles, cells: { activities: { row: 1, column: 10 }, identifiers: { row: 9, column: 7 } }, sizes: { activities: { columns: 3, rows: 2 } } });
    assert.ok((await numberTile(page, "activities")).readable, "Three-column number tiles stay readable while editing");
    await sizeButton(page, "Activities").click();
    assert.deepEqual(await page.locator('.dashboard-size-cell[aria-disabled="false"][aria-hidden="false"]').evaluateAll((cells) => [...new Set(cells.filter((cell) => cell.closest('[role="row"]').getAttribute("aria-hidden") === "false").map((cell) => cell.getAttribute("aria-label")))]), ["2 columns by 2 rows", "3 columns by 2 rows"], "Only sizes that fit beside other tiles can be chosen");
    await page.keyboard.press("Escape");
    const beforeResize = await tilePlaces(page);
    await chooseSize(page, "Statuses", 4, 4);
    await waitForSavedLayout(page, (layout) => layout.sizes.statuses?.columns === 4 && layout.sizes.statuses.rows === 4);
    const { statuses: smaller, ...unchanged } = await tilePlaces(page);
    const { statuses: larger, ...others } = beforeResize;
    assert.ok(smaller[2] < larger[2] && smaller[3] > larger[3] && smaller[0] === larger[0] && smaller[1] === larger[1], "A freely placed tile resizes from its own corner");
    assert.deepEqual(unchanged, others, "Resizing a freely placed tile moves no other tile");
    await page.evaluate((key) => {
        const position = (row, column) => ({ row, column });
        const positions = { activities: position(1, 4), organizations: position(1, 1), contributors: position(1, 2), "top-topics": position(2, 1), statuses: position(3, 3), identifiers: position(5, 1) };
        const text = JSON.stringify({ schema: 1, pages: { portfolio: { order: Object.keys(positions), hidden: ["contributors"], positions } } });
        localStorage.setItem(key, text);
        window.dispatchEvent(new StorageEvent("storage", { key, newValue: text, storageArea: localStorage }));
    }, layoutKey);
    await page.locator('.portfolio-dashboard [data-tile-id="contributors"]').waitFor({ state: "detached" });
    const upgraded = await page.locator(".dashboard-slot").evaluateAll((slots) => Object.fromEntries(slots.map((slot) => { const style = getComputedStyle(slot); return [slot.querySelector(".dashboard-tile").dataset.tileId, `${style.gridRow} ${style.gridColumn}`]; })));
    assert.deepEqual(upgraded, { organizations: "1 / span 2 1 / span 3", activities: "1 / span 2 10 / span 3", "top-topics": "3 / span 6 1 / span 6", statuses: "9 / span 3 7 / span 6", identifiers: "14 / span 3 1 / span 6" }, "A version 1 layout keeps its columns, rows, gaps and hidden tiles");
    await dashboardSort.getByRole("button", { name: "Original" }).click();
    await waitForSavedLayout(page, (layout) => layout.order[0] === "activities" && layout.hidden.join() === "contributors");
    assert.deepEqual((await savedLayout(page)).cells, {}, "Original clears free positions");
    await addTiles(page, "Contributors");
    await page.locator('.portfolio-dashboard [data-tile-id="contributors"]').waitFor();
    await page.setViewportSize({ width: 1280, height: 720 });
    await settledDashboard(page);
    await page.getByRole("button", { name: "Reset dashboard" }).click();
    await page.waitForFunction((key) => !localStorage.getItem(key), layoutKey);
    const defaultPlaces = await tilePlaces(page);
    await chooseSize(page, "Contributors", 6, 2);
    await waitForSavedLayout(page, (layout) => layout.sizes.contributors.columns === 6);
    const packedResize = await tilePlaces(page);
    assert.ok(packedResize.contributors[1] > packedResize.organizations[1] && packedResize.contributors[2] > defaultPlaces.contributors[2], "A packed tile grows onto the next row and the rest follow");
    assert.deepEqual(originalTiles.filter((id) => id !== "contributors").filter((id) => packedResize[id][2] !== defaultPlaces[id][2]), [], "Resizing one tile leaves the width of the others alone");
    await chooseSize(page, "Contributors", 4, 2);
    await waitForSavedLayout(page, (layout) => layout.sizes.contributors.columns === 4);
    assert.deepEqual(await tilePlaces(page), defaultPlaces);
    await page.getByRole("button", { name: "Move Statuses up" }).click();
    assert.deepEqual(await page.locator('.portfolio-dashboard [data-tile-id]').evaluateAll((tiles) => tiles.map((tile) => tile.dataset.tileId)).then((ids) => ids.slice(3, 5)), ["statuses", "top-topics"]);
    assert.equal(await page.locator(".portfolio-dashboard").evaluate((dashboard) => getComputedStyle(dashboard).gridTemplateColumns.split(" ").length), 12, "A desktop has twelve columns");
    const metricRows = await page.locator('.portfolio-dashboard .dashboard-slot:has(.metric)').evaluateAll((slots) => slots.map((slot) => {
        const bounds = slot.getBoundingClientRect();
        return { top: bounds.top, left: bounds.left };
    }));
    assert.equal(metricRows.length, 3);
    assert.ok(metricRows.every(({ top }, index) => Math.abs(top - metricRows[0].top) < 1 && (index === 0 || metricRows[index - 1].left < metricRows[index].left)), "Three number tiles share one row after customization");
    const dashboardNotice = page.locator(".notifications .notification").last();
    assert.match(await dashboardNotice.locator(".notification-text").textContent(), /Moved Statuses up/);
    assert.equal(await dashboardNotice.getAttribute("data-kind"), "success", "Dashboard changes use the success icon");
    const notificationIcon = await dashboardNotice.locator(".notification-icon-success .nav-icon").boundingBox();
    const notificationBounds = await dashboardNotice.boundingBox();
    assert.ok(notificationIcon && notificationBounds && Math.abs(notificationIcon.y + notificationIcon.height / 2 - notificationBounds.y - notificationBounds.height / 2) < 1, "Notification icons are vertically centered");
    const dashboardToast = await dashboardNotice.boundingBox();
    const notificationViewport = await page.evaluate(() => ({ width: document.documentElement.getBoundingClientRect().width, height: innerHeight }));
    assert.ok(dashboardToast && dashboardToast.x + dashboardToast.width >= notificationViewport.width - 25 && dashboardToast.y + dashboardToast.height >= notificationViewport.height - 80, `Dashboard change appears in the bottom right notification: ${JSON.stringify({ dashboardToast, notificationViewport })}`);
    await page.evaluate(() => window.acornChrome.notifications.notify("Second timed notification"));
    const stacked = await page.locator(".notifications .notification").evaluateAll((notices) => notices.slice(-2).map((notice) => notice.getBoundingClientRect().toJSON()));
    assert.ok(stacked.length === 2 && stacked[0].bottom + 7 <= stacked[1].top, "Timed notifications stack vertically without overlapping");
    const timedNotice = page.locator(".notifications .notification", { hasText: "Second timed notification" });
    await timedNotice.getByRole("button", { name: "Dismiss notification" }).click();
    await timedNotice.waitFor({ state: "detached" });
    assert.match(await page.locator(".notifications .notification").last().locator(".notification-text").textContent(), /Moved Statuses up/, "Dismissing one notification keeps the older one");
    await page.locator(".notifications .notification").first().waitFor({ state: "hidden", timeout: 8000 });
    await page.getByRole("button", { name: "Move Statuses down" }).focus();
    await page.keyboard.press("Enter");
    await waitForSavedLayout(page, (layout) => layout.order[4] === "statuses");
    await page.getByRole("button", { name: "Remove Top topics" }).click();
    assert.equal(await page.locator('.portfolio-dashboard [data-tile-id="top-topics"]').count(), 0);
    const focused = (name) => page.waitForFunction((label) => (document.activeElement?.getAttribute("aria-label") ?? document.activeElement?.textContent) === label, name);
    await focused("Remove Statuses");
    await waitForSavedLayout(page, (layout) => layout.hidden.includes("top-topics"));
    await waitForServices(page);
    const layoutAsset = /\/dashboard-layout(?:-dxh[^/]+)?\.js$/;
    await page.route(layoutAsset, async (route) => { await setTimeout(1000); await route.continue(); });
    await page.reload({ waitUntil: "domcontentloaded" });
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    // Read in one step: once the layout loads, it removes this hidden tile and its button.
    const enabledEarly = await page.evaluate(() => !window.acornDashboardLayout && document.querySelector('button[aria-label="Remove Top topics"]')?.disabled === false);
    assert.equal(enabledEarly, false, "Tile controls wait for saved layout restoration");
    await page.waitForFunction(() => Boolean(window.acornDashboardLayout));
    await page.unroute(layoutAsset);
    await waitForServices(page);
    await page.locator('.portfolio-dashboard [data-tile-id="top-topics"]').waitFor({ state: "detached" });
    await showControls(page);
    await addTiles(page, "Top topics");
    assert.equal(await page.locator('.portfolio-dashboard [data-tile-id="top-topics"]').count(), 1);
    assert.equal(await page.locator(".dashboard-tile-controls").count(), 6);
    for (const tile of ["Activities", "Organizations", "Contributors", "Top topics", "Statuses", "Identifiers"]) await page.getByRole("button", { name: `Remove ${tile}` }).click();
    assert.match(await page.locator(".portfolio-dashboard .empty").textContent(), /No tiles on the dashboard/);
    await focused("Add tiles");
    const emptyDashboard = await page.locator(".portfolio-dashboard").boundingBox();
    const emptyState = await page.locator(".portfolio-dashboard .empty").boundingBox();
    assert.ok(emptyDashboard && emptyState && Math.abs(emptyDashboard.width - emptyState.width) < 1, "The empty dashboard message spans the grid");
    assert.ok(await page.locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)").count() > 0, "Removing tiles preserves source data");
    await waitForSavedLayout(page, (layout) => layout.hidden.length === 6);
    await addTiles(page, "Activities", "Organizations", "Contributors", "Top topics", "Statuses", "Identifiers");
    assert.deepEqual(await shownOrder(page), originalTiles, "Tiles that are added again return to their places");
    await waitForSavedLayout(page, (layout) => layout.hidden.length === 0);
    await page.getByRole("button", { name: "Remove Activities" }).click();
    await waitForSavedLayout(page, (layout) => layout.hidden.length === 1);
    await page.getByRole("button", { name: "Reset dashboard" }).click();
    assert.equal(await page.locator(".portfolio-dashboard [data-tile-id]").count(), 6);
    assert.equal(await dashboardSort.getByRole("button", { name: "Original" }).getAttribute("aria-pressed"), "true");
    assert.match(await page.locator(".notifications .notification").last().locator(".notification-text").textContent(), /Dashboard layout reset/);
    assert.equal(await page.getByRole("button", { name: "Reset dashboard" }).isDisabled(), true);
    await page.waitForFunction(() => !localStorage.getItem("acorn.v1.layout.dashboard"));
    // Tiles beyond the default ones, in their smallest sizes.
    const smallTiles = { "unique-identifiers": { columns: 2, rows: 2 }, outputs: { columns: 2, rows: 2 } };
    for (const id of ["technology", "partners", "organization-activities", "open-source"]) smallTiles[id] = { columns: 4, rows: 4 };
    await showDashboardLayout(page, { order: [...Object.keys(smallTiles), ...originalTiles], hidden: originalTiles, sizes: smallTiles });
    // Category colors stand out from the tile in every theme, and a gap separates each slice from the next.
    const contrasts = await page.evaluate(() => {
        const workspace = document.querySelector(".workspace");
        const [theme, accent] = [workspace.getAttribute("data-theme"), workspace.getAttribute("data-grid-accent")];
        const probe = document.createElement("div");
        probe.className = "donut-content";
        probe.style.transition = "none";
        document.querySelector(".dashboard-tile-content").append(probe);
        const canvas = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
        const luminance = (name) => {
            probe.style.backgroundColor = `var(${name})`;
            canvas.clearRect(0, 0, 1, 1);
            canvas.fillStyle = getComputedStyle(probe).backgroundColor;
            canvas.fillRect(0, 0, 1, 1);
            const [red, green, blue] = [...canvas.getImageData(0, 0, 1, 1).data].slice(0, 3).map((part) => part / 255).map((part) => part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4);
            return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
        };
        const names = [...Array(8).keys()].map((index) => `--category-${index}`).concat("--status-active", "--status-canceled", "--status-completed", "--status-paused", "--muted");
        const measured = ["dark", "light", "retro", "uswds", "grid"].flatMap((name) => {
            workspace.setAttribute("data-theme", name);
            workspace.setAttribute("data-color-scheme", window.acornThemes.find(({ id }) => id === name).colorScheme);
            const card = luminance("--card");
            return names.map((color) => {
                const own = luminance(color);
                return [`${name} ${color}`, (Math.max(own, card) + 0.05) / (Math.min(own, card) + 0.05)];
            });
        });
        probe.remove();
        workspace.setAttribute("data-theme", theme);
        workspace.setAttribute("data-color-scheme", window.acornThemes.find(({ id }) => id === theme).colorScheme);
        if (accent) workspace.setAttribute("data-grid-accent", accent);
        return measured;
    });
    assert.deepEqual(contrasts.filter(([, contrast]) => contrast < 3), [], "Chart colors have at least 3:1 contrast with the tile");
    const addedTile = (id) => page.locator(`[data-tile-id="${id}"]`);
    assert.equal(await addedTile("unique-identifiers").locator(".dashboard-tile-heading > .small").textContent(), "7 types");
    assert.equal(await addedTile("outputs").locator(".metric-value").textContent(), "0");
    assert.deepEqual(await addedTile("technology").locator(".count-bars > li").evaluateAll((bars) => bars.slice(0, 3).map((bar) => bar.textContent)), ["python4", "slurm3", "cuda2"], "Technologies rank by the activities that name them");
    await addedTile("partners").getByText("No partners in these activities").waitFor();
    assert.equal(await addedTile("organization-activities").locator(".count-bars > li").count(), 6);
    const sources = await addedTile("open-source").locator(".donut-slice").evaluateAll((slices) => slices.map((slice) => slice.getAttribute("aria-label")));
    assert.deepEqual(sources, ["Other terms: 5 activities, 45%", "Open source: 4 activities, 36%", "Closed source: 2 activities, 18%"]);
    // Element boxes, because the scrollable size counts a font's line height, which is larger than the digits.
    const overflowing = await page.locator(".dashboard-tile-content").evaluateAll((contents) => contents.flatMap((content) => {
        const tile = content.getBoundingClientRect();
        const outside = [...content.querySelectorAll("*")].filter((node) => {
            const box = node.getBoundingClientRect();
            return box.bottom > tile.bottom + 1 || box.right > tile.right + 1;
        });
        return outside.map((node) => `${content.closest("[data-tile-id]").dataset.tileId} ${node.className || node.tagName}`);
    }));
    assert.deepEqual(overflowing, [], "Small tiles hold their content");
    await showDashboardLayout(page, { order: originalTiles });
    const statuses = page.locator('[data-tile-id="statuses"]');
    await showControls(page);
    const formsOf = (tile) => page.getByRole("group", { name: `Show ${tile} as` });
    const formNames = (tile) => formsOf(tile).getByRole("button").evaluateAll((forms) => forms.map((form) => [form.getAttribute("aria-label"), form.querySelectorAll("svg").length, form.textContent.trim()]));
    assert.deepEqual(await formNames("Statuses"), [["Donut", 1, ""], ["Bars", 1, ""], ["Table", 1, ""]], "Chart types are icons with names");
    assert.deepEqual(await formNames("Top topics").then((forms) => forms.map(([name]) => name)), ["Bars", "Table"]);
    const showStatusesAs = (form) => formsOf("Statuses").getByRole("button", { name: form, exact: true }).click();
    const statusCounts = await statuses.locator(".donut-legend-row").allInnerTexts();
    const statusPlace = (await tilePlaces(page)).statuses;
    assert.ok(statusPlace);
    await showStatusesAs("Bars");
    assert.equal(await formsOf("Statuses").getByRole("button", { name: "Bars" }).getAttribute("aria-pressed"), "true");
    const oneLine = (texts) => texts.map((text) => text.trim().split(/\s+/).join(" "));
    assert.deepEqual(oneLine(await statuses.locator(".count-bars > li").allInnerTexts()), oneLine(statusCounts));
    await showStatusesAs("Table");
    assert.deepEqual(oneLine(await statuses.locator("tbody tr").allInnerTexts()), oneLine(statusCounts));
    assert.equal(await statuses.getByRole("region", { name: "Statuses table" }).count(), 1);
    assert.deepEqual((await tilePlaces(page)).statuses, statusPlace, "Another chart form keeps the tile's place and size");
    await page.reload();
    await waitForServices(page);
    assert.equal(await statuses.getAttribute("data-form"), "table", "The chart form is saved");
    await showControls(page);
    await showStatusesAs("Donut");
    await statuses.locator(".donut-chart").waitFor();
    assert.ok(!(await page.evaluate((key) => localStorage.getItem(key), layoutKey)).includes("form"), "The default form is not saved");
    const dataSource = page.getByRole("group", { name: "Dashboard source" });
    assert.equal(await page.locator(".dashboard-source > .muted").textContent(), "Source");
    const counted = page.locator(".dashboard-counted");
    const tileCounts = () => page.locator(".portfolio-dashboard").evaluate((dashboard) => ({ activities: dashboard.querySelector('[data-tile-id="activities"] .metric-value').textContent, statuses: dashboard.querySelector('[data-tile-id="statuses"] .donut-center strong').textContent }));
    const portfolioCounts = await tileCounts();
    assert.equal(await counted.textContent(), `${portfolioCounts.activities} activities`);
    await dataSource.getByRole("button", { name: "Bookmarks" }).click();
    await page.getByText(/^No bookmarks yet/).waitFor();
    assert.equal(await page.locator(".portfolio-dashboard").count(), 0, "An empty source shows advice instead of tiles of zeros");
    assert.equal(await tileControls.getByRole("button", { name: "Show" }).isDisabled(), true);
    const bookmarkToggles = page.locator(".catalog-activity-section .planning-bookmark-toggle");
    await bookmarkToggles.nth(0).click();
    await bookmarkToggles.nth(1).click();
    await counted.getByText("2 bookmarked activities", { exact: true }).waitFor();
    assert.deepEqual(await tileCounts(), { activities: "2", statuses: "2" }, "Every tile counts the bookmarks");
    await page.evaluate(() => {
        const key = "acorn.v1.bookmarks.portfolio";
        localStorage.setItem(key, JSON.stringify([{ activity: "missing/index.json" }, ...JSON.parse(localStorage.getItem(key))]));
    });
    await page.reload();
    await waitForServices(page);
    await counted.getByText("2 bookmarked activities · 1 not loaded", { exact: true }).waitFor();
    await openSettings(page);
    assert.equal(await dataSource.getByRole("button", { name: "Bookmarks" }).getAttribute("aria-pressed"), "true", "The last source is the default for the next visit");
    const activitySearch = page.getByRole("searchbox", { name: "Search activities" });
    await activitySearch.fill("zzqqxx");
    await page.locator(".catalog-activity-section").waitFor({ state: "detached" });
    assert.deepEqual(await tileCounts(), { activities: "2", statuses: "2" }, "Bookmarks ignore the search");
    await dataSource.getByRole("button", { name: "Portfolio" }).focus();
    await page.keyboard.press("Enter");
    await page.getByText("No validated activities match the search and filters.").waitFor();
    assert.equal(await counted.textContent(), `0 of ${portfolioCounts.activities} activities`);
    await activitySearch.fill("");
    await counted.getByText(`${portfolioCounts.activities} activities`, { exact: true }).waitFor();
    assert.deepEqual(await tileCounts(), portfolioCounts, "Portfolio counts every matching activity again");
    await checkMouseDragging(page);
    await checkFreeDragging(page);
    await checkKeyboardEditing(page);
    await checkTilePicker(page);
    await checkTileSizes(page);
    await checkTilePopups(page);
    await checkEveryTile(page);
    await checkDashboardAppearance(page);
    await checkDashboardTab(page);
    await showDashboardLayout(page, { order: originalTiles });
    await page.evaluate(() => localStorage.removeItem("acorn.v1.layout.dashboard"));
    if (engine === "chromium") await checkRestyling(page);
    if (engine === "chromium") await checkTouchDragging(browser, `${origin}${prefix}`);
    // The sample dates every JSON activity, and coverage counts filled fields.
    await showDashboardLayout(page, { order: ["logbook-entries", "coverage", ...originalTiles], hidden: originalTiles });
    const sampleEntries = page.locator('[data-tile-id="logbook-entries"]');
    assert.ok(await sampleEntries.locator(".trend-point").count() > 12, "The sample has more than a year of logbook entries");
    const coverage = page.locator('[data-tile-id="coverage"]');
    const fields = await coverage.locator("li").evaluateAll((rows) => rows.map((row) => [row.querySelector(".count-label").textContent, row.querySelector(".coverage-value").textContent]));
    assert.deepEqual(fields.map(([label]) => label), ["DOI", "Contributor ORCID", "Funder", "Dates", "Outputs", "Image"]);
    assert.equal(await sampleEntries.locator(".dashboard-tile-content > p").innerText(), "1 of 11 activities has no logbook entry.");
    assert.deepEqual(fields.map(([, value]) => value), ["11 100%", "11 100%", "0 0%", "11 100%", "0 0%", "10 91%"], "Coverage gives each count and share");
    // Recent updates open their activity, and closing it returns to the entry.
    await showDashboardLayout(page, { order: ["recent-updates", ...originalTiles], hidden: originalTiles });
    const updates = page.locator('[data-tile-id="recent-updates"]');
    const dates = await updates.locator("time").evaluateAll((times) => times.map((time) => Date.parse(time.dateTime)));
    assert.ok(dates.length === 4 && dates.every((date, index) => index === 0 || date <= dates[index - 1]), `The four newest entries come first: ${dates}`);
    assert.equal(await updates.locator(".dashboard-tile-heading .muted").innerText(), "latest 4 of 30");
    const update = updates.locator(".update").nth(1);
    const updated = await update.locator(".update-title").innerText();
    await update.focus();
    await page.keyboard.press("Enter");
    const opened = page.locator(".details-drawer");
    await opened.getByText(updated, { exact: true }).first().waitFor();
    await page.keyboard.press("Escape");
    await opened.waitFor({ state: "hidden" });
    await page.waitForFunction((button) => document.activeElement === button, await update.elementHandle());
    // Trends from an activity with a logbook, a start date and outputs.
    const datedPage = await browser.newPage({ viewport: { width: 1280, height: 900 } });
    datedPage.setDefaultTimeout(15000);
    await datedPage.goto(`${origin}${prefix}/`);
    const chooser = datedPage.waitForEvent("filechooser");
    await datedPage.locator('[data-workspace-drop="true"] button').click();
    await (await chooser).setFiles({ name: "index.json", mimeType: "application/json", buffer: await readFile(new URL("../assets/examples/computing.json", import.meta.url)) });
    await datedPage.locator('nav a[title="Portfolio"]').click();
    await datedPage.locator(".portfolio-dashboard [data-tile-id]").first().waitFor();
    const trendTiles = ["logbook-entries", "activity-starts", "output-years"];
    await showDashboardLayout(datedPage, { order: [...trendTiles, ...originalTiles], hidden: originalTiles });
    const entries = datedPage.locator('[data-tile-id="logbook-entries"]');
    const months = await entries.locator("tbody tr").evaluateAll((rows) => rows.map((row) => [row.cells[0].textContent, row.cells[1].textContent]));
    assert.deepEqual([months.length, months[0], months.at(-1)], [32, ["Feb 2024", "1"], ["Sep 2026", "1"]], "Every month between the first and last entry is listed");
    assert.equal(months.filter(([, count]) => count === "0").length, 29, "Months without entries count as zero");
    assert.equal(await entries.locator(".trend-point").count(), 32);
    assert.deepEqual(await entries.locator(".trend-periods span").allTextContents(), ["Feb 2024", "May 2025", "Sep 2026"]);
    const plot = await entries.locator(".trend-plot").evaluate((node) => {
        const [area, line] = [node, node.querySelector(".trend-line")].map((shape) => shape.getBoundingClientRect());
        return { width: line.width / area.width, height: line.height / area.height, high: area.height };
    });
    assert.ok(Math.abs(plot.width - 1) < 0.02 && Math.abs(plot.height - 1) < 0.02 && plot.high > 90, `The line fills its plot: ${JSON.stringify(plot)}`);
    assert.deepEqual(await datedPage.locator('[data-tile-id="output-years"] tbody tr').allInnerTexts().then((rows) => rows.map((row) => row.split(/\s+/))), [["2026", "4"]]);
    await showControls(datedPage);
    await datedPage.getByRole("group", { name: "Show Logbook entries as" }).getByRole("button", { name: "Table" }).click();
    assert.equal(await entries.getByRole("region", { name: "Logbook entries table" }).locator("tbody tr").count(), 32);
    await datedPage.close();
    await page.evaluate(() => localStorage.setItem("acorn.v1.bookmarks.portfolio", "[]"));
    await page.reload();
    await waitForServices(page);
    await page.locator(".portfolio-dashboard [data-tile-id]").first().waitFor();
    await showControls(page);
    const numberTiles = originalTiles.slice(0, 3);
    const dashboardLayouts = [
        { name: "default", least: 90, layout: { order: originalTiles, hidden: [] } },
        { name: "reordered", least: 75, layout: { order: ["statuses", "activities", "top-topics", "organizations", "identifiers", "contributors"], hidden: [] } },
        ...originalTiles.map((id) => ({ name: `without ${id}`, least: numberTiles.includes(id) ? 90 : 75, layout: { order: originalTiles, hidden: [id] } })),
    ];
    for (const width of [390, 820, 1440, 2000]) {
        await page.setViewportSize({ width, height: 900 });
        await settledDashboard(page);
        const measured = {};
        for (const { name, least, layout } of dashboardLayouts) {
            await showDashboardLayout(page, layout);
            const geometry = await dashboardGeometry(page);
            measured[name] = geometry;
            assert.deepEqual(geometry.problems, [], `Dashboard tiles stay in place at ${width}px, ${name}`);
            assert.ok(geometry.covered >= (width >= 820 ? least : 75), `The ${name} dashboard covers its grid at ${width}px: ${JSON.stringify(geometry)}`);
            const resized = Object.entries(geometry.sizes).filter(([id, size]) => Math.abs(size - measured.default.sizes[id]) > 1).map(([id, size]) => `${id}: ${measured.default.sizes[id]}px to ${size}px`);
            assert.deepEqual(resized, [], `No tile changes width at ${width}px, ${name}`);
            if (name === "default" && width === 1440) {
                const [, , topicsWidth, topicsHeight] = (await tilePlaces(page))["top-topics"];
                assert.ok(Math.abs(topicsWidth - topicsHeight) <= 2, `Tiles with as many rows as columns are square on a desktop: ${topicsWidth} by ${topicsHeight}`);
                const unused = await topics.evaluate((tile) => tile.getBoundingClientRect().bottom - tile.querySelector(".count-more").getBoundingClientRect().bottom);
                assert.ok(unused <= 24, `Bars use the full height of their tile (${unused}px left)`);
                const filled = await page.locator(".metric").first().evaluate((tile) => tile.querySelector(".metric-value").getBoundingClientRect().height / tile.querySelector(".dashboard-tile-content").getBoundingClientRect().height);
                assert.ok(filled >= 0.8 && filled <= 1.01, `A number fills the space below its title (${Math.round(filled * 100)}%)`);
            }
            if (width === 1440) {
                const packed = await tilePlaces(page);
                await arrange.click();
                assert.equal(await page.locator(".portfolio-dashboard").getAttribute("data-positioned"), "true");
                assert.deepEqual(await tilePlaces(page), packed, `Place freely starts where the grid already shows each tile, ${name}`);
                await arrange.click();
            }
        }
        if (process.env.ACORN_DASHBOARD_GEOMETRY) console.log(width, JSON.stringify(Object.fromEntries(Object.entries(measured).map(([name, { columns, covered, height }]) => [name, [columns, covered, height]]))));
    }
    await page.getByRole("button", { name: "Reset dashboard" }).click();
    await page.waitForFunction(() => !localStorage.getItem("acorn.v1.layout.dashboard"));
    await page.setViewportSize({ width: 390, height: 844 });
    await page.waitForFunction(() => getComputedStyle(document.querySelector("main")).marginLeft === "0px");
    assert.equal(await page.locator('.portfolio-dashboard [data-tile-id]').evaluateAll((tiles) => tiles.map((tile) => tile.dataset.tileId).join(",")), "activities,organizations,contributors,top-topics,statuses,identifiers");
    assert.ok((await numberTile(page, "activities")).readable, "Number tiles stay readable while editing on a phone");
    const narrowDonut = await page.locator('[data-tile-id="statuses"]').evaluate((tile) => {
        const content = tile.querySelector(".donut-content");
        const ring = tile.querySelector(".donut-chart").getBoundingClientRect();
        const legend = tile.querySelector(".donut-legend").getBoundingClientRect();
        const bounds = tile.getBoundingClientRect();
        return { direction: getComputedStyle(content).flexDirection, ringWidth: ring.width, legendTop: legend.top, ringBottom: ring.bottom, tileWidth: bounds.width };
    });
    assert.ok(narrowDonut.direction === "column" && narrowDonut.ringWidth > narrowDonut.tileWidth / 2 && narrowDonut.legendTop >= narrowDonut.ringBottom, "Narrow donut tiles use their width without crowding the legend");
    assert.ok(await taggedRows.locator(".catalog-keywords").evaluateAll((groups) => groups.every((group) => {
        const first = group.querySelector(".catalog-keyword")?.getBoundingClientRect();
        return first && group.getBoundingClientRect().height <= first.height + 1 && getComputedStyle(group).overflowX === "hidden";
    })), "List labels stay clipped to one line on narrow screens");
    assert.ok(await taggedRows.first().locator(".catalog-keywords").evaluate((group) => {
        group.style.width = "48px";
        const clipped = group.scrollWidth > group.clientWidth && getComputedStyle(group).maskImage.includes("linear-gradient");
        group.style.removeProperty("width");
        return clipped;
    }), "Overflowing list labels are clipped beneath the fade");
    assert.ok(await page.locator(".dashboard-tile-controls,.dashboard-settings").evaluateAll((controls) => controls.every((control) => control.scrollWidth <= control.clientWidth && control.getBoundingClientRect().right <= innerWidth)), "Editing controls fit a 390px viewport");
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "The dashboard fits a 390px viewport");
    assert.deepEqual(await page.locator(".dashboard-toolbar").locator("button,a").evaluateAll((controls) => controls.filter((control) => control.checkVisibility()).map((control) => control.getAttribute("aria-label"))), ["Add tile", "Open dashboard in new tab"], "Place freely is offered only on the 12 column grid");
    await showControls(page, false);
    assert.equal(await page.locator(".dashboard-resize-handle").count(), 0, "Hiding the tile controls hides the corners too");
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.evaluate(() => window.acornChrome.theme.choose("dark"));
    assert.equal(await page.locator(".workspace").getAttribute("data-theme"), "dark");
    assert.equal(await page.locator(".portfolio-dashboard [data-tile-id]").count(), 6);
    await page.evaluate(() => window.acornChrome.theme.choose("light"));
    assert.deepEqual(await page.locator('[data-tile-id="identifiers"] .donut-legend-label').allTextContents().then((labels) => [labels[0], labels.at(-1)]), ["DOI", "Other"], "The commonest identifier types are named and the rest are added up");
    assert.equal(await page.locator('[data-tile-id="identifiers"] .donut-slice').count(), await page.locator('[data-tile-id="identifiers"] .donut-legend-row').count(), "Each identifier type has a slice");
    assert.equal(Number(await page.locator('[data-tile-id="identifiers"] .donut-center strong').textContent()),
        (await page.locator('[data-tile-id="identifiers"] .donut-legend-row strong').allTextContents()).map(Number).reduce((sum, count) => sum + count, 0));
    await page.locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)").first().click();
    const drawer = page.getByRole("dialog");
    await drawer.waitFor();
    await drawer.getByRole("tab", { name: "Preview" }).waitFor();
    assert.equal(await drawer.getByRole("button", { name: /View project:/ }).count(), 0);
    await drawer.getByRole("button", { name: "Open in Review", exact: true }).click();
    await drawer.waitFor({ state: "hidden" });
    await page.getByRole("heading", { name: "Review", exact: true }).waitFor();
    await waitForServices(page);
    assert.equal(new URL(page.url()).pathname, `${prefix}/review`);
    assert.deepEqual(await page.locator("#workspace-navigation nav > .nav-heading").allTextContents(), ["WORKSPACE", "METADATA", "ANALYZE", "APPLICATION"]);
    assert.deepEqual(await page.locator("#workspace-navigation nav > a.nav-item .nav-label").evaluateAll((labels) => labels.slice(0, 9).map((label) => label.textContent)), ["Home", "Portfolio", "Planning", "Review", "Format", "Discover", "Inspect", "Compare", "Convert"]);
    const editorLicense = await page.locator('link[title="CodeMirror dependency licenses"]').first().getAttribute("href");
    assert.ok(editorLicense, "The bundled editor exposes its dependency licenses");
    const licenseResponse = await page.request.get(new URL(editorLicense, page.url()).href);
    assert.equal(licenseResponse.status(), 200, "Editor licenses load under the deployment prefix");
    assert.match(await licenseResponse.text(), /@codemirror\//);
    await page.getByRole("button", { name: "Validate", exact: true }).click();
    await page.getByRole("button", { name: "Download result", exact: true }).waitFor();
    const resultActions = page.locator(".results .result-actions");
    assert.deepEqual((await resultActions.getByRole("button").allTextContents()).map((label) => label.trim()), ["Download result"], "Results are copied from their own code blocks");
    const downloadGap = await resultActions.evaluate((bar) => bar.getBoundingClientRect().right - bar.querySelector("button").getBoundingClientRect().right);
    assert.ok(Math.abs(downloadGap) < 1, `Download result sits at the right edge, off by ${downloadGap}px`);
    const resultsSettings = page.locator(".results .result-settings").first();
    assert.equal(await resultsSettings.getAttribute("open"), null, "Results sort and filter controls start collapsed");
    assert.equal(await resultsSettings.locator(".diagnostic-sort").isVisible(), false);
    await resultsSettings.locator("summary").click();
    const selectedResultSort = resultsSettings.locator('.diagnostic-sort button[aria-pressed="true"]').first();
    const unselectedResultSort = resultsSettings.locator('.diagnostic-sort button[aria-pressed="false"]').first();
    assert.equal(await selectedResultSort.evaluate((button) => getComputedStyle(button).borderColor), await resultsSettings.locator('.severity-filters button[aria-pressed="true"]').first().evaluate((button) => getComputedStyle(button).borderColor), "Selected Results sort and filter buttons have the same border");
    assert.notEqual(await selectedResultSort.evaluate((button) => getComputedStyle(button).borderColor), await unselectedResultSort.evaluate((button) => getComputedStyle(button).borderColor), "Selected Results sort buttons have a visible border");
    assert.equal(await selectedResultSort.evaluate((button) => getComputedStyle(button).borderWidth), "1px", "Selected Results sort buttons have a single border");
    assert.equal(await selectedResultSort.evaluate((button) => getComputedStyle(button).outlineStyle), "none", "Selected Results sort buttons have no persistent outline");
    const reviewInput = await page.locator("#content").inputValue();
    const metadataResult = await page.locator(".results").textContent();
    assert.equal(await page.getByRole("tablist", { name: "Review type" }).getByRole("tab").count(), 3);
    for (const mode of ["FAIR assessment", "Readability", "Metadata"]) {
        await page.getByRole("tab", { name: mode, exact: true }).click();
        if (mode === "Metadata") assert.equal(await page.locator(".results").textContent(), metadataResult, "Returning to Metadata keeps its generated result");
        else await page.getByText("Ready when you are").waitFor();
        assert.equal(await page.locator("#content").inputValue(), reviewInput, `${mode} preserves the review input`);
        let fragment = "";
        if (mode === "FAIR assessment") fragment = "#fair";
        else if (mode === "Readability") fragment = "#readability";
        await page.waitForFunction((expected) => location.hash === expected, fragment);
    }
    await page.getByRole("tab", { name: "FAIR assessment", exact: true }).click();
    await page.getByRole("button", { name: "Assess FAIR", exact: true }).click();
    await page.getByRole("button", { name: "Download result", exact: true }).waitFor();
    const fairResult = await page.locator(".results").textContent();
    await page.getByRole("tab", { name: "Metadata", exact: true }).click();
    assert.equal(await page.locator(".results").textContent(), metadataResult, "Review tabs retain separate generated results");
    await page.getByRole("tab", { name: "FAIR assessment", exact: true }).click();
    assert.equal(await page.locator(".results").textContent(), fairResult, "Returning to FAIR keeps its generated result");
    await page.locator('nav a[title="Discover identifiers"]').click();
    await page.getByRole("heading", { name: "Discover identifiers", exact: true }).waitFor();
    await page.getByRole("button", { name: /Use example/ }).click();
    await page.getByRole("button", { name: "Discover identifiers", exact: true }).click();
    await page.locator(".identifier-row").first().waitFor();
    const identifierRow = page.locator(".identifier-row").first();
    for (const name of ["Copy identifier", "Inspect identifier"]) {
        const action = identifierRow.getByRole("button", { name, exact: true });
        assert.equal((await action.textContent()).trim(), "", `${name} uses an icon without visible text`);
        assert.ok((await action.boundingBox()).width <= 32, `${name} fits a compact result row`);
    }
    await page.setViewportSize({ width: 390, height: 844 });
    await page.waitForFunction(() => getComputedStyle(document.querySelector("main")).marginLeft === "0px");
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "Identifier actions fit a 390px viewport");
    await page.setViewportSize({ width: 1280, height: 720 });
    const retainedDiscoverInput = await page.locator("#content").inputValue();
    const retainedDiscoverResult = await page.locator(".results").textContent();
    await page.locator('nav a[title="Review"]').click();
    await page.getByRole("tab", { name: "FAIR assessment", exact: true }).click();
    assert.equal(await page.locator("#content").inputValue(), reviewInput, "Review input survives tool navigation");
    assert.equal(await page.locator(".results").textContent(), fairResult, "Review results survive tool navigation");
    await page.locator('nav a[title="Discover identifiers"]').click();
    assert.equal(await page.locator("#content").inputValue(), retainedDiscoverInput, "Discover input survives tool navigation");
    assert.equal(await page.locator(".results").textContent(), retainedDiscoverResult, "Discover results survive tool navigation");
    await page.locator('nav a[title="Review"]').click();
    await page.getByRole("tab", { name: "Metadata", exact: true }).click();
    await page.waitForFunction(() => location.hash === "");
    await page.getByRole("tab", { name: "FAIR assessment", exact: true }).click();
    await page.waitForFunction(() => location.hash === "#fair");
    await page.reload();
    await waitForServices(page);
    await page.getByRole("tab", { name: "FAIR assessment", exact: true, selected: true }).waitFor();
    await page.getByRole("tab", { name: "Readability", exact: true }).click();
    await page.waitForFunction(() => location.hash === "#readability");
    await page.goBack();
    await page.getByRole("tab", { name: "FAIR assessment", exact: true, selected: true }).waitFor();
    await page.getByRole("tab", { name: "Readability", exact: true }).click();
    await page.waitForFunction(() => location.hash === "#readability");
    await page.reload();
    await waitForServices(page);
    await page.getByRole("tab", { name: "Readability", exact: true, selected: true }).waitFor();
    await page.getByRole("tab", { name: "Metadata", exact: true }).click();
    await page.waitForFunction(() => location.hash === "");
    await page.getByRole("button", { name: /Use example/ }).click();
    const toolSettings = page.locator(".tool-settings");
    assert.equal(await toolSettings.getAttribute("open"), null, "Tool settings start collapsed");
    await toolSettings.locator("summary").first().click();
    const settingLabels = () => toolSettings.locator(".options > .field > span, .options > .check-settings-row legend, .options > .vocabulary-field legend").allTextContents();
    assert.deepEqual(await settingLabels(), ["Standard", "Format", "Skip checks", "Readability metric", "Vocabulary matching"]);
    const standardChoices = toolSettings.locator('.choice-bar[aria-label="Standard"]');
    await standardChoices.getByRole("button", { name: "DCITE", exact: true }).click();
    assert.equal(await page.locator(".vocabulary-choices").count(), 0, "Other standards hide RAD-specific controls");
    assert.deepEqual(await settingLabels(), ["Standard", "Format"]);
    await standardChoices.getByRole("button", { name: "RADS", exact: true }).click();
    assert.deepEqual(await settingLabels(), ["Standard", "Format", "Skip checks", "Readability metric", "Vocabulary matching"]);
    assert.match(await page.locator('.review-modes [role=tab][aria-selected="true"]').first().evaluate((button) => getComputedStyle(button).boxShadow), /inset/, "Selected Review modes have an inner shadow");
    assert.equal(await page.locator('.vocabulary-choices button[aria-pressed="true"]').first().evaluate((button) => getComputedStyle(button).boxShadow), "none", "Selected Vocabulary matching has no inner shadow");
    const vocabularyChoices = page.locator(".vocabulary-choices");
    const vocabularyPositions = await vocabularyChoices.locator("button").evaluateAll((buttons) => buttons.map((button) => button.getBoundingClientRect().left));
    const indicatorBefore = await vocabularyChoices.evaluate((choices) => getComputedStyle(choices, "::before").transform);
    assert.notEqual(await vocabularyChoices.evaluate((choices) => getComputedStyle(choices, "::before").transitionDuration), "0s", "Vocabulary selection indicator animates");
    await vocabularyChoices.getByRole("button", { name: "Relaxed", exact: true }).click();
    await page.waitForTimeout(250);
    assert.notEqual(await vocabularyChoices.evaluate((choices) => getComputedStyle(choices, "::before").transform), indicatorBefore, "Vocabulary selection indicator slides to the selected option");
    assert.deepEqual(await vocabularyChoices.locator("button").evaluateAll((buttons) => buttons.map((button) => button.getBoundingClientRect().left)), vocabularyPositions, "Vocabulary labels stay fixed while selection moves");
    await vocabularyChoices.getByRole("button", { name: "Off", exact: true }).click();
    for (const width of [1280, 320]) {
        await page.setViewportSize({ width, height: 720 });
        if (width === 320) await page.waitForFunction(() => getComputedStyle(document.querySelector("main")).marginLeft === "0px");
        const buttons = await page.locator(".vocabulary-choices button").evaluateAll((items) => items.map((item) => item.getBoundingClientRect()));
        assert.equal(buttons.length, 3, "Research Activity shows all vocabulary options");
        assert.ok(buttons.every((button) => button.top === buttons[0].top), `Vocabulary options stay on one line at ${width}px`);
        assert.ok(buttons.every((button) => button.right <= width), `Vocabulary options fit the viewport at ${width}px`);
    }
    await page.setViewportSize({ width: 390, height: 720 });
    const standardControl = toolSettings.locator(".choice-control").first();
    await page.waitForFunction(() => document.querySelector('.choice-bar[aria-label="Standard"]')?.parentElement?.parentElement?.dataset.overflow === "true");
    const standardBounds = await standardControl.boundingBox();
    assert.ok(standardBounds.x + standardBounds.width <= 390, "Standard choices stay within the phone viewport");
    const mobileChoiceWidths = await standardChoices.locator("button").evaluateAll((buttons) => buttons.map((button) => button.getBoundingClientRect().width));
    assert.ok(mobileChoiceWidths.every((width) => width >= 44), "Mobile Standard options retain usable tap widths");
    assert.equal(await standardChoices.evaluate((bar) => Math.round(parseFloat(getComputedStyle(bar).getPropertyValue('--choice-width')))), Math.round(mobileChoiceWidths.at(-1)), "The sliding selection matches the resized option");
    const visibleStandards = () => standardChoices.evaluate((bar) => {
        const viewport = bar.parentElement.getBoundingClientRect();
        return [...bar.querySelectorAll("button")].filter((button) => {
            const bounds = button.getBoundingClientRect();
            return bounds.left >= viewport.left - 1 && bounds.right <= viewport.right + 1;
        }).map((button) => button.textContent);
    });
    const highlightFollowsSelection = (expected) => page.waitForFunction((expected) => {
        const bar = document.querySelector('.choice-bar[aria-label="Standard"]');
        const selected = bar.querySelector('[aria-pressed="true"]');
        return selected.textContent === expected && Math.abs(parseFloat(bar.style.getPropertyValue('--choice-offset')) - (selected.offsetLeft - bar.querySelector('button').offsetLeft)) < 2;
    }, expected);
    await standardChoices.evaluate((bar) => { bar.parentElement.scrollLeft = bar.parentElement.scrollWidth; });
    await standardChoices.getByRole("button", { name: "TXT", exact: true }).click();
    await highlightFollowsSelection("TXT");
    assert.deepEqual(await visibleStandards(), ["ACRE", "RADS", "TXT"], "Three complete Standard options are visible");
    await standardChoices.getByRole("button", { name: "ACRE", exact: true }).click();
    await highlightFollowsSelection("ACRE");
    await standardChoices.getByRole("button", { name: "RADS", exact: true }).click();
    await highlightFollowsSelection("RADS");
    await standardChoices.getByRole("button", { name: "TXT", exact: true }).click();
    await highlightFollowsSelection("TXT");
    const previousOptions = standardControl.getByRole("button", { name: "Previous Standard options" });
    const nextOptions = standardControl.getByRole("button", { name: "Next Standard options" });
    assert.equal(await nextOptions.isDisabled(), true, "The right arrow is disabled at the last group");
    await previousOptions.click();
    await page.waitForFunction(() => {
        const bar = document.querySelector('.choice-bar[aria-label="Standard"]');
        const stride = bar.children[1].getBoundingClientRect().left - bar.children[0].getBoundingClientRect().left;
        // Paged options sit flush with the edges, so wait until the smooth scroll is within the 1px visibility tolerance.
        return Math.abs(bar.parentElement.scrollLeft - 9 * stride) < 1;
    });
    assert.deepEqual(await visibleStandards(), ["RAiD", "ACRE", "RADS"], "The left arrow moves three options");
    await nextOptions.click();
    await page.waitForFunction(() => {
        const scroll = document.querySelector('.choice-scroll[data-choice-group="Standard"]') ?? document.querySelector('.choice-bar[aria-label="Standard"]')?.parentElement;
        return document.querySelector('.choice-control .choice-arrow:last-child')?.disabled && scroll.scrollWidth - scroll.clientWidth - scroll.scrollLeft < 1;
    });
    assert.deepEqual(await visibleStandards(), ["ACRE", "RADS", "TXT"], "The right arrow restores the last three options");
    await standardControl.locator(".choice-scroll").evaluate((bar) => { bar.scrollLeft = 0; });
    await page.waitForFunction(() => {
        const scroll = document.querySelector('.choice-scroll[data-choice-group="Standard"]');
        return scroll?.scrollLeft <= 4 && scroll.parentElement.querySelector(".choice-arrow")?.disabled;
    });
    assert.equal(await nextOptions.isDisabled(), false, "Next options remain available at the left edge");
    await standardChoices.getByRole("button", { name: "RADS", exact: true }).click();
    await highlightFollowsSelection("RADS");
    const readabilityControls = page.locator(".readability-controls");
    const settingsChoiceWidths = await toolSettings.locator(".choice-control").evaluateAll((controls) => controls.map((control) => Math.round(control.getBoundingClientRect().width)));
    assert.ok(settingsChoiceWidths.every((width) => width === settingsChoiceWidths[0]), "Settings choice controls use the same phone width");
    const mobileMetricBox = await readabilityControls.locator(".choice-control").boundingBox();
    const mobileThresholdBox = await readabilityControls.locator(".integer-stepper").boundingBox();
    assert.ok(mobileThresholdBox.y >= mobileMetricBox.y + mobileMetricBox.height, "Maximum score sits below the metric choices on phones");
    assert.equal(mobileMetricBox.height, mobileThresholdBox.height, "Metric and score controls have matching phone heights");
    const skipRowWidth = await toolSettings.locator(".check-settings-row").evaluate((row) => row.getBoundingClientRect().width);
    const skipChoicesWidth = await toolSettings.locator(".skip-check-choices").evaluate((choices) => choices.getBoundingClientRect().width);
    assert.equal(Math.round(skipChoicesWidth), Math.round(skipRowWidth), "Skip checks fill the narrow Settings row");
    const scoreInput = readabilityControls.locator(".integer-stepper input");
    const initialScore = Number(await scoreInput.inputValue() || await scoreInput.getAttribute("placeholder"));
    await readabilityControls.getByRole("button", { name: "Increase Maximum readability score" }).click();
    assert.equal(Number(await scoreInput.inputValue()), initialScore + 1, "The score's right arrow increments by one");
    await readabilityControls.getByRole("button", { name: "Decrease Maximum readability score" }).click();
    assert.equal(Number(await scoreInput.inputValue()), initialScore, "The score's left arrow decrements by one");
    await page.setViewportSize({ width: 820, height: 720 });
    await standardChoices.getByRole("button", { name: "RAiD", exact: true }).click();
    await highlightFollowsSelection("RAiD");
    await standardChoices.getByRole("button", { name: "RADS", exact: true }).click();
    await highlightFollowsSelection("RADS");
    assert.equal(await readabilityControls.locator(".integer-stepper").evaluate((stepper) => getComputedStyle(stepper).display), "none", "Tablet width keeps the plain number input");
    assert.ok((await readabilityControls.locator(".number-plain").boundingBox()).width <= 80, "The plain number field fits its short value");
    await page.setViewportSize({ width: 1280, height: 720 });
    // The sliding highlight briefly widens a bar after a resize, so wait until every bar has fit for 20 frames in a row.
    await page.evaluate(async () => {
        const settled = () => [...document.querySelectorAll(".tool-settings .choice-control")].every((control) => {
            const scroll = control.querySelector(".choice-scroll");
            return control.dataset.overflow === "true" || scroll.scrollWidth <= scroll.clientWidth + 1;
        });
        const deadline = performance.now() + 10000;
        for (let held = 0; held < 20 && performance.now() < deadline;) {
            await new Promise(requestAnimationFrame);
            held = settled() ? held + 1 : 0;
        }
    });
    assert.ok(await toolSettings.locator('.choice-control').evaluateAll((controls) => controls.every((control) => {
        const scroll = control.querySelector('.choice-scroll');
        return control.dataset.overflow === 'true' || scroll.scrollWidth <= scroll.clientWidth + 1;
    })), "Wide Settings controls expose arrows whenever options are clipped");
    const metadataStandardWidth = await standardChoices.evaluate((choices) => choices.closest(".choice-control").getBoundingClientRect().width);
    assert.ok(await standardChoices.locator('button').first().evaluate((button) => parseFloat(getComputedStyle(button).fontSize) >= 14), "Wide Settings options use readable text");
    const readabilitySkip = page.getByRole("group", { name: "Skip check types" }).getByRole("button", { name: "Readability", exact: true });
    const skipBox = await readabilitySkip.boundingBox();
    const metricBox = await readabilityControls.locator(".choice-control").boundingBox();
    const thresholdBox = await readabilityControls.locator(".number-plain").boundingBox();
    const checkRowBox = await page.locator(".check-settings-row").boundingBox();
    assert.ok(metricBox.y >= skipBox.y + skipBox.height && metricBox.y < checkRowBox.y + checkRowBox.height, `Readability settings follow the skip controls (${JSON.stringify({ skipBox, metricBox, checkRowBox })})`);
    assert.equal(metricBox.y, thresholdBox.y, "Readability metric and threshold share a row");
    assert.equal(metricBox.height, thresholdBox.height, "Metric and score controls match the other desktop Settings controls");
    await readabilityControls.getByRole("button", { name: "FRES", exact: true }).click();
    await readabilityControls.locator(".number-plain").fill("70");
    const validationTypes = page.getByRole("group", { name: "Skip check types" });
    assert.equal(await validationTypes.locator("button .nav-icon").count(), 5);
    assert.ok((await validationTypes.getByRole("button", { name: "FAIR", exact: true }).boundingBox()).height <= 38, "Wide Skip checks keep their compact 38px height");
    const settingsHeader = toolSettings.locator(":scope > summary");
    const headerHeight = (await settingsHeader.boundingBox()).height;
    await validationTypes.getByRole("button", { name: "FAIR", exact: true }).click();
    assert.equal((await settingsHeader.boundingBox()).height, headerHeight, "Skip count does not change Settings height");
    assert.equal(await validationTypes.getByRole("button", { name: "FAIR", exact: true }).evaluate((button) => getComputedStyle(button).boxShadow), "none", "Selected Skip checks have no inner shadow");
    await page.getByRole("button", { name: "Validate", exact: true }).click();
    await page.getByText("Skipped: fair").waitFor();
    assert.equal(await page.locator('.diagnostic-group[data-category="fair"]').count(), 0);
    await page.locator('.diagnostic-group[data-category="document"]').getByText(/FRES = .*\/70/).waitFor();
    await validationTypes.getByRole("button", { name: "Readability", exact: true }).click();
    assert.equal((await settingsHeader.boundingBox()).height, headerHeight, "Additional skipped checks keep Settings height");
    assert.equal(await readabilityControls.count(), 0);
    await page.getByRole("button", { name: "Validate", exact: true }).click();
    await page.getByText("Skipped: fair, readability").waitFor();
    assert.equal(await page.getByText(/FRES = .*\/70/).count(), 0);
    const skipGeometry = () => validationTypes.locator("button").evaluateAll((buttons) => buttons.map((button) => {
        const bounds = button.getBoundingClientRect();
        const group = button.parentElement.getBoundingClientRect();
        return [bounds.x - group.x, bounds.y - group.y, bounds.width, bounds.height];
    }));
    const beforeSkipAll = await skipGeometry();
    await validationTypes.getByRole("button", { name: /^All/ }).click();
    assert.deepEqual(await skipGeometry(), beforeSkipAll, "Selecting every skip check keeps the controls in place");
    await page.getByRole("button", { name: "Validate", exact: true }).click();
    await page.getByText("Schema not checked").waitFor();
    await page.getByText("No diagnostics from the selected checks.").waitFor();
    await validationTypes.getByRole("button", { name: /^All/ }).click();
    assert.equal(await validationTypes.getByRole("button", { name: /^All/ }).getAttribute("aria-pressed"), "false");
    assert.deepEqual(await skipGeometry(), beforeSkipAll, "Clearing every skip check keeps the controls in place");
    await page.getByRole("tab", { name: "FAIR assessment", exact: true }).click();
    const fairExample = page.getByRole("button", { name: /Use example/ });
    if (await fairExample.count()) await fairExample.click();
    if (await page.locator(".tool-settings").getAttribute("open") === null) await page.locator(".tool-settings > summary").click();
    await page.waitForFunction(() => {
        const control = document.querySelector('.choice-bar[aria-label="Standard"]')?.closest(".choice-control");
        const scroll = control?.querySelector(".choice-scroll");
        return control && (control.dataset.overflow === "true" || scroll.scrollWidth <= scroll.clientWidth + 1);
    });
    const fairStandardWidth = await page.locator('.choice-bar[aria-label="Standard"]').evaluate((choices) => choices.closest(".choice-control").getBoundingClientRect().width);
    assert.ok(Math.abs(metadataStandardWidth - fairStandardWidth) <= 1, "Standard control keeps the same width across Review tabs");
    const fairTypes = page.getByRole("group", { name: "Skip check types" });
    await fairTypes.getByRole("button", { name: /^All/ }).click();
    await page.getByRole("button", { name: "Assess FAIR", exact: true }).click();
    await page.getByText("No FAIR checks were run.").waitFor();
    assert.equal(await page.locator('.diagnostic-group[data-category="fair"] .diagnostic').count(), 0);
    await fairTypes.getByRole("button", { name: /^All/ }).click();
    await page.getByRole("tab", { name: "Metadata", exact: true }).click();
    const discovery = (await readFile(new URL("../assets/examples/discovery.txt", import.meta.url), "utf8")).replace(/\r\n?/g, "\n");
    await page.locator('nav a[title="Discover identifiers"]').click();
    await page.getByRole("heading", { name: "Discover identifiers", exact: true }).waitFor();
    await waitForServices(page);
    if (engine !== "chromium") await page.evaluate(() => { window.__editorTrace = []; document.getElementById("content").addEventListener("input", event => window.__editorTrace.push({ length: event.target.value.length, time: performance.now() }), true); });
    const discoveryInput = discovery.repeat(Math.floor(16384 / Buffer.byteLength(discovery)));
    await page.locator("#content-editor").click();
    await page.locator("#content-editor").press("ControlOrMeta+A");
    await page.keyboard.insertText(discoveryInput);
    await page.waitForFunction(input => document.getElementById("content")?.value === input, discoveryInput).catch(async (error) => {
        throw new Error(`Editor did not sync in ${engine}: ${JSON.stringify(await page.evaluate(() => ({ textarea: document.getElementById("content")?.value.length, editor: document.querySelector("#content-editor")?.textContent.length, ready: document.querySelector(".code-editor")?.classList.contains("cm-ready"), trace: window.__editorTrace })))}`, { cause: error });
    });
    await page.evaluate(() => {
        // Record main-thread frame gaps while the operation runs in the worker.
        const gaps = [];
        let last = performance.now();
        window.__acornFrames = { gaps, active: true };
        const tick = (now) => { gaps.push(now - last); last = now; if (window.__acornFrames.active) requestAnimationFrame(tick); };
        requestAnimationFrame(tick);
    });
    const started = Date.now();
    await page.getByRole("button", { name: "Discover identifiers", exact: true }).click();
    await page.getByText(/unique identifiers · normalized and deduplicated/).waitFor().catch(async (error) => {
        throw new Error(`Discovery did not complete in ${engine}: ${JSON.stringify({ results: await page.locator(".results").innerText(), failures })}`, { cause: error });
    });
    const elapsed = Date.now() - started;
    const frames = await page.evaluate(() => { window.__acornFrames.active = false; return { longest: Math.max(...window.__acornFrames.gaps), served: window.acornOperations.status.served }; });
    assert.ok(frames.served >= 2, `Operations must run in the worker; it served ${frames.served}`);
    assert.ok(frames.longest < 250, `The main thread stalled for ${Math.round(frames.longest)} ms during discovery`);
    // Regex recompilation once made a full editor take seconds; keep generous headroom for CI hosts.
    assert.ok(elapsed < 3000, `Discovery at the editor limit took ${elapsed} ms`);
    console.log(`Discovery at the 16 KiB editor limit rendered in ${elapsed} ms in the worker; longest main-thread frame gap ${Math.round(frames.longest)} ms; ${frames.served} worker operations.`);
    const direct = await page.goto(`${origin}${prefix}/readability`);
    assert.equal(direct.status(), 404, "Exercise GitHub Pages' custom 404 response");
    await waitForServices(page);
    await page.getByRole("tab", { name: "Readability", exact: true, selected: true }).waitFor();
    await page.reload();
    await waitForServices(page);
    await page.getByRole("tab", { name: "Readability", exact: true, selected: true }).waitFor();
    for (const legacy of ["metadata", "research-activity", "metadata-standard"]) {
        await page.goto(`${origin}${prefix}/${legacy}`);
        await page.getByRole("heading", { name: "Review", exact: true }).waitFor();
        await waitForServices(page);
        assert.equal(await page.getByRole("tablist", { name: "Review type" }).getByRole("tab").count(), 3);
    }
    // The book embeds remote badges and MathJax. Keep the app's offline checks scoped to the app.
    const bookPage = await browser.newPage();
    await bookPage.route((url) => url.origin !== origin, (route) => route.abort());
    bookPage.on("pageerror", (error) => failures.push(error.message));
    bookPage.on("requestfailed", (request) => {
        if (new URL(request.url()).origin === origin) failures.push(`${request.url()}: ${request.failure()?.errorText}`);
    });
    bookPage.on("response", (response) => {
        if (response.status() >= 400) failures.push(`${response.status()} ${response.url()}`);
    });
    const book = await bookPage.goto(`${origin}${prefix}/docs/`);
    assert.equal(book.status(), 200, "Pages must publish the mdBook at /docs/");
    assert.match(await bookPage.title(), /Plant an acorn, grow your science/, "The /docs/ page is the ACORN book");
    await bookPage.close();
    await page.goto(`${origin}${prefix}/review#readability`);
    await waitForServices(page);
    await page.getByRole("tab", { name: "Readability", exact: true, selected: true }).waitFor();
    assert.equal(new URL(page.url()).hash, "#readability", "Direct Review links retain their tab fragment");
    assert.equal(await page.locator('nav a[title="ASPECT"]').count(), 0, "ASPECT page is removed");
    await page.locator('nav a[title="Code"]').click();
    await page.getByRole("heading", { name: "Code", exact: true }).waitFor();
    assert.deepEqual(await page.getByRole("tablist", { name: "Code view" }).getByRole("tab").allTextContents().then((tabs) => tabs.map((tab) => tab.trim())), ["Overview", "Quality", "Big-O"]);
    await page.getByRole("tab", { name: "Overview", exact: true, selected: true }).waitFor();
    assert.equal(new URL(page.url()).pathname, `${prefix}/software`);
    await page.getByRole("tab", { name: "Big-O", exact: true }).click();
    await page.locator('#software-panel [data-tool="big-o"]').waitFor();
    assert.equal(new URL(page.url()).hash, "#big-o", "Code tabs keep their fragment");
    await page.reload();
    await waitForServices(page);
    await page.getByRole("tab", { name: "Big-O", exact: true, selected: true }).waitFor();
    // One segment matches the `/:page` route; the others match no named route.
    for (const address of ["/portfolo", "/no/such/page", "/graph/not-a-view"]) {
        await page.goto(`${origin}${prefix}${address}`);
        await page.locator(".workspace").getByRole("heading", { name: "Page not found", exact: true }).waitFor();
        await page.locator("#boot").waitFor({ state: "hidden" });
        await waitForServices(page);
        assert.equal(new URL(page.url()).pathname, `${prefix}${address}`, "An unknown address stays in the address bar");
        assert.equal(await page.locator('#workspace-navigation [aria-current="page"]').count(), 0, `${address} is not marked as an open page`);
        await page.getByRole("link", { name: "Return Home", exact: true }).click();
        await page.getByRole("heading", { name: "Research Intelligence" }).waitFor();
        assert.equal(new URL(page.url()).pathname, `${prefix}/`);
    }
    await page.goto(`${origin}${prefix}/missing-page-fixture`);
    await page.getByRole("heading", { name: "Page not found", exact: true }).waitFor();
    const missingGif = page.locator(".missing-page-gif");
    assert.equal(await missingGif.getAttribute("alt"), "My acorn is missing");
    await missingGif.evaluate(image => image.decode());
    assert.equal(await missingGif.evaluate(image => image.naturalWidth), 400);
    assert.equal(await missingGif.evaluate(image => getComputedStyle(image).objectFit), "contain");
    assert.equal(Math.round((await missingGif.boundingBox()).width), await page.locator(".missing-page-card").evaluate(card => card.clientWidth));
    await page.getByRole("link", { name: "Return Home", exact: true }).waitFor();
    await page.locator('nav a[title="Geospatial"]').click();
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
    assert.equal(await layerButton.getAttribute("aria-label"), "Map layers: Natural Earth II");
    await layerButton.click();
    await page.getByRole("radiogroup", { name: "Basemap layers" }).getByRole("radio").first().waitFor();
    assert.equal(await page.getByRole("radiogroup", { name: "Basemap layers" }).getByRole("radio").count(), 4, "Every basemap is directly discoverable");
    await page.locator("#geospatial-map").screenshot({ path: resolve(root, "geospatial-layer-control.png") });
    // The camera belongs to the viewer, so the view stays where it was only while the viewer is not built again.
    await page.locator("#geospatial-map .cesium-viewer").evaluate((viewer) => { viewer.dataset.kept = ""; });
    await page.getByRole("radio", { name: "Black Marble", exact: true }).click();
    assert.equal(await layerButton.getAttribute("aria-label"), "Map layers: Black Marble");
    await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    assert.equal(await page.locator("#geospatial-map .cesium-viewer[data-kept]").count(), 1, "Changing the layer keeps the viewer and its view");
    // The globe opens where it was left, in every mode. A saved view loses its `seed` when the globe saves its own.
    const globe = () => page.evaluate(() => JSON.parse(localStorage.getItem("acorn.v1.view.globe")));
    const visit = async (view) => {
        await page.locator('nav a[title="Install"]').click();
        await page.getByRole("heading", { name: "Desktop channels" }).waitFor();
        await page.evaluate((view) => localStorage.setItem("acorn.v1.view.globe", JSON.stringify({ layer: "black-marble", view: { ...view, seed: true } })), view);
        await page.locator('nav a[title="Geospatial"]').click();
        await page.waitForFunction(() => !JSON.parse(localStorage.getItem("acorn.v1.view.globe")).view.seed, null, { timeout: 60000 });
        assert.equal(await layerButton.getAttribute("aria-label"), "Map layers: Black Marble", "the basemap returns");
        return (await globe()).view;
    };
    for (const view of [
        { mode: "columbus", longitude: 139.65, latitude: 35.68, height: 900000, heading: 30, pitch: -60, roll: 0 },
        { mode: "3d", longitude: -70.5, latitude: -33.4, height: 2000000, heading: 300, pitch: -75, roll: 0 },
        { mode: "2d", longitude: 12.5, latitude: 41.9, height: 3000000, heading: 0, pitch: -90, roll: 0 },
    ]) {
        const found = await visit(view);
        const turned = (one, other) => Math.abs(((one - other + 540) % 360) - 180);
        const near = Math.abs(found.longitude - view.longitude) < 0.01 && Math.abs(found.latitude - view.latitude) < 0.01 && Math.abs(found.height / view.height - 1) < 0.01;
        assert.ok(found.mode === view.mode && near && ["heading", "pitch", "roll"].every((angle) => turned(found[angle], view[angle]) < 0.5), `the globe opens where it was left: ${JSON.stringify({ found, view })}`);
    }
    // Zooming by wheel is saved while the globe stays open. Cesium never reports that such a move has ended.
    const { height } = (await globe()).view;
    await page.locator("#geospatial-map canvas").evaluate((canvas) => canvas.scrollIntoView({ block: "center" }));
    await page.locator("#geospatial-map canvas").hover();
    await page.mouse.wheel(0, -400);
    await page.waitForFunction((before) => JSON.parse(localStorage.getItem("acorn.v1.view.globe")).view.height < before * 0.9, height, { timeout: 20000 });
    await page.getByRole("button", { name: "Reset view", exact: true }).click();
    await page.waitForFunction(() => { const { mode, longitude } = JSON.parse(localStorage.getItem("acorn.v1.view.globe")).view; return mode === "columbus" && Math.abs(longitude + 84.27) < 1; }, null, { timeout: 20000 });
    await page.locator('nav a[title="Install"]').click();
    await page.getByRole("heading", { name: "Desktop channels" }).waitFor();
    assert.deepEqual(await page.locator(".channel-mark").evaluateAll((marks) => marks.map((mark) => mark.dataset.brand)), ["appimage", "debian", "homebrew", "windows", "windows"]);
    await page.waitForFunction(() => [...document.querySelectorAll(".channel-mark img")].every((image) => image.complete && image.naturalWidth > 0));
    for (const title of ["Devicon icon license", "Simple Icons license"]) {
        const href = await page.locator(`link[title="${title}"]`).getAttribute("href");
        assert.equal((await page.request.get(new URL(href, page.url()).href)).status(), 200, `${title} is bundled`);
    }
    await page.setViewportSize({ width: 320, height: 720 });
    await page.waitForFunction(() => getComputedStyle(document.querySelector("main")).marginLeft === "0px");
    assert.ok(await page.locator(".channel-mark").evaluateAll((marks) => marks.every((mark) => mark.getBoundingClientRect().right <= innerWidth)), "Channel marks fit a narrow viewport");
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.locator('nav a[title="Home"]').click();
    await page.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    assert.equal(new URL(page.url()).pathname, `${prefix}/`);
    const planningPage = await browser.newPage();
    await planningPage.goto(`${origin}${prefix}/`);
    await planningPage.getByRole("button", { name: "Try Sample Data" }).click();
    await planningPage.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    // A bookmark whose source is not loaded stays saved, but is neither listed nor counted.
    await planningPage.locator(".catalog-activity-section .catalog-activity-bookmark .planning-bookmark-toggle").first().click();
    const activityBookmarks = planningPage.locator(".catalog-bookmark-section");
    await activityBookmarks.locator(".section-card-meta").getByText("1 bookmark", { exact: true }).waitFor();
    await planningPage.evaluate(() => {
        const saved = JSON.parse(localStorage.getItem("acorn.v1.bookmarks.portfolio"));
        localStorage.setItem("acorn.v1.bookmarks.portfolio", JSON.stringify([{ activity: "missing/index.json" }, ...saved]));
        localStorage.setItem("acorn.v1.bookmarks.planning", JSON.stringify([{ plan: "missing/plan.md" }, { plan: "missing/plan.md", phase: "AA-01" }]));
    });
    await planningPage.locator('nav a[title="Planning"]').click();
    // "Fade older plans" dims plans by age, from full opacity down to 50%, except the one under the pointer or keyboard focus.
    const plans = planningPage.locator('.planning-plans[aria-label="Plans"] > .planning-plan');
    await plans.first().waitFor();
    const opacities = () => plans.evaluateAll((items) => Promise.all(items.map(async (item) => {
        await Promise.all(item.getAnimations().map((animation) => animation.finished.catch(() => {})));
        return Number(getComputedStyle(item).opacity);
    })));
    assert.ok((await opacities()).every((opacity) => opacity === 1), "Plans start at full opacity");
    await planningPage.locator(".planning-settings > summary").first().click();
    const fade = planningPage.getByRole("group", { name: "Fade older plans" });
    // The settings slide open, and what is inside has no role until they do.
    await fade.getByRole("button", { name: "ON", exact: true }).waitFor();
    assert.deepEqual(await fade.locator(".choice-bar button").allTextContents(), ["OFF", "ON"]);
    await fade.getByRole("button", { name: "ON", exact: true }).click();
    await planningPage.mouse.move(0, 0);
    await planningPage.waitForFunction(() => document.querySelector('.planning-plans[aria-label="Plans"] > .planning-plan[style]'));
    const fadedPlans = await opacities();
    assert.ok(Math.max(...fadedPlans) === 1 && Math.min(...fadedPlans) === 0.5, `Plans fade from 1 to 0.5: ${fadedPlans}`);
    const oldest = fadedPlans.indexOf(0.5);
    await plans.nth(oldest).hover();
    assert.equal((await opacities())[oldest], 1, "A hovered plan shows at full opacity");
    await planningPage.mouse.move(0, 0);
    assert.deepEqual(await opacities(), fadedPlans, "The plan fades again once the pointer leaves");
    await plans.nth(oldest).getByRole("button").first().focus();
    await planningPage.keyboard.press("Tab");
    await planningPage.keyboard.press("Shift+Tab");
    assert.equal((await opacities())[oldest], 1, "A plan with keyboard focus shows at full opacity");
    if (process.env.PORTFOLIO_SHOTS) await planningPage.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/planning-fade.png`, fullPage: true });
    assert.equal(await planningPage.locator(".planning-settings").first().getByRole("button", { name: "Reset", exact: true }).locator(".nav-icon").count(), 1, "Reset has its icon");
    await planningPage.locator(".planning-settings").first().getByRole("button", { name: /^Reset/ }).click();
    assert.ok((await opacities()).every((opacity) => opacity === 1), "Reset turns the fade off");
    // A plan is related to what it links, not to everything in its project.
    const openPlan = (title) => plans.filter({ hasText: title }).getByRole("button", { name: new RegExp(title) }).first().click();
    const detail = planningPage.getByRole("dialog");
    await openPlan("Lunar observation ledger");
    await detail.getByRole("tab", { name: "Related" }).click();
    const research = detail.getByRole("region", { name: "Research" }).getByRole("button");
    assert.deepEqual(
      await research.evaluateAll((items) => items.map((item) => item.title)),
      ["Open acorn-sample/jade-hare-observatory/index.json", "Open acorn-sample/chang-e-moon-ledger/index.json"],
      "Only linked research is related",
    );
    const rows = detail.locator(".plan-related-item");
    for (const theme of ["dark", "light", "retro", "uswds", "grid"]) {
      await planningPage.evaluate((name) => { document.querySelector(".workspace").dataset.theme = name; document.querySelector(".workspace").dataset.colorScheme = window.acornThemes.find((theme) => theme.id === name).colorScheme; }, theme);
      for (const width of [360, 1440]) {
        await planningPage.setViewportSize({ width, height: 900 });
        const fits = await rows.evaluateAll((items) => items.every((item) => {
          const [row, drawer] = [item, item.closest(".details-drawer")].map((element) => element.getBoundingClientRect());
          const inside = [...item.children].every((child) => child.getBoundingClientRect().right <= row.right + 1);
          const list = item.closest("ul");
          return row.height <= 44 && list.offsetHeight <= list.children.length * 45 + 2 && inside && row.left >= drawer.left && row.right <= Math.min(drawer.right, innerWidth);
        }));
        assert.ok(fits, `Related rows stay on one line inside the drawer in ${theme} at ${width}px`);
        if (process.env.PORTFOLIO_SHOTS) await planningPage.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/related-${theme}-${width}.png` });
      }
    }
    await planningPage.evaluate(() => { document.querySelector(".workspace").dataset.theme = "dark"; document.querySelector(".workspace").dataset.colorScheme = "dark"; });
    await research.first().click();
    await detail.getByRole("heading", { name: "Jade Hare Observatory" }).first().waitFor();
    await planningPage.keyboard.press("Escape");
    await detail.waitFor({ state: "detached" });
    const planBookmarks = planningPage.locator(".planning-bookmark-group");
    assert.equal(await planBookmarks.count(), 0, "Bookmarks without a loaded plan are not listed");
    for (const place of [0, -1]) await plans.nth(place).locator(".planning-bookmark-toggle").click();
    const listedBookmarks = async (count) => {
        await planBookmarks.locator(".planning-column-count").getByText(`${count}`, { exact: true }).waitFor();
        assert.equal(await planBookmarks.locator(".planning-bookmarks > li").count(), count, "The count is the number of bookmarks listed");
    };
    await listedBookmarks(2);
    await planningPage.locator(".planning-wiki-chip").first().click();
    await listedBookmarks(1);
    await planningPage.getByRole("button", { name: "Show all", exact: true }).click();
    await listedBookmarks(2);
    assert.equal(await planningPage.evaluate(() => JSON.parse(localStorage.getItem("acorn.v1.bookmarks.planning")).length), 4, "Bookmarks that are not listed stay saved");
    await planningPage.getByText("Phase Tracker", { exact: true }).first().click();
    const phaseSettings = planningPage.locator(".planning-panel > .planning-settings");
    await phaseSettings.locator(":scope > summary").click();
    // Phases fade the same way, each by the date of its plan; an expanded phase stays at full opacity.
    const phaseCards = planningPage.locator(".planning-phase-cards > .planning-phase-card");
    const phaseOpacities = () => phaseCards.evaluateAll((items) => Promise.all(items.map(async (item) => {
        await Promise.all(item.getAnimations().map((animation) => animation.finished.catch(() => {})));
        return { plan: item.querySelector(".planning-phase-meta > span").textContent, opacity: Number(getComputedStyle(item).opacity) };
    })));
    assert.ok((await phaseOpacities()).every(({ opacity }) => opacity === 1), "Phases start at full opacity");
    await phaseSettings.getByRole("group", { name: "Fade older phases" }).getByRole("button", { name: "ON", exact: true }).click();
    await planningPage.mouse.move(0, 0);
    await planningPage.waitForFunction(() => document.querySelector(".planning-phase-card[style]"));
    const fadedPhases = await phaseOpacities();
    const phaseLevels = fadedPhases.map(({ opacity }) => opacity);
    assert.ok(Math.max(...phaseLevels) === 1 && Math.min(...phaseLevels) === 0.5, `Phases fade from 1 to 0.5: ${phaseLevels}`);
    assert.ok(fadedPhases.every((phase) => fadedPhases.every((other) => phase.plan !== other.plan || phase.opacity === other.opacity)), "Phases of one plan fade alike");
    const oldestPhase = phaseCards.nth(phaseLevels.indexOf(0.5));
    await oldestPhase.hover();
    assert.equal((await phaseOpacities())[phaseLevels.indexOf(0.5)].opacity, 1, "A hovered phase shows at full opacity");
    if (process.env.PORTFOLIO_SHOTS) await planningPage.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/phases-fade.png`, fullPage: true });
    // Reset changes the values from outside the bars, so the highlight must follow without a click on an option.
    const highlightsMatch = () => planningPage.waitForFunction(() => [...document.querySelectorAll(".planning-settings .choice-bar")].every((bar) => {
        const selected = bar.querySelector('[aria-pressed="true"]');
        const highlight = getComputedStyle(bar, "::before");
        const offset = highlight.transform === "none" ? 0 : new DOMMatrix(highlight.transform).m41;
        return Math.abs(offset - (selected.offsetLeft - bar.querySelector("button").offsetLeft)) <= 1 && Math.abs(parseFloat(highlight.width) - selected.clientWidth) <= 1;
    }), null, { timeout: 5000 });
    await phaseSettings.getByRole("group", { name: "Needs attention", exact: true }).getByRole("button", { name: "ON", exact: true }).click();
    await phaseSettings.getByRole("group", { name: "Impact", exact: true }).getByRole("button", { name: "critical", exact: true }).click();
    await highlightsMatch();
    assert.equal(await phaseSettings.getByRole("button", { name: "Reset", exact: true }).locator(".nav-icon").count(), 1, "Reset has its icon in Phases too");
    await phaseSettings.getByRole("button", { name: "Reset", exact: true }).click();
    await planningPage.locator(".planning-count").getByText(/^15 remaining phases/).waitFor();
    await highlightsMatch();
    // Critical impact has its own colour in every theme, apart from blocked work and high impact.
    const impacts = await planningPage.evaluate(() => {
        const page = document.querySelector(".planning-page");
        const workspace = page.closest(".workspace");
        const theme = workspace.dataset.theme;
        const samples = page.appendChild(document.createElement("div"));
        samples.innerHTML = '<span class="planning-impact" data-level="4"></span><span class="planning-plan-blocked"></span><span class="planning-impact" data-level="3"></span>';
        const colours = ["dark", "light", "retro", "uswds", "grid"].map((name) => {
            workspace.dataset.theme = name; workspace.dataset.colorScheme = window.acornThemes.find((theme) => theme.id === name).colorScheme;
            return [name, ...[...samples.children].map((sample) => getComputedStyle(sample).color)];
        });
        samples.remove();
        workspace.dataset.theme = theme;
        workspace.dataset.colorScheme = window.acornThemes.find(({ id }) => id === theme).colorScheme;
        return colours;
    });
    for (const [theme, ...colours] of impacts) assert.equal(new Set(colours).size, 3, `critical, blocked and high differ in ${theme}: ${colours}`);
    await planningPage.locator("main").getByText("Graph", { exact: true }).first().click();
    const planningCanvas = planningPage.locator(".graph-visual");
    const fullscreenLegend = planningCanvas.locator(".graph-fullscreen-legend");
    await planningCanvas.waitFor();
    // Epics are squares as in the legend. They move with the layout, so each square must still sit on its own label.
    await planningPage.locator(".planning-node").first().waitFor();
    const planShapes = await planningPage.locator(".planning-node").evaluateAll((nodes) => nodes.map((node) => {
        const shape = node.querySelector(":scope > circle, :scope > rect");
        const box = shape.getBBox();
        return { kind: node.dataset.kind, shape: shape.localName, square: box.width === box.height, offset: Math.abs(box.x + box.width / 2 - Number(node.querySelector(".graph-node-label").getAttribute("x"))), dash: getComputedStyle(shape).strokeDasharray };
    }));
    const epics = planShapes.filter(({ kind }) => kind === "epic");
    assert.ok(epics.length > 0 && epics.length < planShapes.length, "The sample wiki has Epics and plans");
    assert.ok(epics.every(({ shape, square, dash }) => shape === "rect" && square && dash === "none"), `Epics are solid squares: ${JSON.stringify(epics)}`);
    assert.ok(planShapes.every(({ kind, shape }) => kind === "epic" || shape === "circle"), "Other plans stay circles");
    assert.ok(planShapes.every(({ offset }) => offset < 0.01), `Each shape is centered on its label: ${JSON.stringify(planShapes)}`);
    // A proposed plan that waits on a blocked one keeps the Proposed outline; red dashes would read as a dependency cycle.
    const planOutlines = await planningPage.locator('.planning-node[data-kind="plan"]:not(.selected)').first().evaluate((node) => Object.fromEntries(Object.entries({ proposed: ["proposed", false, false], waiting: ["proposed", true, false], cycle: ["proposed", true, true], blockedPath: ["ready", true, false], ready: ["ready", false, false] }).map(([name, [status, blocked, cycle]]) => {
        const copy = node.cloneNode(true);
        Object.assign(copy.dataset, { status, blocked, cycle });
        node.parentNode.append(copy);
        const { stroke, strokeWidth, strokeDasharray } = getComputedStyle(copy.querySelector("circle"));
        copy.remove();
        return [name, `${stroke} ${strokeWidth} ${strokeDasharray}`];
    })));
    assert.equal(planOutlines.waiting, planOutlines.proposed, "A blocked path does not restyle a proposed plan");
    assert.notEqual(planOutlines.cycle, planOutlines.proposed, "A cycle still marks a proposed plan");
    assert.notEqual(planOutlines.blockedPath, planOutlines.ready, "A blocked path still marks a committed plan");
    assert.equal(await fullscreenLegend.isVisible(), false, "The page shows only the legend below the graph");
    await planningPage.getByRole("button", { name: "Fullscreen graph" }).click();
    await fullscreenLegend.waitFor();
    const proposedMark = await fullscreenLegend.locator("[data-status=proposed]").evaluate((mark) => [getComputedStyle(mark).borderTopColor, getComputedStyle(mark.closest(".graph-visual")).backgroundColor]);
    assert.notEqual(proposedMark[0], proposedMark[1], "The Proposed mark stands out from the canvas");
    await planningPage.getByRole("button", { name: "Exit fullscreen graph" }).click();
    await fullscreenLegend.waitFor({ state: "hidden" });
    await planningPage.locator('nav a[title="Portfolio"]').click();
    await activityBookmarks.locator(".section-card-meta").getByText("1 bookmark", { exact: true }).waitFor();
    assert.equal(await activityBookmarks.locator(".catalog-bookmarks > li").count(), 1, "An activity that is not loaded is not listed");
    await planningPage.close();
    const contentPage = await browser.newPage();
    await contentPage.goto(`${origin}${prefix}/`);
    await waitForServices(contentPage);
    await contentPage.getByRole("button", { name: "Try Sample Data" }).click();
    await contentPage.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    const contentTree = contentPage.locator(".loaded-tree");
    const selectedBeforeImage = await contentTree.locator('.file-leaf[aria-pressed="true"]').allTextContents();
    assert.equal(selectedBeforeImage.length, 1, "A research activity is selected before the image preview");
    await contentTree.locator(":scope > summary").click();
    await openSampleFolder(contentTree);
    await contentTree.locator(".file-tree details > summary").filter({ hasText: "amaterasu-mirror-garden" }).click();
    await contentTree.locator(".file-leaf").filter({ hasText: "00.svg" }).first().click();
    await contentPage.getByRole("dialog").locator(".details-standalone-image").waitFor();
    assert.deepEqual(await contentTree.locator('.file-leaf[aria-pressed="true"]').allTextContents(), selectedBeforeImage, "Image preview keeps the selected activity");
    await contentPage.getByRole("button", { name: "Close details" }).click();
    await contentPage.locator('nav a[title="Review"]').click();
    await contentPage.getByRole("heading", { name: "Review", exact: true }).waitFor();
    await contentPage.locator(".tool-settings > summary").click();
    const formatChoices = contentPage.locator('.choice-bar[aria-label="Format"]');
    const reviewTree = contentPage.locator(".loaded-tree");
    await reviewTree.locator(":scope > summary").click();
    await openSampleFolder(reviewTree);
    for (const [folder, file, format] of [["bamboo-shoots-after-rain", "index.md", "MD"], ["kitsune-lantern-atlas", "index.yaml", "YAML"]]) {
        const folderSummary = reviewTree.locator(".file-tree details > summary").filter({ hasText: folder });
        await folderSummary.click();
        await folderSummary.locator("..").locator(":scope > .file-tree > li > .file-leaf").filter({ hasText: file }).click();
        assert.equal(await formatChoices.locator('button[aria-pressed="true"]').textContent(), format, `${file} selects its format`);
    }
    await contentPage.close();
    // With nothing to act on, the batch actions are disabled and the dashboard is collapsed; both follow the loaded files.
    const activity = await readFile(new URL("../../../tests/fixtures/data/valid_project/index.json", import.meta.url), "utf8");
    const wikiFolder = await mkdtemp(join(tmpdir(), "acorn-wiki-"));
    await mkdir(join(wikiFolder, "project/.wiki/_assets"), { recursive: true });
    await writeFile(join(wikiFolder, "project/.wiki/index.md"), "# Plans\n");
    for (const [name, title, status] of [["a", "First idea", "proposed"], ["b", "Committed work", "planned"], ["c", "Second idea", "proposed"]]) {
        await writeFile(join(wikiFolder, `project/.wiki/${name}.md`), `---\ntype: Plan\ntitle: ${title}\nstatus: ${status}\nexecution: phased\n---\n\n# Execution phases\n\n## AB${name.toUpperCase()}-01 — Work\n\n- Status: planned\n`);
    }
    await writeFile(join(wikiFolder, "project/.wiki/_assets/data.json"), "{}");
    await writeFile(join(wikiFolder, "project/.wiki/_assets/record.json"), activity);
    await writeFile(join(wikiFolder, "project/.wiki/_assets/index.json"), activity);
    const emptyPage = await browser.newPage();
    // Chromium's own folder picker cannot be automated; without it the app uses a file input.
    await emptyPage.addInitScript(() => { delete window.showDirectoryPicker; });
    await emptyPage.goto(`${origin}${prefix}/`);
    await waitForServices(emptyPage);
    const openInPortfolio = async (kind, files, name, count) => {
        await emptyPage.locator('nav a[title="Home"]').click();
        await emptyPage.getByRole("button", { name: "Open file or folder" }).click();
        const chosen = emptyPage.waitForEvent("filechooser").then((chooser) => chooser.setFiles(files));
        await Promise.all([emptyPage.getByRole("button", { name: kind, exact: true }).click(), chosen]);
        await emptyPage.waitForFunction((expected) => document.querySelector(".sidebar-session")?.textContent.includes(expected), count);
        await emptyPage.locator(".loaded-tree").filter({ hasText: name }).waitFor({ state: "attached" });
        if (kind === "Files") {
            const folder = emptyPage.locator(".loaded-tree .tree-folder");
            assert.deepEqual(await folder.locator(":scope > summary").allTextContents(), [await todayFolder(emptyPage)], "Loose files go into a folder named for today");
            assert.notEqual(await folder.getAttribute("open"), null, "The date folder starts open");
        }
        await emptyPage.locator('nav a[title="Portfolio"]').click();
        await emptyPage.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    };
    const openFile = (name, mimeType, content) => openInPortfolio("Files", { name, mimeType, buffer: Buffer.from(content) }, name, "1 file");
    const portfolioState = (validate, read, present, open) => emptyPage.waitForFunction((expected) => {
        const disabled = [...document.querySelectorAll(".batch-actions .actions button")].map((button) => button.disabled);
        return JSON.stringify([...disabled, document.querySelector(".portfolio-dashboard-section")?.open]) === JSON.stringify(expected);
    }, [!validate, !read, !read, !present, open]);
    await openFile("notes.md", "text/markdown", "# Notes\n");
    // Files without a project leave the same screen as no files at all.
    const nothingListed = async (advice, link = /Open Home/) => {
        const card = emptyPage.locator(".info-page[data-page=portfolio] .page-empty");
        await card.getByRole("heading", { name: "No research activities loaded", exact: true }).waitFor();
        await card.getByText(advice).waitFor();
        await card.getByRole("link", { name: link }).waitFor();
        assert.equal(await emptyPage.locator(".batch-actions, .loaded-tree, .portfolio-section, .status-filter").count(), 0, "Nothing else is shown");
        assert.match(await emptyPage.locator(".sidebar-session").innerText(), /0 activities/);
    };
    await nothingListed("Open local content or try the bundled sample from Home.");
    if (process.env.PORTFOLIO_SHOTS) await emptyPage.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/portfolio-empty.png` });
    await openFile("other.json", "application/json", "{}");
    await nothingListed("None of the loaded files is a valid research activity.", /Open Review/);
    await openFile("index.json", "application/json", "{}");
    await nothingListed("An index file is not a valid research activity.", /Open Review/);
    // A corrected file waits for validation, which the empty page offers itself.
    await emptyPage.locator('nav a[title="Review"]').click();
    const correction = emptyPage.locator(".cm-content").first();
    await correction.filter({ hasText: "{}" }).click();
    await emptyPage.keyboard.press("ControlOrMeta+a");
    await emptyPage.keyboard.insertText(activity);
    await emptyPage.getByRole("button", { name: /^Save/ }).first().click();
    await emptyPage.locator('nav a[title="Portfolio"]').click();
    await nothingListed("Some of the loaded files have not been validated yet.");
    if (process.env.PORTFOLIO_SHOTS) await emptyPage.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/portfolio-unvalidated.png` });
    await emptyPage.locator(".page-empty").getByRole("button", { name: "Validate", exact: true }).click();
    await portfolioState(false, true, true, true);
    // A project kept as commented JSON is read too, though Format and Discover take plain JSON only.
    await openFile("index.jsonc", "application/json", `// Project record\n${activity}`);
    await portfolioState(false, false, true, true);
    // A file from a link is validated like one from this device.
    await emptyPage.route("https://example.org/index.json", (route) => route.fulfill({ body: activity, contentType: "application/json", headers: { "Access-Control-Allow-Origin": "*" } }));
    await emptyPage.locator('nav a[title="Home"]').click();
    await emptyPage.getByRole("button", { name: "Open file or folder" }).click();
    await emptyPage.getByRole("button", { name: "URL", exact: true }).click();
    await emptyPage.getByLabel("File URL", { exact: true }).fill("https://example.org/index.json");
    await emptyPage.getByRole("button", { name: "Load URL", exact: true }).click();
    await emptyPage.getByText("1 files loaded; 0 entries skipped").first().waitFor();
    await emptyPage.locator('nav a[title="Portfolio"]').click();
    await portfolioState(false, true, true, true);
    // A valid activity that is not a project's index file stays out of Portfolio, which says so.
    await openFile("baseline.json", "application/json", activity);
    await nothingListed("The loaded activities have other file names.");
    if (process.env.PORTFOLIO_SHOTS) await emptyPage.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/portfolio-unlisted.png` });
    await openFile("index.json", "application/json", activity);
    await portfolioState(false, true, true, true);
    if (process.env.PORTFOLIO_SHOTS) await emptyPage.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/portfolio-filled.png` });
    // Portfolio and Planning are separate: a wiki alone is an empty portfolio, even with an index file among its assets.
    await openInPortfolio("Folder", wikiFolder, "record.json", "0 activities · 7 files");
    await nothingListed("Open local content or try the bundled sample from Home.");
    if (process.env.PORTFOLIO_SHOTS) await emptyPage.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/portfolio-wiki.png` });
    // Proposed plans follow the others in a section of their own.
    await emptyPage.locator('nav a[title="Planning"]').click();
    await emptyPage.locator(".planning-plan-group").first().waitFor();
    const planSections = () => emptyPage.locator(".planning-plan-group").evaluateAll((sections) => sections.map((section) => [...section.querySelectorAll(":scope > summary .planning-group-name, :scope > summary .planning-column-count, .planning-plan strong")].map((element) => element.textContent.trim())));
    assert.deepEqual(await planSections(), [["Plans", "1", "Committed work"], ["Proposed plans", "2", "First idea", "Second idea"]]);
    if (process.env.PORTFOLIO_SHOTS) await emptyPage.screenshot({ path: `${process.env.PORTFOLIO_SHOTS}/planning-proposed.png`, fullPage: true });
    await emptyPage.locator(".planning-settings > summary").first().click();
    await emptyPage.getByRole("group", { name: "Group by wiki" }).getByRole("button", { name: "ON", exact: true }).click();
    await emptyPage.locator(".planning-plan-group .planning-group").first().waitFor();
    assert.deepEqual((await planSections()).map(([label, count]) => [label, count]), [["Plans", "1"], ["Proposed plans", "2"]]);
    await emptyPage.close();
    const identifierPage = await browser.newPage({ viewport: { width: 1280, height: 800 } });
    identifierPage.setDefaultTimeout(15000);
    await identifierPage.goto(`${origin}${prefix}/`);
    await waitForServices(identifierPage);
    await identifierPage.getByRole("button", { name: "Try Sample Data" }).click();
    await identifierPage.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    // Leaving Home while files are still being checked does not cancel the checks.
    const leavingPage = await browser.newPage();
    leavingPage.setDefaultTimeout(15000);
    await leavingPage.goto(`${origin}${prefix}/`);
    await waitForServices(leavingPage);
    await leavingPage.evaluate(() => { const run = window.acornOperations.run.bind(window.acornOperations); window.checks = new Promise((release) => { window.releaseChecks = release; }); window.acornOperations.run = async (...request) => { window.checking = true; await window.checks; return run(...request); }; });
    const leavingChooser = leavingPage.waitForEvent("filechooser");
    await leavingPage.locator('[data-workspace-drop="true"] button').click();
    await (await leavingChooser).setFiles({ name: "index.json", mimeType: "application/json", buffer: Buffer.from(activity) });
    await leavingPage.waitForFunction(() => window.checking);
    await leavingPage.locator('nav a[title="Portfolio"]').click();
    await leavingPage.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await leavingPage.evaluate(() => window.releaseChecks());
    await leavingPage.locator(".sidebar-session").getByText("1 activity · 1 file", { exact: true }).waitFor();
    await leavingPage.close();
    // Saving an edit leaves the record not validated until Validate is pressed, whatever else reads the selected file.
    const validateAll = identifierPage.locator(".batch-actions").getByRole("button", { name: "Validate", exact: true });
    assert.equal(await validateAll.isDisabled(), true, "The sample loads validated");
    await identifierPage.locator('nav a[title="Review"]').click();
    await identifierPage.locator(".code-editor.cm-ready").first().waitFor();
    await identifierPage.waitForFunction(() => document.getElementById("content")?.value.includes('"title"'));
    await identifierPage.locator("#content-editor").press("ControlOrMeta+End");
    await identifierPage.keyboard.insertText("\n");
    await identifierPage.locator("#tool-save").click();
    await identifierPage.locator('nav a[title="Portfolio"]').click();
    await identifierPage.locator(".activity-dirty-status").getByText(/^1 edited activity not validated/).waitFor();
    await validateAll.click();
    await identifierPage.locator(".activity-dirty-status").waitFor({ state: "detached" });
    assert.equal(await validateAll.isDisabled(), true, "Validate has nothing left to do");
    await checkDetailsSize(identifierPage);
    await checkFullScreenImages(identifierPage);
    await checkPlanAssets(identifierPage);
    await identifierPage.locator('nav a[title="Portfolio"]').click();
    await checkBatchDiscovery(identifierPage);
    await checkIdentifierLookup(identifierPage);
    await identifierPage.close();
    const longPage = await browser.newPage({ viewport: { width: 1280, height: 800 } });
    longPage.setDefaultTimeout(15000);
    await checkLongAsset(longPage, `${origin}${prefix}/`);
    await longPage.close();
    const namedPage = await browser.newPage();
    namedPage.setDefaultTimeout(20000);
    await checkEveryAbbreviation(namedPage, `${origin}${prefix}/`);
    await namedPage.close();
    await rm(wikiFolder, { recursive: true, force: true });
    const busyPage = await browser.newPage();
    await busyPage.goto(`${origin}${prefix}/review`);
    await waitForServices(busyPage);
    await busyPage.evaluate(() => { window.acornOperations.run = () => new Promise(() => {}); });
    await busyPage.locator(".run-actions > button.primary").click();
    await busyPage.locator('.run-actions > button.primary[aria-busy="true"]').waitFor();
    await busyPage.locator('nav a[title="Home"]').click();
    await busyPage.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    await busyPage.locator('nav a[title="Review"]').click();
    await busyPage.getByRole("heading", { name: "Review", exact: true }).waitFor();
    await busyPage.waitForFunction(() => !document.querySelector(".run-actions > button.primary")?.disabled);
    assert.equal(await busyPage.locator(".run-actions > button.primary").getAttribute("aria-busy"), "false", "Leaving a busy tool resets its retained run state");
    await busyPage.close();
    const tourPage = await browser.newPage();
    await tourPage.goto(`${origin}${prefix}/`);
    await tourPage.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    await tourPage.waitForFunction(() => Boolean(window.acornChrome?.tour));
    await tourPage.getByRole("button", { name: "Take a tour" }).click();
    const done = tourPage.getByRole("button", { name: "Done", exact: true });
    for (let step = 0; step < 20 && !await done.isVisible(); step += 1) {
        await tourPage.getByRole("button", { name: "Next", exact: true }).click();
    }
    await done.click();
    await tourPage.locator("#tour-start").waitFor({ state: "hidden" });
    assert.equal(await tourPage.evaluate(() => localStorage.getItem("acorn.v1.state.tour.completed")), "true");
    await tourPage.reload();
    await tourPage.getByRole("heading", { name: "Research Intelligence" }).waitFor();
    await tourPage.locator("#tour-start").waitFor({ state: "hidden" });
    await tourPage.locator('nav a[title="Settings"]').click();
    await tourPage.getByRole("heading", { name: "Settings", exact: true }).waitFor();
    await tourPage.locator("#appearance-settings > summary").click();
    await tourPage.waitForFunction(() => Boolean(window.acornDashboardLayout && window.acornChrome?.tour));
    await tourPage.getByRole("button", { name: "Clear saved settings" }).click();
    await tourPage.getByRole("status").getByText("Saved appearance, sidebar, tour, dashboard, graph, globe, Portfolio view, skipped folders, page settings, settings section, and tab states cleared.", { exact: true }).waitFor();
    assert.equal(await tourPage.evaluate(() => localStorage.getItem("acorn.v1.state.tour.completed")), null);
    await tourPage.locator('nav a[title="Home"]').click();
    await tourPage.getByRole("button", { name: "Take a tour" }).waitFor();
    await tourPage.close();
    const themePage = await browser.newPage({ colorScheme: "light" });
    await themePage.goto(`${origin}${prefix}/settings`);
    await themePage.getByRole("heading", { name: "Settings", exact: true }).waitFor();
    assert.equal(await themePage.locator("details.settings-section").count(), 8, "All Settings cards are disclosures");
    assert.equal(await themePage.locator("details.settings-section[open]").count(), 0, "Settings cards start closed");
    assert.equal(await themePage.locator("details.settings-section > summary h2 .nav-icon").count(), 8, "Every Settings title has an icon");
    await themePage.locator("#appearance-settings > summary").click();
    assert.equal(await themePage.getByRole("button", { name: "System", exact: true }).getAttribute("aria-pressed"), "true", "System is the initial theme choice");
    assert.equal(await themePage.locator("[data-syntax-theme-choice]").count(), 12, "Settings offers all syntax themes");
    assert.equal(await themePage.locator(".theme-selector-acorn .theme-thumbnail-half").count(), 2, "ACORN previews both appearances");
    assert.match(await themePage.locator(".theme-thumbnail-half-dark").evaluate((node) => getComputedStyle(node).clipPath), /^polygon\(/);
    await themePage.locator("[data-syntax-theme-choice=github]").click();
    assert.equal(await themePage.locator(".syntax-theme-preview").evaluate((node) => getComputedStyle(node).backgroundColor), "rgb(255, 255, 255)");
    for (const [choice, background, keyword] of [["dracula", "rgb(40, 42, 54)", "rgb(139, 233, 253)"], ["material-dark", "rgb(47, 47, 47)", "rgb(199, 146, 234)"], ["night-owl", "rgb(1, 22, 39)", "rgb(127, 219, 202)"]]) {
        await themePage.locator(`[data-syntax-theme-choice=${choice}]`).click();
        assert.equal(await themePage.locator(".syntax-theme-preview").evaluate((node) => getComputedStyle(node).backgroundColor), background);
        assert.equal(await themePage.locator(".syntax-theme-preview .token.keyword").first().evaluate((node) => getComputedStyle(node).color), keyword);
    }
    await themePage.locator("[data-syntax-theme-choice=vscode]").click();
    assert.equal(await themePage.locator(".syntax-theme-preview .token.keyword").first().evaluate((node) => getComputedStyle(node).color), "rgb(0, 0, 255)");
    await themePage.getByRole("button", { name: "Dark", exact: true }).click();
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.appearance.theme")), "dark");
    assert.equal(await themePage.locator(".syntax-theme-preview").evaluate((node) => getComputedStyle(node).backgroundColor), "rgb(30, 30, 30)");
    const darkToggle = themePage.locator("#theme-toggle");
    const restingBackground = await darkToggle.evaluate((button) => getComputedStyle(button).backgroundColor);
    await darkToggle.hover();
    await themePage.waitForTimeout(150);
    assert.notEqual(await darkToggle.evaluate((button) => getComputedStyle(button).backgroundColor), restingBackground, "The dark theme toggle highlights on hover");
    await themePage.reload();
    await themePage.getByRole("heading", { name: "Settings", exact: true }).waitFor();
    await themePage.locator("#appearance-settings[open]").waitFor();
    assert.equal(await themePage.locator(".workspace").getAttribute("data-theme"), "dark", "A saved theme is applied on reload");
    assert.equal(await themePage.getByRole("button", { name: "Dark", exact: true }).getAttribute("aria-pressed"), "true");
    assert.equal(await themePage.locator("[data-syntax-theme-choice=vscode]").getAttribute("aria-pressed"), "true", "The syntax theme survives reload");
    await themePage.getByRole("button", { name: "Collapse sidebar" }).click();
    await themePage.evaluate(() => {
        localStorage.setItem("acorn.v1.layout.dashboard", JSON.stringify({ schema: 2, pages: { portfolio: { tiles: [{ id: "statuses" }] } } }));
        localStorage.setItem("acorn.v1.state.tour.completed", "true");
        localStorage.setItem("acorn.v1.state.saved-note.hidden", "true");
        localStorage.setItem("acorn.v1.view.globe", JSON.stringify({ layer: "black-marble" }));
        localStorage.setItem("acorn.v1.history.bucket", JSON.stringify({ repositories: ["https://example.com/bucket"], refs: [] }));
    });
    await themePage.locator("#browser-storage > summary").click();
    await themePage.getByRole("button", { name: "Delete all data" }).click();
    await themePage.waitForFunction(() => localStorage.getItem("acorn.v1.history.bucket") === null);
    await themePage.locator(".notifications .notification-text").getByText("Workspace data deleted.", { exact: true }).waitFor();
    assert.equal(await themePage.locator(".workspace").getAttribute("data-theme"), "dark", "Data deletion leaves the active theme selected");
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.appearance.theme")), "dark", "Data deletion preserves appearance");
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.appearance.syntax-theme")), "vscode", "Data deletion preserves code colors");
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.state.tour.completed")), "true", "Data deletion preserves tour completion");
    assert.ok(await themePage.evaluate(() => localStorage.getItem("acorn.v1.layout.dashboard")), "Data deletion preserves dashboard layout");
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.state.sidebar.closed")), "true", "Data deletion preserves sidebar setting");
    assert.ok(await themePage.evaluate(() => localStorage.getItem("acorn.v1.view.globe")), "Data deletion preserves the globe's view");
    // Oakley's look follows the theme until people choose one for every theme.
    await themePage.locator("#assistant-settings > summary").click();
    const looks = themePage.getByRole("group", { name: "Oakley's look", exact: true });
    assert.equal(await looks.count(), 0, "Oakley's look is offered only while Oakley shows");
    await themePage.getByRole("group", { name: "Show Oakley", exact: true }).getByRole("button", { name: "ON" }).click();
    await looks.waitFor();
    assert.deepEqual(await looks.getByRole("button").evaluateAll((buttons) => buttons.map((button) => [button.textContent, button.getAttribute("aria-pressed")])), [["Theme", "true"], ["Smooth", "false"], ["Retro", "false"]]);
    // The place and look controls are the same size, side by side or stacked, with each label above its control on the left.
    const choiceBoxes = () => themePage.locator("#assistant-settings .oakley-choice-field").evaluateAll((fields) => fields.map((field) => [".oakley-control-label", "[role=group]"].map((part) => {
        const { bottom, height, left, top, width } = field.querySelector(part).getBoundingClientRect();
        return { bottom, height, left, top, width };
    })));
    const wideViewport = themePage.viewportSize();
    for (const [width, isStacked] of [[wideViewport.width, false], [390, true]]) {
        await themePage.setViewportSize({ width, height: wideViewport.height });
        const boxes = await choiceBoxes();
        const [[, place], [, look]] = boxes;
        const shown = `at ${width}px: ${JSON.stringify(boxes)}`;
        assert.equal(boxes.length, 2);
        assert.ok(Math.abs(place.height - look.height) < 0.5 && Math.abs(place.width - look.width) < 0.5, `The place and look controls are the same size ${shown}`);
        assert.equal(look.top > place.bottom, isStacked, `The place and look controls share a row while both fit ${shown}`);
        assert.ok(isStacked || Math.abs(place.top - look.top) < 0.5, `The place and look controls line up ${shown}`);
        assert.ok(boxes.every(([label, control]) => label.bottom <= control.top && Math.abs(label.left - control.left) < 1), `Each label is above its control on the left ${shown}`);
    }
    await themePage.setViewportSize(wideViewport);
    const drawnByTheme = () => themePage.locator(".workspace").evaluate((workspace) => {
        const before = workspace.dataset.theme;
        const drawn = ["dark", "light", "uswds", "grid", "retro"].map((theme) => {
            workspace.dataset.theme = theme; workspace.dataset.colorScheme = window.acornThemes.find(({ id }) => id === theme).colorScheme;
            const shown = [...document.querySelectorAll("#oakley-launcher :is(.oakley-chat-avatar,.oakley-avatar-pixel)")].filter((drawing) => drawing.getBoundingClientRect().width > 0);
            const ink = getComputedStyle(shown[0].querySelector(".oakley")).color;
            return [theme, ...shown.map((drawing) => drawing.className === "oakley-avatar-pixel" ? "retro" : "smooth"), ink];
        });
        workspace.dataset.theme = before; workspace.dataset.colorScheme = window.acornThemes.find((theme) => theme.id === before).colorScheme;
        return drawn;
    });
    const look = async (name) => {
        await looks.getByRole("button", { name, exact: true }).click();
        await themePage.locator(`.workspace[data-oakley-avatar="${name.toLowerCase()}"]`).waitFor();
        return drawnByTheme();
    };
    const followed = await drawnByTheme();
    assert.deepEqual(followed.map(([theme, drawing]) => [theme, drawing]), [["dark", "smooth"], ["light", "smooth"], ["uswds", "smooth"], ["grid", "retro"], ["retro", "retro"]], "Oakley follows the theme at first");
    for (const [name, drawing] of [["Smooth", "smooth"], ["Retro", "retro"]]) assert.deepEqual(await look(name), followed.map(([theme, , ink]) => [theme, drawing, ink]), `${name} Oakley shows in every theme with that theme's color`);
    await themePage.reload();
    await looks.waitFor();
    assert.equal(await looks.getByRole("button", { name: "Retro" }).getAttribute("aria-pressed"), "true", "Oakley's look survives a reload");
    assert.equal((await drawnByTheme())[0][1], "retro");
    const clearButton = themePage.getByRole("button", { name: "Clear saved settings" });
    assert.match(await clearButton.evaluate((button) => document.getElementById(button.getAttribute("aria-describedby")).textContent), /^Go back to the default settings.*your theme, .*globe views, the folders skipped when loading, and what you chose in each page's Settings\..*Your files and bookmarks are kept\.$/);
    if (process.env.DIAGRAM_SHOTS) {
        await themePage.setViewportSize({ width: 1280, height: 900 });
        for (const theme of ["dark", "light", "retro", "uswds", "grid"]) {
            await themePage.locator(".workspace").evaluate((node, name) => { node.dataset.theme = name; node.dataset.colorScheme = window.acornThemes.find((theme) => theme.id === name).colorScheme; }, theme);
            await themePage.locator(".settings-reset").screenshot({ path: resolve(process.env.DIAGRAM_SHOTS, `reset-${theme}.png`) });
        }
        const roomy = themePage.viewportSize();
        await themePage.setViewportSize({ width: 390, height: 844 });
        await themePage.locator(".workspace").evaluate((node) => { node.dataset.theme = "dark"; node.dataset.colorScheme = "dark"; });
        await themePage.locator(".settings-reset").screenshot({ path: resolve(process.env.DIAGRAM_SHOTS, "reset-phone.png") });
        await themePage.setViewportSize(roomy);
    }
    await themePage.evaluate(() => {
        const remove = Storage.prototype.removeItem;
        Storage.prototype.removeItem = function (key) { if (key === "acorn.v1.layout.dashboard") throw Error("storage denied"); return remove.call(this, key); };
        window.__restoreRemoveItem = () => { Storage.prototype.removeItem = remove; };
    });
    await themePage.getByRole("button", { name: "Clear saved settings" }).click();
    await themePage.getByRole("status").getByText("Some saved settings could not be cleared. Check browser storage and retry.", { exact: true }).waitFor();
    assert.ok(await themePage.evaluate(() => localStorage.getItem("acorn.v1.layout.dashboard")), "Failed removal retains the saved layout");
    await themePage.evaluate(() => window.__restoreRemoveItem());
    await themePage.getByRole("button", { name: "Clear saved settings" }).click();
    await themePage.getByRole("status").getByText("Saved appearance, sidebar, tour, dashboard, graph, globe, Portfolio view, skipped folders, page settings, settings section, and tab states cleared.", { exact: true }).waitFor();
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.layout.dashboard")), null);
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.appearance.theme")), null);
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.appearance.syntax-theme")), null);
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.state.tour.completed")), null);
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.state.sidebar.closed")), null);
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.state.saved-note.hidden")), null);
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.appearance.oakley")), null);
    assert.equal(await themePage.locator(".workspace").getAttribute("data-oakley-avatar"), "theme", "Clearing settings lets Oakley follow the theme again");
    assert.equal(await themePage.evaluate(() => localStorage.getItem("acorn.v1.view.globe")), null);
    assert.equal(await themePage.getByRole("button", { name: "System", exact: true }).getAttribute("aria-pressed"), "true");
    assert.equal(await themePage.locator(".workspace").getAttribute("data-theme"), "light");
    await themePage.getByRole("button", { name: "Collapse sidebar" }).waitFor();
    await themePage.reload();
    await themePage.getByRole("heading", { name: "Settings", exact: true }).waitFor();
    await themePage.locator("#appearance-settings > summary").click();
    assert.equal(await themePage.getByRole("button", { name: "System", exact: true }).getAttribute("aria-pressed"), "true", "Clearing settings restores the System default after reload");
    assert.equal(await themePage.locator("[data-syntax-theme-choice=auto]").getAttribute("aria-pressed"), "true", "Clearing settings restores Match theme");
    await themePage.close();
    const previewPage = await browser.newPage({ colorScheme: "dark" });
    await previewPage.goto(`${origin}${prefix}/settings?preview-loader=1&theme=light`);
    await waitForServices(previewPage);
    assert.equal(await previewPage.getByRole("status", { name: "Loading ACORN Research Intelligence" }).count(), 1, "The preview announces that startup is in progress");
    assert.equal(await previewPage.locator("#boot").isVisible(), true, "Loader preview stays visible after the app is ready");
    assert.equal(await previewPage.locator("#main").evaluate((main) => getComputedStyle(main).visibility), "hidden");
    assert.equal(await previewPage.locator(".workspace").getAttribute("data-theme"), "light", "URL theme overrides the dark system preference");
    assert.equal(await previewPage.locator("#boot").evaluate((boot) => getComputedStyle(boot).backgroundColor), "rgb(247, 248, 250)");
    assert.equal(await previewPage.evaluate(() => localStorage.getItem("acorn.v1.appearance.theme")), null, "URL theme is not saved");
    assert.equal(await previewPage.locator("#boot span").textContent(), "Plant an acorn, grow your science 🌱");
    await previewPage.waitForFunction(() => { const image = document.querySelector("#boot img"); return image && image.complete && image.naturalWidth > 0; });
    await previewPage.evaluate(() => localStorage.setItem("acorn.v1.appearance.theme", "light"));
    await previewPage.goto(`${origin}${prefix}/settings?preview-loader=1&theme=dark`);
    await waitForServices(previewPage);
    assert.equal(await previewPage.locator(".workspace").getAttribute("data-theme"), "dark", "URL theme overrides the saved light preference");
    assert.equal(await previewPage.locator("#boot").evaluate((boot) => getComputedStyle(boot).backgroundColor), "rgb(31, 34, 41)");
    assert.equal(await previewPage.evaluate(() => localStorage.getItem("acorn.v1.appearance.theme")), "light", "URL theme leaves the saved preference unchanged");
    await previewPage.goto(`${origin}${prefix}/settings`);
    await previewPage.getByRole("heading", { name: "Settings", exact: true }).waitFor();
    await previewPage.locator("#boot").waitFor({ state: "hidden" });
    assert.equal(await previewPage.locator(".workspace").getAttribute("data-theme"), "light", "Removing the override restores the saved preference");
    await previewPage.close();
    assert.deepEqual(failures, []);
    console.log(`Pages browser smoke passed at ${prefix || "/"}: assets, WASM operation, navigation and direct-route refresh.`);
} finally {
    await browser.close();
    await new Promise((closed) => server.close(closed));
}
