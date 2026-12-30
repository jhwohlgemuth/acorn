// Abbreviation checks for the browser smokes: ACORN and ASPECT say what they stand for wherever the interface shows them.
import assert from "node:assert/strict";

const meanings = {
    ACORN: "Accessible Content Optimization for Research Needs",
    ASPECT: "A Scientific Paradigm for the Efficient Classification of Technology",
};
/** Check every project name in the text of the page as it stands, and return how many there are. Code and drawings are left out. */
export async function checkAbbreviations(page, place) {
    const found = await page.evaluate((meanings) => {
        const names = [];
        const walker = document.createTreeWalker(document.querySelector(".workspace"), NodeFilter.SHOW_TEXT);
        while (walker.nextNode()) {
            const text = walker.currentNode;
            const parent = text.parentElement;
            if (parent.closest("code, pre, textarea, option, svg, script, style")) continue;
            for (const [name] of text.data.matchAll(/(?<![\p{L}\p{N}_])(?:ACORN|ASPECT)(?![\p{L}\p{N}_])/gu)) {
                names.push({ marked: parent.closest("abbr")?.title === meanings[name], text: parent.parentElement.textContent.trim().slice(0, 90) });
            }
        }
        return names;
    }, meanings);
    const spread = await page.locator(".workspace abbr").evaluateAll((all) => all.filter(({ parentElement }) => [...parentElement.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && node.data.trim()) && /flex|grid/.test(getComputedStyle(parentElement).display)).map(({ parentElement }) => parentElement.textContent.trim()));
    assert.deepEqual(spread, [], `Text around a name on ${place} keeps its normal spaces`);
    assert.deepEqual(found.filter(({ marked }) => !marked).map(({ text }) => text), [], `Every project name on ${place} says what it stands for`);
    return found.length;
}
/** Check the banner that the theme shows on Home. */
export async function checkBannerAbbreviation(page) {
    const banners = await page.locator(".home-banner > *").evaluateAll((all) => all.filter((banner) => banner.checkVisibility()).map((banner) => ({ tag: banner.localName, title: banner.title, inner: banner.querySelectorAll("svg > title").length, name: banner.querySelector("svg").getAttribute("aria-label") })));
    assert.deepEqual(banners, [{ tag: "abbr", title: meanings.ACORN, inner: 0, name: "ACORN" }], "One banner shows, with the full name as its only tooltip");
}
/** Check the pages that show project names, then a project's details. `address` is the workspace's Home. */
export async function checkEveryAbbreviation(page, address) {
    await page.goto(address);
    await page.locator(".home-banner").waitFor();
    for (const theme of ["dark", "grid"]) {
        await page.evaluate((name) => { document.querySelector(".workspace").dataset.theme = name; document.querySelector(".workspace").dataset.colorScheme = window.acornThemes.find((theme) => theme.id === name).colorScheme; document.documentElement.dataset.theme = name; document.documentElement.dataset.colorScheme = window.acornThemes.find((theme) => theme.id === name).colorScheme; }, theme);
        await checkBannerAbbreviation(page);
    }
    for (const route of ["crosswalk", "install", "webmcp", "skills", "settings", "about", "host", "bot", "export"]) {
        await page.goto(`${address}${route}`);
        await page.locator("main h1").first().waitFor();
        if (route === "webmcp") await page.locator(".webmcp-tool").first().waitFor();
        if (route === "skills") await page.locator(".skill-match-status").first().waitFor({ state: "attached" });
        await page.locator("main").evaluate((main) => main.querySelectorAll("details").forEach((section) => { section.open = true; }));
        assert.ok(await checkAbbreviations(page, route) > 0, `The app's name shows on ${route}`);
    }
    await page.goto(address);
    await page.locator("#tour-start").click();
    const step = page.locator(".driver-popover-title");
    for (let title = await step.innerText(); title !== "Your data stays private"; title = await step.innerText()) {
        await page.locator(".driver-popover-next-btn").click();
        await page.waitForFunction((before) => document.querySelector(".driver-popover-title")?.innerText !== before, title);
    }
    assert.equal(await page.locator(".driver-popover-description abbr").getAttribute("title"), meanings.ACORN, "The tour says what the name stands for");
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.locator(".catalog-activity-row").first().click();
    await page.locator(".details-aspect abbr", { hasText: "ASPECT" }).waitFor();
    await checkAbbreviations(page, "a project's details");
    assert.equal(await page.locator(".details-drawer").getByRole("heading", { name: "ASPECT profile", exact: true }).count(), 1, "A heading keeps its short name");
}
