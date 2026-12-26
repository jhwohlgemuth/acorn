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
            const restHeights = await bars.evaluateAll((elements) => elements.map((element) => element.height.baseVal.value * new DOMMatrix(getComputedStyle(element).transform).d));
            assert.deepEqual(restHeights, selector.includes("okp-bar") ? [1, 3, 5, 3, 1] : [4, 8, 12, 9, 5]);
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

test("Oakley preview states, actions, themes, and launcher demo work offline", async () => {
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
        assert.equal(await page.locator("[data-catalog-link]").getAttribute("href"), "../index.html#agent-avatar");
        assert.equal(await page.locator("#heroAv svg").count(), 1);
        assert.equal(await page.locator("#states .card").count(), 4);
        assert.equal(await page.locator("#actions .card").count(), 9);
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
            if (label === "Sleeping") assert.equal(await page.locator("#heroAv .ok-sleep path").count(), 3);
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
        assert.equal(await page.locator("#fab").evaluate((fab) => getComputedStyle(fab).borderTopColor), "rgb(0, 94, 162)");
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
        assert.equal(await page.locator("#heroAv svg.oakley-pixel").getAttribute("shape-rendering"), "crispEdges");
        await page.locator("#actionBtns").getByRole("button", { name: "Huh?", exact: true }).click();
        assert.equal(await page.locator("#heroAv .okp-huh").count(), 1);
        await page.locator("#actionBtns").getByRole("button", { name: "Wink", exact: true }).click();
        await assertWinkTiltsRight(page, "#heroAv .okp-wink-tilt");
        for (const [label, marker] of [["Bored", "okp-bored"], ["Sleeping", "okp-sleep"]]) {
            await page.locator("#actionBtns").getByRole("button", { name: label, exact: true }).click();
            assert.equal(await page.locator("#roAction").textContent(), label.toLowerCase());
            assert.equal(await page.locator(`#heroAv .${marker}`).count(), 1);
            if (label === "Sleeping") assert.equal(await page.locator("#heroAv .okp-sleep path").count(), 3);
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
        assert.equal(await page.locator("#agent-avatar .sample-oakley-launcher").getAttribute("aria-label"), "Open Oakley chat, 1 new message");
    } finally {
        await browser.close();
    }
});
