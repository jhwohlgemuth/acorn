import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium, firefox, webkit } from "playwright";

const root = resolve(process.argv[2]);
const prefix = `/${(process.argv[3] ?? "").replace(/^\/+|\/+$/g, "")}`.replace(/\/$/, "");
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
    try {
        const path = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
        assert.ok(path.startsWith(`${prefix}/`));
        const relative = path.slice(prefix.length);
        const file = resolve(root, `.${relative}`);
        assert.ok(file === root || file.startsWith(`${root}${sep}`));
        const candidate = relative === "/" ? `${root}/index.html` : file;
        const bytes = await readFile(candidate).catch(() => readFile(`${root}/index.html`));
        response.writeHead(200, { "Content-Type": types[extname(candidate)] ?? "text/html" });
        response.end(bytes);
    } catch {
        response.writeHead(404);
        response.end();
    }
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
const browser = await ({ chromium, firefox, webkit })[process.argv[4] || "chromium"].launch();
async function waitForResultsPanel(page, collapsed) {
    await page.locator(collapsed ? ".tool-grid.results-collapsed" : ".tool-grid:not(.results-collapsed)").waitFor();
    await page.locator(".tool-grid").evaluate(async node => {
        await Promise.all(node.getAnimations().map(animation => animation.finished));
    });
}
async function assertPidUnderlineColors(page) {
    const colors = await page.evaluate(() => {
        const workspace = document.querySelector(".workspace");
        const originalTheme = workspace.getAttribute("data-theme");
        const marks = Array.from(document.querySelectorAll(".cm-discovered-pid[data-pid]"));
        const badges = Array.from(document.querySelectorAll(".pid-badge[data-pid]"));
        try {
            return ["dark", "light"].map(theme => {
                workspace.setAttribute("data-theme", theme);
                return marks.map(mark => ({
                    kind: mark.dataset.pid,
                    underline: getComputedStyle(mark).textDecorationColor,
                    tag: getComputedStyle(badges.find(badge => badge.dataset.pid === mark.dataset.pid)).color,
                }));
            });
        } finally {
            if (originalTheme === null) workspace.removeAttribute("data-theme");
            else workspace.setAttribute("data-theme", originalTheme);
        }
    });
    assert.ok(new Set(colors[0].map(color => color.kind)).size > 1, "the example discovers multiple PID types");
    for (const theme of colors) {
        assert.ok(new Set(theme.map(color => color.underline)).size > 1, "PID types use distinct underline colors");
        for (const color of theme) assert.equal(color.underline, color.tag, `${color.kind} underline matches its tag`);
    }
}
async function createProject(page, name) {
    await page.locator('nav a[title="Home"]').click();
    await page.getByRole("button", { name: /Start from template/ }).click();
    await page.getByRole("region", { name: "Project templates" }).getByRole("button", { name }).click();
    await page.getByRole("region", { name: "Template preview" }).getByRole("button", { name: "Create from template" }).click();
}
// Wait until IndexedDB holds a file in every named folder.
async function storedFolders(page, folders) {
    const paths = () => page.evaluate(async () => {
        const settled = request => new Promise((resolve, reject) => {
            request.onsuccess = () => resolve(request.result);
            request.onerror = () => reject(request.error);
        });
        const database = await settled(indexedDB.open("acorn.workspace"));
        const stored = await settled(database.transaction("files").objectStore("files").getAllKeys());
        database.close();
        return stored;
    });
    const missing = stored => folders.filter(folder => !stored.some(path => path.startsWith(`${folder}/`)));
    const deadline = Date.now() + 15000;
    let absent = missing(await paths());
    while (absent.length && Date.now() < deadline) {
        await page.waitForTimeout(50);
        absent = missing(await paths());
    }
    assert.deepEqual(absent, [], "every project is stored");
}
// Two tabs each create a project before either hears of the other's save. `hold` decides which step of the exchange waits
// until the second project exists; both projects must then be in storage and in every tab.
async function assertBothProjectsSurvive(hold) {
    const context = await browser.newContext();
    try {
        const url = `http://127.0.0.1:${server.address().port}${prefix}/`;
        const [own, other] = [await context.newPage(), await context.newPage()];
        [own, other].forEach(page => page.setDefaultTimeout(15000));
        await own.goto(url);
        await createProject(own, /Single activity/);
        await storedFolders(own, ["single-activity"]);
        await other.goto(url);
        await other.waitForFunction(() => document.querySelector(".sidebar-session")?.textContent.includes("1 activity"));
        const held = hold === "notice" ? other : own;
        await held.evaluate(step => {
            const gate = new Promise(resolve => { window.releaseSync = resolve; });
            const [target, name] = step === "notice" ? [window.acornWindowSync, "notifyStorage"] : [window.acornWorkspaceStorage, "restoreChanges"];
            const original = target[name].bind(target);
            target[name] = async (...values) => {
                const early = step === "answer" ? await original(...values) : null;
                window.syncHeld = true;
                await gate;
                return step === "answer" ? early : original(...values);
            };
        }, hold);
        await createProject(other, /Project with papers/);
        await held.waitForFunction(() => window.syncHeld === true);
        await createProject(own, /Collaboration project/);
        await own.waitForFunction(() => document.getElementById("content")?.value.includes("collaboration-project"));
        // A held notice must not be needed: the save itself finds that storage moved on.
        if (hold === "notice") await storedFolders(own, ["collaboration-project", "publication-project/publication-first"]);
        await held.evaluate(() => window.releaseSync());
        await storedFolders(own, ["collaboration-project", "publication-project/publication-first"]);
        const fresh = await context.newPage();
        await fresh.goto(url);
        await fresh.waitForFunction(() => /[1-9]\d* activit/.test(document.querySelector(".sidebar-session")?.textContent));
        const stored = await fresh.locator(".sidebar-session").textContent();
        for (const page of [own, other]) await page.waitForFunction(text => document.querySelector(".sidebar-session")?.textContent === text, stored);
        assert.equal(await own.getByText("Workspace saving stopped").count(), 0, "another tab's save is not reported as a failure");
    } finally {
        await context.close();
    }
}
try {
    const emptyContext = await browser.newContext();
    const emptyPage = await emptyContext.newPage();
    await emptyPage.goto(`http://127.0.0.1:${server.address().port}${prefix}/discover`);
    await emptyPage.locator(".code-editor:has(#content).cm-ready").waitFor();
    const emptyPopoutPromise = emptyContext.waitForEvent("page");
    await emptyPage.locator(".code-editor:has(#content)").getByRole("button", { name: "Open code editor in new tab" }).click();
    await emptyPage.getByRole("button", { name: "Use example", exact: true }).click();
    const emptyPopout = await emptyPopoutPromise;
    await emptyPopout.locator("#content").waitFor({ state: "attached" });
    await emptyPage.waitForFunction(() => document.getElementById("content")?.value.length > 0);
    const emptyExample = await emptyPage.locator("#content").inputValue();
    await emptyPopout.waitForFunction(text => document.getElementById("content")?.value === text, emptyExample);
    const exampleLines = emptyExample.split("\n");
    const revealedIndex = exampleLines.findIndex((line, index) => index > 0 && line.trim().length > 3);
    const revealedLine = exampleLines[revealedIndex];
    const revealedStart = revealedLine.length - revealedLine.trimStart().length + 1;
    await emptyPage.evaluate(([line, start, end]) => window.acornEditors.reveal("content", line, start, line, end), [revealedIndex + 1, revealedStart, revealedLine.trimEnd().length + 1]);
    await emptyPopout.waitForFunction(text => window.getSelection()?.toString() === text, revealedLine.trim());
    await emptyPage.evaluate(() => { window.acornWindowSync.publish = () => {}; });
    await emptyPage.getByRole("button", { name: "Clear", exact: true }).click();
    await emptyPage.waitForFunction(() => document.getElementById("content")?.value === "");
    await emptyPopout.waitForFunction(() => document.getElementById("content")?.value === "");
    await emptyPage.getByRole("button", { name: "Use example", exact: true }).click();
    await emptyPopout.waitForFunction(text => document.getElementById("content")?.value === text, emptyExample);
    await emptyContext.close();
    const context = await browser.newContext();
    const page = await context.newPage();
    page.setDefaultTimeout(15000);
    await page.goto(`http://127.0.0.1:${server.address().port}${prefix}/`);
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    const popupPromise = page.context().waitForEvent("page");
    await page.getByRole("link", { name: "Open dashboard in new tab" }).click();
    const dashboard = await popupPromise;
    await dashboard.getByRole("heading", { name: "Dashboard", exact: true }).waitFor();
    await dashboard.waitForFunction(() => Number(document.querySelector('.metric[data-tile-id="activities"] strong')?.textContent) > 0);
    assert.equal(await dashboard.locator("#workspace-navigation, .mobile-bar, .page-toolbar").count(), 0, "the dashboard tab contains no workspace navigation or toolbar");
    assert.equal(await dashboard.locator("main").evaluate(node => getComputedStyle(node).marginLeft), "0px", "the dashboard uses the full tab width");
    await page.locator('nav a[title="Settings"]').click();
    await page.locator("#browser-storage > summary").click();
    await page.getByRole("button", { name: "Delete all data" }).click();
    await dashboard.getByText(/^No validated activities yet/).waitFor();
    await page.locator('nav a[title="Home"]').click();
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await dashboard.waitForFunction(() => Number(document.querySelector('.metric[data-tile-id="activities"] strong')?.textContent) > 0);
    await page.locator('nav a[title="Portfolio"]').click();
    await page.getByRole("button", { name: "Edit dashboard" }).click();
    await page.getByRole("button", { name: "Remove Organizations" }).click();
    await dashboard.locator('[data-tile-id="organizations"]').waitFor({ state: "detached" });
    const activityTotal = await page.locator('.metric[data-tile-id="activities"] strong').textContent();
    const counts = (tab, text) => tab.waitForFunction((expected) => document.querySelector('.metric[data-tile-id="activities"] strong')?.textContent === expected, text);
    const sourceOf = (tab) => tab.getByRole("group", { name: "Dashboard data" }).locator('[aria-pressed="true"]').textContent();
    const bookmarkToggles = page.locator(".catalog-activity-section .planning-bookmark-toggle");
    await page.getByRole("group", { name: "Dashboard data" }).getByRole("button", { name: "Bookmarks" }).click();
    const bookmarksPopup = page.context().waitForEvent("page");
    await page.getByRole("link", { name: "Open dashboard in new tab" }).click();
    const bookmarksDashboard = await bookmarksPopup;
    bookmarksDashboard.setDefaultTimeout(15000);
    await bookmarksDashboard.getByText(/^No bookmarks yet/).waitFor();
    assert.equal(new URL(bookmarksDashboard.url()).pathname + new URL(bookmarksDashboard.url()).search, `${prefix}/dashboard?source=bookmarks`);
    await bookmarkToggles.nth(0).click();
    await counts(bookmarksDashboard, "1");
    await bookmarkToggles.nth(1).click();
    await counts(bookmarksDashboard, "2");
    await bookmarkToggles.nth(1).click();
    await counts(bookmarksDashboard, "1");
    assert.equal(await sourceOf(dashboard), "Portfolio", "Another tab's choice leaves this tab's source alone");
    await counts(dashboard, activityTotal);
    await Promise.all([dashboard.reload(), bookmarksDashboard.reload()]);
    await Promise.all([counts(dashboard, activityTotal), counts(bookmarksDashboard, "1")]);
    assert.deepEqual([await sourceOf(dashboard), await sourceOf(bookmarksDashboard)], ["Portfolio", "Bookmarks"], "Each tab keeps its source after a reload");
    assert.equal(await bookmarksDashboard.locator('[data-tile-id="organizations"]').count(), 0, "Both sources share one layout");
    // A direct visit starts with the last choice and names it in the address; an unknown source means Portfolio.
    await bookmarksDashboard.goto(`http://127.0.0.1:${server.address().port}${prefix}/dashboard`);
    await bookmarksDashboard.waitForURL(`**${prefix}/dashboard?source=bookmarks`);
    await counts(bookmarksDashboard, "1");
    await bookmarksDashboard.goto(`http://127.0.0.1:${server.address().port}${prefix}/dashboard?source=everything`);
    await counts(bookmarksDashboard, activityTotal);
    assert.equal(await sourceOf(bookmarksDashboard), "Portfolio");
    await bookmarksDashboard.getByRole("group", { name: "Dashboard data" }).getByRole("button", { name: "Bookmarks" }).click();
    await bookmarksDashboard.waitForURL(`**${prefix}/dashboard?source=bookmarks`);
    await counts(bookmarksDashboard, "1");
    await page.locator('nav a[title="Settings"]').click();
    // Settings remembers that this section is open from the earlier visit.
    if (!await page.getByRole("button", { name: "Delete all data" }).isVisible()) await page.locator("#browser-storage > summary").click();
    await page.getByRole("button", { name: "Delete all data" }).click();
    await bookmarksDashboard.getByText(/^No bookmarks yet/).waitFor();
    await dashboard.getByText(/^No validated activities yet/).waitFor();
    await bookmarksDashboard.close();
    await page.locator('nav a[title="Home"]').click();
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await counts(dashboard, activityTotal);
    await page.locator('nav a[title="Portfolio"]').click();
    await page.getByRole("group", { name: "Dashboard data" }).getByRole("button", { name: "Portfolio" }).click();
    await page.getByRole("button", { name: "Edit dashboard" }).click();
    if (await page.locator('[data-tile-id="organizations"]').count()) await page.getByRole("button", { name: "Remove Organizations" }).click();
    await dashboard.locator('[data-tile-id="organizations"]').waitFor({ state: "detached" });
    await dashboard.getByRole("button", { name: "Edit dashboard" }).click();
    await dashboard.getByRole("button", { name: "Move Statuses up" }).click();
    await page.waitForFunction(() => [...document.querySelectorAll("[data-tile-id]")].map(tile => tile.dataset.tileId).join() === "activities,contributors,statuses,top-topics,identifiers");
    const saved = await dashboard.evaluate(() => localStorage.getItem("acorn.dashboard.layout.v1"));
    assert.equal(JSON.parse(saved).schema, 2);
    await dashboard.evaluate(text => {
        const layout = JSON.parse(text);
        layout.pages.portfolio.tiles.find(tile => tile.id === "statuses").cell = { row: 12, column: 4 };
        localStorage.setItem("acorn.dashboard.layout.v1", JSON.stringify(layout));
    }, saved);
    await page.locator('.dashboard-slot[style*="--tile-row:12"] [data-tile-id="statuses"]').waitFor();
    const newer = JSON.stringify({ schema: 3, pages: {} });
    await dashboard.evaluate(text => localStorage.setItem("acorn.dashboard.layout.v1", text), newer);
    await page.locator('[data-tile-id="organizations"]').waitFor();
    await page.getByRole("button", { name: "Remove Organizations" }).click();
    await page.getByText("Tile visibility changed, but could not be saved on this device.").waitFor();
    assert.equal(await dashboard.evaluate(() => localStorage.getItem("acorn.dashboard.layout.v1")), newer, "a layout from a newer version is never overwritten");
    await dashboard.evaluate(() => localStorage.removeItem("acorn.dashboard.layout.v1"));
    await page.locator('[data-tile-id="organizations"]').waitFor();
    await dashboard.close();
    await page.locator('nav a[title="Review"]').click();
    await page.locator(".code-editor:has(#content).cm-ready").waitFor();
    await page.locator("#content-editor").press("ControlOrMeta+End");
    await page.keyboard.insertText(" ");
    let source = await page.locator("#content").inputValue();
    const ordinary = await page.context().newPage();
    await ordinary.goto(page.url());
    await ordinary.locator("#content").waitFor({ state: "attached" });
    await ordinary.waitForFunction(text => document.getElementById("content")?.value === text, source);
    assert.equal(await page.locator("#content").inputValue(), source, "opening an ordinary tab preserves the active draft");
    await ordinary.close();
    await page.getByRole("button", { name: "Use example" }).click();
    source = await page.locator("#content").inputValue();
    const editorPromise = page.context().waitForEvent("page");
    await page.locator(".code-editor:has(#content)").getByRole("button", { name: "Open code editor in new tab" }).click();
    const editor = await editorPromise;
    await editor.locator("#content-editor").waitFor();
    await editor.getByRole("button", { name: "Show results" }).waitFor();
    assert.ok(await editor.locator(".editor-run-action").evaluate(node => {
        const pane = node.closest(".tool-input-column");
        return pane.getBoundingClientRect().right - node.getBoundingClientRect().right >= 14;
    }), "the Run button has space before the results panel bar");
    assert.equal(await editor.locator(".editor-fullscreen-name").innerText(), "Review Metadata", "the editor tab names its active Review mode");
    assert.equal(await page.locator(".editor-fullscreen-name").textContent(), "Content", "the main editor keeps its field label");
    assert.equal(await editor.locator("#tool-result-content").isVisible(), false, "a new editor tab starts with empty results closed");
    await page.locator("#tool-run").click();
    await page.locator(".results .empty").waitFor({ state: "detached" });
    await page.locator(".editor-issue-nav:not([hidden])").waitFor({ state: "attached" });
    await editor.getByRole("button", { name: "Hide results" }).waitFor();
    assert.equal(await editor.locator("#workspace-navigation, .mobile-bar, .page-toolbar").count(), 0, "the code editor tab contains no workspace navigation or toolbar");
    await editor.getByRole("button", { name: "Find", exact: true }).waitFor();
    await editor.locator(".tool-settings").waitFor({ state: "hidden" });
    assert.equal(await editor.locator(".review-modes").isVisible(), false, "Review mode selection stays in the main window");
    assert.equal(await page.locator(".tool-settings").isVisible(), true, "Review settings remain in the main window");
    await editor.locator(".results").waitFor({ state: "attached" });
    await editor.locator(".results .empty").waitFor({ state: "detached" });
    assert.equal(await editor.locator(".results .result-settings").isVisible(), true, "Review result settings appear in the editor tab");
    await editor.locator(".results .result-settings > summary").click();
    await editor.locator(".results .result-settings .result-controls").waitFor();
    assert.equal(await editor.locator(".results .result-settings .result-controls").isVisible(), true, "Review result settings can be opened");
    await editor.locator(".results .result-settings > summary").click();
    const toggleStyleProperties = ["backgroundColor", "borderTopWidth", "boxShadow", "paddingTop", "minHeight"];
    const leftToggleStyle = await page.locator(".sidebar .collapse").evaluate((node, properties) => properties.map(property => getComputedStyle(node)[property]), toggleStyleProperties);
    const rightToggleStyle = await editor.locator(".results-toggle").evaluate((node, properties) => properties.map(property => getComputedStyle(node)[property]), toggleStyleProperties);
    assert.deepEqual(rightToggleStyle, leftToggleStyle, "the right panel toggle shares the left panel toggle styling");
    assert.equal(await editor.locator("#content").inputValue(), source, "the editor tab starts with the current input");
    await editor.locator(".editor-issue-nav:not([hidden])").waitFor();
    assert.equal(await editor.locator(".page-title").isVisible(), false, "the editor tab does not reopen the Review page heading");
    assert.equal(await editor.locator(".card.editor .field:has(> .code-editor) > span").count(), 0, "the editor tab omits the duplicate Content heading");
    assert.equal(await editor.locator("#content").getAttribute("aria-label"), "Review Metadata", "the editor uses the tool title as its accessible label");
    assert.ok(await editor.locator(".code-editor:has(#content)").evaluate(node => {
        const editorRect = node.getBoundingClientRect();
        const fieldRect = node.parentElement.getBoundingClientRect();
        return editorRect.top - fieldRect.top <= 1 && editorRect.left - fieldRect.left <= 1 && editorRect.height > fieldRect.height * 0.9;
    }), "the code editor fills its field without a heading or inset");
    assert.equal(await editor.locator(".results").evaluate(node => {
        const rect = node.getBoundingClientRect();
        return node.contains(document.elementFromPoint(rect.left + Math.min(20, rect.width / 2), rect.top + Math.min(20, rect.height / 2)));
    }), true, "validation results are visible beside the editor without scrolling");
    assert.ok(await editor.locator(".code-editor:has(#content)").evaluate(node => node.getBoundingClientRect().bottom <= innerHeight + 1), "the editor fits the window height");
    const expandedEditorWidth = await editor.locator(".tool-input-column").evaluate(node => node.getBoundingClientRect().width);
    const expandedResultsIcon = await editor.locator(".results-toggle-side .legacy-icon").innerHTML();
    assert.ok(expandedResultsIcon.includes("m4-12 3 4-3 4"), "the expanded results use the panel-open icon");
    await editor.locator('.cm-content').first().focus();
    await editor.keyboard.press('Control+Shift+\\');
    assert.equal(await editor.locator('#tool-result-content').isVisible(), false, 'Ctrl+Shift+backslash hides Results from editor focus');
    await editor.keyboard.press('Meta+Shift+\\');
    assert.equal(await editor.locator('#tool-result-content').isVisible(), true, 'Command+Shift+backslash restores Results');
    await waitForResultsPanel(editor, false);
    assert.ok(await editor.locator(".tool-grid").evaluate(node => getComputedStyle(node).transitionDuration.split(",").some(duration => parseFloat(duration) > 0)), "the Results panel animates when toggled");
    await editor.getByRole("button", { name: "Hide results" }).click();
    await waitForResultsPanel(editor, true);
    assert.equal(await editor.locator("#tool-result-content").isVisible(), false, "hiding results hides their content");
    assert.ok((await editor.locator(".results-toggle-side .legacy-icon").innerHTML()).includes("M14 8l-3 4 3 4"), "the collapsed results use the panel icon");
    assert.ok(await editor.locator(".tool-input-column").evaluate(node => node.getBoundingClientRect().width) > expandedEditorWidth, "hiding results gives the editor more width");
    assert.ok(await editor.locator(".results").evaluate(node => node.getBoundingClientRect().width <= 48), "the hidden results use a narrow reopen control");
    await editor.getByRole("button", { name: "Show results" }).press("Enter");
    await waitForResultsPanel(editor, false);
    assert.equal(await editor.locator("#tool-result-content").isVisible(), true, "keyboard activation restores the results");
    assert.equal(await editor.locator(".results-toggle-side .legacy-icon").innerHTML(), expandedResultsIcon, "the results toggle restores its expanded icon");
    await editor.setViewportSize({ width: 390, height: 844 });
    await waitForResultsPanel(editor, false);
    assert.ok(await editor.locator(".code-editor:has(#content)").isVisible(), "the editor remains visible at a narrow width");
    assert.ok(await editor.locator(".code-editor:has(#content)").evaluate(node => node.getBoundingClientRect().bottom < innerHeight), "the editor leaves room for results at a narrow width");
    assert.ok(await editor.locator(".results").evaluate(node => node.getBoundingClientRect().bottom <= innerHeight + 1), "results fit the editor tab viewport at a narrow width");
    const expandedEditorHeight = await editor.locator(".tool-input-column").evaluate(node => node.getBoundingClientRect().height);
    await editor.getByRole("button", { name: "Hide results" }).click();
    await waitForResultsPanel(editor, true);
    assert.ok(await editor.locator(".tool-input-column").evaluate(node => node.getBoundingClientRect().height) > expandedEditorHeight, "hiding results gives the editor more height on narrow screens");
    const collapsedResultsHeight = await editor.locator(".results").evaluate(node => node.getBoundingClientRect().height);
    assert.ok(collapsedResultsHeight <= 48, `the hidden results remain accessible on narrow screens (${collapsedResultsHeight}px)`);
    await editor.getByRole("button", { name: "Show results" }).click();
    await waitForResultsPanel(editor, false);
    await editor.setViewportSize({ width: 1280, height: 720 });
    const popoutEditor = editor.locator(".code-editor:has(#content)");
    await popoutEditor.locator(".editor-run-action").waitFor();
    await editor.waitForFunction(() => document.querySelector(".code-editor:has(#content)")?.classList.contains("is-fullscreen"));
    assert.equal(await popoutEditor.locator(".editor-fullscreen-group").isVisible(), false, "the editor tab has no duplicate full-screen control");
    await editor.locator("#content-editor").press("Escape");
    assert.equal(await popoutEditor.evaluate(node => node.classList.contains("is-fullscreen")), true, "Escape keeps the editor tab full screen");
    await editor.evaluate(() => window.acornEditors.toggleFullscreen("content"));
    assert.equal(await popoutEditor.evaluate(node => node.classList.contains("is-fullscreen")), true, "the full-screen API keeps the editor tab locked");
    await page.getByRole("link", { name: "Open code editor tab" }).waitFor();
    await page.locator(".review-modes [role=tab]").filter({ hasText: "FAIR" }).click();
    await editor.waitForFunction(() => document.querySelector('.review-modes [role=tab][aria-selected="true"]')?.textContent?.includes("FAIR"));
    await editor.getByText("Review FAIR", { exact: true }).waitFor();
    assert.equal(await popoutEditor.evaluate(node => node.classList.contains("is-fullscreen")), true, "changing review modes keeps the editor full screen");
    await page.locator(".review-modes [role=tab]").filter({ hasText: "Readability" }).click();
    await editor.getByText("Review Readability", { exact: true }).waitFor();
    await page.locator(".review-modes [role=tab]").filter({ hasText: "Metadata" }).click();
    await editor.waitForFunction(() => document.querySelector('.review-modes [role=tab][aria-selected="true"]')?.textContent?.includes("Metadata"));
    await editor.getByText("Review Metadata", { exact: true }).waitFor();
    assert.equal(await editor.locator("#content").inputValue(), source);
    await editor.locator("#content-editor").press("ControlOrMeta+End");
    await editor.keyboard.insertText(" ");
    await page.waitForFunction(text => document.getElementById("content")?.value === `${text} `, source);
    await page.getByRole("button", { name: "Clear", exact: true }).click();
    await page.getByRole("button", { name: "Use example" }).click();
    await editor.waitForFunction(() => document.getElementById("content")?.value.length > 20);
    const example = await editor.locator("#content").inputValue();
    await page.waitForFunction(text => document.getElementById("content")?.value === text, example);
    await popoutEditor.locator(".editor-run-action").click();
    await page.locator(".results .empty").waitFor({ state: "detached" });
    await page.locator(".editor-issue-nav:not([hidden])").waitFor({ state: "attached" });
    assert.equal(await page.locator("#content").inputValue(), await editor.locator("#content").inputValue());
    await page.locator('nav a[title="Discover identifiers"]').click();
    await page.getByRole("button", { name: "Use example" }).click();
    await page.getByRole("button", { name: "Discover identifiers", exact: true }).click();
    await page.locator(".results .empty").waitFor({ state: "detached" });
    assert.equal(await page.locator(".results .result-settings").isVisible(), true, "Discover sorting and filtering remain in the main window");
    const discoverInput = await page.locator("#content").inputValue();
    await page.locator(".code-editor:has(#content) .cm-discovered-pid").first().waitFor();
    await assertPidUnderlineColors(page);
    assert.equal(await page.locator(".editor-issue-nav").isVisible(), false, "discovered PIDs are not validation issues");
    assert.equal(await page.locator(".cm-discovered-pid").first().evaluate(node => getComputedStyle(node).textDecorationStyle), "dotted", "discovered PIDs have a dotted underline");
    await page.locator('.cm-discovered-pid[data-pid="doi"]').first().hover();
    const pidTooltip = page.locator('.cm-diagnostic-tooltip[data-severity="discovered"]');
    await pidTooltip.waitFor();
    assert.equal(await pidTooltip.locator(".cm-diagnostic-tooltip-badge").innerText(), "DOI");
    assert.equal(await pidTooltip.locator(".cm-diagnostic-tooltip-path").innerText(), "10.1000/182");
    assert.equal(await pidTooltip.locator("a").getAttribute("href"), "https://www.doi.org/the-identifier/resources/handbook/");
    assert.equal(await pidTooltip.locator("a").getAttribute("rel"), "noopener noreferrer");
    assert.equal(await pidTooltip.evaluate(node => getComputedStyle(node).borderLeftColor), await page.locator('.pid-badge[data-pid="doi"]').first().evaluate(node => getComputedStyle(node).color), "PID popup matches its tag color");
    await pidTooltip.locator("a").hover();
    assert.equal(await pidTooltip.isVisible(), true, "the documentation link stays available when hovered");
    await page.locator(".identifier-row").filter({ hasText: "10.1000/182" }).getByRole("button", { name: /Show identifier in input/ }).click();
    await page.waitForFunction(() => window.getSelection()?.toString() === "10.1000/182");
    const discoverPromise = page.context().waitForEvent("page");
    await page.locator(".code-editor:has(#content)").getByRole("button", { name: "Open code editor in new tab" }).click();
    const discoverEditor = await discoverPromise;
    await discoverEditor.locator("#content-editor").waitFor();
    await discoverEditor.getByRole("button", { name: "Hide results" }).waitFor();
    assert.equal(await discoverEditor.locator(".editor-fullscreen-name").innerText(), "Discover identifiers", "other editor tabs use their tool title");
    assert.equal(new URL(editor.url()).pathname.endsWith("/review"), true, "the original Review editor stays on Review");
    assert.equal(new URL(discoverEditor.url()).pathname.endsWith("/discover"), true, "Discover opens its own editor tab");
    assert.equal(await editor.locator("#content").inputValue(), example, "the Review draft remains in its editor tab");
    assert.equal(await discoverEditor.locator(".review-modes:visible, .tool-settings:visible").count(), 0, "tool settings and Review modes stay in the main window");
    assert.equal(await discoverEditor.locator(".results .result-settings").isVisible(), true, "Discover result settings appear in the editor tab");
    await discoverEditor.locator(".results .result-settings > summary").click();
    await discoverEditor.locator(".results .result-settings .result-controls").waitFor();
    assert.equal(await discoverEditor.getByRole("group", { name: "Filter identifiers by type" }).isVisible(), true, "Discover filters can be opened in the editor tab");
    await discoverEditor.locator(".results .result-settings > summary").click();
    await editor.locator("#content-editor").press("ControlOrMeta+End");
    await editor.keyboard.insertText(" ");
    assert.equal(await editor.locator("#content").inputValue(), `${example} `, "the Review editor remains editable while Discover is open");
    assert.equal(await page.locator("#content").inputValue(), discoverInput, "background Review edits do not replace Discover input");
    await discoverEditor.locator(".results .empty").waitFor({ state: "detached" });
    await discoverEditor.locator(".cm-discovered-pid").first().waitFor();
    await assertPidUnderlineColors(discoverEditor);
    await discoverEditor.locator('.cm-discovered-pid[data-pid="doi"]').first().hover();
    await discoverEditor.locator('.cm-diagnostic-tooltip[data-severity="discovered"] a').waitFor();
    assert.equal(await discoverEditor.locator("#content").inputValue(), discoverInput, "the editor tab starts with the current tool input");
    await page.getByRole("button", { name: "Clear", exact: true }).click();
    await page.waitForFunction(() => document.getElementById("content")?.value === "");
    await discoverEditor.waitForFunction(() => document.getElementById("content")?.value === "");
    await page.getByRole("button", { name: "Use example", exact: true }).click();
    await page.waitForFunction(text => document.getElementById("content")?.value === text, discoverInput);
    await discoverEditor.waitForFunction(text => document.getElementById("content")?.value === text, discoverInput);
    await page.getByRole("button", { name: "Discover identifiers", exact: true }).click();
    await discoverEditor.locator(".cm-discovered-pid").first().waitFor();
    await discoverEditor.setViewportSize({ width: 390, height: 844 });
    assert.ok(await discoverEditor.locator(".results").evaluate(node => node.scrollWidth <= node.clientWidth + 1), "Discover source links fit a narrow results panel");
    await discoverEditor.setViewportSize({ width: 1280, height: 720 });
    await discoverEditor.locator(".identifier-row").filter({ hasText: "10.1000/182" }).getByRole("button", { name: /Show identifier in input/ }).click();
    await discoverEditor.waitForFunction(() => window.getSelection()?.toString() === "10.1000/182");
    assert.ok(await discoverEditor.locator(".code-editor:has(#content)").evaluate(node => node.getBoundingClientRect().height > innerHeight / 2), "other tools also open in the editor layout");
    await discoverEditor.getByRole("button", { name: "Hide results" }).click();
    assert.equal(await discoverEditor.locator("#tool-result-content").isVisible(), false, "Discover results can be hidden in the editor tab");
    await discoverEditor.getByRole("button", { name: "Show results" }).click();
    const popupEdit = "DOI: 10.1000/99999";
    await discoverEditor.locator("#content-editor").press("ControlOrMeta+End");
    await discoverEditor.keyboard.insertText(popupEdit);
    await page.waitForFunction(text => document.getElementById("content")?.value === text, `${discoverInput}${popupEdit}`);
    await discoverEditor.locator(".cm-discovered-pid").first().waitFor({ state: "detached" });
    await discoverEditor.close();
    await page.locator(".editor-popout-placeholder").waitFor({ state: "detached" });
    assert.equal(await page.locator("#content").inputValue(), `${discoverInput}${popupEdit}`, "popup edits remain in the parent after closing the editor tab");
    await page.locator("#content-editor").press("ControlOrMeta+End");
    assert.equal(await page.locator("#content-editor .cm-line:last-child").textContent(), popupEdit, "the parent code editor shows the popup edit");
    await page.locator('nav a[title="Review"]').click();
    await page.getByRole("link", { name: "Open code editor tab" }).waitFor();
    await page.waitForFunction(text => document.getElementById("content")?.value === text, `${example} `);
    assert.equal(await editor.locator("#content").inputValue(), `${example} `, "Review edits survive while Discover is open");
    const tabCount = page.context().pages().length;
    await page.getByRole("link", { name: "Open code editor tab" }).click();
    assert.equal(page.context().pages().length, tabCount, "reopening the same tool focuses its existing tab");
    await editor.evaluate(() => { window.acornOperations.run = () => new Promise(() => {}); });
    await popoutEditor.locator(".editor-run-action").click();
    await editor.locator("#tool-run[disabled]").waitFor({ state: "attached" });
    await editor.close();
    await page.locator("#tool-run:not([disabled])").waitFor();
    await page.locator(".editor-popout-placeholder").waitFor({ state: "detached" });
    await page.locator(".code-editor:has(#content) .editor-toolbar").waitFor({ state: "visible" });
    const copiedUrl = new URL(page.url());
    copiedUrl.searchParams.set("acorn-editor", "content");
    const copiedEditor = await page.context().newPage();
    await copiedEditor.goto(copiedUrl.href);
    await copiedEditor.locator("#content-editor").waitFor();
    assert.equal(await copiedEditor.evaluate(() => window.name), "", "a copied editor URL has no popup window name");
    const copiedLayout = await copiedEditor.evaluate(() => ({ url: location.href, body: document.body.className, navigation: document.querySelectorAll("#workspace-navigation, .mobile-bar, .page-toolbar").length }));
    assert.equal(copiedLayout.navigation, 0, `a copied editor URL uses the standalone layout: ${JSON.stringify(copiedLayout)}`);
    const copiedToggle = copiedEditor.locator(".results-toggle");
    await copiedToggle.waitFor();
    const copiedToggleLabel = await copiedToggle.getAttribute("aria-label");
    await copiedToggle.click();
    assert.notEqual(await copiedToggle.getAttribute("aria-label"), copiedToggleLabel, "a copied editor URL can toggle results");
    await copiedEditor.close();

    await page.getByRole("button", { name: "Clear", exact: true }).click();
    await page.getByRole("button", { name: "Use example" }).click();
    assert.ok((await page.locator("#content").inputValue()).length > 0);
    let releaseNavigation;
    const navigationHold = new Promise(resolve => { releaseNavigation = resolve; });
    let markNavigationPaused;
    const navigationPaused = new Promise(resolve => { markNavigationPaused = resolve; });
    await page.context().route(/\/review\?acorn-editor=content(?:$|&|#)/, async route => {
        markNavigationPaused();
        await navigationHold;
        await route.continue();
    });
    const delayedEditorPromise = page.context().waitForEvent("page");
    const openEditor = page.locator(".code-editor:has(#content)").getByRole("button", { name: "Open code editor in new tab" }).click();
    await navigationPaused;
    await page.getByRole("button", { name: "Clear", exact: true }).click();
    await page.waitForFunction(() => document.getElementById("content")?.value === "");
    releaseNavigation();
    await openEditor;
    const delayedEditor = await delayedEditorPromise;
    await delayedEditor.locator("#content-editor").waitFor();
    await delayedEditor.waitForFunction(() => document.getElementById("content")?.value === "");
    assert.equal(await delayedEditor.locator("#content").inputValue(), "", "the editor refreshes state changed while its page loaded");
    await delayedEditor.close();
    const outcomes = await Promise.allSettled(["answer", "read", "notice"].map(hold => assertBothProjectsSurvive(hold).catch(cause => { throw new Error(`Held ${hold}: ${cause.message}`, { cause }); })));
    assert.deepEqual(outcomes.filter(outcome => outcome.status === "rejected").map(outcome => outcome.reason.message), [], "unsaved projects survive another tab's save");
    console.log("Dashboard and code editor tabs synchronized.");
} finally {
    await browser.close();
    await new Promise(resolve => server.close(resolve));
}
