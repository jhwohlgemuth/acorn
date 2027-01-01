// Smoke-test a site written by site.mjs behind a server without an application fallback, as on acorn.ornl.gov.
import assert from "node:assert/strict";
import { readFile, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium } from "playwright";

const root = resolve(process.argv[2]);
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
    const url = new URL(request.url, "http://localhost");
    const file = resolve(root, `.${decodeURIComponent(url.pathname)}`);
    const info = file === root || file.startsWith(`${root}${sep}`) ? await stat(file).catch(() => null) : null;
    if (info?.isDirectory() && !url.pathname.endsWith("/")) {
        response.writeHead(301, { Location: `${url.pathname}/${url.search}` });
        response.end();
    } else {
        const path = info?.isDirectory() ? `${file}/index.html` : file;
        const bytes = await readFile(path).catch(() => null);
        response.writeHead(bytes ? 200 : 404, { "Content-Type": types[extname(path)] ?? "application/octet-stream" });
        response.end(bytes ?? "Not found");
    }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const origin = `http://127.0.0.1:${server.address().port}`;
const pages = JSON.parse(await readFile(new URL("site-pages.json", import.meta.url), "utf8"));
const browser = await chromium.launch();
const failures = [];
async function open(address) {
    const page = await browser.newPage();
    // The book loads badges and MathJax from other hosts; this check covers only the site's own files.
    await page.route((url) => url.origin !== origin, (route) => route.abort());
    page.on("pageerror", (error) => failures.push(`${address}: ${error.message}`));
    page.on("response", (response) => {
        if (response.status() >= 400) failures.push(`${address}: ${response.status()} ${response.url()}`);
    });
    await page.goto(`${origin}${address}`);
    return page;
}
async function checkWorkspace(name) {
    const page = await open(`/${name}`);
    await page.locator("#boot").waitFor({ state: "hidden" });
    await page.locator(".workspace h1").first().waitFor();
    assert.equal(await page.getByRole("heading", { name: "Page not found", exact: true }).count(), 0, `/${name} opens its page`);
    await page.close();
}
async function checkForward(from, to) {
    const page = await open(from);
    await page.waitForURL(`${origin}${to}`);
    await page.locator("main h1").first().waitFor();
    await page.close();
}
try {
    while (pages.length) await Promise.all(pages.splice(0, 4).map(checkWorkspace));
    const review = await open("/review?code=%7B%7D#readability");
    await review.getByRole("tab", { name: "Readability", exact: true, selected: true }).waitFor();
    await review.waitForFunction(() => document.querySelector(".cm-content")?.textContent === "{}");
    assert.equal(new URL(review.url()).pathname, "/review", "The slash that the server adds is removed");
    await review.reload();
    await review.getByRole("tab", { name: "Readability", exact: true, selected: true }).waitFor();
    await review.close();
    const home = await open("/");
    await home.locator(".home-docs").waitFor();
    await home.close();
    await Promise.all([
        checkForward("/getting-started.html", "/docs/getting-started.html"),
        checkForward("/learn", "/docs/learn/"),
        checkForward("/packages/mcpb.html", "/docs/packages/mcpb.html"),
        checkForward("/learn/oakley.html#use-claude-codex-github-copilot-or-opencode", "/docs/browser/oakley.html#use-claude-codex-github-copilot-or-opencode"),
    ]);
    const ontology = await fetch(`${origin}/_assets/ontology/rads.owl`);
    assert.equal(ontology.status, 200, "The ontology keeps its old address");
    await ontology.arrayBuffer();
    assert.deepEqual(failures, []);
    console.log("Site smoke test passed without an application fallback.");
} finally {
    await browser.close();
    server.close();
}
