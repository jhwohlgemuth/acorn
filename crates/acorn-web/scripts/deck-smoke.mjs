// Opens rendered presentations from disk with networking off and checks every slide.
// Usage: node deck-smoke.mjs <deck directory> [engine...]; engines default to Chromium, Firefox and WebKit.
import assert from "node:assert/strict";
import { readdir } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import playwright from "playwright";
import { inspectSlide, nextSlide } from "./deck-inspect.mjs";

const [folder = "target/decks", ...named] = process.argv.slice(2);
const engines = named.length ? named : ["chromium", "firefox", "webkit"];
const written = (await readdir(folder)).filter((name) => name.endsWith(".html")).sort();
// Decks with every plugin are checked on their own, because one of their plugins fails on purpose.
const extended = written.filter((name) => name.startsWith("plugins-"));
const files = written.filter((name) => !extended.includes(name));
assert.ok(files.length && extended.length, `${folder} holds no decks`);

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
        assert.equal(await page.evaluate(() => window.Reveal.getSlides().indexOf(window.Reveal.getCurrentSlide())), index, `${name}: Space reaches slide ${index + 1}`);
        const inspect = async () => problems.push(...(await page.evaluate(inspectSlide)).map((problem) => `slide ${index + 1}: ${problem}`));
        await inspect();
        await nextSlide(page, "Space", inspect);
    }
    // Right moves between topics, and Down through the detail below each one.
    const columns = await page.evaluate(() => window.Reveal.getHorizontalSlides().map((topic) => topic.querySelectorAll(":scope > section").length || 1));
    const at = () => page.evaluate(() => { const { h, v } = window.Reveal.getIndices(); return [h, v ?? 0]; });
    // A column opens where it was left, so this starts from a fresh page.
    await page.goto("about:blank");
    await page.goto(url);
    await page.waitForFunction(() => window.Reveal?.isReady());
    // The dots stand for the slides below a topic, also for the topic a deck opens on, and fade in once it is shown.
    const dots = (topic) => columns[topic] > 1 && page.waitForFunction((count) => document.querySelectorAll(".verticator.visible a[aria-label]").length === count, columns[topic], { timeout: 5000 });
    await dots(0);
    for (const [topic, count] of columns.entries()) {
        for (let detail = 0; detail < count; detail += 1) {
            assert.deepEqual(await at(), [topic, detail], `${name}: the arrows reach detail ${detail} of topic ${topic + 1}`);
            if (detail + 1 < count) await nextSlide(page, "ArrowDown");
        }
        await nextSlide(page, "ArrowRight");
    }
    // The menu names every slide as text.
    if (total > 1) {
        const button = page.getByRole("link", { name: "Slide menu" });
        await button.click();
        await page.locator(".slide-menu.active").waitFor();
        const names = await page.evaluate(() => [[...document.querySelectorAll(".slide-menu-item-title")], window.Reveal.getSlides().map((slide) => slide.querySelector("h1,h2"))].map((nodes) => nodes.map((node) => [...node.childNodes].filter((part) => part.className !== "cite").map((part) => part.textContent).join(""))));
        // The title of a slide with steps names the one that is shown.
        const stepped = await page.evaluate(() => window.Reveal.getSlides().map((slide) => Boolean(slide.querySelector(".seq-stage"))));
        assert.deepEqual(names[0], names[1].map((title, index) => (stepped[index] ? "Phases" : title)), `${name}: the menu names the slides`);
        await page.keyboard.press("m");
    }
    const deepest = columns.indexOf(Math.max(...columns));
    await page.evaluate((topic) => window.Reveal.slide(topic, 0), deepest);
    await dots(deepest);
    assert.deepEqual(problems, [], `${name}: every slide fits and can be read`);
    assert.equal(await page.evaluate(() => window.hacked), undefined, `${name}: source text never runs`);
    assert.equal(await page.locator(".slides script, .slides iframe, .slides img[onerror]").count(), 0);
    assert.equal(await page.locator('a[href^="javascript:"]').count(), 0);
    assert.equal(await page.locator("html[lang] head title").count(), 1);
    if (speaker) {
        await page.evaluate(() => window.Reveal.slide(0, 0));
        const [popup] = await Promise.all([page.waitForEvent("popup"), page.keyboard.press("s")]);
        await popup.waitForFunction(() => document.querySelector(".speaker-controls-notes .value")?.textContent.includes("Source:"), null, { timeout: 15000 });
        await popup.close();
    }
    assert.deepEqual(errors, [], `${name}: no console errors`);
    assert.deepEqual(requests, [], `${name}: no network requests`);
    await page.close();
    if (/-(portfolio-review|epic-overview)-/.test(name)) assert.ok(columns.some((count) => count > 1), `${name}: detail goes below its topic`);
    return total;
}
async function checkPlugins(context, name) {
    const page = await context.newPage();
    page.setDefaultTimeout(10000);
    const errors = [];
    const requests = [];
    page.on("console", (message) => message.type() === "error" && errors.push(message.text()));
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("request", (request) => /^(data|file|about|blob):/.test(request.url()) || requests.push(request.url()));
    await page.goto(pathToFileURL(resolve(folder, name)).href);
    await page.waitForFunction(() => window.Reveal?.isReady());
    // An added plugin runs with its settings and styles, cannot reach a network, and one that fails or never finishes stops nothing else.
    const clock = page.locator(".clock");
    assert.equal(await clock.textContent(), "00:00");
    assert.equal(await clock.evaluate((node) => getComputedStyle(node).position), "absolute");
    await page.waitForFunction(() => window.clockOffline);
    assert.deepEqual(requests, [], `${name}: a plugin cannot fetch`);
    for (const id of ["broken", "stuck"]) assert.ok(errors.some((text) => text.includes(`The plugin ${id} did not start`)), `${name}: ${id} is reported: ${errors}`);
    assert.ok(!errors.some((text) => text.includes("The plugin clock did not start")), `${name}: a plugin that waits for its own styles starts`);
    assert.equal(errors.filter((text) => !/did not start|Content.Security.Policy|Refused to connect|access control checks|connect-src|style-src|local resource: \S+clock\.css/i.test(text)).length, 0, `${name}: ${errors}`);
    assert.deepEqual(await page.evaluate(() => Object.keys(window.Reveal.getPlugins()).sort()), ["broken", "clock", "copycode", "fill", "highlight", "katex", "markdown", "menu", "notes", "pointer", "search", "stuck", "zoom"]);
    assert.ok(await page.evaluate(() => window.ownCopyCode), `${name}: an added copy of a built-in plugin takes its place`);
    // Markdown shows in steps, and its formulas are typeset and its source code is colored.
    await page.keyboard.press("ArrowRight");
    assert.equal(await page.locator(".present [data-markdown] .math .katex-html").count(), 1, `${name}: a formula in Markdown is typeset`);
    const steps = page.locator(".present [data-markdown] li");
    assert.deepEqual(await steps.evaluateAll((nodes) => nodes.map((node) => node.className)), ["", "fragment", "fragment"]);
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("ArrowRight");
    assert.equal(await page.locator(".present li.fragment.visible").count(), 2);
    assert.ok(await page.locator(".present .hljs-string").count(), `${name}: source code in Markdown is colored`);
    const faint = () => page.evaluate(() => {
        const context = Object.assign(document.createElement("canvas"), { height: 1, width: 1 }).getContext("2d", { willReadFrequently: true });
        const light = (text) => {
            context.fillStyle = text;
            context.fillRect(0, 0, 1, 1);
            const [red, green, blue] = [...context.getImageData(0, 0, 1, 1).data].map((value) => (value / 255 <= 0.04045 ? value / 255 / 12.92 : ((value / 255 + 0.055) / 1.055) ** 2.4));
            return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
        };
        const ground = light(getComputedStyle(document.body).backgroundColor);
        return [...document.querySelectorAll('.present [class^="hljs-"]')].filter((node) => {
            const ink = light(getComputedStyle(node).color);
            return (Math.max(ink, ground) + 0.05) / (Math.min(ink, ground) + 0.05) < 4.5;
        }).map((node) => node.className);
    });
    const problems = [...await page.evaluate(inspectSlide), ...await faint()];
    // Formulas are typeset with the fonts in the file, and prices stay text.
    await page.keyboard.press("ArrowRight");
    assert.equal(await page.locator(".present .math .katex-html").count(), 2);
    assert.equal(await page.locator(".present .katex-error").count(), 0);
    assert.ok((await page.locator(".present .panel p").first().innerText()).endsWith("The grant is $5M of $10M."));
    await page.waitForFunction(() => [...document.fonts].some((font) => font.family.includes("KaTeX_Math") && font.status === "loaded"));
    // The parts of a formula overlap by design, so only what surrounds it is read.
    await page.evaluate(() => document.querySelectorAll(".present .math").forEach((node) => { node.style.visibility = "hidden"; }));
    problems.push(...(await page.evaluate(inspectSlide)).filter((problem) => !problem.startsWith("covered text: <p>")));
    await page.keyboard.press("ArrowRight");
    assert.ok(await page.locator(".present .language-rust .hljs-keyword").count() >= 2);
    problems.push(...await page.evaluate(inspectSlide), ...await faint());
    assert.deepEqual(problems, [], `${name}: every slide fits and can be read`);
    // A button on source code copies it.
    const copy = page.locator(".present .codeblock button");
    await page.locator(".present pre").hover();
    await copy.click();
    await copy.getByText("Copied!").waitFor();
    // M lists the slides, and Q turns the pointer into a dot.
    await page.keyboard.press("m");
    const menu = page.locator(".slide-menu.active");
    await menu.getByText("Formulas").click();
    await page.waitForFunction(() => window.Reveal.getIndices().h === 2);
    // It covers the slide until it has moved out of the window.
    await page.waitForFunction(() => document.querySelector(".slide-menu").getBoundingClientRect().right <= 0);
    await page.keyboard.press("q");
    await page.mouse.move(300, 200, { steps: 3 });
    await page.waitForFunction(() => Number(getComputedStyle(document.querySelector(".cursor-dot")).opacity) > 0.7);
    await page.keyboard.press("q");
    // Search moves to the slide that has the words, and zoom magnifies until Escape.
    await page.keyboard.press("Control+Shift+F");
    await page.locator(".searchinput").fill("energy");
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => window.Reveal.getIndices().h === 2);
    await page.keyboard.press("Control+Shift+F");
    const key = await page.evaluate(() => (/Linux/.test(navigator.platform) ? "Control" : "Alt"));
    await page.mouse.move(300, 300);
    await page.keyboard.down(key);
    await page.mouse.down();
    await page.mouse.up();
    await page.keyboard.up(key);
    await page.waitForFunction(() => document.documentElement.classList.contains("zoomed"));
    await page.keyboard.press("Escape");
    await page.waitForFunction(() => !document.documentElement.classList.contains("zoomed"));
    await page.close();
}
// Charts, references, the glossary, the topic bar and the steps of a plan do their work.
async function checkContent(context, engine) {
    const page = await context.newPage();
    page.setDefaultTimeout(10000);
    const problems = [];
    const open = async (name) => {
        await page.goto(pathToFileURL(resolve(folder, name)).href);
        await page.waitForFunction(() => window.Reveal?.isReady());
    };
    const shown = page.locator("section.present:not(.stack)");
    page.on("console", (message) => message.type() === "error" && problems.push(message.text()));
    page.on("pageerror", (error) => problems.push(error.message));
    for (const theme of engine === "chromium" ? ["acorn-dark", "acorn-light", "ornl", "uswds"] : ["acorn-dark"]) {
        await open(`program-portfolio-review-${theme}.html`);
        // The bar names the topics above the slides and covers none of them.
        const bar = page.locator(".simplemenu-bar");
        assert.equal(await bar.getByRole("link").count(), await page.evaluate(() => window.Reveal.getHorizontalSlides().length), `${theme}: the bar names each topic`);
        const above = () => page.evaluate(() => [document.querySelector(".simplemenu-bar"), window.Reveal.getCurrentSlide()].map((node) => node.getBoundingClientRect()).map(({ bottom, top }) => [Math.round(top), Math.round(bottom)]));
        await page.waitForFunction(() => document.querySelector(".simplemenu-bar").getAnimations({ subtree: true }).every((motion) => motion.playState === "finished"));
        const [strip, slide] = await above();
        assert.ok(strip[0] === 0 && strip[1] <= slide[0] && slide[1] <= 721, `${theme}: the bar is above the slide: ${strip} ${slide}`);
        await bar.getByRole("link", { name: "The portfolio in numbers" }).click();
        await page.waitForFunction(() => window.Reveal.getIndices().h === 1);
        assert.equal(await bar.locator("li.active").innerText(), "The portfolio in numbers");
        // Each chart draws one bar for each row of its table, all of them with the number beside it.
        const charts = await shown.locator("figure.chart").evaluateAll((nodes) => nodes.map((node) => [node.querySelectorAll("tbody tr").length, node.querySelectorAll(".tablechart-bar").length]));
        assert.equal(charts.length, 4, `${theme}: four charts`);
        for (const [rows, bars] of charts) assert.ok(rows > 1 && rows === bars, `${theme}: ${rows} rows and ${bars} bars`);
        // ASPECT levels are beside their profile, for the portfolio and then for each project.
        for (const [column, row, facts] of [[2, 0, 5], [3, 1, 4]]) {
            await page.evaluate((place) => window.Reveal.slide(...place), [column, row]);
            const [levels, rose] = [shown.locator("dl"), shown.locator("figure.rose")];
            assert.ok(await levels.locator("dt").count() >= facts, `${theme}: the levels of ASPECT are listed`);
            await rose.locator("svg").waitFor();
            const [left, right] = [await levels.boundingBox(), await rose.locator("svg").boundingBox()];
            assert.ok(left.x + left.width <= right.x && right.y < left.y + left.height && right.width > 300, `${theme}: the profile is beside its levels`);
            assert.equal(await rose.locator("path").count(), 4, `${theme}: a quarter for each attribute`);
            assert.equal(await rose.innerText(), "", `${theme}: the profile has no text`);
            const colors = await levels.locator("[class^=aspect-] dt").evaluateAll((nodes) => nodes.map((node) => getComputedStyle(node, "::before").backgroundColor).sort());
            assert.deepEqual(await rose.locator("path").evaluateAll((nodes) => nodes.map((node) => getComputedStyle(node).fill).sort()), colors, `${theme}: the levels are the key of the profile`);
        }
        // A number shows its reference, stays open when it is pressed, and leads to the list and back.
        await page.evaluate(() => window.Reveal.slide(3, 0));
        const cite = shown.locator(".panels .cite a").first();
        const card = page.locator(".reference-card");
        await cite.hover();
        await card.getByText("10.1234/acorn.1").waitFor();
        assert.equal(await card.getByRole("button").count(), 0);
        await cite.click();
        await card.getByRole("button", { name: "All references" }).waitFor();
        const outside = await card.evaluate((node) => { const { bottom, left, right, top } = node.getBoundingClientRect(); return left < 0 || top < 0 || right > innerWidth || bottom > innerHeight; });
        assert.equal(outside, false, `${theme}: the card is on the screen`);
        await page.keyboard.press("Escape");
        await card.waitFor({ state: "hidden" });
        assert.equal(await page.evaluate(() => window.Reveal.isOverview()), false, "Escape only closes the card");
        await cite.press("Enter");
        await card.getByRole("button", { name: "All references" }).click();
        await shown.locator("#reference-1 .reference-back").click();
        await page.waitForFunction(() => window.Reveal.getIndices().h === 3);
        assert.equal(await page.locator(".references li").count(), 6, "a publication of every project is listed once");
        assert.ok(await page.locator('.references a[href="https://doi.org/10.1234/acorn.1"]').count(), "a reference opens its publication");
        // Terms explain themselves, also with the keyboard.
        await page.mouse.move(2, 700);
        for (const [term, meaning] of [["DOE", "Department of Energy"], ["HPC", "High-performance computing"]]) {
            const word = shown.locator(".term", { hasText: term }).first();
            await word.focus();
            await word.locator(".term-tip").getByText(meaning, { exact: false }).waitFor();
            const faint = await word.locator(".term-tip").evaluate((node) => getComputedStyle(node).color === getComputedStyle(node).backgroundColor);
            assert.equal(faint, false);
        }
        await open(`plan-plan-review-${theme}.html`);
        const at = await page.evaluate(() => window.Reveal.getSlides().findIndex((slide) => slide.querySelector(".sequence")));
        await page.evaluate((index) => { const { h, v } = window.Reveal.getIndices(window.Reveal.getSlides()[index]); window.Reveal.slide(h, v); }, at);
        const steps = page.locator(".present .seq-dot");
        assert.equal(await steps.count(), 3);
        assert.match(await steps.first().getAttribute("aria-label"), /^Step 1: MSR-01/);
        await page.keyboard.press("Space");
        const heading = shown.locator("header");
        await heading.getByRole("heading", { name: "MSR-02 Send measurements", exact: true }).waitFor();
        await heading.getByText("Blocked, 5 hours", { exact: true }).waitFor();
        assert.equal(await page.locator(".present .seq-dot.done").count(), 1);
        await steps.last().click();
        await heading.getByRole("heading", { name: "MSR-03 Report gaps", exact: true }).waitFor();
        // More phases than a list has room for still share one slide, and the numbers stay in place while the titles change.
        await open(`long-plan-review-${theme}.html`);
        const slides = await page.evaluate(() => window.Reveal.getSlides().flatMap((slide) => (slide.querySelector(".sequence") ? [window.Reveal.getIndices(slide)] : [])));
        assert.equal(slides.length, 1, "phases share one slide");
        await page.evaluate(({ h, v }) => window.Reveal.slide(h, v), slides[0]);
        const seen = [];
        for (let step = 0; step < 9; step += 1) {
            if (step) await page.keyboard.press("Space");
            seen.push(await page.evaluate(() => {
                const slide = window.Reveal.getCurrentSlide();
                return { now: slide.querySelector(".seq-dot.now").textContent, title: slide.querySelector("h2").textContent, top: Math.round(slide.querySelector(".seq-rail").getBoundingClientRect().top) };
            }));
        }
        assert.deepEqual(seen.map(({ now, title }) => [now, title.slice(0, 6)]), Array.from({ length: 9 }, (_, step) => [`${step + 1}`, `MSR-0${step + 1}`]));
        // A title that has two lines at its usual size gets smaller to take one.
        const lines = await page.evaluate(() => {
            const heading = window.Reveal.getCurrentSlide().querySelector("h2");
            const { fontSize, lineHeight } = getComputedStyle(heading);
            const taken = (text) => { heading.textContent = text; return Math.round(heading.clientHeight / parseFloat(lineHeight)); };
            const name = heading.textContent;
            const found = { long: taken("MSR-05 Compare the measurements of neighboring sites and flag the ones that differ"), size: parseFloat(fontSize) };
            heading.textContent = name;
            return found;
        });
        assert.ok(lines.long === 1 && lines.size >= 26 && lines.size < 34, `a long title takes one line: ${JSON.stringify(lines)}`);
        assert.equal(new Set(seen.map(({ top }) => top)).size, 1, `the numbers stay in place: ${seen.map(({ top }) => top)}`);
        await page.keyboard.press("Shift+Space");
        await shown.getByRole("heading", { name: "MSR-08 Train operators", exact: true }).waitFor();
    }
    assert.deepEqual(problems, []);
    await page.close();
}
// Slides fill screens of other shapes, and the menu, arrows and slide number keep clear of the title and of each other.
// `bars` marks windows that are taller or wider than a slide gets, which leave space beside or below it.
async function checkScreens(browser, engine, names) {
    const screens = [{ height: 820, hasTouch: true, width: 1180 }, { height: 950, width: 1920 }, { height: 600, width: 1024 }, { height: 2160, width: 3840 }, { bars: true, height: 1000, width: 800 }, { bars: true, height: 600, width: 1920 }];
    const check = async ({ bars = false, hasTouch = false, height, width }) => {
        const context = await browser.newContext({ hasTouch, ...(engine === "firefox" ? {} : { isMobile: hasTouch }), offline: true, viewport: { height, width } });
        const page = await context.newPage();
        const problems = [];
        for (const name of names) {
            await page.goto("about:blank");
            await page.goto(pathToFileURL(resolve(folder, name)).href);
            await page.waitForFunction(() => window.Reveal?.isReady() && (window.Reveal.getTotalSlides() === 1 || document.querySelector(".slide-menu-button a")));
            const total = await page.evaluate(() => window.Reveal.getTotalSlides());
            // Every arrow shares one square, also in decks that go sideways only or up and down only.
            const squares = await page.evaluate(() => {
                const ways = ["has-horizontal-slides", "has-vertical-slides"];
                const deck = document.querySelector(".reveal");
                const had = ways.filter((way) => deck.classList.contains(way));
                const found = [ways, [ways[0]], [ways[1]]].map((kept) => {
                    ways.forEach((way) => deck.classList.toggle(way, kept.includes(way)));
                    return new Set([...document.querySelectorAll(".controls button")].map((button) => ["bottom", "height", "left", "right", "top", "width"].map((side) => getComputedStyle(button)[side]).join())).size;
                });
                ways.forEach((way) => deck.classList.toggle(way, had.includes(way)));
                return found;
            });
            if (squares.some((count) => count !== 1)) problems.push(`${width} by ${height}, ${name}: arrows are cut off`);
            for (let index = 0; index < total; index += 1) {
                const found = await page.evaluate((bars) => {
                    const box = (node) => node.getBoundingClientRect();
                    const near = (one, other, gap) => one.left < other.right + gap && other.left < one.right + gap && one.top < other.bottom && other.top < one.bottom;
                    // An arrow slides into its place when a direction opens.
                    document.querySelector(".controls").getAnimations({ subtree: true }).forEach((motion) => motion.finish());
                    const slide = window.Reveal.getCurrentSlide();
                    const frame = box(slide);
                    const button = document.querySelector(".slide-menu-button");
                    const menu = button ? box(button) : new DOMRect(0, 0, 0, 0);
                    const number = box(document.querySelector(".slide-number"));
                    const arrows = [...document.querySelectorAll(".controls button.enabled .controls-arrow")].map(box);
                    // A chevron is drawn in the half of its box that it points to.
                    const drawn = [...document.querySelectorAll(".controls button.enabled .controls-arrow")].map((arrow) => {
                        const { height, width, x, y } = box(arrow);
                        const [down, right, up] = ["down", "right", "up"].map((way) => arrow.closest(`.navigate-${way}`));
                        return new DOMRect(right ? x + width / 2 : x, down ? y + height / 2 : y, up || down ? width : width / 2, up || down ? height / 2 : height);
                    });
                    const covers = (line) => arrows.some((arrow) => near(arrow, line, 0));
                    const words = document.createRange();
                    words.selectNodeContents(slide.querySelector("header"));
                    const room = box(document.querySelector(".reveal"));
                    const band = slide.querySelector(".brand") && box(slide.querySelector(".brand"));
                    const spare = [frame.left - room.left, frame.top - room.top, room.right - frame.right, room.bottom - frame.bottom];
                    return [
                        !bars && spare.some((gap) => Math.abs(gap) > 2) && `empty space around the slide: ${spare.map(Math.round)}`,
                        button && [...words.getClientRects()].some((line) => near(menu, line, 16)) && "the menu button is close to the title",
                        arrows.some((arrow) => near(number, arrow, 8)) && "the slide number touches an arrow",
                        [...slide.querySelectorAll(".panels :is(p, li, dd, dt, td, th, h3, h4, figcaption, code)")].some((node) => (words.selectNodeContents(node), !node.children.length && [...words.getClientRects()].some(covers))) && "an arrow covers text",
                        drawn.some((arrow, index) => drawn.slice(index + 1).some((other) => near(arrow, other, 0))) && "arrows overlap",
                        [menu, number, ...arrows].some((item) => item.left < 0 || item.top < 0 || item.right > innerWidth || item.bottom > innerHeight) && "a control leaves the screen",
                        [...slide.querySelectorAll(".brand span, footer span")].some((mark) => near(number, box(mark), 4)) && "the slide number touches the footer",
                        band && [number, ...drawn].some((item) => item.left < band.left || item.top < band.top || item.right > band.right || item.bottom > band.bottom) && "an arrow or the slide number is off the band it is colored for",
                    ].filter(Boolean);
                }, bars);
                problems.push(...[...found, ...await page.evaluate(inspectSlide)].map((problem) => `${width} by ${height}, ${name}, slide ${index + 1}: ${problem}`));
                await nextSlide(page);
            }
        }
        // A window that changes shape takes its slide along.
        await page.setViewportSize({ height: 720, width: 1280 });
        await page.waitForFunction(() => Math.abs(window.Reveal.getCurrentSlide().getBoundingClientRect().height - 720) < 2);
        await context.close();
        return problems;
    };
    assert.deepEqual((await Promise.all(screens.map(check))).flat(), []);
}
// Rows move up from the slides that go on with a table where a screen has room, and back down where it has not.
async function checkFilled(browser, name) {
    const context = await browser.newContext({ offline: true, viewport: { height: 966, width: 1269 } });
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    const url = pathToFileURL(resolve(folder, name)).href;
    const [one, two] = [["ASPECT by project"], ["ASPECT by project (1 of 2)", "ASPECT by project (2 of 2)"]];
    const table = (target = page) => target.evaluate(() => {
        const slides = window.Reveal.getSlides().filter((slide) => slide.querySelector(".profiles"));
        const names = [...document.querySelectorAll(".slide-menu-item-title")].map((item) => item.textContent);
        return { menu: names.filter((name) => name.startsWith("ASPECT")), rows: slides.flatMap((slide) => [...slide.querySelectorAll("tbody tr")].map((row) => row.cells[1].textContent)), titles: slides.map((slide) => slide.querySelector("h2").textContent), total: [names.length, window.Reveal.getTotalSlides()] };
    });
    const check = async (titles, rows) => {
        const found = await table();
        assert.deepEqual([found.titles, found.menu], [titles, titles], `${name}: slides of the table`);
        assert.equal(found.total[0], found.total[1], `${name}: the menu lists every slide`);
        assert.equal(found.rows.length, 11, `${name}: every project is shown once`);
        assert.deepEqual(found.rows, rows ?? found.rows, `${name}: the projects keep their order`);
        assert.deepEqual(await page.evaluate(inspectSlide), [], `${name}: the slide fits`);
        return found.rows;
    };
    // Slides are 4:3 at the most, a little wider than the taller window here.
    const resize = async (height, width) => {
        await page.setViewportSize({ height, width });
        await page.waitForFunction((shape) => Math.abs(window.Reveal.getConfig().width / window.Reveal.getConfig().height - shape) < 0.05, width / height);
        await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    };
    const at = () => page.evaluate(() => { const { h, v } = window.Reveal.getIndices(); return [h, v ?? 0]; });
    await page.goto(`${url}#/1`);
    await page.waitForFunction(() => window.Reveal?.isReady() && document.querySelector(".slide-menu-button a"));
    const rows = await check(one);
    await resize(720, 1280);
    await check(two, rows);
    await page.waitForFunction(() => document.querySelectorAll(".verticator.visible a").length === 2);
    // An entry that the menu did not have at first works like the others.
    await page.evaluate(() => [...document.querySelectorAll(".slide-menu-items li")].find((item) => item.textContent.includes("(2 of 2)")).click());
    await page.waitForFunction(() => window.Reveal.getIndices().v === 1);
    await check(two, rows);
    // An address, which RevealJS writes a moment after a move, leads to the same slide again.
    await page.waitForFunction(() => location.hash === "#/1/1");
    await page.reload();
    await page.waitForFunction(() => window.Reveal?.isReady() && document.querySelector(".slide-menu-button a"));
    assert.deepEqual(await at(), [1, 1]);
    // The slide that is shown goes, so the one that took its rows is shown.
    await resize(966, 1269);
    assert.deepEqual(await at(), [1, 0]);
    await check(one, rows);
    // The speaker window has the slides of the presenter's screen, whatever its own size.
    if (browser.browserType().name() === "chromium") {
        await page.evaluate(() => window.Reveal.slide(2, 0));
        const [popup] = await Promise.all([page.waitForEvent("popup"), page.keyboard.press("s")]);
        await popup.waitForFunction(() => document.querySelectorAll("iframe").length === 2);
        const frame = await popup.locator("iframe").first().elementHandle().then((node) => node.contentFrame());
        await frame.waitForFunction(() => window.Reveal?.isReady() && window.Reveal.getIndices().h === 2);
        assert.deepEqual((await table(frame)).titles, one, `${name}: the speaker window has the same slides`);
        await popup.close();
    }
    // A window as narrow as a phone scrolls through the slides as they were arranged, and one that is widened fills them.
    await page.setViewportSize({ height: 780, width: 390 });
    await page.waitForFunction(() => window.Reveal.isScrollView());
    assert.deepEqual((await page.evaluate(() => [...document.querySelectorAll("section:has(.profiles) h2")].map((heading) => heading.textContent))), two, `${name}: a narrow window keeps the arranged slides`);
    await page.setViewportSize({ height: 966, width: 1269 });
    await page.waitForFunction(() => !window.Reveal.isScrollView() && document.querySelector(".slides > section"));
    assert.deepEqual((await table()).titles, one, `${name}: a widened window fills its slides`);
    // Printed slides keep their arrangement.
    await page.goto("about:blank");
    await page.goto(`${url}?print-pdf`);
    await page.waitForFunction(() => window.Reveal?.isReady() && document.querySelector(".pdf-page .profiles"));
    assert.deepEqual((await page.evaluate(() => [...document.querySelectorAll("section:has(.profiles) h2")].map((heading) => heading.textContent))), two, `${name}: printed slides`);
    assert.deepEqual(errors, []);
    await context.close();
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
    // On paper every phase is in a list, over as many pages as it needs.
    await page.goto(`${pathToFileURL(resolve(folder, "long-plan-review-ornl.html")).href}?print-pdf`);
    await page.waitForFunction(() => window.Reveal?.isReady() && document.querySelector(".pdf-page"));
    const listed = await page.evaluate(() => [...document.querySelectorAll("section:has(.sequence)")].map((slide) => {
        const steps = [...slide.querySelectorAll(".step")];
        const end = slide.getBoundingClientRect().bottom - 60;
        return { count: steps.filter((step) => step.offsetHeight && step.getBoundingClientRect().bottom < end).length, title: slide.querySelector("h2").textContent };
    }));
    assert.equal(listed.reduce((sum, { count }) => sum + count, 0), 9, `every phase is printed: ${JSON.stringify(listed)}`);
    assert.deepEqual(listed.map(({ title }) => title), listed.map((_, index) => `Phases (${index + 1} of ${listed.length})`));
    await context.close();
}
async function checkEngine(engine) {
    const browser = await playwright[engine].launch();
    try {
        // Chromium asks for a permission to copy when it has no window, and the others know no such permission.
        const permissions = engine === "chromium" ? ["clipboard-read", "clipboard-write"] : [];
        const context = await browser.newContext({ offline: true, permissions, viewport: { height: 720, width: 1280 } });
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
                    failures.push(`${engine} ${next.name}: ${error.message}`);
                }
            }
        };
        await Promise.all([work(), work(), work()]);
        assert.deepEqual(failures, [], failures.join("\n"));
        const plugins = async () => { for (const name of extended) await checkPlugins(context, name); };
        const shaped = files.filter((name) => /^(atlas|epic|long|plan|program|project|projects)-.*-(acorn-dark|ornl)\.html$/.test(name));
        await Promise.all([plugins(), checkContent(context, engine), checkScreens(browser, engine, shaped)]);
        const sample = files.find((name) => name.startsWith("project-project-brief")) ?? files[0];
        await Promise.all([checkNarrow(browser, sample), ...["acorn-dark", "ornl"].map((theme) => checkFilled(browser, `atlas-atlas-${theme}.html`))]);
        if (engine === "chromium") await checkPrint(browser, sample, totals[sample]);
        return `${Object.values(totals).reduce((sum, count) => sum + count, 0)} slides in ${read.length} decks passed, and ${extended.length} with every plugin`;
    } finally {
        await browser.close();
    }
}
const results = await Promise.allSettled(engines.map(checkEngine));
results.forEach(({ reason, value }, index) => console.log(reason ? `${engines[index]} failed:\n${reason.message}` : `${engines[index]}: ${value}`));
process.exitCode = results.some(({ status }) => status === "rejected") ? 1 : 0;
