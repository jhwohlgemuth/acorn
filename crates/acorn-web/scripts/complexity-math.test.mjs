import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { chromium } from "playwright";

test("Big-O results render as MathML and retain their source notation", async () => {
    const browser = await chromium.launch();
    try {
        const page = await browser.newPage();
        await page.setContent("<!doctype html><body></body>");
        const katex = await readFile(new URL("../../acorn-export/assets/vendor/revealjs/katex.js", import.meta.url), "base64");
        const loader = await readFile(new URL("../assets/complexity-math.js", import.meta.url), "base64");
        await page.evaluate(({ katex, loader }) => {
            const script = document.createElement("script");
            script.dataset.katex = `data:text/javascript;base64,${katex}`;
            script.src = `data:text/javascript;base64,${loader}`;
            document.head.append(script);
        }, { katex, loader });
        assert.equal(await page.evaluate(() => typeof window.katex), "undefined");
        await page.locator("body").evaluate((body) => {
            const expression = document.createElement("span");
            expression.className = "complexity-math";
            expression.dataset.latex = "\\mathcal{O}\\left(n^{2}\\right)";
            expression.dataset.notation = "O(n^2)";
            expression.textContent = expression.dataset.notation;
            body.append(expression);
        });
        await page.locator(".complexity-math math").first().waitFor({ state: "attached" });
        assert.equal(await page.evaluate(() => typeof window.katex?.render), "function");
        assert.equal(await page.locator(".complexity-math").first().getAttribute("data-rendered"), "\\mathcal{O}\\left(n^{2}\\right)");
        assert.match(await page.locator(".complexity-math").first().innerHTML(), /<math/);
        assert.equal(await page.locator(".complexity-math math msup").count(), 1);
        assert.ok((await page.locator(".complexity-math math").first().boundingBox()).width > 0);
        assert.equal(await page.locator(".complexity-math").getAttribute("data-notation"), "O(n^2)");
        await page.locator("body").evaluate((body) => {
            const next = document.createElement("span");
            next.className = "complexity-math";
            next.dataset.latex = "\\mathcal{O}\\left(\\log\\left(n\\right)\\right)";
            next.dataset.notation = "O(log(n))";
            next.textContent = next.dataset.notation;
            body.append(next);
        });
        await page.locator(".complexity-math math").nth(1).waitFor({ state: "attached" });
        assert.equal(await page.locator(".complexity-math math").count(), 2);
    } finally {
        await browser.close();
    }
});
