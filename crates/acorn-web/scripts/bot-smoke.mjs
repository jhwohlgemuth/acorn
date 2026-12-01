import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium, webkit } from "playwright";

const root = resolve(process.argv[2] || "target/dx/acorn-web/release/web/public");
const engine = process.argv[3] || "chromium";
assert.ok(["chromium", "webkit"].includes(engine));
const token = "private-network-fixture-token-0123456789";
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm" };
const requests = [];
const streams = new Set();
let mode = "ready";
let polls = 2;
let browserOrigin;
const bot = createServer((request, response) => {
    requests.push({ method: request.method, path: request.url, headers: request.headers });
    if (mode !== "cors-denied") {
        response.setHeader("Access-Control-Allow-Origin", browserOrigin);
        response.setHeader("Access-Control-Allow-Headers", "Authorization");
        response.setHeader("Access-Control-Allow-Methods", "GET");
    }
    if (request.method === "OPTIONS") response.writeHead(204).end();
    else if (mode === "unauthorized") response.writeHead(401).end(token);
    else if (request.url !== "/events" || request.headers.authorization !== `Bearer ${token}`) response.writeHead(403).end();
    else {
        response.writeHead(200, { "Content-Type": "text/event-stream", "Cache-Control": "no-store" });
        response.write(`event: state\ndata: ${JSON.stringify({ after: "2026-11-30T00:00:00Z", poll_count: polls, processed_count: 3, last_error: token, webhook: { ready: true, accepting: true, active_claims: 1 }, private: token })}\n\n`);
        streams.add(response);
        response.on("close", () => streams.delete(response));
    }
});
const web = createServer(async (request, response) => {
    const path = resolve(root, `.${new URL(request.url, "http://localhost").pathname}`);
    if (path !== root && !path.startsWith(root + sep)) response.writeHead(403).end();
    else {
        const bytes = await readFile(path).catch(() => null);
        response.writeHead(200, { "Content-Type": bytes ? types[extname(path)] || "application/octet-stream" : "text/html" });
        response.end(bytes || await readFile(resolve(root, "index.html")));
    }
});
await Promise.all([bot, web].map(server => new Promise(resolve => server.listen(0, "127.0.0.1", resolve))));
browserOrigin = `http://127.0.0.1:${web.address().port}`;
const botOrigin = `http://127.0.0.1:${bot.address().port}`;
const browser = await ({ chromium, webkit })[engine].launch();
try {
    const page = await browser.newPage();
    page.setDefaultTimeout(15000);
    const unexpected = [];
    page.on("request", request => {
        if (/^https?:/.test(request.url()) && ![browserOrigin, botOrigin].some(origin => request.url().startsWith(origin + "/"))) unexpected.push(request.url());
    });
    await page.addInitScript(() => { window.__TAURI_INTERNALS__ = {}; });
    await page.goto(`${browserOrigin}/bot`);
    await page.getByRole("heading", { name: "Bot status", exact: true }).waitFor();
    await page.evaluate(token => {
        const control = window.acornBot.control;
        window.botRequests = [];
        window.acornBot.control = request => {
            window.botRequests.push(request);
            const supplied = request.kind === "connect" ? {...request, token} : request;
            return control(supplied);
        };
    }, token);
    const panel = page.locator("details.desktop-section").filter({ has: page.getByRole("heading", { name: "Bot status", exact: true }) });
    const connect = panel.getByRole("button", { name: "Connect / reconnect", exact: true });
    const consent = panel.getByRole("group", { name: "Connect to this bot using the selected observation credential", exact: true });
    const credential = panel.getByLabel("Credential profile", { exact: true });
    await panel.getByLabel("Bot origin", { exact: true }).fill(botOrigin);
    await credential.fill("observation");
    assert.equal(requests.length, 0, "No connection before consent");
    assert.equal(await connect.isDisabled(), true);
    const start = async () => {
        await credential.fill("observation");
        await consent.getByRole("button", { name: "ON", exact: true }).click();
        await connect.click();
        assert.equal(await credential.inputValue(), "observation");
        assert.equal(await page.evaluate(() => window.botRequests.filter(request => request.kind === "connect").every(request => request.profile === "observation" && !Object.hasOwn(request, "token"))), true, "The UI passes only a protected credential profile");
    };
    await start();
    await panel.getByRole("status", { name: "" }).filter({ hasText: /^Connected$/ }).waitFor();
    assert.equal(await panel.locator("dt").filter({ hasText: /^Polling cycles$/ }).evaluate(node => node.nextElementSibling.textContent), "2");
    assert.ok(requests.some(request => request.method === "OPTIONS"), "Real browser CORS preflight occurred");
    const first = requests.find(request => request.method === "GET");
    assert.equal(first.path, "/events");
    assert.equal(first.headers.authorization, `Bearer ${token}`);
    assert.equal(first.headers.cookie, undefined);
    assert.equal(first.headers.referer, undefined);
    assert.equal(first.headers.origin, browserOrigin);
    assert.equal((await panel.textContent()).includes(token), false);
    assert.equal(await page.evaluate(secret => JSON.stringify({ local: { ...localStorage }, session: { ...sessionStorage } }).includes(secret), token), false);
    await panel.getByRole("button", { name: "Disconnect", exact: true }).click();
    await panel.getByText("Last received snapshot; this connection is not live.", { exact: true }).waitFor();
    await panel.getByRole("status").filter({ hasText: "Disconnected" }).waitFor();
    polls = 7;
    await start();
    await page.waitForFunction(() => [...document.querySelectorAll("dt")].find(node => node.textContent === "Polling cycles")?.nextElementSibling?.textContent === "7");
    for (const response of streams) response.end();
    await panel.getByRole("status").filter({ hasText: "Stream ended" }).waitFor();
    mode = "unauthorized";
    await start();
    await panel.getByRole("alert").filter({ hasText: "rejected the observation credential" }).waitFor();
    assert.equal((await panel.textContent()).includes(token), false);
    mode = "cors-denied";
    await start();
    await panel.getByRole("alert").filter({ hasText: "browser-origin allowlist" }).waitFor();
    assert.equal((await panel.textContent()).includes(token), false);
    assert.deepEqual(unexpected, []);
    await page.reload();
    assert.equal(await credential.inputValue(), "default");
    assert.equal(await panel.getByLabel("Bot origin", { exact: true }).inputValue(), "");
    console.log(`${engine}: private-network bot UI with a fixture credential resolver passed real browser CORS/authenticated SSE, explicit consent, profile-only requests/redaction, disconnect/reconnect, stream end, unauthorized and denied-CORS cases.`);
} finally {
    await browser.close();
    for (const response of streams) response.destroy();
    await Promise.all([bot, web].map(server => new Promise(resolve => { server.close(resolve); server.closeAllConnections(); })));
}
