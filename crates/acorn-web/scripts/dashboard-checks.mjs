// Dashboard checks shared by the browser smokes, each on a page that shows the sample portfolio.
import assert from "node:assert/strict";

export const layoutKey = "acorn.v1.layout.dashboard";
/** Every tile with the size it starts at, as `src/dashboard/mod.rs` lists them. */
const catalog = (() => {
    const [number, breakdown, chart, review] = [[4, 2], [6, 6], [6, 3], [4, 4]].map(([columns, rows]) => ({ columns, rows }));
    return {
        activities: number, organizations: number, contributors: number, "top-topics": breakdown, statuses: chart, identifiers: chart,
        "unique-identifiers": number, outputs: number, technology: breakdown, partners: breakdown, "organization-activities": breakdown, health: chart, "open-source": chart,
        "logbook-entries": chart, "activity-starts": chart, "output-years": chart, coverage: review, "recent-updates": review,
    };
})();
export const originalTiles = ["activities", "organizations", "contributors", "top-topics", "statuses", "identifiers"];
// The saved dashboard as the app writes it, or the original one when nothing is saved.
export async function savedLayout(page) {
    const text = await page.evaluate((key) => localStorage.getItem(key), layoutKey);
    const saved = text && JSON.parse(text);
    assert.ok(!saved || saved.schema === 2, `The app saves version 2 layouts: ${text}`);
    const every = saved?.pages.portfolio.tiles ?? originalTiles.map((id) => ({ id }));
    // Tiles that the original dashboard lacks stay hidden until someone adds them.
    const tiles = every.filter((tile) => originalTiles.includes(tile.id) || !tile.hidden);
    const named = (name) => Object.fromEntries(tiles.filter((tile) => tile[name]).map((tile) => [tile.id, tile[name]]));
    return { order: tiles.map(({ id }) => id), hidden: tiles.filter((tile) => tile.hidden).map(({ id }) => id), cells: named("cell"), sizes: named("size") };
}
export async function waitForSavedLayout(page, expected) {
    const end = Date.now() + 15000;
    let layout = await savedLayout(page);
    while (!expected(layout) && Date.now() < end) {
        await page.waitForTimeout(25);
        layout = await savedLayout(page);
    }
    assert.ok(expected(layout), `The dashboard layout is saved: ${expected} for ${JSON.stringify(layout)}`);
}
/** Open the dashboard's Settings section, which holds every control and starts closed. */
export async function openSettings(page) {
    const settings = page.locator(".dashboard-settings");
    if (!await settings.evaluate((section) => section.open)) await settings.locator("summary").click();
    // The section shows what it holds a frame after it opens.
    await settings.getByRole("group", { name: "Dashboard source" }).waitFor();
}
/** Show or hide the controls on each tile with the choice in Settings. */
export async function showControls(page, shown = true) {
    await openSettings(page);
    await page.getByRole("group", { name: "Tile controls", exact: true }).getByRole("button", { name: shown ? "Show" : "Hide", exact: true }).click();
    await page.waitForFunction((expected) => (document.querySelectorAll(".dashboard-tile-controls").length > 0) === expected, shown);
}
/** The icon button that gives a tile's size in its name and opens the size grid. */
export const sizeButton = (page, tile) => page.getByRole("button", { name: new RegExp(`^Size of ${tile}, `) });
/** Give a tile a size by its bottom right corner in the size grid. */
export async function chooseSize(page, tile, columns, rows) {
    await sizeButton(page, tile).click();
    const grid = page.getByRole("grid", { name: `Size of ${tile}, columns by rows` });
    await grid.getByRole("gridcell", { name: `${columns} columns by ${rows} rows`, exact: true }).click();
    await grid.waitFor({ state: "detached" });
}
// Show a saved dashboard layout without a reload, the way a change made in another tab arrives.
export async function showDashboardLayout(page, { order, hidden = [], cells = {}, sizes = {} }) {
    const tiles = order.map((id) => ({ id, size: sizes[id], cell: cells[id], hidden: hidden.includes(id) }));
    await page.evaluate(([key, text]) => {
        localStorage.setItem(key, text);
        window.dispatchEvent(new StorageEvent("storage", { key, newValue: text, storageArea: localStorage }));
    }, [layoutKey, JSON.stringify({ schema: 2, pages: { portfolio: { tiles } } })]);
    const shown = order.filter((id) => !hidden.includes(id));
    await page.waitForFunction(({ shown, cells }) => {
        const slots = new Map([...document.querySelectorAll(".dashboard-slot")].map((slot) => [slot.querySelector(".dashboard-tile").dataset.tileId, slot]));
        const placed = Object.entries(cells);
        const packed = document.querySelector(".portfolio-dashboard").dataset.positioned === "false" && [...slots.keys()].join() === shown.join();
        return placed.length ? slots.size === shown.length && placed.every(([id, { row, column }]) => slots.get(id)?.style.getPropertyValue("--tile-row") === `${row}` && slots.get(id).style.getPropertyValue("--tile-column") === `${column}`) : packed;
    }, { shown, cells });
}
// Resolves once a resized window has finished its own transitions, such as the sidebar's.
export async function settledDashboard(page) {
    const { width } = page.viewportSize();
    await page.waitForFunction((expected) => innerWidth === expected, width);
    await page.locator("main").evaluate(async (main) => {
        await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        const tiles = [...main.querySelectorAll(".dashboard-slot")].flatMap((slot) => slot.getAnimations());
        await Promise.allSettled([...main.getAnimations(), ...tiles].map((animation) => animation.finished));
    });
}
// How a number tile shows its value: below a readable title and inside the tile.
export async function numberTile(page, id) {
    return page.locator(`.metric[data-tile-id="${id}"]`).evaluate((tile) => {
        const [bounds, title, value] = [tile, tile.querySelector("h3"), tile.querySelector(".metric-value")].map((node) => node.getBoundingClientRect());
        const [titleSize, valueSize] = ["h3", ".metric-value"].map((name) => Number.parseFloat(getComputedStyle(tile.querySelector(name)).fontSize));
        return { width: bounds.width, valueSize, readable: titleSize >= 14 && valueSize >= 40 && title.bottom <= value.top && value.bottom <= bounds.bottom && value.right <= bounds.right };
    });
}
// Left, top, width and height of every tile, relative to the dashboard.
export async function tilePlaces(page) {
    await settledDashboard(page);
    return page.locator(".portfolio-dashboard").evaluate((dashboard) => {
        const grid = dashboard.getBoundingClientRect();
        return Object.fromEntries([...dashboard.querySelectorAll(".dashboard-slot")].map((slot) => {
            const { left, top, width, height } = slot.getBoundingClientRect();
            return [slot.querySelector(".dashboard-tile").dataset.tileId, [left - grid.left, top - grid.top, width, height].map(Math.round)];
        }));
    });
}
// Problems with where the tiles sit: overlaps, tiles outside the grid or below their smallest size, and visual order that differs from page order.
export async function dashboardGeometry(page) {
    await settledDashboard(page);
    return page.locator(".portfolio-dashboard").evaluate((dashboard) => {
        const style = getComputedStyle(dashboard);
        const [gap, columns, grid] = [Number.parseFloat(style.rowGap), style.gridTemplateColumns.split(" ").length, dashboard.getBoundingClientRect()];
        const column = (grid.width + gap) / columns;
        const smallest = { 2: { number: 1, chart: 2 }, 6: { number: 2, chart: 2 }, 12: { number: 2, chart: 2 } }[columns];
        const tiles = [...dashboard.querySelectorAll(".dashboard-slot")].map((slot) => {
            const { left, right, top, bottom, width, height } = slot.getBoundingClientRect();
            const tile = slot.querySelector(".dashboard-tile");
            const text = document.createRange();
            text.selectNodeContents(tile.querySelector(".dashboard-tile-title"));
            const broken = new Set([...text.getClientRects()].map((line) => Math.round(line.top))).size > text.toString().split(" ").length;
            return { id: tile.dataset.tileId, broken, left, right, top, bottom, width, height, least: smallest[tile.matches(".metric") ? "number" : "chart"] * column - gap };
        });
        const before = (one, other) => one.top < other.top - 1 || (Math.abs(one.top - other.top) <= 1 && one.left < other.left);
        const problems = tiles.flatMap((tile, index) => [
            ...(tile.broken ? [`${tile.id} breaks a word of its title`] : []),
            ...(tile.width < tile.least - 1 ? [`${tile.id} is ${tile.width}px wide, less than ${tile.least}px`] : []),
            ...(tile.left < grid.left - 1 || tile.right > grid.right + 1 || tile.bottom > grid.bottom + 1 ? [`${tile.id} leaves the grid`] : []),
            ...(index > 0 && !before(tiles[index - 1], tile) ? [`${tile.id} appears before ${tiles[index - 1].id}`] : []),
            ...tiles.slice(index + 1).filter((other) => tile.left < other.right - 1 && other.left < tile.right - 1 && tile.top < other.bottom - 1 && other.top < tile.bottom - 1).map((other) => `${tile.id} overlaps ${other.id}`),
        ]);
        const covered = tiles.reduce((sum, { width, height }) => sum + (width + gap) * (height + gap), 0) / ((grid.width + gap) * (grid.height + gap));
        return { columns, covered: Math.round(covered * 1000) / 10, height: Math.round(grid.height), problems, sizes: Object.fromEntries(tiles.map(({ id, width }) => [id, Math.round(width)])) };
    });
}
/** Middle of an element in the window, after scrolling it into view. */
async function middle(locator) {
    await locator.evaluate((node) => node.scrollIntoView({ block: "center" }));
    const { x, y, width, height } = await locator.boundingBox();
    return { x: x + width / 2, y: y + height / 2 };
}
/** Tiles in the order the page lists them. */
export const shownOrder = (page) => page.locator(".portfolio-dashboard [data-tile-id]").evaluateAll((tiles) => tiles.map((tile) => tile.dataset.tileId));
/** Drag packed tiles by handle and corner with a mouse: each step previews, Escape undoes it, and a release saves it. */
export async function checkMouseDragging(page) {
    await page.setViewportSize({ width: 1440, height: 1000 });
    await showDashboardLayout(page, { order: originalTiles });
    await settledDashboard(page);
    await showControls(page);
    const handle = page.getByRole("button", { name: "Drag Activities to reorder" });
    const slot = (id) => page.locator(`.dashboard-slot:has([data-tile-id="${id}"])`);
    const start = await middle(handle);
    const target = await slot("contributors").boundingBox();
    const saved = () => page.evaluate((key) => localStorage.getItem(key), layoutKey);
    const before = await saved();
    const dragged = ["organizations", "contributors", "activities", ...originalTiles.slice(3)];
    const over = async () => {
        await settledDashboard(page);
        await page.mouse.move(start.x, start.y);
        await page.mouse.down();
        await page.mouse.move(target.x + 40, target.y + 40, { steps: 6 });
        await page.waitForFunction((order) => [...document.querySelectorAll(".portfolio-dashboard [data-tile-id]")].map((tile) => tile.dataset.tileId).join() === order, dragged.join());
    };
    await over();
    assert.equal(await saved(), before, "A preview is not saved");
    // The place under the pointer does not change with the preview, so holding still or shaking never flips it back.
    await page.mouse.move(target.x + 60, target.y + 60, { steps: 4 });
    assert.deepEqual(await shownOrder(page), dragged);
    await page.keyboard.press("Escape");
    await page.waitForFunction((order) => [...document.querySelectorAll(".portfolio-dashboard [data-tile-id]")].map((tile) => tile.dataset.tileId).join() === order, originalTiles.join());
    await page.mouse.up();
    assert.deepEqual([await shownOrder(page), await saved(), await page.locator(".is-dragging").count()], [originalTiles, before, 0], "Escape puts the tile back and saves nothing");
    assert.equal(await handle.count(), 1, "Escape ends the drag, not editing");
    await over();
    await page.mouse.up();
    await waitForSavedLayout(page, (layout) => layout.order[2] === "activities");
    await page.waitForFunction(() => document.activeElement?.getAttribute("aria-label") === "Drag Activities to reorder");
    await settledDashboard(page);
    const corner = await middle(slot("statuses").locator(".dashboard-resize-handle"));
    const { width, height } = await slot("statuses").boundingBox();
    await page.mouse.move(corner.x, corner.y);
    await page.mouse.down();
    await page.mouse.move(corner.x - width / 3, corner.y + height / 3, { steps: 6 });
    await page.waitForFunction((width) => document.querySelector('.dashboard-slot:has([data-tile-id="statuses"])').getBoundingClientRect().width < width * 0.75, width);
    assert.equal(await sizeButton(page, "Statuses").getAttribute("aria-label"), "Size of Statuses, 4 columns by 4 rows", "The size button follows the preview");
    await page.mouse.up();
    await waitForSavedLayout(page, (layout) => layout.sizes.statuses?.columns === 4 && layout.sizes.statuses.rows === 4);
    // A pointer held near the bottom of the window scrolls to tiles that were out of view.
    await page.setViewportSize({ width: 1440, height: 620 });
    await settledDashboard(page);
    const high = await middle(page.getByRole("button", { name: "Drag Organizations to reorder" }));
    const scrolled = await page.evaluate(() => scrollY);
    await page.mouse.move(high.x, high.y);
    await page.mouse.down();
    await page.mouse.move(high.x, 600, { steps: 6 });
    await page.waitForFunction((from) => scrollY > from + 200, scrolled);
    await page.keyboard.press("Escape");
    await page.mouse.up();
    const still = await page.evaluate(() => scrollY);
    await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    assert.equal(await page.evaluate(() => scrollY), still, "Scrolling stops with the drag");
    await showControls(page, false);
}
/** Drag tiles to any place that fits: a gap stays, an occupied place is refused, and corners grow only into free space. */
export async function checkFreeDragging(page) {
    await page.setViewportSize({ width: 1440, height: 1200 });
    await showDashboardLayout(page, { order: originalTiles });
    await settledDashboard(page);
    // Placing freely shows the tile controls, and ending it goes back to what Tile controls was set to.
    const arrange = page.getByRole("button", { name: "Place freely" });
    const arranging = (on, controls) => page.waitForFunction(([on, controls]) => {
        const chosen = document.querySelector('.dashboard-controls-choices [aria-pressed="true"]')?.textContent;
        return document.querySelector(".dashboard-arrange").getAttribute("aria-pressed") === `${on}` && document.querySelectorAll(".dashboard-tile-controls").length > 0 === controls && chosen === (controls ? "Show" : "Hide");
    }, [on, controls]);
    await showControls(page, false);
    await arrange.click();
    await arranging(true, true);
    await arrange.click();
    await arranging(false, false);
    await arrange.click();
    await showControls(page, false);
    await arranging(false, false);
    await showControls(page);
    await arrange.click();
    await arranging(true, true);
    await arrange.click();
    await arranging(false, true);
    await arrange.click();
    const slot = (id) => page.locator(`.dashboard-slot:has([data-tile-id="${id}"])`);
    const cell = (id) => slot(id).evaluate((node) => [getComputedStyle(node).gridRowStart, getComputedStyle(node).gridColumnStart].join());
    await slot("statuses").evaluate((node) => node.scrollIntoView({ block: "center" }));
    const places = () => page.locator(".dashboard-slot").evaluateAll((slots) => Object.fromEntries(slots.map((node) => {
        const { gridColumn, gridRow } = getComputedStyle(node);
        return [node.querySelector("[data-tile-id]").dataset.tileId, `${gridRow} ${gridColumn}`];
    })));
    const unit = await page.locator(".portfolio-dashboard").evaluate((grid) => {
        const style = getComputedStyle(grid);
        const gap = Number.parseFloat(style.rowGap);
        return { column: (grid.getBoundingClientRect().width + gap) / 12, row: Number.parseFloat(style.gridTemplateRows) + gap };
    });
    const drag = async (locator, columns, rows) => {
        await settledDashboard(page);
        const { x, y, width, height } = await locator.boundingBox();
        await page.mouse.move(x + width / 2, y + height / 2);
        await page.mouse.down();
        await page.mouse.move(x + width / 2 + columns * unit.column, y + height / 2 + rows * unit.row, { steps: 5 });
    };
    const identifiers = page.getByRole("button", { name: "Drag Identifiers to place" });
    const saved = () => page.evaluate((key) => localStorage.getItem(key), layoutKey);
    const before = await saved();
    await drag(identifiers, 0, -3);
    const refused = page.locator(".dashboard-no-room");
    await refused.waitFor();
    assert.equal(await refused.evaluate((node) => [getComputedStyle(node).gridRow, getComputedStyle(node).gridColumn].join()), "3 / span 3,7 / span 6", "The outline shows where the tile does not fit");
    assert.equal(await cell("identifiers"), "6,7", "A tile stays put over an occupied place");
    await page.mouse.up();
    await refused.waitFor({ state: "detached" });
    assert.equal(await saved(), before, "A refused drop saves nothing");
    await page.getByText("No room there. Identifiers stays where it was.", { exact: true }).waitFor();
    await drag(identifiers, -1, 3);
    await page.waitForFunction(() => getComputedStyle(document.querySelector('.dashboard-slot:has([data-tile-id="identifiers"])')).gridColumnStart === "6");
    assert.equal(await cell("identifiers"), "9,6", "The tile previews its place in single-column steps");
    await page.mouse.up();
    await waitForSavedLayout(page, (layout) => layout.cells.identifiers?.row === 9 && layout.cells.identifiers.column === 6);
    const { identifiers: moved, ...others } = await places();
    // The gap below Statuses lets it grow by three rows and no more.
    await drag(slot("statuses").locator(".dashboard-resize-handle"), 0, 4);
    await page.mouse.up();
    await waitForSavedLayout(page, (layout) => layout.sizes.statuses?.rows === 6);
    const { identifiers: unmoved, ...grown } = await places();
    assert.deepEqual([unmoved, { ...grown, statuses: null }], [moved, { ...others, statuses: null }], "Resizing moves no other tile");
    await page.reload();
    await page.waitForFunction(() => Boolean(window.acornDashboardLayout));
    await page.locator('.portfolio-dashboard[data-positioned=true] [data-tile-id="identifiers"]').waitFor();
    await settledDashboard(page);
    assert.deepEqual(await places(), { identifiers: moved, ...grown }, "Places and gaps survive a reload");
    await page.setViewportSize({ width: 800, height: 900 });
    await settledDashboard(page);
    await page.setViewportSize({ width: 1440, height: 1200 });
    await settledDashboard(page);
    assert.deepEqual(await places(), { identifiers: moved, ...grown }, "Places return after a narrower width");
}
/** Add tiles by name with the pointer, leaving the picker closed. */
export async function addTiles(page, ...names) {
    await openSettings(page);
    await page.getByRole("button", { name: "Add tile", exact: true }).click();
    const picker = page.locator("#dashboard-catalog");
    for (const name of names) {
        await picker.getByRole("button", { name: `Add ${name}`, exact: true }).click();
        await picker.getByRole("button", { name: `Remove ${name}`, exact: true }).waitFor();
    }
    await picker.getByRole("button", { name: "Done" }).click();
    await picker.waitFor({ state: "detached" });
}
/** The tile picker lists the catalog once, adds and removes by keyboard, and finds room in a freely placed layout. */
export async function checkTilePicker(page) {
    await page.setViewportSize({ width: 1440, height: 1200 });
    await showDashboardLayout(page, { order: originalTiles });
    await settledDashboard(page);
    await showControls(page);
    const open = page.getByRole("button", { name: "Add tile", exact: true });
    const picker = page.locator("#dashboard-catalog");
    const said = (text) => page.waitForFunction((expected) => document.querySelector(".dashboard-catalog-result")?.textContent === expected, text);
    const focused = (name) => page.waitForFunction((expected) => (document.activeElement?.getAttribute("aria-label") ?? document.activeElement?.textContent) === expected, name);
    await open.focus();
    await page.keyboard.press("Enter");
    await picker.waitFor();
    assert.equal(await page.getByRole("dialog", { name: "Add a tile" }).count(), 1, "The picker is a named dialog");
    assert.deepEqual(await picker.getByRole("heading", { level: 3 }).allTextContents(), ["Totals", "Breakdowns", "Over time", "Portfolio review"]);
    const listed = await picker.locator("[data-catalog-tile]").evaluateAll((entries) => entries.map((entry) => entry.dataset.catalogTile));
    assert.deepEqual(listed.toSorted(), Object.keys(catalog).toSorted(), "The picker lists every tile once");
    assert.equal(await picker.getByRole("button", { name: /^Remove / }).count(), 6, "Shown tiles offer Remove");
    await focused("Done");
    await page.keyboard.press("Tab");
    await focused("Remove Activities");
    await picker.getByRole("button", { name: "Add Outputs", exact: true }).focus();
    await page.keyboard.press("Enter");
    await said("Outputs added. 7 tiles on the dashboard.");
    await focused("Remove Outputs");
    await page.keyboard.press("Space");
    await said("Outputs removed. 6 tiles on the dashboard.");
    await focused("Add Outputs");
    await page.keyboard.press("Enter");
    await said("Outputs added. 7 tiles on the dashboard.");
    await page.keyboard.press("Escape");
    await picker.waitFor({ state: "detached" });
    await focused("Add tile");
    assert.deepEqual(await shownOrder(page), [...originalTiles, "outputs"], "Added tiles follow the others");
    // Reset goes back to the original tiles, keeps the dialog open and leaves the focus where Escape still closes it.
    await open.click();
    const reset = picker.getByRole("button", { name: "Reset", exact: true });
    await picker.getByRole("button", { name: "Remove Activities", exact: true }).click();
    await said("Activities removed. 6 tiles on the dashboard.");
    await reset.focus();
    await page.keyboard.press("Enter");
    await said("Dashboard reset. 6 tiles on the dashboard.");
    await focused("Done");
    assert.equal(await reset.isDisabled(), true, "Nothing is left to reset");
    assert.deepEqual(await shownOrder(page), originalTiles, "Reset brings back the original tiles");
    await page.waitForFunction((key) => localStorage.getItem(key) === null, layoutKey);
    await page.keyboard.press("Escape");
    await picker.waitFor({ state: "detached" });
    await focused("Add tile");
    for (const [width, height] of [[390, 760], [1440, 900]]) {
        await page.setViewportSize({ width, height });
        await open.click();
        await picker.waitFor();
        assert.equal(await picker.locator("[data-catalog-tile]").evaluateAll((rows) => new Set(rows.map((row) => Math.round(row.getBoundingClientRect().left))).size), 1, "The picker lists one tile to a row");
        const fits = await picker.evaluate(async (dialog) => {
            // WebKit reports a place below the window until it draws the opened dialog for the first time.
            await new Promise((drawn) => { requestAnimationFrame(() => requestAnimationFrame(drawn)); });
            const box = dialog.getBoundingClientRect();
            // The page can reserve up to 17px for its scrollbar, which centers the dialog in what is left.
            return box.left >= 0 && box.right <= innerWidth && box.top >= 0 && box.bottom <= innerHeight && dialog.scrollWidth <= dialog.clientWidth && Math.abs(box.left - (document.documentElement.clientWidth - box.right)) < 18;
        });
        assert.ok(fits, `The tile picker is centered in a ${width}px window and fits it`);
        const corners = await picker.locator(".dashboard-catalog-empty").first().evaluate((note) => {
            const workspace = document.querySelector(".workspace");
            const before = workspace.dataset.theme;
            const radii = ["uswds", "retro", "grid"].map((theme) => { workspace.dataset.theme = theme; workspace.dataset.colorScheme = window.acornThemes.find(({ id }) => id === theme).colorScheme; return getComputedStyle(note).borderRadius; });
            workspace.dataset.theme = before; workspace.dataset.colorScheme = window.acornThemes.find((theme) => theme.id === before).colorScheme;
            return radii;
        });
        assert.deepEqual(corners, ["0px", "0px", "0px"], "Notes on tiles without data have square corners in the USWDS, Retro and Grid themes");
        await picker.getByRole("button", { name: "Done" }).click();
        await picker.waitFor({ state: "detached" });
    }
    // The organizations tile leaves a gap that a number tile fits and a trend does not.
    const placed = { order: originalTiles, hidden: ["organizations"], cells: { activities: { row: 1, column: 1 }, contributors: { row: 1, column: 9 }, "top-topics": { row: 3, column: 1 }, statuses: { row: 3, column: 7 }, identifiers: { row: 6, column: 7 } } };
    await showDashboardLayout(page, placed);
    await settledDashboard(page);
    const others = await tilePlaces(page);
    await addTiles(page, "Outputs", "Logbook entries");
    await waitForSavedLayout(page, (layout) => layout.cells.outputs && layout.cells["logbook-entries"]);
    const cells = await page.evaluate((key) => Object.fromEntries(JSON.parse(localStorage.getItem(key)).pages.portfolio.tiles.map(({ id, cell }) => [id, cell])), layoutKey);
    assert.deepEqual([cells.outputs, cells["logbook-entries"]], [{ row: 1, column: 5 }, { row: 9, column: 1 }], "Each tile takes the first space with room for it");
    const now = await tilePlaces(page);
    for (const [id, place] of Object.entries(others)) assert.deepEqual(now[id], place, `${id} stays where it was`);
    await page.getByRole("button", { name: "Reset dashboard" }).click();
    await showControls(page, false);
}
/** Edit with the keyboard alone: pick up, move, resize, drop, refuse and cancel, keeping focus and saying each step. */
export async function checkKeyboardEditing(page) {
    await page.setViewportSize({ width: 1440, height: 1200 });
    await showDashboardLayout(page, { order: originalTiles });
    await settledDashboard(page);
    await page.evaluate(() => {
        const { animate } = Element.prototype;
        window.tileMotions = 0;
        Element.prototype.animate = function (...options) {
            if (this.matches(".dashboard-slot")) window.tileMotions += 1;
            return animate.apply(this, options);
        };
    });
    const motions = () => page.evaluate(() => window.tileMotions);
    const press = async (...keys) => { for (const key of keys) await page.keyboard.press(key); };
    const spoken = (text) => page.waitForFunction((expected) => document.querySelector(".dashboard-steps")?.textContent === expected, text);
    const focused = (name) => page.waitForFunction((expected) => document.activeElement?.getAttribute("aria-label") === expected, name);
    const saved = () => page.evaluate((key) => localStorage.getItem(key), layoutKey);
    const ordered = (order) => page.waitForFunction((expected) => [...document.querySelectorAll(".portfolio-dashboard [data-tile-id]")].map((tile) => tile.dataset.tileId).join() === expected, order.join());
    await openSettings(page);
    await page.getByRole("group", { name: "Tile controls", exact: true }).getByRole("button", { name: "Show", exact: true }).focus();
    await press("Enter");
    const handle = page.getByRole("button", { name: "Drag Activities to reorder" });
    await handle.focus();
    const before = await saved();
    await press("ArrowRight");
    assert.deepEqual(await shownOrder(page), originalTiles, "Arrow keys do nothing until the tile is picked up");
    await press("Enter");
    await page.getByText("Activities picked up.", { exact: false }).waitFor();
    assert.equal(await handle.getAttribute("aria-pressed"), "true");
    await press("ArrowRight", "ArrowDown");
    await spoken("Place 3 of 6.");
    await ordered(["organizations", "contributors", "activities", ...originalTiles.slice(3)]);
    await focused("Drag Activities to reorder");
    assert.equal(await saved(), before, "Moving is a preview until the tile is dropped");
    assert.ok(await motions() > 0, "Tiles slide to their new places");
    await press("Enter");
    await waitForSavedLayout(page, (layout) => layout.order[2] === "activities");
    await focused("Drag Activities to reorder");
    assert.equal(await handle.getAttribute("aria-pressed"), "false");
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.waitForFunction(() => matchMedia("(prefers-reduced-motion: reduce)").matches);
    await settledDashboard(page);
    const calm = await motions();
    const dropped = await shownOrder(page);
    await press("Enter", "ArrowLeft");
    await spoken("Place 2 of 6.");
    await press("Escape");
    await ordered(dropped);
    await page.getByText("Activities is back where it was.", { exact: true }).waitFor();
    await focused("Drag Activities to reorder");
    assert.equal(await motions(), calm, "Tiles move at once with reduced motion");
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await press("Space", "ArrowLeft", "Tab");
    await ordered(dropped);
    await focused("Size of Activities, 4 columns by 2 rows");
    assert.equal(await page.locator(".dashboard-drag-handle[aria-pressed=true]").count(), 0, "Leaving the handle puts the tile back");
    await page.getByRole("button", { name: "Drag Statuses to reorder" }).focus();
    await press("Enter", "Shift+ArrowRight");
    await spoken("7 columns by 3 rows.");
    await press("Shift+ArrowLeft", "Shift+ArrowUp");
    await spoken("6 columns by 2 rows.");
    await press("Shift+ArrowUp");
    await spoken("No further size that way.");
    await press("Shift+ArrowDown", "Shift+ArrowDown");
    await spoken("6 columns by 4 rows.");
    await press("Enter");
    await waitForSavedLayout(page, (layout) => layout.sizes.statuses?.columns === 6 && layout.sizes.statuses.rows === 4);
    await page.getByRole("button", { name: "Move Statuses up" }).focus();
    await press("Enter");
    await waitForSavedLayout(page, (layout) => layout.order[3] === "statuses");
    await focused("Move Statuses up");
    await page.getByRole("button", { name: "Reset dashboard" }).focus();
    await press("Enter");
    await ordered(originalTiles);
    await page.getByRole("button", { name: "Place freely" }).focus();
    await press("Enter");
    const cell = () => page.locator('.dashboard-slot:has([data-tile-id="identifiers"])').evaluate((slot) => [getComputedStyle(slot).gridRowStart, getComputedStyle(slot).gridColumnStart].join());
    await page.getByRole("button", { name: "Drag Identifiers to place" }).focus();
    await press("Enter", "ArrowUp");
    await spoken("Row 5, column 7. No room.");
    await press("Enter");
    await spoken("No room there. Move Identifiers on, or press Escape to put it back.");
    assert.equal(await page.locator(".dashboard-no-room").count(), 1, "A refused drop keeps the tile picked up");
    await press("ArrowDown", "ArrowDown");
    await spoken("Row 7, column 7.");
    await press("ArrowLeft");
    await spoken("Row 7, column 6. No room.");
    await press("ArrowRight", "Shift+ArrowLeft");
    await spoken("5 columns by 3 rows.");
    await focused("Drag Identifiers to place");
    await press("Enter");
    await waitForSavedLayout(page, (layout) => layout.cells.identifiers?.row === 7 && layout.cells.identifiers.column === 7 && layout.sizes.identifiers?.columns === 5);
    assert.equal(await cell(), "7,7");
    await page.getByRole("group", { name: "Tile controls", exact: true }).getByRole("button", { name: "Hide", exact: true }).focus();
    await press("Enter");
    await handle.waitFor({ state: "detached" });
    assert.equal(await page.locator(".dashboard-empty-cell").count(), 0, "Hiding the tile controls ends arranging");
}
/** Drag a packed tile with a finger on its handle, while a swipe elsewhere on the tile still scrolls the page. */
export async function checkTouchDragging(browser, address) {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
    const page = await context.newPage();
    page.setDefaultTimeout(15000);
    await page.goto(`${address}/`);
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.locator("[data-tile-id]").first().waitFor();
    await showControls(page);
    await settledDashboard(page);
    const session = await context.newCDPSession(page);
    const touch = (type, x, y) => session.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x, y }] });
    const swipe = async (from, to) => {
        await touch("touchStart", from.x, from.y);
        for (const step of [0.25, 0.5, 0.75, 1]) await touch("touchMove", from.x + (to.x - from.x) * step, from.y + (to.y - from.y) * step);
    };
    const title = await middle(page.locator('[data-tile-id="top-topics"] .dashboard-tile-title'));
    const top = await page.evaluate(() => scrollY);
    await swipe(title, { x: title.x, y: title.y - 200 });
    await touch("touchEnd");
    // Chromium on Linux keeps scrolling after the finger lifts, which would carry the handle away from where it is measured.
    // Chromium on Windows may hold back `scrollend` until the next touch, so the page is at rest once it stays put for 15 frames.
    await page.waitForFunction(async (from) => {
        let [last, still] = [scrollY, 0];
        while (still < 15) {
            await new Promise(requestAnimationFrame);
            still = scrollY > from + 50 && scrollY === last ? still + 1 : 0;
            last = scrollY;
        }
        return true;
    }, top);
    assert.deepEqual(await shownOrder(page), originalTiles, "A swipe outside a handle scrolls and moves no tile");
    const handle = await middle(page.getByRole("button", { name: "Drag Activities to reorder" }));
    const place = await page.locator('.dashboard-slot:has([data-tile-id="organizations"])').boundingBox();
    const held = await page.evaluate(() => scrollY);
    await swipe(handle, { x: place.x + place.width / 2, y: place.y + place.height / 2 });
    await page.waitForFunction(() => document.querySelector(".portfolio-dashboard [data-tile-id]").dataset.tileId === "organizations");
    assert.equal(await page.evaluate(() => scrollY), held, "A finger on a handle does not scroll the page");
    await touch("touchEnd");
    await waitForSavedLayout(page, (layout) => layout.order[0] === "organizations" && layout.order[1] === "activities");
    await context.close();
}
/** Text and marks that leave their tile, other than inside a region that scrolls. */
async function clippedTiles(page) {
    return page.locator(".dashboard-tile").evaluateAll((tiles) => tiles.flatMap((tile) => {
        const bounds = tile.getBoundingClientRect();
        const scrolls = (node) => node !== tile && (["auto", "scroll"].includes(getComputedStyle(node).overflowY) || scrolls(node.parentElement));
        const outside = [...tile.querySelectorAll(".dashboard-tile-heading *,.dashboard-tile-content *")].filter((node) => {
            const box = node.getBoundingClientRect();
            // Firefox adds room for stroke corners that a slice does not have, so the ring around the slices is measured.
            const hidden = box.width <= 1 || box.height <= 1 || node.closest(".trend-table") || node.matches(".donut-slice");
            return !hidden && !scrolls(node) && (box.left < bounds.left - 1 || box.right > bounds.right + 1 || box.bottom > bounds.bottom + 1);
        });
        return outside.slice(0, 1).map((node) => `${tile.dataset.tileId}: ${node.className?.baseVal ?? node.className} leaves its tile`);
    }));
}
/** Every tile of the catalog at its default size, the smallest, the largest and small squares, packed and freely placed, for both data sources. */
export async function checkEveryTile(page) {
    const order = Object.keys(catalog);
    const every = (columns, rows) => Object.fromEntries(order.map((id) => [id, { columns, rows }]));
    // One tile to a row, left and right in turn, with an empty row after each.
    let row = 1;
    const cells = Object.fromEntries(order.map((id, index) => {
        const cell = { row, column: index % 2 ? 13 - catalog[id].columns : 1 };
        row += catalog[id].rows + 1;
        return [id, cell];
    }));
    const layouts = { "default sizes": { sizes: catalog }, "2 by 2": { sizes: every(2, 2) }, "3 by 3": { sizes: every(3, 3) }, "2 by 5": { sizes: every(2, 5) }, "12 by 8": { sizes: every(12, 8) }, "free places": { sizes: catalog, cells } };
    await page.setViewportSize({ width: 1440, height: 1000 });
    // Bookmark every other activity, so that the two sources differ.
    await page.evaluate(() => {
        const key = "acorn.v1.bookmarks.portfolio";
        const paths = [...document.querySelectorAll(".catalog-activity-section [data-path]")].map((entry) => entry.dataset.path);
        const text = JSON.stringify(paths.filter((_, index) => index % 2 === 0).map((activity) => ({ activity })));
        localStorage.setItem(key, text);
        window.dispatchEvent(new StorageEvent("storage", { key, newValue: text, storageArea: localStorage }));
    });
    let measured = 0;
    for (const source of ["Bookmarks", "Portfolio"]) {
        await openSettings(page);
        await page.getByRole("group", { name: "Dashboard source" }).getByRole("button", { name: source }).click();
        // A tile that a new layout puts under the pointer would open its popup.
        await page.mouse.move(2, 2);
        await page.waitForFunction((bookmarked) => document.querySelector(".dashboard-counted").textContent.includes("bookmarked") === bookmarked, source === "Bookmarks");
        for (const width of [390, 820, 1440, 2000]) {
            await page.setViewportSize({ width, height: 1000 });
            for (const [name, layout] of Object.entries(layouts)) {
                await showDashboardLayout(page, { order, ...layout });
                const { columns, problems } = await dashboardGeometry(page);
                assert.deepEqual([...problems, ...await clippedTiles(page)], [], `Every tile stays in place at ${width}px, ${source}, ${name}`);
                if (layout.cells && columns === 12) {
                    const places = await page.locator(".dashboard-slot").evaluateAll((slots) => Object.fromEntries(slots.map((slot) => [slot.querySelector(".dashboard-tile").dataset.tileId, { row: Number(getComputedStyle(slot).gridRowStart), column: Number(getComputedStyle(slot).gridColumnStart) }])));
                    assert.deepEqual(places, cells, `Free places are kept at ${width}px, ${source}`);
                }
                measured += 1;
            }
        }
    }
    await page.setViewportSize({ width: 1440, height: 1000 });
    return measured;
}
/** Every tile stays readable in each theme, in forced colors where the engine has them, and with text at 200%. With 12 columns a tile keeps the size people chose, so enlarged text may be cut short there, but its number stays whole. */
export async function checkDashboardAppearance(page) {
    await page.mouse.move(2, 2);
    await showDashboardLayout(page, { order: Object.keys(catalog), sizes: catalog });
    await settledDashboard(page);
    const theme = (name) => page.evaluate((next) => {
        const roots = [document.documentElement, document.querySelector(".workspace")];
        const before = roots[1].dataset.theme;
        const { colorScheme } = window.acornThemes.find(({ id }) => id === next);
        for (const root of roots) Object.assign(root.dataset, { colorScheme, theme: next });
        return before;
    }, name);
    const faint = () => page.locator(".dashboard-tile").evaluateAll((tiles) => {
        const context = Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d", { willReadFrequently: true });
        const paint = (...colors) => {
            context.clearRect(0, 0, 1, 1);
            for (const color of colors) { context.fillStyle = color; context.fillRect(0, 0, 1, 1); }
            return [...context.getImageData(0, 0, 1, 1).data].slice(0, 3).map((part) => part / 255);
        };
        const light = (color) => color.map((part) => part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4).reduce((sum, part, index) => sum + part * [0.2126, 0.7152, 0.0722][index], 0);
        const behind = (node) => node ? [...behind(node.parentElement), getComputedStyle(node).backgroundColor] : ["#fff"];
        return tiles.flatMap((tile) => [...tile.querySelectorAll(".dashboard-tile-heading *,.dashboard-tile-content *")].flatMap((node) => {
            const own = [...node.childNodes].some((child) => child.nodeType === Node.TEXT_NODE && child.textContent.trim());
            const box = node.getBoundingClientRect();
            if (!own || box.width <= 1 || box.height <= 1 || node.closest(".trend-table,.sr-only")) return [];
            const style = getComputedStyle(node);
            const below = behind(node);
            const [text, back] = [light(paint(...below, style.color)), light(paint(...below))];
            const contrast = (Math.max(text, back) + 0.05) / (Math.min(text, back) + 0.05);
            const size = Number.parseFloat(style.fontSize);
            const least = size >= 24 || (size >= 18.66 && Number(style.fontWeight) >= 700) ? 3 : 4.5;
            return contrast < least ? [`${tile.dataset.tileId} "${node.textContent.trim().slice(0, 24)}" has ${contrast.toFixed(2)}:1`] : [];
        }));
    });
    const original = await theme("dark");
    for (const name of ["dark", "light", "retro", "uswds", "grid"]) {
        await theme(name);
        // Color transitions end before contrast is read.
        await page.locator(".portfolio-dashboard").evaluate((dashboard) => Promise.allSettled(dashboard.getAnimations({ subtree: true }).map((animation) => animation.finished)));
        const { problems } = await dashboardGeometry(page);
        assert.deepEqual([...problems, ...await clippedTiles(page), ...await faint()], [], `Every tile is readable in the ${name} theme`);
    }
    await theme(original);
    await page.emulateMedia({ forcedColors: "active" });
    const forced = await page.evaluate(() => matchMedia("(forced-colors: active)").matches);
    if (forced) {
        const plain = await page.locator(".dashboard-tile").evaluateAll((tiles) => tiles.flatMap((tile) => {
            const back = getComputedStyle(tile).backgroundColor;
            const marks = [...tile.querySelectorAll(".count-bar,.trend-line,.donut-slice")].filter((mark) => mark.getBoundingClientRect().width > 0);
            const drawn = (mark) => { const style = getComputedStyle(mark); return mark.matches(".trend-line,.donut-slice") ? style.stroke !== back && style.stroke !== "none" : style.backgroundImage !== "none" || style.backgroundColor !== back || Number.parseFloat(style.borderTopWidth) > 0; };
            return [...getComputedStyle(tile).borderTopStyle === "none" ? [`${tile.dataset.tileId} has no border`] : [], ...marks.filter((mark) => !drawn(mark)).slice(0, 1).map((mark) => `${tile.dataset.tileId}: ${mark.className.baseVal ?? mark.className} disappears`)];
        }));
        assert.deepEqual(plain, [], "Tiles and charts keep visible edges in forced colors");
    }
    await page.emulateMedia({ forcedColors: null });
    for (const [width, grows] of [[390, true], [820, true], [1440, false]]) {
        await page.setViewportSize({ width, height: 1000 });
        await settledDashboard(page);
        const enlarged = await page.locator(".portfolio-dashboard").evaluate((dashboard) => {
            const nodes = [...dashboard.querySelectorAll(".dashboard-tile *")].filter((node) => !node.matches(".metric-value") && node instanceof HTMLElement);
            const sizes = nodes.map((node) => Number.parseFloat(getComputedStyle(node).fontSize) * 2);
            nodes.forEach((node, index) => { node.style.fontSize = `${sizes[index]}px`; });
            return nodes.length;
        });
        assert.ok(enlarged > 50);
        const { problems } = await dashboardGeometry(page);
        // Words may break at this size on a phone, where a title is wider than its tile.
        const placed = problems.filter((problem) => !problem.includes("breaks a word"));
        const cut = (await clippedTiles(page)).filter((problem) => grows || problem.includes("metric-value"));
        assert.deepEqual([...placed, ...cut], [], `Tiles make room for ${grows ? "text" : "their number"} at 200% in a ${width}px window`);
        await page.locator(".portfolio-dashboard").evaluate((dashboard) => { for (const node of dashboard.querySelectorAll(".dashboard-tile *")) node.style?.removeProperty("font-size"); });
    }
    await page.setViewportSize({ width: 1440, height: 1000 });
    return forced;
}
/** The size grid follows the pointer and the keyboard, refuses sizes without room, and closes without a change. */
export async function checkTileSizes(page) {
    await page.setViewportSize({ width: 1440, height: 1200 });
    await showDashboardLayout(page, { order: originalTiles });
    await showControls(page);
    const button = sizeButton(page, "Statuses");
    const grid = page.getByRole("grid", { name: "Size of Statuses, columns by rows" });
    const cell = (columns, rows) => grid.getByRole("gridcell", { name: `${columns} columns by ${rows} rows`, exact: true });
    const caption = (...texts) => page.waitForFunction((expected) => [...document.querySelectorAll(".dashboard-size-name > *")].map((node) => node.textContent).join() === expected, texts.join());
    const chosen = () => grid.locator('.dashboard-size-cell[data-chosen="true"]').count();
    const before = await page.evaluate((key) => localStorage.getItem(key), layoutKey);
    assert.deepEqual(await button.evaluate((node) => [node.textContent.trim(), node.querySelectorAll("svg").length, node.title]), ["", 1, "Size of Statuses: 6 × 3"], "The size button is an icon with its size in the tooltip");
    await button.scrollIntoViewIfNeeded();
    await button.click();
    await caption("6 × 3", "Current size");
    assert.equal(await grid.locator(".dashboard-size-cell").count(), 96, "The grid has twelve columns and eight rows");
    assert.equal(await grid.getByRole("gridcell").count(), 77, "Sizes from two columns by two rows are offered");
    await cell(3, 3).hover();
    await caption("3 × 3", "");
    assert.equal(await chosen(), 9, "Every cell up to the pointer is marked");
    await page.keyboard.press("Escape");
    await grid.waitFor({ state: "detached" });
    assert.equal(await page.evaluate((key) => localStorage.getItem(key), layoutKey), before, "Escape changes nothing");
    assert.equal(await button.evaluate((node) => node === document.activeElement), true, "Focus returns to the size button");
    await button.click();
    await cell(3, 3).click();
    await waitForSavedLayout(page, (layout) => layout.sizes.statuses?.columns === 3 && layout.sizes.statuses.rows === 3);
    await settledDashboard(page);
    const donut = await page.locator('[data-tile-id="statuses"]').evaluate((tile) => {
        const [frame, ring] = [tile, tile.querySelector(".donut-chart")].map((node) => node.getBoundingClientRect());
        const controls = [...tile.querySelectorAll(".dashboard-tile-controls button")].map((node) => node.getBoundingClientRect());
        return { size: ring.width, inside: ring.left >= frame.left && ring.right <= frame.right && ring.bottom <= frame.bottom, rows: new Set(controls.map(({ top, height }) => Math.round(top + height / 2))).size };
    });
    assert.ok(donut.size >= 90 && donut.inside, `A donut keeps its ring in three columns and rows: ${JSON.stringify(donut)}`);
    assert.equal(donut.rows, 1, "The controls of a three-column tile share one row");
    await button.focus();
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => document.activeElement?.matches(".dashboard-size-grid"));
    for (const key of ["ArrowLeft", "ArrowLeft", "ArrowUp", "ArrowUp"]) await page.keyboard.press(key);
    await caption("2 × 2", "");
    assert.equal(await grid.evaluate((node) => document.getElementById(node.getAttribute("aria-activedescendant")).getAttribute("aria-label")), "2 columns by 2 rows");
    await page.keyboard.press("Enter");
    await waitForSavedLayout(page, (layout) => layout.sizes.statuses.columns === 2 && layout.sizes.statuses.rows === 2);
    // A mouse that lies still where the grid opens leaves the choice to the keyboard, and takes it over once it moves.
    await button.focus();
    await page.keyboard.press("Enter");
    const spot = await cell(8, 6).boundingBox();
    await page.keyboard.press("Escape");
    await grid.waitFor({ state: "detached" });
    await page.mouse.move(spot.x + 4, spot.y + 4);
    await page.keyboard.press("Enter");
    await grid.waitFor();
    await page.waitForTimeout(200);
    await caption("2 × 2", "Current size");
    await page.keyboard.press("ArrowRight");
    await page.waitForTimeout(200);
    await caption("3 × 2", "");
    await cell(4, 4).hover();
    await caption("4 × 4", "");
    await page.keyboard.press("Escape");
    // Six of the smallest tiles fill one row, and the grid of the last one keeps its size without leaving the dashboard.
    await showDashboardLayout(page, { order: originalTiles, sizes: Object.fromEntries(originalTiles.map((id) => [id, { columns: 2, rows: 2 }])) });
    await settledDashboard(page);
    await sizeButton(page, "Identifiers").click();
    const picker = await page.locator(".dashboard-size-picker").evaluate((node) => {
        const [own, dashboard] = [node, node.closest(".portfolio-dashboard")].map((element) => element.getBoundingClientRect());
        return { cell: node.querySelector(".dashboard-size-cell").getBoundingClientRect().width, inside: own.left >= dashboard.left && own.right <= dashboard.right };
    });
    assert.ok(picker.cell >= 20 && picker.inside, `The size grid is easy to point at from a small tile: ${JSON.stringify(picker)}`);
    await page.keyboard.press("Escape");
    await showDashboardLayout(page, { order: originalTiles });
    await page.getByRole("button", { name: "Place freely" }).click();
    await button.click();
    await cell(6, 4).hover();
    await caption("6 × 4", "No room");
    assert.equal(await cell(6, 4).getAttribute("aria-disabled"), "true");
    // Playwright does not click a disabled cell unless it is told to.
    await cell(6, 4).click({ force: true });
    assert.equal(await grid.count(), 1, "A size without room cannot be chosen");
    await page.locator(".dashboard-settings > summary").focus();
    await grid.waitFor({ state: "detached" });
    await showControls(page, false);
}
/** Pointing at a part of a tile, or reaching it with the keyboard, highlights it and explains it in a popup that stays on screen. */
export async function checkTilePopups(page) {
    await page.setViewportSize({ width: 1440, height: 1200 });
    await showDashboardLayout(page, { order: ["statuses", "top-topics", "activities", "coverage", "logbook-entries", "organizations", "contributors", "identifiers"], hidden: ["organizations", "contributors", "identifiers"] });
    await settledDashboard(page);
    const popup = page.locator(".tile-popup");
    const tile = (id) => page.locator(`[data-tile-id="${id}"]`);
    const says = (text) => page.waitForFunction((expected) => [...document.querySelectorAll(".tile-popup")].map((node) => node.innerText.split(/\s+/).join(" ")).join("|").includes(expected), text);
    const onScreen = async () => assert.ok(await popup.evaluate((node) => { const box = node.getBoundingClientRect(); return box.left >= 0 && box.top >= 0 && box.right <= innerWidth && box.bottom <= innerHeight; }), "The popup stays in the window");
    const [first, second] = await tile("statuses").locator(".donut-legend-row").evaluateAll((rows) => rows.map((row) => ({ label: row.querySelector(".donut-legend-label").textContent, count: row.querySelector("strong").textContent })));
    await tile("statuses").evaluate((node) => node.scrollIntoView({ block: "center" }));
    // The first slice starts at the top of the ring, so this point is on it.
    const ring = await tile("statuses").locator(".donut-ring").boundingBox();
    await page.mouse.move(ring.x + ring.width * 0.6, ring.y + ring.height * 0.11);
    await says(`${first.label} ${first.count} activities`);
    await onScreen();
    const marked = await tile("statuses").evaluate((node) => ["donut-slice", "donut-legend-row"].map((name) => [...node.querySelectorAll(`.${name}`)].map((mark) => mark.dataset.marked === "true").indexOf(true)));
    assert.deepEqual(marked, [0, 0], "A slice and its legend row are highlighted together");
    await tile("statuses").locator(".donut-legend-row").nth(1).hover();
    await says(second.label);
    await page.mouse.move(2, 2);
    await popup.waitFor({ state: "detached" });
    await tile("statuses").locator(".donut-slice").nth(0).focus();
    await says(first.label);
    // The slice grows past the ring's box, so nothing up to the tile may clip it and the tile's padding has to hold it.
    const grown = await tile("statuses").evaluate((node) => {
        const ring = node.querySelector(".donut-ring");
        const rules = [...document.styleSheets].flatMap((sheet) => [...sheet.cssRules]).filter((rule) => rule.selectorText?.startsWith(".donut-slice"));
        const widest = Math.max(...rules.map((rule) => Number.parseFloat(rule.style.strokeWidth) || 0));
        const [box, frame] = [ring, node.querySelector(".dashboard-tile") ?? node].map((part) => part.getBoundingClientRect());
        const reach = (40 + widest / 2 - 50) * box.width / 100;
        const clips = [];
        for (let part = ring; part !== node.parentElement; part = part.parentElement) if (getComputedStyle(part).overflow !== "visible") clips.push(part.getAttribute("class"));
        return { clips, reach, isInside: box.left - reach >= frame.left && box.right + reach <= frame.right && box.top - reach >= frame.top && box.bottom + reach <= frame.bottom };
    });
    assert.deepEqual(grown.clips, [], "A highlighted slice is not cut off");
    assert.ok(grown.reach > 0 && grown.isInside, `A highlighted slice stays in its tile: ${JSON.stringify(grown)}`);
    await page.keyboard.press("Escape");
    await popup.waitFor({ state: "detached" });
    for (const [id, mark, text] of [["top-topics", ".count-bars > li", "of 11 activities"], ["activities", ".metric-value", "Number of activities"], ["coverage", "li", "DOI 11"]]) {
        await tile(id).locator(mark).first().hover();
        await says(text);
        await onScreen();
        assert.equal(await popup.count(), 1, "One popup shows at a time");
    }
    await tile("logbook-entries").locator(".trend-plot").hover();
    await popup.waitFor();
    await onScreen();
    assert.equal(await tile("logbook-entries").locator('.trend-point[data-marked="true"]').count(), 1, "The nearest point of a trend is marked");
    await page.mouse.move(2, 2);
    await popup.waitFor({ state: "detached" });
}
/** The dashboard alone in a new tab: the same layout without any way to change it, its own source after a reload, and changes from the workspace tab. */
export async function checkDashboardTab(page) {
    await showDashboardLayout(page, { order: originalTiles });
    await openSettings(page);
    const opening = page.waitForEvent("popup");
    await page.locator(".dashboard-open").click();
    const tab = await opening;
    tab.setDefaultTimeout(20000);
    await tab.waitForFunction((count) => document.querySelectorAll("[data-tile-id]").length === count && Boolean(window.acornDashboardLayout), originalTiles.length);
    assert.equal(new URL(tab.url()).search, "?source=portfolio");
    assert.equal(await tab.locator(".catalog-activity-section,.dashboard-open").count(), 0, "The new tab shows the dashboard alone");
    const frames = await tab.locator(".portfolio-dashboard-section").evaluate((section) => {
        const workspace = document.querySelector(".workspace");
        const before = workspace.dataset.theme;
        const drawn = ["dark", "light", "retro", "uswds", "grid"].map((theme) => {
            workspace.dataset.theme = theme; workspace.dataset.colorScheme = window.acornThemes.find(({ id }) => id === theme).colorScheme;
            const { borderBottomWidth, boxShadow } = getComputedStyle(section);
            return [theme, borderBottomWidth, boxShadow, getComputedStyle(section, "::after").content].join(" ");
        });
        workspace.dataset.theme = before; workspace.dataset.colorScheme = window.acornThemes.find((theme) => theme.id === before).colorScheme;
        return drawn;
    });
    assert.deepEqual(frames, ["dark", "light", "retro", "uswds", "grid"].map((theme) => `${theme} 0px none none`), "No theme draws a frame around the dashboard in its own tab");
    assert.deepEqual(await tab.locator(".portfolio-dashboard-section").getByRole("button").allTextContents(), ["Portfolio", "Bookmarks"], "The new tab only chooses what to count");
    assert.equal(await tab.locator(".dashboard-settings").count(), 0, "The new tab has no Settings section");
    assert.equal(await tab.getByRole("group", { name: "Dashboard source" }).isVisible(), true, "The source shows without opening anything");
    assert.equal(await tab.locator(".dashboard-tile-controls,.dashboard-resize-handle,.dashboard-buttons,.dashboard-toolbar,#dashboard-catalog").count(), 0, "The new tab cannot change the dashboard");
    await tab.locator('[data-tile-id="statuses"] .donut-slice').first().focus();
    await tab.locator(".tile-popup").waitFor();
    await tab.getByRole("group", { name: "Dashboard source" }).getByRole("button", { name: "Bookmarks" }).click();
    await tab.waitForURL((address) => address.search === "?source=bookmarks");
    await tab.reload();
    await tab.waitForFunction(() => document.querySelector(".dashboard-counted")?.textContent.includes("bookmarked"));
    assert.equal(await page.locator(".dashboard-counted").textContent().then((text) => text.includes("bookmarked")), false, "Each tab keeps its own source");
    await tab.getByRole("group", { name: "Dashboard source" }).getByRole("button", { name: "Portfolio" }).click();
    await tab.locator("[data-tile-id]").first().waitFor();
    await addTiles(page, "Recent updates");
    await tab.locator('[data-tile-id="recent-updates"]').waitFor();
    await showDashboardLayout(page, { order: originalTiles });
    await tab.locator('[data-tile-id="recent-updates"]').waitFor({ state: "detached" });
    await showDashboardLayout(page, { order: originalTiles, hidden: originalTiles });
    await tab.locator(".dashboard-no-tiles").waitFor();
    assert.equal(await tab.locator(".dashboard-no-tiles").getByRole("button").count(), 0, "An empty dashboard offers no tiles to add in the new tab");
    await showDashboardLayout(page, { order: originalTiles });
    await tab.close();
}
/** Adding an element restyles that element, not the activity rows beside it. Chromium only, because it reads a browser trace. */
export async function checkRestyling(page) {
    const session = await page.context().newCDPSession(page);
    const events = [];
    session.on("Tracing.dataCollected", ({ value }) => events.push(...value));
    await session.send("Tracing.start", { categories: "devtools.timeline", transferMode: "ReportEvents" });
    await page.evaluate(() => {
        const added = document.createElement("div");
        document.querySelector(".portfolio-dashboard").append(added);
        added.getBoundingClientRect();
        added.remove();
        document.body.getBoundingClientRect();
    });
    const complete = new Promise((done) => { session.once("Tracing.tracingComplete", done); });
    await session.send("Tracing.end");
    await complete;
    await session.detach();
    const restyled = events.filter(({ name }) => name === "UpdateLayoutTree").map(({ args }) => args.elementCount).filter(Number.isFinite);
    assert.ok(restyled.length > 0, "The trace records restyling");
    assert.ok(Math.max(...restyled) < 100, `Adding an element restyles ${Math.max(...restyled)} elements; look for a :has() rule that ends in a bare element`);
    return Math.max(...restyled);
}
