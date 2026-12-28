// Identifier checks for the browser smokes: Portfolio's Discover results, and the lookup on the Inspect page.
import assert from "node:assert/strict";

const landing = "https://publisher.example/articles/4375";
const json = (status, body) => ({ status, headers: { "Access-Control-Allow-Origin": "*" }, json: body });
/** Answers that doi.org and CiteAs give, so the checks never reach the real services. */
async function answerFor(page, asked, held) {
    await page.route((url) => url.protocol.startsWith("http") && url.hostname !== "127.0.0.1", async (route) => {
        const request = route.request();
        const address = decodeURIComponent(request.url());
        asked.push({ address, referrer: request.headers().referer });
        if (address.startsWith("https://doi.org/api/handles/")) {
            await held.promise;
            const known = address.includes("10.7717/");
            await route.fulfill(known ? json(200, { values: [{ type: "URL", data: { value: landing } }] }) : json(404, { responseCode: 100 }));
        } else if (address === "https://api.citeas.org/product/10.7717/peerj.4375") {
            const citation = (style, text) => ({ style_shortname: style, citation: text });
            await route.fulfill(json(200, { metadata: { title: "The state of OA" }, citations: [citation("apa", "Piwowar, H. (2018). The state of OA. <i>PeerJ</i>, 6."), citation("vancouver", "1. Piwowar H. The state of OA. PeerJ; 2018.")] }));
        } else if (address === "https://api.citeas.org/product/https://arxiv.org/abs/2301.00001") {
            await route.fulfill(json(200, { metadata: { title: "" }, citations: [{ style_shortname: "apa", citation: "(n.d.). Retrieved from arXiv" }] }));
        } else {
            await route.abort();
        }
    });
}
/** Check Discover on a page that shows the sample portfolio. */
export async function checkBatchDiscovery(page) {
    await page.locator(".batch-actions").getByRole("button", { name: "Discover", exact: true }).click();
    const results = page.locator(".batch-discovered");
    await results.waitFor();
    const files = results.locator(".batch-file");
    const total = Number((await page.locator(".batch-actions > p.status").innerText()).match(/^Found (\d+) persistent identifiers/)[1]);
    assert.equal(await results.locator(".identifier-row").count(), total, "Every identifier has a row");
    assert.equal((await results.locator("summary .section-card-meta").innerText()).trim(), String(total));
    assert.equal(await results.evaluate((details) => details.open), true, "Results open without another click");
    const activity = files.filter({ has: page.locator(".batch-file-path") }).first();
    assert.notEqual((await activity.locator("h3").textContent()).trim(), (await activity.locator(".batch-file-path").textContent()).trim(), "An activity goes by its title, with its path below");
    const kinds = await activity.locator(".pid-badge").allTextContents();
    assert.deepEqual(kinds, [...kinds].sort(), "Identifiers of one type are together");
    const starts = await activity.locator(".identifier-row > code").evaluateAll((codes) => [...new Set(codes.map((code) => Math.round(code.getBoundingClientRect().x)))]);
    assert.equal(starts.length, 1, "Identifiers line up in one column");
    const edges = await results.evaluate((section) => [section, section.querySelector(".batch-file")].map((part) => { const { left, right, bottom } = part.getBoundingClientRect(); return { left, right, bottom, border: getComputedStyle(part).borderLeftWidth }; }));
    assert.ok(edges[0].border !== "0px" && edges[1].left - edges[0].left >= 8 && edges[0].right - edges[1].right >= 8, `Files sit inside the Discovered identifiers section: ${JSON.stringify(edges)}`);
    for (const width of [390, 1280]) {
        await page.setViewportSize({ width, height: 800 });
        await page.waitForFunction((narrow) => (getComputedStyle(document.querySelector("main")).marginLeft === "0px") === narrow, width === 390);
        const outside = await results.evaluate((panel) => [...panel.querySelectorAll(".batch-file, .identifier-row > *")].filter((part) => part.getBoundingClientRect().right > panel.getBoundingClientRect().right + 1).length);
        assert.equal(outside, 0, `Discover results fit a ${width}px window`);
    }
    const row = activity.locator(".identifier-row").first();
    const value = (await row.locator("code").textContent()).trim();
    await page.evaluate(() => { window.acornCopy = (text) => { window.copiedIdentifier = text; }; });
    await row.getByRole("button", { name: "Copy identifier", exact: true }).click();
    await page.waitForFunction((expected) => window.copiedIdentifier === expected, value);
    await row.getByRole("button", { name: "Inspect identifier", exact: true }).click();
    await page.getByRole("heading", { name: "Inspect identifier", exact: true }).waitFor();
    assert.equal(await page.locator("#content").inputValue(), value, "Inspect opens with the identifier from the row");
}
/** Check what the Inspect page says about identifiers of several types. Requests are answered by the check. */
export async function checkIdentifierLookup(page) {
    const asked = [];
    const held = Promise.withResolvers();
    await answerFor(page, asked, held);
    const results = page.locator(".results");
    const inspect = async (value) => {
        await page.locator("#content-editor").fill(value);
        await page.getByRole("button", { name: "Inspect identifier", exact: true }).click();
        await results.locator(".identifier-value code").filter({ hasText: value.replace(/^\w+:/, "") }).waitFor();
    };
    const links = () => results.locator(".identifier-links a").evaluateAll((all) => all.map((link) => link.href));
    await inspect("doi:10.7717/peerj.4375");
    assert.deepEqual(await links(), ["https://doi.org/10.7717/peerj.4375"], "The resolver link needs no lookup");
    assert.match(await results.innerText(), /Sends only this identifier to doi\.org and CiteAs\./);
    assert.deepEqual(asked, [], "Inspecting asks no service");
    const lookUp = results.locator(".identifier-lookup button");
    await lookUp.click();
    await page.waitForFunction(() => document.querySelector(".identifier-lookup button")?.getAttribute("aria-busy") === "true");
    await page.keyboard.press("Enter");
    // The answer for one identifier must not be shown for the next.
    await inspect("doi:10.7717/peerj.9999");
    held.resolve();
    const citation = results.locator(".identifier-citation");
    await page.waitForTimeout(300);
    assert.equal(await citation.count(), 0);
    assert.equal(asked.filter(({ address }) => address.startsWith("https://doi.org/api/handles/10.7717/peerj.4375")).length, 1, "Pressing the button again while it waits asks nothing more");
    assert.deepEqual(await links(), ["https://doi.org/10.7717/peerj.9999"]);
    await inspect("doi:10.7717/peerj.4375");
    await lookUp.click();
    await citation.waitFor();
    assert.deepEqual(await links(), ["https://doi.org/10.7717/peerj.4375", landing]);
    assert.equal((await citation.locator(".code-block code").innerText()).trim(), "Piwowar, H. (2018). The state of OA. PeerJ, 6.");
    assert.match(await results.innerText(), /resolver confirms that this identifier is registered/);
    assert.equal(await lookUp.evaluate((button) => button === document.activeElement), true, "The button keeps focus when the citation appears above it");
    assert.equal((await lookUp.innerText()).trim(), "Look up again");
    const sizes = await results.evaluate((panel) => [".identifier-value code", ".identifier-citation h3", ".identifier-links a", ".identifier-lookup button"].map((part) => parseFloat(getComputedStyle(panel.querySelector(part)).fontSize)));
    assert.deepEqual(sizes, [...sizes].sort((left, right) => right - left), `The identifier leads, then the citation, links and button: ${sizes}`);
    const corner = await citation.locator(".code-block").evaluate((block) => { const outer = block.getBoundingClientRect(); const copy = block.querySelector("button").getBoundingClientRect(); const text = block.querySelector("code").getBoundingClientRect(); return { top: copy.top - outer.top, right: outer.right - copy.right, clear: copy.left - text.right }; });
    assert.ok(corner.top <= 12 && corner.right <= 12 && corner.clear >= 0, `Copy sits in the block's top right corner, clear of the text: ${JSON.stringify(corner)}`);
    const gap = await results.evaluate((panel) => panel.querySelector(".identifier-card").getBoundingClientRect().right - panel.querySelector(".result-actions > :last-child").getBoundingClientRect().right);
    assert.ok(Math.abs(gap) < 1, `The result buttons end at the card's right edge: ${gap}px`);
    const viewport = page.viewportSize();
    for (const width of [390, viewport.width]) {
        await page.setViewportSize({ width, height: viewport.height });
        await page.waitForFunction((narrow) => (getComputedStyle(document.querySelector("main")).marginLeft === "0px") === narrow, width === 390);
        const outside = await results.evaluate((panel) => [...panel.querySelectorAll(".identifier-card *, .identifier-citation .code-block, .identifier-lookup *")].filter((part) => part.getBoundingClientRect().right > panel.getBoundingClientRect().right).length);
        assert.equal(outside, 0, `Inspect results fit a ${width}px window`);
    }
    await citation.getByRole("button", { name: "Vancouver", exact: true }).click();
    await citation.locator(".code-block code").filter({ hasText: "1. Piwowar H." }).waitFor();
    await page.evaluate(() => { window.acornCopy = (text) => { window.copiedCitation = text; }; });
    await citation.getByRole("button", { name: "Copy citation", exact: true }).click();
    await page.waitForFunction(() => window.copiedCitation === "1. Piwowar H. The state of OA. PeerJ; 2018.");
    asked.length = 0;
    await inspect("doi:10.1234/unregistered");
    assert.equal(await citation.count(), 0, "A citation goes away with its identifier");
    await lookUp.click();
    await results.getByText("Not registered: the resolver has no web address for this identifier.").waitFor();
    assert.deepEqual(asked, [{ address: "https://doi.org/api/handles/10.1234/unregistered?type=URL", referrer: undefined }], "CiteAs is not asked about an unregistered DOI");
    assert.match(await results.innerText(), /does not establish that the identifier exists or resolves/);
    await inspect("arXiv:2301.00001");
    await lookUp.click();
    await results.getByText("CiteAs has no citation for this identifier.").waitFor();
    await inspect("https://ror.org/01qz5mb56");
    assert.deepEqual(await links(), ["https://ror.org/01qz5mb56"]);
    assert.equal(await lookUp.count(), 0, "No lookup is offered where no service would add to the link");
    await results.getByText("CiteAs has citations for DOIs and arXiv identifiers only.").waitFor();
}
