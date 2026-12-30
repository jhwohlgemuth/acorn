import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { chromium } from "playwright";
import { themeIds } from "../../assets/generated/themes/registry.mjs";

const root = resolve(process.env.ACORN_STORYBOOK_ROOT ?? fileURLToPath(new URL("./storybook-static/", import.meta.url)));
const prefix = (process.env.ACORN_STORYBOOK_BASE ?? "").split("/").filter(Boolean).map((segment) => `/${segment}`).join("");
const catalog = JSON.parse(await readFile(new URL("../components.json", import.meta.url), "utf8"));
const index = JSON.parse(await readFile(resolve(root, "index.json"), "utf8"));
const stories = Object.values(index.entries).filter((entry) => entry.type === "story");
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml" };

test("all built stories pass interactions; themes, controls, docs and mobile render", { timeout: 240000 }, async () => {
    const server = createServer(async (request, response) => {
        const pathname = new URL(request.url, "http://localhost").pathname;
        if (prefix && pathname === prefix) {
            response.writeHead(301, { Location: `${prefix}/${new URL(request.url, "http://localhost").search}` }).end();
        } else if (pathname.startsWith(`${prefix}/`)) {
            const relative = pathname.slice(prefix.length);
            const path = resolve(root, `.${decodeURIComponent(relative === "/" ? "/index.html" : relative)}`);
            if (path.startsWith(`${root}${sep}`)) {
                try {
                    const data = await readFile(path);
                    const extension = path.slice(path.lastIndexOf("."));
                    response.writeHead(200, { "Content-Type": types[extension] ?? "application/octet-stream" });
                    response.end(data);
                } catch {
                    response.writeHead(404).end();
                }
            } else {
                response.writeHead(403).end();
            }
        } else {
            response.writeHead(404).end();
        }
    });
    await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
    let browser;
    try {
        browser = await chromium.launch();
        const page = await browser.newPage({ viewport: { width: 1280, height: 1000 } });
        const base = `http://127.0.0.1:${server.address().port}${prefix}`;
        const errors = [];
        const consoleErrors = [];
        const failedResources = [];
        page.on("pageerror", (error) => errors.push(error.message));
        page.on("console", (message) => {
            if (message.type() === "error") consoleErrors.push(message.text());
        });
        page.on("response", (response) => {
            if (response.status() >= 400) failedResources.push(`${response.status()} ${response.url()}`);
        });
        if (prefix) {
            const response = await page.request.get(base, { maxRedirects: 0 });
            assert.equal(response.status(), 301);
            assert.equal(response.headers().location, `${prefix}/`);
        }
        for (const story of stories) {
            await page.goto(`${base}/iframe.html?id=${story.id}&viewMode=story`);
            await page.locator('.story-preview[data-checks="passed"]').waitFor().catch(async (error) => {
                throw new Error(`${story.id}: ${error.message}\n${consoleErrors.slice(-3).join("\n")}\n${await page.locator("body").innerText()}`);
            });
        }
        const thinking = stories.find((story) => story.title === "Agent/Oakley avatar" && story.name === "Thinking");
        await page.goto(`${base}/iframe.html?id=${thinking.id}&viewMode=story`);
        await page.locator('.story-preview[data-checks="passed"]').waitFor();
        assert.equal(await page.locator(".story-shell").getAttribute("data-motion"), "animated");
        const barMotion = await page.locator(".story-preview .ok-bar").first().evaluate((bar) => {
            const animation = bar.getAnimations()[0];
            animation.pause();
            animation.currentTime = 0;
            const start = getComputedStyle(bar).transform;
            animation.currentTime = 450;
            return { start, midpoint: getComputedStyle(bar).transform };
        });
        assert.notEqual(barMotion.start, barMotion.midpoint, "Thinking bars animate");
        await page.goto(`${base}/iframe.html?id=${thinking.id}&viewMode=story&globals=motion:paused`);
        await page.locator('.story-preview[data-checks="passed"]').waitFor();
        assert.equal(await page.locator(".story-preview .ok-bar").first().evaluate((bar) => bar.getAnimations().length), 0);
        const oakley = stories.find((story) => story.title === "Agent/Oakley playground" && story.name === "Interactive Preview");
        await page.goto(`${base}/iframe.html?id=${oakley.id}&viewMode=story`);
        await page.locator('.story-preview[data-checks="passed"]').waitFor();
        const avatar = page.frameLocator('iframe[title="Oakley interactive preview"]');
        assert.equal(await avatar.locator("[data-catalog-link]").getAttribute("href"), `${base}/?path=/story/agent-oakley-avatar--all-states`);
        for (const theme of ["System", "Dark", "Light", "Grid", "USWDS", "Retro"]) {
            await avatar.locator("#themeBtns").getByRole("button", { name: theme, exact: true }).click();
            assert.equal(await avatar.locator("#themeBtns button[aria-pressed=true]").textContent(), theme);
        }
        for (const style of ["Smooth", "Pixel"]) {
            await avatar.locator("#styleBtns").getByRole("button", { name: style, exact: true }).click();
            assert.equal(await avatar.locator("#heroAv svg.oakley-pixel").count(), style === "Pixel" ? 1 : 0);
        }
        await avatar.locator("#ink").selectOption("neutral");
        await avatar.locator("#status").check();
        await avatar.getByRole("button", { name: "Run validation with issues" }).click();
        await avatar.locator("#badge").waitFor({ state: "visible", timeout: 5000 });
        await avatar.getByRole("button", { name: "Open Oakley chat, 1 new message" }).click();
        await avatar.locator("#panel").waitFor({ state: "visible" });
        await avatar.getByRole("button", { name: "Close Oakley chat" }).click();
        await avatar.locator("#panel").waitFor({ state: "hidden" });
        await avatar.getByRole("button", { name: "Run clean validation" }).click();
        await avatar.locator("#bubble", { hasText: "All 14 records pass" }).waitFor({ timeout: 5000 });
        await avatar.getByRole("button", { name: "Reset", exact: true }).click();
        await page.setViewportSize({ width: 390, height: 844 });
        const oakleyLayout = await avatar.locator("html").evaluate(async (node) => {
            await new Promise(requestAnimationFrame);
            return { width: node.clientWidth, scroll: node.scrollWidth };
        });
        await page.setViewportSize({ width: 1280, height: 1000 });
        const disclosure = stories.find((story) => story.title === "Containers/Disclosure" && story.name === "Closed");
        await page.goto(`${base}/iframe.html?id=${disclosure.id}&viewMode=story`);
        await page.locator('.story-preview[data-checks="passed"]').waitFor();
        await page.locator(".story-preview summary").focus();
        await page.keyboard.press("Enter");
        assert.equal(await page.locator(".story-preview details").evaluate((node) => node.open), true);
        await page.keyboard.press("Space");
        assert.equal(await page.locator(".story-preview details").evaluate((node) => node.open), false);
        const button = stories.find((story) => story.title === "Controls/Buttons" && story.name === "Primary");
        for (const appearance of themeIds) {
            await page.goto(`${base}/iframe.html?id=${button.id}&viewMode=story&globals=appearance:${appearance}`);
            await page.locator('.story-preview[data-checks="passed"]').waitFor();
            assert.equal(await page.locator(".story-shell").getAttribute("data-theme"), appearance);
            assert.notEqual(await page.locator(".story-shell").evaluate((node) => getComputedStyle(node).backgroundColor), "rgba(0, 0, 0, 0)");
            const report = stories.find((story) => story.title === "Patterns/Validation report" && story.name === "Mixed Severity");
            await page.goto(`${base}/iframe.html?id=${report.id}&viewMode=story&globals=appearance:${appearance}`);
            await page.locator('.story-preview[data-checks="passed"]').waitFor();
            assert.notEqual(await page.locator(".scenario-bar").first().evaluate((node) => getComputedStyle(node).backgroundColor), "rgba(0, 0, 0, 0)");
        }
        await page.goto(`${base}/iframe.html?id=${button.id}&viewMode=story&args=text:Changed;disableControls:true`);
        await page.locator('.story-preview[data-checks="passed"]').waitFor();
        assert.equal(await page.locator(".story-preview button").isDisabled(), true);
        assert.equal(await page.locator(".story-preview button").textContent(), "Changed");
        assert.equal((await page.locator(".story-shell").boundingBox()).x, 0);
        const responsive = stories.filter((entry) => entry.name === "All States" || entry.title.startsWith("Patterns/"));
        for (const story of responsive) {
            await page.setViewportSize({ width: 390, height: 844 });
            await page.goto(`${base}/iframe.html?id=${story.id}&viewMode=story`);
            await page.locator('.story-preview[data-checks="passed"]').waitFor();
            assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, story.id);
        }
        const dialog = stories.find((entry) => entry.title === "Patterns/Details dialog" && entry.name === "Closed");
        await page.goto(`${base}/iframe.html?id=${dialog.id}&viewMode=story`);
        await page.locator('.story-preview[data-checks="passed"]').waitFor();
        const opener = page.getByRole("button", { name: "Open activity details" });
        await opener.click();
        await page.keyboard.press("Tab");
        assert.equal(await page.locator("dialog").evaluate((node) => node.contains(document.activeElement)), true);
        await page.keyboard.press("Shift+Tab");
        assert.equal(await page.locator("dialog").evaluate((node) => node.contains(document.activeElement)), true);
        await page.keyboard.press("Escape");
        await page.locator("dialog").waitFor({ state: "hidden" });
        assert.equal(await opener.evaluate((node) => node === document.activeElement), true);
        const workspace = stories.find((entry) => entry.title === "Patterns/Workspace navigator" && entry.name === "Collapsed Folders");
        await page.goto(`${base}/iframe.html?id=${workspace.id}&viewMode=story`);
        await page.locator('.story-preview[data-checks="passed"]').waitFor();
        const folder = page.locator(".scenario-body details").first();
        await folder.locator(":scope > summary").focus();
        await page.keyboard.press("Enter");
        assert.equal(await folder.evaluate((node) => node.open), true);
        await page.keyboard.press("Space");
        assert.equal(await folder.evaluate((node) => node.open), false);
        await page.setViewportSize({ width: 1440, height: 1000 });
        await page.goto(`${base}/?path=/story/${button.id}`);
        await page.locator("#storybook-preview-iframe").waitFor();
        await page.frameLocator("#storybook-preview-iframe").locator('.story-preview[data-checks="passed"]').waitFor();
        if (process.env.ACORN_STORYBOOK_SCREENSHOT) await page.screenshot({ path: process.env.ACORN_STORYBOOK_SCREENSHOT });
        const docs = Object.values(index.entries).find((entry) => entry.type === "docs" && entry.title === "Controls/Buttons");
        await page.goto(`${base}/?path=/docs/${docs.id}`);
        await page.frameLocator("#storybook-preview-iframe").locator(".sbdocs-content").waitFor();
        const identifiers = await page.frameLocator("#storybook-preview-iframe").locator(".story-shell [id]").evaluateAll((nodes) => nodes.map((node) => node.id));
        assert.equal(new Set(identifiers).size, identifiers.length);
        for (const entry of Object.values(index.entries).filter((entry) => entry.type === "docs" && entry.title.startsWith("Patterns/"))) {
            await page.goto(`${base}/?path=/docs/${entry.id}`);
            await page.frameLocator("#storybook-preview-iframe").locator(".sbdocs-content").waitFor();
            await page.frameLocator("#storybook-preview-iframe").locator(".story-shell").first().waitFor();
            const ids = await page.frameLocator("#storybook-preview-iframe").locator(".story-shell [id]").evaluateAll((nodes) => nodes.map((node) => node.id));
            assert.equal(new Set(ids).size, ids.length, entry.id);
        }
        assert.deepEqual(errors, []);
        assert.deepEqual(failedResources, []);
        assert.equal(oakleyLayout.scroll <= oakleyLayout.width, true, JSON.stringify(oakleyLayout));
        console.log(`Verified ${stories.length} stories at ${prefix || "/"}, ${responsive.length} mobile examples, dialog keyboard focus, ${themeIds.length} catalog themes, Oakley playground controls and six themes, and documentation.`);
    } finally {
        await browser?.close();
        await new Promise((resolve) => server.close(resolve));
    }
});

test("every story family resolves to one schema 1.0.0 component or pattern recipe", () => {
    const recipes = [...catalog.components, ...catalog.patterns];
    const entryIds = new Set(Object.keys(index.entries));
    for (const { id, recipe } of recipes) assert.ok(entryIds.has(recipe.story), `${id}: ${recipe.story}`);
    const families = new Set(Object.values(index.entries).map((entry) => entry.id.split("--")[0]));
    const covered = new Set(recipes.map(({ recipe }) => recipe.story.split("--")[0]));
    const orphans = [...families].filter((family) => !covered.has(family) && family !== "agent-oakley-playground");
    assert.deepEqual(orphans, []);
});

test("every catalog family has individual state stories and an overview", async () => {
    assert.equal(stories.filter((story) => story.name === "All States").length, catalog.components.length);
    assert.ok(stories.length >= 130);
    assert.equal(Object.values(index.entries).filter((entry) => entry.type === "docs").length, new Set(stories.map((story) => story.title)).size);
    assert.equal(new Set(stories.filter((story) => story.title.startsWith("Patterns/")).map((story) => story.title)).size, 7);
    const markup = await readFile(new URL("../index.html", import.meta.url), "utf8");
    for (const component of catalog.components) {
        const family = stories.filter((story) => story.importPath.endsWith(`/${component.id}.stories.js`));
        assert.ok(family.length >= 3, component.id);
        const source = await readFile(new URL(`./stories/${component.id}.stories.js`, import.meta.url), "utf8");
        const section = markup.split(`<section class="specimen" id="${component.id}">`)[1].split("</section>")[0];
        for (const [, id] of section.matchAll(/<div class="catalog-item" id="([^"]+)"/g)) assert.ok(source.includes(`specimen: "${id}"`), id);
    }
});
