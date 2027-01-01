import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { chromium, firefox } from "playwright";

const root = new URL("../", import.meta.url);
const preview = new URL("design-system/oakley/index.html", root);
const catalog = await readFile(new URL("design-system/index.html", root), "utf8");
const browserType = { chromium, firefox }[process.env.ACORN_WEB_ENGINE ?? "chromium"];
assert.ok(browserType, "Supported Oakley browser engine");

/** Check that a blink closes around a fixed centre. A one-shot action is played in the same step, so it cannot end before it is read. */
async function assertCenteredBlink(page, selector, closedTime, play) {
    const blink = await page.evaluate(({ play, selector, time }) => {
        if (play) document.querySelector(play).click();
        const eye = document.querySelector(selector);
        const animation = eye.getAnimations()[0];
        animation.pause();
        animation.currentTime = 0;
        const open = { y: parseFloat(getComputedStyle(eye).y), height: parseFloat(getComputedStyle(eye).height) };
        animation.currentTime = time;
        const closed = { y: parseFloat(getComputedStyle(eye).y), height: parseFloat(getComputedStyle(eye).height) };
        animation.cancel();
        return { open, closed };
    }, { play, selector, time: closedTime });
    assert.ok(Math.abs(blink.open.y + blink.open.height / 2 - blink.closed.y - blink.closed.height / 2) < 0.5, `${selector} stays centered: ${JSON.stringify(blink)}`);
    assert.ok(blink.closed.height < blink.open.height / 2, `${selector} closes: ${JSON.stringify(blink)}`);
}

// How many of the sleeping Zs show at the start, once each of them has appeared, and in the pause before the next round.
const sleepingZs = (page, selector) => page.locator(selector).evaluateAll((paths) => {
    const animations = paths.flatMap((path) => path.getAnimations());
    return [0, 1.1, 2.2, 3.4, 7, 11.5].map((second) => {
        for (const animation of animations) { animation.pause(); animation.currentTime = second * 1000; }
        return paths.filter((path) => Number(getComputedStyle(path).opacity) > 0.9).length;
    });
});
/** Check that the Zs shrink, never grow, along a curve that goes right and bends down. */
async function assertZsCurve(page, selector) {
    const zs = await page.locator(selector).evaluateAll((paths) => paths.map((path) => { const { height, width, x, y } = path.getBBox(); return { area: height * width, x: x + width / 2, y: y + height / 2 }; }));
    assert.equal(zs.length, 3);
    const [first, second] = [1, 2].map((index) => ({ right: zs[index].x - zs[index - 1].x, down: zs[index].y - zs[index - 1].y }));
    const shown = `${selector}: ${JSON.stringify(zs)}`;
    assert.ok([first, second].every(({ down, right }) => right > 0 && down > 0), `The Zs go right and down in ${shown}`);
    assert.ok(second.down / second.right > first.down / first.right, `The curve bends down in ${shown}`);
    assert.ok(zs[0].area > zs[1].area && zs[1].area > zs[2].area, `The Zs shrink in ${shown}`);
}
/** Check that each button of the Look pad points both eyes its way, that they stay inside the nut, and that no two directions look alike. */
async function assertLooksAround(page, selector) {
    const look = async (name) => {
        await page.getByRole("button", { name, exact: true }).click();
        return page.locator(`${selector} rect`).evaluateAll((eyes) => eyes.map((eye) => {
            const group = eye.parentElement;
            for (const animation of [...eye.getAnimations(), ...group.getAnimations()]) if (animation instanceof CSSTransition) animation.finish(); else animation.cancel();
            const { transform, transformOrigin } = getComputedStyle(group);
            const [originX, originY] = transformOrigin.split(" ").map(parseFloat);
            const { a, d, e, f } = new DOMMatrix(transform);
            const [fullHeight, fullWidth, x, y] = ["height", "width", "x", "y"].map((name) => parseFloat(getComputedStyle(eye)[name]));
            const [height, width, svg] = [fullHeight * d, fullWidth * a, eye.ownerSVGElement];
            const [left, top] = [originX + (x - originX) * a + e, originY + (y - originY) * d + f];
            const shapes = [...svg.querySelectorAll("path")].filter((path) => !path.closest("defs, mask") && path.getAttribute("fill") !== "none");
            const edge = [[left + width / 2, top], [left + width, top + height / 2], [left + width / 2, top + height], [left, top + height / 2], [left + 0.3 * width, top + 0.9 * height], [left + 0.7 * width, top + 0.9 * height]];
            const isInside = edge.every(([x, y]) => shapes.some((shape) => shape.isPointInFill(new DOMPoint(x, y)) || shape.isPointInStroke(new DOMPoint(x, y))));
            return { height, isInside, left, top, width };
        }));
    };
    const ahead = await look("Look ahead");
    const seen = new Set();
    for (const [name, x, y] of [["top left", -1, -1], ["top", 0, -1], ["top right", 1, -1], ["right", 1, 0], ["bottom right", 1, 1], ["bottom", 0, 1], ["bottom left", -1, 1], ["left", -1, 0]]) {
        const eyes = await look(`Look ${name}`);
        assert.deepEqual(eyes.map(({ left, top }, index) => [Math.sign(left - ahead[index].left), Math.sign(top - ahead[index].top)]), [[x, y], [x, y]], `${selector} looks to the ${name}`);
        assert.ok(eyes.every(({ isInside }) => isInside), `${selector} keeps the eyes inside the nut when it looks to the ${name}: ${JSON.stringify(eyes)}`);
        seen.add(JSON.stringify(eyes));
    }
    assert.equal(seen.size, 8);
    // Curious eyes are wider, stay inside the nut in every direction and leave some of it between them and the cap.
    await page.getByLabel("Curious, with wider eyes").check();
    for (const name of ["Look ahead", "Look top left", "Look top", "Look top right", "Look right", "Look bottom right", "Look bottom", "Look bottom left", "Look left"]) {
        const eyes = await look(name);
        assert.ok(eyes.every(({ width }, index) => width > ahead[index].width), `${selector} widens the eyes: ${name}`);
        assert.ok(eyes.every(({ isInside }) => isInside), `${selector} keeps the wide eyes inside the nut: ${name} ${JSON.stringify(eyes)}`);
        if (selector.includes(".ok-")) assert.ok(eyes.every(({ top }) => top > 38.4), `${selector} keeps the wide eyes clear of the cap: ${name}`);
    }
    await page.getByLabel("Curious, with wider eyes").uncheck();
    await look("Look ahead");
}
async function assertWinkTiltsRight(page, selector) {
    const tilt = await page.locator(selector).evaluate((body) => {
        const animation = body.getAnimations()[0];
        animation.pause();
        animation.currentTime = 800;
        const wink = new DOMMatrix(getComputedStyle(body).transform).b;
        animation.currentTime = 1500;
        const settled = new DOMMatrix(getComputedStyle(body).transform).b;
        animation.cancel();
        return { wink, settled };
    });
    assert.ok(tilt.wink > 0.05, `${selector} tilts clockwise toward the right eye: ${JSON.stringify(tilt)}`);
    assert.ok(Math.abs(tilt.settled) < 0.001, `${selector} returns upright: ${JSON.stringify(tilt)}`);
}

test("thinking bars stay staggered during animation and with reduced motion", async () => {
    const browser = await browserType.launch();
    try {
        const page = await browser.newPage();
        const cases = [
            [preview, "#states [data-st='thinking'] .ok-bar", false],
            [preview, "#states [data-st='thinking'] .okp-bar", true],
            [new URL("design-system/index.html", root), "#agent-avatar-thinking .ok-bar", false],
            [new URL("design-system/oakley/svg/oakley-thinking.svg", root), ".ok-bar", false],
            [new URL("design-system/oakley/svg/pixel/oakley-pixel-thinking.svg", root), ".okp-bar", false],
        ];
        for (const [url, selector, pixel] of cases) {
            await page.emulateMedia({ reducedMotion: "no-preference" });
            await page.goto(url.href);
            if (url === preview) await page.locator(`[data-style='${pixel ? "pixel" : "smooth"}']`).click();
            const bars = page.locator(selector);
            assert.equal(await bars.count(), 5);
            const minimumSpread = await bars.evaluateAll((elements) => {
                const animations = elements.map((element) => element.getAnimations()[0]);
                animations.forEach((animation) => animation.pause());
                const spreads = Array.from({ length: 1801 }, (_, time) => {
                    animations.forEach((animation) => { animation.currentTime = time; });
                    const heights = elements.map((element) => element.height.baseVal.value * new DOMMatrix(getComputedStyle(element).transform).d);
                    return Math.max(...heights) - Math.min(...heights);
                });
                return Math.min(...spreads);
            });
            assert.ok(minimumSpread > 0.1, `${url.href} stays staggered across two animation cycles`);
            await page.emulateMedia({ reducedMotion: "reduce" });
            const restHeights = await bars.evaluateAll((elements) => elements.map((element) => Number((element.height.baseVal.value * new DOMMatrix(getComputedStyle(element).transform).d).toFixed(4))));
            assert.deepEqual(restHeights, selector.includes("okp-bar") ? [1, 3, 5, 3, 1] : [4, 8, 12, 9, 5]);
        }
    } finally {
        await browser.close();
    }
});

// Browsers disagree on how parts inside a mask scale, and computed styles do not show it, so this compares pictures.
test("a closing eye and the thinking bars leave the rest of the drawing alone", async () => {
    const browser = await browserType.launch();
    try {
        const page = await browser.newPage({ viewport: { width: 256, height: 256 } });
        const canvas = await browser.newPage();
        // Each drawing with the first and last pixel row, of 256, that its eyes or bars may touch.
        for (const [file, first, last] of [["oakley-wink", 156, 196], ["oakley-thinking", 153, 208], ["pixel/oakley-pixel-wink", 156, 208], ["pixel/oakley-pixel-thinking", 153, 214]]) {
            const drawing = await readFile(new URL(`design-system/oakley/svg/${file}.svg`, root), "utf8");
            await page.setContent(`<style>body{margin:0}svg{display:block;width:256px;height:256px}</style>${drawing}`);
            const picture = async (time) => {
                await page.evaluate((time) => {
                    for (const animation of document.getAnimations()) {
                        if (animation.effect.target.closest("mask")) { animation.pause(); animation.currentTime = time; } else animation.cancel();
                    }
                }, time);
                return (await page.screenshot()).toString("base64");
            };
            const resting = await picture(0);
            for (const time of [340, 370, 400, 430, 700, 1050, 1090]) {
                // Soft edges may differ a little from one frame to the next; a part that moved changes whole pixels.
                const moved = await canvas.evaluate(async ({ first, last, pictures }) => {
                    const [before, after] = await Promise.all(pictures.map(async (picture) => {
                        const image = Object.assign(new Image(), { src: `data:image/png;base64,${picture}` });
                        await image.decode();
                        const context = Object.assign(document.createElement("canvas"), { width: 256, height: 256 }).getContext("2d");
                        context.drawImage(image, 0, 0);
                        return context.getImageData(0, 0, 256, 256).data;
                    }));
                    return before.filter((value, index) => { const row = Math.floor(index / 1024); return (row < first || row >= last) && Math.abs(value - after[index]) > 64; }).length;
                }, { first, last, pictures: [resting, await picture(time)] });
                assert.equal(moved, 0, `${file} changes only its eyes at ${time} ms`);
            }
        }
    } finally {
        await browser.close();
    }
});

test("catalog links its Oakley specimen to the preview", () => {
    assert.match(catalog, /<section class="specimen" id="agent-avatar">/);
    assert.match(catalog, /href="oakley\/index\.html"/);
    assert.match(catalog, /href="#agent-avatar">Agent<\/a>/);
});

test("Oakley preview states, actions, themes, and dock demo work offline", async () => {
    const browser = await browserType.launch();
    try {
        const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
        const errors = [];
        const external = [];
        page.on("pageerror", (error) => errors.push(String(error)));
        await page.route("**/*", (route) => {
            const local = route.request().url().startsWith("file:");
            void (local ? route.continue() : (external.push(route.request().url()), route.abort()));
        });
        await page.goto(preview.href);
        await assertCenteredBlink(page, "#states [data-st='idle'] .ok-blink", 4800);
        await assertCenteredBlink(page, "#actions [data-ac='double-blink'] .ok-dbl", 1776, "#actions [data-play='double-blink']");
        await assertLooksAround(page, "#heroAv .ok-look");
        assert.equal(await page.locator("[data-catalog-link]").getAttribute("href"), "../index.html#agent-avatar");
        assert.equal(await page.locator("#heroAv svg").count(), 1);
        assert.equal(await page.locator("#states .card").count(), 4);
        assert.equal(await page.locator("#actions .card").count(), 12);
        assert.equal(await page.locator("#heroAv svg [d^='M22.5 46']").count(), 0, "Idle Oakley has no mouth or happy eyes");
        await page.getByRole("button", { name: "Thinking", exact: true }).click();
        assert.equal(await page.locator("#roState").textContent(), "thinking");
        assert.equal(await page.locator("#heroAv .ok-bar").count(), 5);
        await page.locator("#actionBtns").getByRole("button", { name: "Wink", exact: true }).click();
        assert.equal(await page.locator("#roAction").textContent(), "wink");
        assert.equal(await page.locator("#heroAv .ok-caret").count(), 1);
        await assertWinkTiltsRight(page, "#heroAv .ok-wink-tilt");
        await page.locator("#actionBtns").getByRole("button", { name: "Huh?", exact: true }).click();
        assert.equal(await page.locator("#roAction").textContent(), "huh?");
        assert.equal(await page.locator("#heroAv .ok-huh").count(), 1);
        for (const [label, marker] of [["Bored", "ok-bored"], ["Sleeping", "ok-sleep"]]) {
            await page.locator("#actionBtns").getByRole("button", { name: label, exact: true }).click();
            assert.equal(await page.locator("#roAction").textContent(), label.toLowerCase());
            assert.equal(await page.locator(`#heroAv .${marker}`).count(), 1);
            if (label === "Sleeping") {
                assert.deepEqual(await sleepingZs(page, "#heroAv .ok-sleep path"), [0, 1, 2, 3, 0, 0]);
                await assertZsCurve(page, "#heroAv .ok-sleep path");
            }
        }
        assert.equal(await page.locator("#panel").isHidden(), true);
        await page.getByRole("button", { name: "Run validation with issues" }).click();
        await page.locator("#fabAv .ok-bar").first().waitFor({ state: "attached" });
        await page.locator("#badge").waitFor({ state: "visible", timeout: 5000 });
        assert.equal(await page.locator("#fabAv .ok-arc").count(), 2);
        assert.match(await page.locator("#bubble").textContent(), /2 DOIs/);
        await page.getByRole("button", { name: "Open Oakley chat, 1 new message" }).click();
        assert.equal(await page.locator("#panel").isVisible(), true);
        assert.equal(await page.locator("#badge").isHidden(), true);
        await page.locator("#log .msg", { hasText: "doi.org?" }).waitFor({ timeout: 8000 });
        await page.getByRole("button", { name: "Close Oakley chat" }).click();
        assert.equal(await page.locator("#panel").isHidden(), true);
        await page.getByRole("button", { name: "Run clean validation" }).click();
        await page.locator("#bubble", { hasText: "All 14 records pass" }).waitFor({ timeout: 5000 });
        assert.equal(await page.locator("#sizesUswds figure").count(), 6);
        await page.locator("#themeBtns").getByRole("button", { name: "USWDS", exact: true }).click();
        assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), "uswds");
        assert.equal(await page.locator("#heroAv svg").evaluate((svg) => getComputedStyle(svg).color), "rgb(0, 94, 162)");
        assert.equal(await page.locator("#fab svg").evaluate((svg) => getComputedStyle(svg).color), "rgb(0, 94, 162)");
        const edges = await page.locator("#app").evaluate((app) => [app, app.querySelector("#fab")].map((element) => element.getBoundingClientRect().right));
        assert.ok(edges[0] - edges[1] <= 2, "The closed dock lies against the right edge");
        assert.equal(await page.locator(".card").first().evaluate((card) => getComputedStyle(card).borderRadius), "0px");
        await page.reload();
        assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), "uswds", "Theme choice survives reload");
        await page.locator("#themeBtns").getByRole("button", { name: "System", exact: true }).click();
        assert.equal(await page.evaluate(() => document.documentElement.hasAttribute("data-theme")), false);
        await page.locator("#themeBtns").getByRole("button", { name: "Grid", exact: true }).click();
        assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), "grid");
        assert.equal(await page.locator("#heroAv svg.oakley-pixel").count(), 1, "Grid selects Pixel Oakley");
        assert.equal(await page.locator("#heroAv svg").evaluate((svg) => getComputedStyle(svg).color), "rgb(100, 219, 234)");
        assert.equal(await page.locator(".stage").evaluate((stage) => getComputedStyle(stage).backgroundColor), "rgb(17, 29, 43)");
        assert.equal(await page.locator(".stage").evaluate((stage) => getComputedStyle(stage).backgroundImage), "none");
        assert.equal(await page.locator("#themeBtns button[aria-pressed='true']").evaluate((button) => getComputedStyle(button).borderRadius), "3px");
        assert.equal(await page.locator("#sizesGrid figure").count(), 6);
        await page.reload();
        assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), "grid", "Grid theme survives reload");
        await page.locator("#themeBtns").getByRole("button", { name: "System", exact: true }).click();
        await page.locator("#styleBtns").getByRole("button", { name: "Pixel", exact: true }).click();
        await assertCenteredBlink(page, "#states [data-st='idle'] .okp-blink", 4800);
        await assertCenteredBlink(page, "#actions [data-ac='double-blink'] .okp-dbl", 1728, "#actions [data-play='double-blink']");
        await assertLooksAround(page, "#heroAv .okp-look");
        assert.equal(await page.locator("#heroAv svg.oakley-pixel").getAttribute("shape-rendering"), "crispEdges");
        await page.locator("#actionBtns").getByRole("button", { name: "Huh?", exact: true }).click();
        assert.equal(await page.locator("#heroAv .okp-huh").count(), 1);
        await page.locator("#actionBtns").getByRole("button", { name: "Wink", exact: true }).click();
        await assertWinkTiltsRight(page, "#heroAv .okp-wink-tilt");
        for (const [label, marker] of [["Bored", "okp-bored"], ["Sleeping", "okp-sleep"]]) {
            await page.locator("#actionBtns").getByRole("button", { name: label, exact: true }).click();
            assert.equal(await page.locator("#roAction").textContent(), label.toLowerCase());
            assert.equal(await page.locator(`#heroAv .${marker}`).count(), 1);
            if (label === "Sleeping") {
                assert.deepEqual(await sleepingZs(page, "#heroAv .okp-sleep path"), [0, 1, 2, 3, 0, 0]);
                await assertZsCurve(page, "#heroAv .okp-sleep path");
            }
        }
        assert.equal(await page.locator("#states svg.oakley-pixel").count(), 4);
        await page.locator("#states [data-st='thinking'] .okp-bar").first().waitFor({ state: "attached" });
        assert.equal(await page.locator("#states [data-st='thinking'] .okp-bar").count(), 5);
        assert.equal(await page.locator("#heroAv svg [d^='M22.5 46']").count(), 0, "Pixel Oakley has no mouth");
        await page.locator("#styleBtns").getByRole("button", { name: "Smooth", exact: true }).click();
        assert.equal(await page.locator("#heroAv svg.oakley-pixel").count(), 0);
        await page.locator("#themeBtns").getByRole("button", { name: "Retro", exact: true }).click();
        assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), "retro");
        assert.equal(await page.locator("#styleBtns [data-style='pixel']").getAttribute("aria-pressed"), "true", "Retro switches to the pixel style");
        assert.equal(await page.locator("#heroAv svg").evaluate((svg) => getComputedStyle(svg).color), "rgb(44, 54, 24)");
        assert.equal(await page.locator("#sizesRetro svg.oakley-pixel").count(), 4);
        await page.reload();
        assert.equal(await page.locator("#heroAv svg.oakley-pixel").count(), 1, "Pixel style survives reload");
        await page.locator("#themeBtns").getByRole("button", { name: "System", exact: true }).click();
        await page.locator("#styleBtns").getByRole("button", { name: "Smooth", exact: true }).click();
        await page.setViewportSize({ width: 390, height: 844 });
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, "No horizontal page scroll at 390px");
        assert.deepEqual(errors, []);
        assert.deepEqual(external, []);
    } finally {
        await browser.close();
    }
});

test("catalog Oakley specimen follows the catalog appearance", async () => {
    const browser = await browserType.launch();
    try {
        const page = await browser.newPage({ viewport: { width: 1200, height: 800 } });
        await page.goto(new URL("design-system/index.html#agent-avatar", root).href);
        const ink = () => page.locator("#agent-avatar-idle svg").evaluate((svg) => getComputedStyle(svg).color);
        const expected = { light: "rgb(0, 102, 44)", dark: "rgb(152, 195, 121)", uswds: "rgb(0, 94, 162)" };
        for (const [theme, color] of Object.entries(expected)) {
            await page.locator("#catalog-theme").selectOption(theme);
            assert.equal(await ink(), color, theme);
            assert.equal(await page.locator("#agent-avatar-pixel svg").evaluate((svg) => getComputedStyle(svg).color), color, `${theme} pixel`);
        }
        assert.equal(await page.locator("#agent-avatar-pixel svg").getAttribute("shape-rendering"), "crispEdges");
        const docks = page.locator("#agent-avatar-dock .oakley-dock");
        assert.deepEqual(await docks.evaluateAll((all) => all.map((dock) => dock.dataset.position)), ["right", "bottom", "top"]);
        assert.equal(await docks.first().getByRole("status").textContent(), "New reply", "The dock says its state in words");
    } finally {
        await browser.close();
    }
});
