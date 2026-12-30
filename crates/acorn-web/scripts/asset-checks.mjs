// Plan asset checks for the browser smokes: the cards in the details drawer, their downloads, code blocks and full-screen view.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

const samples = new URL("../assets/examples/planning/.wiki/sensor-archive/_assets/", import.meta.url);
/** Each sample asset, the type it is saved with and the language it is highlighted as: for text and code, or for the source of a diagram. */
const assets = [
    ["correction.patch", "text/plain;charset=utf-8", "diff"],
    ["coverage-plot.png", "image/png"],
    ["events.jsonl", "application/x-ndjson;charset=utf-8", "json"],
    ["field-photo.jpg", "image/jpeg"],
    ["flight-path.pikchr", "text/x-pikchr;charset=utf-8", undefined, "pikchr"],
    ["notes.html", "text/html;charset=utf-8", "markup"],
    ["readings.csv", "text/csv;charset=utf-8", "plain"],
    ["retention-brief.pdf", "application/pdf"],
    ["sketch.svg", "image/svg+xml;charset=utf-8"],
    ["tile.webp", "image/webp"],
];
/** Record what the page copies, and the type of each file it creates, by address: the page also creates files for its diagrams. */
async function watchOutput(page) {
    await page.evaluate(() => {
        window.copiedText = [];
        window.savedTypes = {};
        Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText: async (text) => { window.copiedText.push(text); } } });
        const create = URL.createObjectURL.bind(URL);
        URL.createObjectURL = (blob) => { const url = create(blob); window.savedTypes[url] = blob.type; return url; };
    });
}
async function copiedBy(page, button) {
    const before = await page.evaluate(() => window.copiedText.length);
    await button.click();
    await page.waitForFunction((count) => window.copiedText.length > count, before);
    return page.evaluate(() => window.copiedText.at(-1));
}
async function openAssets(page, plan) {
    await page.locator('nav a[title="Planning"]').click();
    await page.getByRole("tab", { name: "Overview", exact: true }).click();
    await page.locator(".planning-plans li").filter({ hasText: plan }).getByRole("button", { name: new RegExp(plan) }).first().click();
    const drawer = page.locator(".details-drawer");
    await drawer.locator(".plan-detail-assets").waitFor();
    return drawer;
}
/** A diagram's source is a highlighted code block with a copy button that a keyboard can scroll, and opening it does not draw the diagram again. */
async function checkDiagramSource(page, figure, language, source) {
    await figure.locator(`[data-${language}-state=ready]`).waitFor();
    const image = await figure.locator(`.plan-detail-${language}-canvas img`).elementHandle();
    await figure.getByText("Diagram source", { exact: true }).click();
    const code = figure.locator(`.code-block code.language-${language}`);
    await code.locator(".token.string").first().waitFor();
    assert.equal(await code.textContent(), source, "Highlighting keeps the source as written");
    assert.equal(await copiedBy(page, figure.getByRole("button", { name: "Copy diagram source", exact: true })), source);
    assert.equal(await figure.locator(".code-viewport pre").getAttribute("tabindex"), "0");
    const [text, copy] = [await figure.locator(".code-block").boundingBox(), await figure.locator(".code-toolbar button").boundingBox()];
    assert.ok(copy.x >= text.x && copy.x + copy.width <= text.x + text.width, "The copy button sits inside the block");
    assert.ok(await image.evaluate((node) => node.isConnected), "The diagram is not drawn again");
    if (process.env.ASSET_SHOTS) await figure.screenshot({ path: join(process.env.ASSET_SHOTS, `diagram-source-${language}.png`) });
    await figure.getByText("Diagram source", { exact: true }).click();
}
/** Check every kind of asset in the sample's Sensor archive plan, on a page that has loaded the sample. */
export async function checkPlanAssets(page) {
    await watchOutput(page);
    const drawer = await openAssets(page, "Sensor archive retention");
    const cards = drawer.locator(".plan-detail-assets > li");
    const slideshow = page.locator("#asset-slideshow");
    assert.equal(await cards.count(), assets.length, "Every sample asset has a card");
    for (const [name, type, language, diagram] of assets) {
        const path = `sensor-archive/_assets/${name}`;
        const card = cards.filter({ has: page.getByText(path, { exact: true }) });
        const save = card.getByRole("button", { name: `Download ${name}`, exact: true });
        const expand = card.getByRole("button", { name: `Open ${path} full screen`, exact: true });
        await expand.scrollIntoViewIfNeeded();
        const [frame, left, right] = [await card.boundingBox(), await save.boundingBox(), await expand.boundingBox()];
        assert.ok(Math.abs(left.y - right.y) < 1 && left.x + left.width <= right.x, `${name}: download sits beside full screen`);
        assert.ok(frame.x + frame.width - right.x - right.width < 20 && right.y - frame.y < 20, `${name}: both are in the top right corner`);
        const [download] = await Promise.all([page.waitForEvent("download"), save.click()]);
        assert.equal(download.suggestedFilename(), name);
        assert.deepEqual(await readFile(await download.path()), await readFile(new URL(name, samples)), `${name} is saved byte for byte`);
        assert.equal(await page.evaluate((url) => window.savedTypes[url], download.url()), type, `${name} is saved with its type`);
        // Only the button opens the asset: the card and its preview neither react to a click nor look as if they would.
        const inert = await card.evaluate((node) => [node, ...node.querySelectorAll("strong, img, pre, .code-block")].every((part) => !["pointer", "zoom-in"].includes(getComputedStyle(part).cursor)) && !node.title && !node.hasAttribute("tabindex") && !node.hasAttribute("role"));
        assert.ok(inert, `${name}: nothing but the buttons looks clickable`);
        await card.locator("strong").click();
        const preview = card.locator(":scope > img, .plan-detail-pikchr-canvas, .code-viewport");
        if (await preview.count()) await preview.first().click();
        await card.click({ position: { x: 3, y: 3 } });
        assert.equal(await slideshow.count(), 0, `${name}: a click on the card opens nothing`);
        assert.equal(await card.locator(".code-block").count(), language || diagram ? 1 : 0);
        if (diagram) await checkDiagramSource(page, card, diagram, await readFile(new URL(name, samples), "utf8"));
        if (language) {
            const source = await readFile(new URL(name, samples), "utf8");
            await card.locator(`code.language-${language}`).waitFor();
            assert.equal(await copiedBy(page, card.getByRole("button", { name: "Copy code", exact: true })), source, `${name} is copied whole`);
        }
        await expand.click();
        await slideshow.waitFor();
        const slide = slideshow.locator(".carousel-slide").filter({ has: page.getByText(path, { exact: true }) });
        await page.waitForFunction((shown) => {
            const track = document.querySelector("#asset-slideshow .carousel-track").getBoundingClientRect();
            const figure = [...document.querySelectorAll("#asset-slideshow .carousel-slide")].find((node) => node.querySelector("figcaption code").textContent === shown);
            return Math.abs(figure.getBoundingClientRect().left - track.left) < 2;
        }, path);
        if (language) {
            const block = await slide.locator(".code-block").boundingBox();
            const window = page.viewportSize();
            assert.ok(block.x >= 0 && block.y >= 0 && block.x + block.width <= window.width && block.y + block.height <= window.height, `${name} fits the window`);
            const clear = await page.evaluate(() => {
                const [copy, next] = ["#asset-slideshow .code-toolbar button", "#asset-slideshow [data-carousel-action=next]"].map((selector) => document.querySelector(selector).getBoundingClientRect());
                return copy.bottom <= next.top || copy.top >= next.bottom;
            });
            assert.ok(clear, `${name}: the copy button stays clear of the arrows`);
            const source = await readFile(new URL(name, samples), "utf8");
            assert.equal(await copiedBy(page, slide.getByRole("button", { name: "Copy code", exact: true })), source);
        }
        await page.keyboard.press("Escape");
        await slideshow.waitFor({ state: "detached" });
        await page.waitForFunction((label) => document.activeElement?.getAttribute("aria-label") === label, `Open ${path} full screen`);
    }
    const pdf = cards.filter({ hasText: "retention-brief.pdf" });
    assert.equal(await pdf.getByRole("link").count(), 0, "The PDF's download is in the corner, not its body");
    await pdf.getByRole("button", { name: "Show PDF", exact: true }).click();
    await pdf.locator("object.plan-detail-pdf").waitFor({ state: "attached" });
    await pdf.getByRole("button", { name: "Hide PDF", exact: true }).click();
    await pdf.locator("object.plan-detail-pdf").waitFor({ state: "detached" });
    assert.equal(await slideshow.count(), 0, "Showing the PDF does not open it full screen");
    // A link in the plan's text moves to the asset without opening it.
    await drawer.locator(".plan-markdown").getByRole("button", { name: "Readings", exact: true }).click();
    await page.waitForFunction(() => document.activeElement?.textContent === "sensor-archive/_assets/readings.csv");
    assert.equal(await slideshow.count(), 0);
    if (process.env.ASSET_SHOTS) await shootThemes(page, drawer, cards);
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
}
/** A text asset longer than its card shows is still copied, saved and shown full screen whole. */
export async function checkLongAsset(page, address) {
    const folder = await mkdtemp(join(tmpdir(), "acorn-assets-"));
    const source = `site,reading\n${Array.from({ length: 12000 }, (_, row) => `Ridge ${row},${row % 7}`).join("\n")}\n`;
    assert.ok(source.length > 131072, "The file is longer than the highlighter accepts");
    try {
        await mkdir(join(folder, "project/.wiki/long/_assets"), { recursive: true });
        await writeFile(join(folder, "project/.wiki/long/_assets/long readings.csv"), source);
        await writeFile(join(folder, "project/.wiki/long/index.md"), "---\ntype: Plan\ntitle: Long asset plan\nstatus: ready\nexecution: phased\n---\n\n# Execution phases\n\n## LNG-01 — Read\n\n- Status: ready\n\nRead [the file](<_assets/long readings.csv>).\n");
        // Chromium's own folder picker cannot be automated; without it the app uses a file input.
        await page.addInitScript(() => { delete window.showDirectoryPicker; });
        await page.goto(address);
        await page.waitForFunction(() => Boolean(window.acornWorkspace && window.acornDownload));
        await page.getByRole("button", { name: "Open file or folder", exact: false }).click();
        const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("button", { name: "Folder", exact: true }).click()]);
        await chooser.setFiles(folder);
        await page.locator(".load-status").getByText(/2 files loaded/).waitFor();
        await watchOutput(page);
        const drawer = await openAssets(page, "Long asset plan");
        const card = drawer.locator(".plan-detail-assets > li");
        await card.getByText("Showing the first 20000 characters.").waitFor();
        assert.equal((await card.locator(".code-viewport pre").textContent()).length, 20000);
        assert.equal(await copiedBy(page, card.getByRole("button", { name: "Copy code", exact: true })), source, "Copy takes the whole file, not the part shown");
        const [download] = await Promise.all([page.waitForEvent("download"), card.getByRole("button", { name: "Download long readings.csv", exact: true }).click()]);
        assert.equal(download.suggestedFilename(), "long readings.csv", "The file keeps its own name");
        assert.equal(await readFile(await download.path(), "utf8"), source);
        await card.getByRole("button", { name: /full screen$/ }).click();
        const text = page.locator("#asset-slideshow .code-viewport pre");
        await text.waitFor();
        assert.equal(await text.textContent(), source, "Full screen shows the whole file");
        // The keyboard scrolls it, and the line numbers follow.
        await text.press("End");
        await page.waitForFunction((lines) => [...document.querySelectorAll("#asset-slideshow .line-numbers > span")].some((number) => Number(number.dataset.line) === lines), source.trimEnd().split("\n").length);
    } finally {
        await rm(folder, { recursive: true, force: true });
    }
}
/** Save pictures of the cards and a full-screen code block in every theme and at phone width, for review by eye. */
async function shootThemes(page, drawer, cards) {
    const before = page.viewportSize();
    const theme = await page.locator(".workspace").getAttribute("data-theme");
    const csv = cards.filter({ has: page.getByText("sensor-archive/_assets/readings.csv", { exact: true }) });
    for (const name of ["dark", "light", "retro", "uswds", "grid"]) {
        await page.locator(".workspace").evaluate((node, value) => { node.dataset.theme = value; node.dataset.colorScheme = window.acornThemes.find((theme) => theme.id === value).colorScheme; }, name);
        for (const width of [1440, 390]) {
            await page.setViewportSize({ width, height: 900 });
            await csv.scrollIntoViewIfNeeded();
            await page.screenshot({ path: join(process.env.ASSET_SHOTS, `assets-${name}-${width}.png`) });
            await csv.getByRole("button", { name: /full screen$/ }).click();
            await page.locator("#asset-slideshow").waitFor();
            await page.waitForTimeout(300);
            await page.screenshot({ path: join(process.env.ASSET_SHOTS, `assets-full-${name}-${width}.png`) });
            await page.keyboard.press("Escape");
            await page.locator("#asset-slideshow").waitFor({ state: "detached" });
        }
    }
    await page.locator(".workspace").evaluate((node, value) => { node.dataset.theme = value; node.dataset.colorScheme = window.acornThemes.find((theme) => theme.id === value).colorScheme; }, theme);
    await page.setViewportSize(before);
}
