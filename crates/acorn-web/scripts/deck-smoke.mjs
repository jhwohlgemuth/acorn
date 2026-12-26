// Opens rendered presentations from disk with networking off and checks every slide.
// Usage: node deck-smoke.mjs <deck directory> [engine...]; engines default to Chromium, Firefox and WebKit.
import assert from "node:assert/strict";
import { readdir } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import playwright from "playwright";

const [folder = "target/decks", ...named] = process.argv.slice(2);
const engines = named.length ? named : ["chromium", "firefox", "webkit"];
const files = (await readdir(folder)).filter((name) => name.endsWith(".html")).sort();
assert.ok(files.length, `${folder} holds no decks`);

// Runs in the page: text that leaves its slide, overlapping regions, broken images, and contrast below WCAG 2.2 AA.
function inspectSlide() {
    const slide = window.Reveal.getCurrentSlide();
    const scale = window.Reveal.getScale();
    const frame = slide.getBoundingClientRect();
    const problems = [];
    const describe = (node) => `<${node.localName}> ${node.textContent.trim().slice(0, 60)}`;
    const channel = (value) => (value / 255 <= 0.04045 ? value / 255 / 12.92 : ((value / 255 + 0.055) / 1.055) ** 2.4);
    const luminance = ([red, green, blue]) => 0.2126 * channel(red) + 0.7152 * channel(green) + 0.0722 * channel(blue);
    const colour = (text) => (text.match(/[\d.]+/g) ?? []).map(Number);
    const backdrop = (node) => {
        for (let at = node; at; at = at.parentElement) {
            const found = colour(getComputedStyle(at).backgroundColor);
            if (found.length >= 3 && found[3] !== 0) return found;
        }
        return [255, 255, 255];
    };
    const footer = slide.querySelector("footer")?.getBoundingClientRect();
    const labels = slide.querySelector(".labels")?.getBoundingClientRect();
    const floor = Math.min(footer?.top ?? Infinity, labels && labels.top > frame.top + 300 * scale ? labels.top : Infinity, frame.bottom);
    for (const node of slide.querySelectorAll("h1,h2,h3,h4,p,li,dt,dd,th,td,code,figcaption,img,footer span")) {
        if (node.closest(".notes")) continue;
        const box = node.getBoundingClientRect();
        const limit = node.closest("footer,.labels") ? frame.bottom : floor;
        if (box.bottom > limit + 1 || box.right > frame.right + 1 || box.left < frame.left - 1 || box.top < frame.top - 1) problems.push(`outside: ${describe(node)}`);
        if (node.localName === "img") {
            if (!node.complete || !node.naturalWidth || box.height < 40 * scale) problems.push(`image: ${node.alt}`);
            if (!node.alt) problems.push("image without alternative text");
            continue;
        }
        const style = getComputedStyle(node);
        if (parseFloat(style.fontSize) < 15) problems.push(`small text: ${describe(node)}`);
        const [light, dark] = [luminance(colour(style.color)), luminance(backdrop(node))].sort((a, b) => b - a);
        if (node.textContent.trim() && (light + 0.05) / (dark + 0.05) < 4.5) problems.push(`contrast: ${describe(node)}`);
    }
    const words = document.createRange();
    for (const node of labels ? slide.querySelectorAll("h1,h2,.subtitle") : []) {
        words.selectNodeContents(node);
        const covered = [...words.getClientRects()].some((line) => line.right > labels.left && line.left < labels.right && line.bottom > labels.top && line.top < labels.bottom);
        if (covered) problems.push(`label covered: ${describe(node)}`);
    }
    const marks = [...slide.querySelectorAll(".brand span")];
    if (getComputedStyle(document.documentElement).getPropertyValue("--deck-logo-ornl") && marks.length !== 2) problems.push("a branded slide needs both logos");
    const logos = marks.map((mark) => mark.getBoundingClientRect());
    if (logos.some((mark) => mark.height < 28 * scale || mark.top < frame.top || mark.bottom > frame.bottom + 1)) problems.push("a logo is not fully shown");
    // Every line of text must be the topmost thing at its start, middle and end, and clear of the logos.
    for (const node of slide.querySelectorAll("h1,h2,h3,h4,p,li,dt,dd,th,td,pre,figcaption,footer span")) {
        if (node.closest(".notes")) continue;
        words.selectNodeContents(node);
        const lines = [...words.getClientRects()].filter((line) => line.width > 4 && line.height > 4);
        const hidden = lines.some((line) => [line.left + 2, (line.left + line.right) / 2, line.right - 2].some((x) => {
            const top = document.elementFromPoint(x, (line.top + line.bottom) / 2);
            return !top || !(node.contains(top) || top.contains(node));
        }));
        const under = lines.some((line) => logos.some((mark) => line.right > mark.left && line.left < mark.right && line.bottom > mark.top && line.top < mark.bottom));
        if (hidden || under) problems.push(`covered text: ${describe(node)}`);
    }
    const number = document.querySelector(".slide-number");
    const [bright, dim] = [luminance(colour(getComputedStyle(number).color)), luminance(backdrop(number))].sort((a, b) => b - a);
    if ((bright + 0.05) / (dim + 0.05) < 4.5) problems.push("slide number contrast");
    const panels = [...slide.querySelectorAll(".panel")].map((panel) => [panel, panel.getBoundingClientRect()]);
    panels.forEach(([panel, box], index) => panels.slice(index + 1).forEach(([other, next]) => {
        const across = Math.min(box.right, next.right) - Math.max(box.left, next.left);
        const down = Math.min(box.bottom, next.bottom) - Math.max(box.top, next.top);
        // Firefox counts a tall fallback font past its line box, by a few pixels; a real spill is at least one line.
        const spills = panel.scrollHeight > panel.clientHeight + 6;
        if ((across > 1 && down > 1) || spills) problems.push(`overlap: ${describe(panel)} / ${describe(other)}`);
    }));
    // An image that opens a column starts level with the first section beside it, at the top of the body.
    const top = slide.querySelector(".panels")?.getBoundingClientRect().top;
    for (const image of slide.querySelectorAll(".column > .panel-media:first-child figure > img:first-child")) {
        if (Math.abs(image.getBoundingClientRect().top - top) > 2) problems.push(`image below the top of the body: ${image.alt}`);
    }
    if (slide.querySelectorAll("h1,h2").length !== 1) problems.push("a slide needs one main heading");
    return problems;
}
async function checkDeck(context, name, speaker) {
    const page = await context.newPage();
    const errors = [];
    const requests = [];
    page.on("console", (message) => message.type() === "error" && errors.push(message.text()));
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("request", (request) => /^(data|file|about|blob):/.test(request.url()) || requests.push(request.url()));
    const url = pathToFileURL(resolve(folder, name)).href;
    await page.goto(url);
    await page.waitForFunction(() => window.Reveal?.isReady());
    const total = await page.evaluate(() => window.Reveal.getTotalSlides());
    const problems = [];
    for (let index = 0; index < total; index += 1) {
        assert.equal(await page.evaluate(() => window.Reveal.getIndices().h), index, `${name}: the right arrow reaches slide ${index + 1}`);
        problems.push(...(await page.evaluate(inspectSlide)).map((problem) => `slide ${index + 1}: ${problem}`));
        await page.keyboard.press("ArrowRight");
    }
    assert.deepEqual(problems, [], `${name}: every slide fits and can be read`);
    assert.equal(await page.evaluate(() => window.hacked), undefined, `${name}: source text never runs`);
    assert.equal(await page.locator(".slides script, .slides iframe, .slides img[onerror]").count(), 0);
    assert.equal(await page.locator('a[href^="javascript:"]').count(), 0);
    assert.equal(await page.locator("html[lang] head title").count(), 1);
    if (speaker) {
        await page.evaluate(() => window.Reveal.slide(0));
        const [popup] = await Promise.all([page.waitForEvent("popup"), page.keyboard.press("s")]);
        await popup.waitForFunction(() => document.querySelector(".speaker-controls-notes .value")?.textContent.includes("Source:"), null, { timeout: 15000 });
        await popup.close();
    }
    assert.deepEqual(errors, [], `${name}: no console errors`);
    assert.deepEqual(requests, [], `${name}: no network requests`);
    await page.close();
    return total;
}
async function checkNarrow(browser, name) {
    const context = await browser.newContext({ offline: true, viewport: { height: 780, width: 390 } });
    const page = await context.newPage();
    await page.goto(pathToFileURL(resolve(folder, name)).href);
    await page.waitForFunction(() => window.Reveal?.isReady());
    assert.equal(await page.evaluate(() => window.Reveal.isScrollView()), true, "narrow screens scroll");
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1), "narrow screens do not scroll sideways");
    await context.close();
}
async function checkPrint(browser, name, total) {
    const context = await browser.newContext({ offline: true });
    const page = await context.newPage();
    await page.goto(`${pathToFileURL(resolve(folder, name)).href}?print-pdf`);
    await page.waitForFunction(() => window.Reveal?.isReady() && document.querySelector(".pdf-page"));
    const pdf = await page.pdf({ preferCSSPageSize: true, printBackground: true });
    const pages = pdf.toString("latin1").match(/\/Type\s*\/Page\b/g)?.length ?? 0;
    assert.equal(pages, total, `${name}: prints one page for each slide`);
    await context.close();
}
async function checkEngine(engine) {
    const browser = await playwright[engine].launch();
    try {
        const context = await browser.newContext({ offline: true, viewport: { height: 720, width: 1280 } });
        // Only the ORNL theme changes the layout, so only Chromium reads every theme.
        const read = files.filter((name) => engine === "chromium" || /-(acorn-dark|ornl)\.html$/.test(name));
        const queue = read.map((name) => ({ name, speaker: name.endsWith("project-brief-acorn-dark.html") }));
        const totals = {};
        const failures = [];
        const work = async () => {
            for (let next = queue.shift(); next; next = queue.shift()) {
                try {
                    totals[next.name] = await checkDeck(context, next.name, next.speaker);
                } catch (error) {
                    failures.push(`${engine} ${error.message}`);
                }
            }
        };
        await Promise.all([work(), work(), work()]);
        assert.deepEqual(failures, [], failures.join("\n"));
        const sample = files.find((name) => name.startsWith("project-project-brief")) ?? files[0];
        await checkNarrow(browser, sample);
        if (engine === "chromium") await checkPrint(browser, sample, totals[sample]);
        return `${Object.values(totals).reduce((sum, count) => sum + count, 0)} slides in ${read.length} decks passed`;
    } finally {
        await browser.close();
    }
}
const results = await Promise.allSettled(engines.map(checkEngine));
results.forEach(({ reason, value }, index) => console.log(reason ? `${engines[index]} failed:\n${reason.message}` : `${engines[index]}: ${value}`));
process.exitCode = results.some(({ status }) => status === "rejected") ? 1 : 0;
