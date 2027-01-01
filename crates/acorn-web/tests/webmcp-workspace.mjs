import assert from "node:assert/strict";
import { readFile, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium } from "playwright";

const root = resolve(process.argv[2] ?? "target/dx/acorn-web/release/web/public");
const prefix = (process.argv[3] ?? "").replace(/\/$/, "");
const TOOL_NAMES = [
    "acorn_assess_fair_metadata", "acorn_check_readability", "acorn_compare_big_o", "acorn_crosswalk_metadata",
    "acorn_diff_content", "acorn_discover_persistent_identifiers", "acorn_export_schema", "acorn_format_metadata", "acorn_inspect_persistent_identifier",
    "acorn_parse_acre_metadata", "acorn_validate_metadata_standard", "acorn_validate_research_activity",
    "acorn_validate_workspace_settings",
];
// The page that each tool opens from the WebMCP page: its address, its heading and the Review tab it selects. No page shows a schema.
const TOOL_PAGES = [
    ["/review#fair", "Review", "FAIR assessment"], ["/review#readability", "Review", "Readability"], ["/big-o", "Code"], ["/crosswalk", "Convert"],
    ["/diff", "Compare"], ["/discover", "Discover identifiers"], null, ["/format", "Format metadata"], ["/inspect", "Inspect identifier"],
    ["/review#metadata-standard", "Review", "Metadata"], ["/review#metadata-standard", "Review", "Metadata"], ["/review#metadata-standard", "Review", "Metadata"],
    ["/settings", "Settings"],
];
const activity = await readFile(new URL("../assets/examples/publications.json", import.meta.url), "utf8");
const withoutNulls = (value) => JSON.parse(JSON.stringify(value, (_key, item) => item === null ? undefined : item));
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
    try {
        const requested = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
        assert.ok(requested.startsWith(`${prefix}/`), `${requested} is outside the ${prefix}/ base path`);
        const path = resolve(root, `.${requested.slice(prefix.length)}`);
        assert.ok(path === root || path.startsWith(`${root}${sep}`));
        const file = await stat(path).then((info) => info.isDirectory() ? resolve(path, "index.html") : path).catch(() => path);
        const bytes = await readFile(file).catch(() => null);
        response.writeHead(bytes ? 200 : 404, { "Content-Type": bytes ? types[extname(file)] ?? "application/octet-stream" : "text/html" });
        response.end(bytes ?? await readFile(resolve(root, "index.html")));
    } catch {
        if (!response.headersSent) response.writeHead(404);
        response.end();
    }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const origin = `http://127.0.0.1:${server.address().port}${prefix}`;
const browser = await chromium.launch();
try {
    const failures = [];
    const supported = await browser.newContext();
    await supported.addInitScript(() => {
        window.__acornTools = new Map();
        Object.defineProperty(document, "modelContext", { configurable: true, value: {
            async registerTool(tool, { signal }) {
                window.__acornTools.set(tool.name, tool);
                signal.addEventListener("abort", () => window.__acornTools.delete(tool.name), { once: true });
            },
        } });
    });
    const page = await supported.newPage();
    page.on("pageerror", (error) => failures.push(error.message));
    page.on("request", (request) => { if (/^https?:/.test(request.url()) && !request.url().startsWith(`${origin}/`)) failures.push(`External request: ${request.url()}`); });
    await page.goto(`${origin}/settings`);
    await page.waitForFunction(() => document.getElementById("webmcp-status")?.textContent === "WebMCP ✔ installed" && window.__acornTools?.size >= 13);
    const names = await page.evaluate(() => [...window.__acornTools.keys()]);
    assert.deepEqual(names, TOOL_NAMES);
    assert.equal(await page.evaluate(() => [...window.__acornTools.values()].every((tool) => tool.inputSchema?.additionalProperties === false && tool.annotations?.readOnlyHint === true && tool.annotations?.consequentialHint === false)), true);
    await page.locator('nav a[title="Home"]').click();
    await page.getByRole("heading", { name: "Research Intelligence", exact: true }).waitFor();
    await page.locator('nav a[title="Settings"]').click();
    await page.waitForFunction(() => document.getElementById("webmcp-status")?.textContent === "WebMCP ✔ installed");
    assert.equal(await page.evaluate(() => window.__acornTools.size), TOOL_NAMES.length);
    // The sidebar lists WebMCP right before Skills, and the page links every tool to the page that does the same job.
    const labels = await page.locator("#workspace-navigation nav .nav-label").allTextContents();
    assert.equal(labels.indexOf("WebMCP"), labels.indexOf("Skills") - 1, labels.join(", "));
    await page.locator('nav a[title="WebMCP"]').click();
    await page.getByRole("heading", { name: "WebMCP", exact: true }).waitFor();
    await page.locator("#webmcp-availability.status:not(.invalid)", { hasText: "This browser supports WebMCP." }).waitFor();
    assert.deepEqual(await page.locator(".webmcp-tool-name").allTextContents(), TOOL_NAMES);
    assert.deepEqual(await page.locator(".webmcp-tool > a").evaluateAll((links) => links.map((link) => link.getAttribute("href"))), TOOL_PAGES.filter(Boolean).map(([address]) => `${prefix}${address}`));
    // Two columns only while both have room; the sidebar takes part of the window.
    const columns = () => page.locator(".webmcp-tools").evaluate((grid) => getComputedStyle(grid).gridTemplateColumns.split(" ").length);
    const viewport = page.viewportSize();
    for (const [width, expected] of [[1280, 2], [1000, 1], [800, 1]]) {
        await page.setViewportSize({ width, height: viewport.height });
        assert.equal(await columns(), expected, `Cards at ${width}px`);
    }
    await page.setViewportSize(viewport);
    // An input names its fields while closed, and says more about each once open.
    const input = page.locator(".webmcp-tool").nth(1).locator(".webmcp-input");
    assert.deepEqual(await input.locator(".webmcp-input-preview code").allTextContents(), ["metric", "text"]);
    // Opening it moves only the cards below it in its own column.
    const tops = () => page.locator(".card-column").evaluateAll((columns) => columns.map((column) => [...column.children].map((card) => card.getBoundingClientRect().top)));
    const before = await tops();
    assert.deepEqual(before.map((column) => column.length), [Math.ceil(TOOL_NAMES.length / 2), Math.floor(TOOL_NAMES.length / 2)]);
    await input.locator("summary").click();
    await input.getByRole("list", { name: "Allowed values of metric" }).waitFor();
    await page.waitForFunction((top) => document.querySelector(".card-column").children[2].getBoundingClientRect().top > top, before[0][2]);
    const after = await tops();
    assert.deepEqual([after[0].slice(0, 2), after[1]], [before[0].slice(0, 2), before[1]], "The other column and the cards above stay in place");
    assert.deepEqual(await input.locator(".webmcp-field-need").allTextContents(), ["Required", "Required"]);
    assert.equal(await input.locator(".webmcp-input-preview").isVisible(), false);
    for (const [index, opened] of TOOL_PAGES.entries()) {
        if (!opened) continue;
        const [address, heading, tab] = opened;
        await page.locator(".webmcp-tool").nth(index).getByRole("link").click();
        await page.getByRole("heading", { name: heading, exact: true, level: 1 }).waitFor();
        if (tab) await page.getByRole("tab", { name: tab, exact: true, selected: true }).waitFor();
        await page.locator('nav a[title="WebMCP"]').click();
        await page.locator(".webmcp-tool").nth(TOOL_NAMES.length - 1).waitFor();
        assert.equal(new URL(page.url()).pathname, `${prefix}/webmcp`, `Back on the WebMCP page after ${address}`);
    }
    await page.locator('nav a[title="Settings"]').click();
    const specs = [
        [names[0], { json: activity, standard: "research-activity-data" }, "fair", { input: activity }, ["findings", "profile"]],
        [names[1], { metric: "fkgl", text: "The team published clear research results." }, "readability", { input: "The team published clear research results.", metric: "fkgl" }, ["checks", "summary"]],
        [names[2], { left: "O(n)", right: "O(n^2)" }, "big-o", { input: "O(n)", after: "O(n^2)" }, ["dominance", "left", "right"]],
        [names[3], { content: activity, format: "json", source: "research-activity-data", target: "datacite" }, "crosswalk", { input: activity, target: "datacite" }, ["content", "warnings"]],
        [names[4], { before: "before\n", after: "after\n", mode: "unified" }, "diff", { input: "before\n", after: "after\n" }, ["changed", "diff"]],
        [names[5], { text: "doi:10.1000/182" }, "discover", { input: "doi:10.1000/182" }, ["count", "identifiers"]],
        [names[7], { content: activity, format: "json", standard: "research-activity-data" }, "format", { input: activity }, ["content", "changed"]],
        [names[8], { value: "https://doi.org/10.1000/182" }, "inspect", { input: "https://doi.org/10.1000/182" }, ["status", "kind", "normalized"]],
        [names[10], { content: activity, format: "json", standard: "research-activity-data" }, "metadata-standard", { input: activity }, ["valid"]],
        [names[11], { json: activity, fuzzy: "off" }, "research-activity", { input: activity }, ["valid"]],
    ];
    const baseRequest = {
        input: "", after: "", standard: "research-activity-data", format: "json", target: "datacite", metric: "fres",
        threshold: "", activityMetric: "fkgl", activityMax: "", mode: "unified", kind: "", fuzzy: "off",
        skip: [], contact: "", localIdentifier: "", assumptions: "{}",
    };
    // Each tool's input and simulated-context result, which the native run below must reproduce.
    const calls = [];
    for (const [name, input, slug, request, fields] of specs) {
        const outputs = await page.evaluate(async ({ name, input, slug, request, baseRequest }) => {
            const adapter = await window.__acornTools.get(name).execute(input);
            const worker = await window.acornOperations.run(JSON.stringify([slug, { ...baseRequest, ...request }]));
            return { adapter, manual: worker.reply ? JSON.parse(worker.reply) : worker };
        }, { name, input, slug, request, baseRequest });
        assert.equal(outputs.adapter.ok, true, `${name}: ${JSON.stringify(outputs.adapter)}`);
        assert.ok(outputs.manual.ok, `${slug}: ${JSON.stringify(outputs.manual)}`);
        for (const field of fields) assert.deepEqual(withoutNulls(outputs.adapter.result[field]), withoutNulls(outputs.manual.ok[field]), `${name}.${field}`);
        calls.push({ name, input, expected: outputs.adapter });
    }
    const acre = { content: "{\"schemaVersion\":\"2.0.0\"}", format: "json" };
    const parsed = await page.evaluate(async (input) => window.__acornTools.get("acorn_parse_acre_metadata").execute(input), acre);
    assert.equal(parsed.ok, true, JSON.stringify(parsed));
    assert.equal(parsed.result.valid, true);
    assert.equal(parsed.result.schemaVersion, "2.0.0");
    assert.equal(typeof parsed.result.configuration, "string");
    calls.push({ name: "acorn_parse_acre_metadata", input: acre, expected: parsed });
    const settings = { json: JSON.stringify({ format: "acorn.settings", version: 1, appearance: { later: 1, theme: "unknown" }, state: { "sidebar.closed": true } }) };
    const reviewed = await page.evaluate(async (input) => window.__acornTools.get("acorn_validate_workspace_settings").execute(input), settings);
    assert.equal(reviewed.result?.valid, false, JSON.stringify(reviewed));
    assert.deepEqual(reviewed.result.diagnostics.map(({ path, severity }) => [path, severity]), [["appearance.theme", "error"], ["appearance.later", "warning"]]);
    calls.push({ name: "acorn_validate_workspace_settings", input: settings, expected: reviewed });
    const described = { schema: "browser-storage" };
    const schema = await page.evaluate(async (input) => window.__acornTools.get("acorn_export_schema").execute(input), described);
    assert.equal(schema.ok, true, JSON.stringify(schema).slice(0, 400));
    assert.ok("acorn.v1.appearance.theme" in JSON.parse(schema.result.content).properties, "The schema names the keys of browser storage");
    calls.push({ name: "acorn_export_schema", input: described, expected: schema });
    const policy = await page.evaluate(async () => {
        const tool = window.__acornTools.get("acorn_check_readability");
        const input = { metric: "fkgl", text: "The team published clear research results." };
        const first = tool.execute(input);
        const busy = await tool.execute(input);
        const completed = await first;
        const controller = new AbortController();
        controller.abort();
        const cancelled = await tool.execute(input, { signal: controller.signal });
        const oversized = await tool.execute({ metric: "fkgl", text: "x".repeat(16385) });
        const malformed = await tool.execute({ metric: "invalid", text: "Text." });
        return { busy, cancelled, completed, malformed, oversized };
    });
    assert.equal(policy.completed.ok, true);
    assert.equal(policy.busy.error.code, "busy");
    assert.equal(policy.cancelled.error.code, "cancelled");
    assert.equal(policy.oversized.error.code, "input_too_large");
    assert.equal(policy.malformed.error.code, "invalid_arguments");
    await page.evaluate(() => window.dispatchEvent(new PageTransitionEvent("pagehide", { persisted: false })));
    assert.equal(await page.evaluate(() => window.__acornTools.size), 0);
    await supported.close();

    const unsupported = await browser.newPage();
    unsupported.on("pageerror", (error) => failures.push(error.message));
    await unsupported.goto(`${origin}/settings`);
    await unsupported.waitForFunction(() => document.getElementById("webmcp-status")?.textContent === "WebMCP ❌ unsupported");
    await unsupported.goto(`${origin}/webmcp`);
    await unsupported.locator("#webmcp-availability.invalid", { hasText: "This browser does not support WebMCP" }).waitFor();
    assert.equal(await unsupported.locator(".webmcp-tool").count(), TOOL_NAMES.length);
    await unsupported.goto(`${origin}/review`);
    await unsupported.getByRole("button", { name: "Use example", exact: true }).click();
    await unsupported.getByRole("button", { name: "Validate", exact: true }).click();
    await unsupported.locator(".results .status").first().waitFor();
    await unsupported.close();

    const rejected = await browser.newContext();
    await rejected.addInitScript(() => {
        window.__acornTools = new Map();
        Object.defineProperty(document, "modelContext", { configurable: true, value: {
            async registerTool(tool, { signal }) {
                if (tool.name === "acorn_diff_content") throw Error("registration rejected");
                window.__acornTools.set(tool.name, tool);
                signal.addEventListener("abort", () => window.__acornTools.delete(tool.name), { once: true });
            },
        } });
    });
    const rejectedPage = await rejected.newPage();
    rejectedPage.on("pageerror", (error) => failures.push(error.message));
    await rejectedPage.goto(`${origin}/settings`);
    await rejectedPage.waitForFunction(() => document.getElementById("webmcp-status")?.textContent === "WebMCP ❌ failed (manual tools available)");
    assert.equal(await rejectedPage.evaluate(() => window.__acornTools.size), 0);
    await rejectedPage.locator('nav a[title="WebMCP"]').click();
    await rejectedPage.locator("#webmcp-availability.invalid", { hasText: "This browser could not add the tools" }).waitFor();
    assert.equal(await rejectedPage.locator(".webmcp-tool").count(), TOOL_NAMES.length);
    await rejectedPage.goto(`${origin}/review`);
    await rejectedPage.getByRole("button", { name: "Use example", exact: true }).click();
    await rejectedPage.getByRole("button", { name: "Validate", exact: true }).click();
    await rejectedPage.locator(".results .status").first().waitFor();
    await rejected.close();

    // The browser's own implementation, which Chromium leaves off unless asked for it.
    const nativeBrowser = await chromium.launch({ args: ["--enable-features=WebMCP"] });
    try {
        const native = await nativeBrowser.newPage();
        native.on("pageerror", (error) => failures.push(error.message));
        native.on("request", (request) => { if (/^https?:/.test(request.url()) && !request.url().startsWith(`${origin}/`)) failures.push(`External request: ${request.url()}`); });
        await native.goto(`${origin}/settings`);
        assert.equal(await native.evaluate(() => typeof document.modelContext?.executeTool), "function", `Chromium ${nativeBrowser.version()} has no native WebMCP support`);
        await native.waitForFunction(() => document.getElementById("webmcp-status")?.textContent === "WebMCP ✔ installed");
        const registered = () => native.evaluate(async () => (await document.modelContext.getTools()).map((tool) => tool.name).sort());
        assert.deepEqual(await registered(), TOOL_NAMES);
        assert.deepEqual(calls.map((call) => call.name).sort(), TOOL_NAMES, "Every registered tool needs a native call");
        for (const { name, input, expected } of calls) {
            const output = await native.evaluate(async ({ name, input }) => {
                const tool = (await document.modelContext.getTools()).find((candidate) => candidate.name === name);
                return JSON.parse(await document.modelContext.executeTool(tool, input));
            }, { name, input });
            assert.equal(output.ok, true, `native ${name}: ${JSON.stringify(output)}`);
            assert.deepEqual(withoutNulls(output), withoutNulls(expected), `native ${name} differs from the simulated context`);
        }
        await native.evaluate(() => window.dispatchEvent(new PageTransitionEvent("pagehide", { persisted: false })));
        assert.deepEqual(await registered(), []);
    } finally {
        await nativeBrowser.close();
    }
    assert.deepEqual(failures, []);
    console.log(`WebMCP workspace smoke passed in Chromium ${browser.version()}: ${TOOL_NAMES.length} registered schemas and worker parity, route remount without duplicate registration, busy/cancel/bounds, partial-failure cleanup, unsupported manual route, final disposal, and native calls to all ${TOOL_NAMES.length} tools with matching results at ${prefix || ""}/.`);
} finally {
    await browser.close();
    await new Promise((closed) => server.close(closed));
}
