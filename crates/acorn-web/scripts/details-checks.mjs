// Details panel checks for the browser smokes: its size on phones and wide windows, and its full-screen images.
import assert from "node:assert/strict";

/** The panel is the whole screen on a phone held either way, and a side panel of limited width elsewhere. */
export async function checkDetailsSize(page) {
    const before = page.viewportSize();
    const drawer = page.locator(".details-drawer");
    for (const [width, height, side] of [[390, 844], [844, 390], [720, 900], [768, 1024, 560], [1440, 900, 648], [2560, 1300, 760]]) {
        const note = `in a ${width} by ${height} window`;
        await page.setViewportSize({ width, height });
        const row = page.locator(".catalog-activity-row").first();
        await row.scrollIntoViewIfNeeded();
        await row.click();
        await drawer.locator(".details-body").waitFor();
        await drawer.evaluate((panel) => Promise.all(panel.getAnimations().map((animation) => animation.finished)));
        const shown = await drawer.evaluate((panel) => {
            const { left, top, right, bottom } = panel.getBoundingClientRect();
            const workspace = panel.closest(".workspace");
            const theme = workspace.dataset.theme;
            const edges = ["dark", "light", "retro", "uswds", "grid"].map((name) => {
                workspace.dataset.theme = name; workspace.dataset.colorScheme = window.acornThemes.find((theme) => theme.id === name).colorScheme;
                const { borderTopWidth, borderLeftWidth, borderTopLeftRadius } = getComputedStyle(panel);
                return [borderTopWidth, borderLeftWidth, borderTopLeftRadius].map(parseFloat);
            });
            workspace.dataset.theme = theme; workspace.dataset.colorScheme = window.acornThemes.find(({ id }) => id === theme).colorScheme;
            return { box: [left, top, right, bottom].map(Math.round), body: panel.querySelector(".details-body").clientHeight, edges, modal: panel.matches(":modal") };
        });
        if (side) {
            assert.equal(shown.box[2] - shown.box[0], side, `The panel is ${side}px wide ${note}`);
            assert.equal(shown.modal, false, `The page stays usable ${note}`);
        } else {
            assert.deepEqual(shown.box, [0, 0, width, height], `The panel is the whole screen ${note}`);
            assert.ok(shown.edges.flat().every((edge) => edge === 0), `No theme leaves an edge or a round corner ${note}: ${JSON.stringify(shown.edges)}`);
            assert.ok(shown.body >= height * 0.4, `Its content has room ${note}: ${shown.body}px`);
            assert.equal(shown.modal, true);
        }
        await page.keyboard.press("Escape");
        await drawer.waitFor({ state: "hidden" });
        assert.deepEqual(await page.evaluate(() => [document.documentElement.style.overflow, document.documentElement.style.scrollbarGutter]), ["", ""], `The page scrolls again ${note}`);
    }
    await page.setViewportSize(before);
}
/** Pictures with their own width and height, from an icon to one larger than any window. */
const pictures = [[48, 48], [64, 16], [20, 90], [4000, 3000]];
/** Check the slideshow of a project's images, on a page that shows the sample portfolio. */
export async function checkFullScreenImages(page) {
    const before = page.viewportSize();
    await page.locator(".catalog-activity-row").first().click();
    const drawer = page.locator(".details-drawer");
    const expand = drawer.locator("#details-images-expand");
    const slideshow = page.locator(".slideshow");
    await expand.click();
    const picture = slideshow.locator(".slideshow-image").first();
    await picture.waitFor();
    for (const [width, height] of [[1440, 900], [390, 844]]) {
        await page.setViewportSize({ width, height });
        for (const [wide, tall] of pictures) {
            const placed = await picture.evaluate(async (image, [wide, tall]) => {
                const loaded = new Promise((done) => image.addEventListener("load", done, { once: true }));
                image.src = `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${wide}" height="${tall}"><rect width="100%" height="100%" fill="teal"/></svg>`)}`;
                await loaded;
                await new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn)));
                const [shown, stage] = [image, image.closest(".slideshow-stage")].map((node) => node.getBoundingClientRect());
                return { window: image.closest(".slideshow").clientWidth, width: shown.width, height: shown.height, stageWidth: stage.width, stageHeight: stage.height, inside: shown.left >= stage.left - 1 && shown.right <= stage.right + 1 && shown.top >= stage.top - 1 && shown.bottom <= stage.bottom + 1 };
            }, [wide, tall]);
            const note = `A ${wide} by ${tall} picture in a ${width}px window: ${JSON.stringify(placed)}`;
            assert.ok(placed.inside, `${note} stays in view`);
            assert.ok(Math.abs(placed.width - placed.stageWidth) < 1 || Math.abs(placed.height - placed.stageHeight) < 1, `${note} reaches two edges`);
            assert.ok(Math.abs(placed.width / placed.height / (wide / tall) - 1) < 0.02, `${note} keeps its shape`);
            assert.ok(placed.stageWidth >= placed.window * 0.95 && placed.stageHeight >= height * 0.8, `${note} has most of the window`);
        }
    }
    await page.setViewportSize({ width: 1440, height: 900 });
    // The last picture is as tall as the window allows, so there is room beside it.
    const { left, top } = await picture.evaluate((image) => { const { left, top, height } = image.getBoundingClientRect(); return { left, top: top + height / 4 }; });
    await page.mouse.click(left + 40, top);
    assert.equal(await slideshow.count(), 1, "A click on the picture keeps it open");
    await page.mouse.click(left - 40, top);
    await slideshow.waitFor({ state: "detached" });
    await drawer.waitFor();
    assert.equal(await expand.evaluate((button) => button === document.activeElement), true, "Focus returns to the full-screen button");
    await page.keyboard.press("Escape");
    await drawer.waitFor({ state: "hidden" });
    await page.setViewportSize(before);
}
