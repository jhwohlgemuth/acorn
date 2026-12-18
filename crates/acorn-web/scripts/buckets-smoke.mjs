import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium } from "playwright";

const root = resolve(process.argv[2] || "target/dx/acorn-web/release/web/public");
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm" };
const content = await readFile("crates/acorn-web/assets/examples/publications.json", "utf8");
const configuration = "crates/acorn-web/scripts/fixtures/acre-buckets.acorn.yaml";
const acre = await readFile(configuration, "utf8");
// Repository bodies are checked against their git blob ids, so the listing carries the real ones.
const gitBlob = (text) => createHash("sha1").update(`blob ${Buffer.byteLength(text)}\0`).update(text).digest("hex");
const contentSha = gitBlob(content);
const acreSha = gitBlob(acre);
const notes = "# Notes\n\nKept beside the activity.\n";
const notesSha = gitBlob(notes);
const server = createServer(async (request, response) => {
    const path = resolve(root, `.${new URL(request.url, "http://localhost").pathname}`);
    if (path !== root && !path.startsWith(root + sep)) response.writeHead(403).end();
    else {
        const bytes = await readFile(path).catch(() => null);
        response.writeHead(200, { "Content-Type": bytes ? types[extname(path)] || "application/octet-stream" : "text/html" });
        response.end(bytes || await readFile(resolve(root, "index.html")));
    }
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
const origin = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch();
try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    page.setDefaultTimeout(15000);
    const unexpected = [], errors = [], requests = [];
    let revision = "a".repeat(40);
    let failGitLab = false;
    let serveAcre = false;
    let serveNotes = false;
    let offline = false;
    const raws = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.route("**/*", async route => {
        const url = route.request().url();
        if (url.startsWith(origin + "/")) await route.continue();
        else if (url.startsWith("https://raw.githubusercontent.com/acorn-test/bucket/")) {
            // Tokenless GitHub loads read each file at the commit from raw.githubusercontent.com.
            requests.push(url);
            raws.push(url);
            if (offline) await route.abort("internetdisconnected");
            else await route.fulfill({ status: 200, contentType: "text/plain", headers: { "Access-Control-Allow-Origin": "*" }, body: url.endsWith("/.acorn.yaml") ? acre : url.endsWith("/notes.md") ? notes : content });
        }
        else if (url.startsWith("https://api.github.com/repos/acorn-test/bucket") || url.startsWith("https://gitlab.com/api/v4/projects/acorn-test%2Fbucket") || url === "https://gitlab.com/api/graphql") {
            requests.push(url);
            const headers = { "Access-Control-Allow-Origin": origin, "Access-Control-Allow-Headers": "authorization,accept,content-type", "Access-Control-Allow-Methods": "GET,POST,OPTIONS" };
            // GraphQL reports no project, so GitLab discovery and downloads fall back to the REST endpoints mocked below.
            const body = url.endsWith("/api/graphql") ? { data: { project: null } }
                : url.endsWith("/bucket") || url.endsWith("%2Fbucket") ? { default_branch: "main" }
                : url.includes("/commits/") ? { sha: revision, id: revision }
                : url.includes("/git/trees/") ? { tree: [{ type: "blob", path: "activity.json", sha: contentSha, size: Buffer.byteLength(content) }, ...serveAcre ? [{ type: "blob", path: ".acorn.yaml", sha: acreSha, size: Buffer.byteLength(acre) }] : [], ...serveNotes ? [{ type: "blob", path: "notes.md", sha: notesSha, size: Buffer.byteLength(notes) }] : []] }
                : url.includes(`/git/blobs/${acreSha}`) ? { encoding: "base64", content: Buffer.from(acre).toString("base64") }
                : url.includes("/git/blobs/") ? { encoding: "base64", content: Buffer.from(content).toString("base64") }
                : url.includes("/repository/tree?") ? [{ type: "blob", path: "activity.json" }]
                : content;
            if (route.request().method() === "OPTIONS") await route.fulfill({ status: 204, headers });
            else if (failGitLab && url.startsWith("https://gitlab.com/")) await route.fulfill({ status: 500, contentType: "application/json", headers, body: "{}" });
            else await route.fulfill({ status: 200, contentType: "application/json", headers, body: typeof body === "string" ? body : JSON.stringify(body) });
        } else { unexpected.push(url); await route.abort(); }
    });
    await page.goto(origin);
    await page.locator(".remote-entry > summary").click();
    await page.locator(".repository-options > summary").click();
    const repository = page.getByRole("combobox", { name: "Repository or URL", exact: true });
    const reference = page.getByRole("combobox", { name: "Reference (optional)", exact: true });
    const load = page.getByRole("button", { name: "Add / refresh bucket", exact: true });
    const rows = page.locator(".bucket-source");
    const sources = page.locator(".bucket-sources");
    const persisted = async (count, revision = null) => page.waitForFunction(async ({ count, revision }) => {
        const db = await new Promise((resolve, reject) => {
            const request = indexedDB.open("acorn.workspace", 3);
            request.onsuccess = () => resolve(request.result);
            request.onerror = () => reject(request.error);
        });
        try {
            const saved = await new Promise((resolve, reject) => {
                const request = db.transaction("state").objectStore("state").get("workspace");
                request.onsuccess = () => resolve(request.result);
                request.onerror = () => reject(request.error);
            });
            const buckets = Object.values(saved?.workspace?.buckets || {});
            return buckets.length === count && (!revision || buckets.some(bucket => bucket.source.revision === revision));
        } finally { db.close(); }
    }, { count, revision });
    for (const [index, source] of ["acorn-test/bucket", "https://gitlab.com/acorn-test/bucket"].entries()) {
        await repository.fill(source);
        await reference.fill("main");
        await load.click();
        await page.locator(".notifications .notification-text").getByText(`${index + 1} buckets · ${index + 1} files · 0 entries skipped · 0 downloads unavailable.`, { exact: true }).waitFor();
    }
    const github = rows.filter({ hasText: "api.github.com/acorn-test/bucket" });
    const gitlab = rows.filter({ hasText: "gitlab.com/acorn-test/bucket" });
    assert.equal(await rows.count(), 2);
    const mainSectionOrder = await page.locator(".remote-entry, .bucket-sources, .loaded-tree").evaluateAll(elements => elements.map(element => ["remote-entry", "bucket-sources", "loaded-tree"].find(className => element.classList.contains(className))));
    assert.deepEqual(mainSectionOrder, ["remote-entry", "bucket-sources", "loaded-tree"], "Repository sources sits between repository loading and loaded files");
    const mainSectionGaps = await page.locator(".remote-entry, .bucket-sources, .loaded-tree").evaluateAll(elements => elements.slice(1).map((element, index) => Math.round(element.getBoundingClientRect().top - elements[index].getBoundingClientRect().bottom)));
    assert.deepEqual(mainSectionGaps, [16, 16], "Main-page sections share a 16px gap");
    assert.notEqual(await sources.getAttribute("open"), null, "Repository sources starts open");
    assert.equal(await sources.locator(":scope > summary .nav-icon").count(), 1, "Repository sources has a title icon");
    const capacity = sources.locator(".bucket-sources-overview progress");
    const capacityValues = sources.locator(".bucket-capacity-value");
    assert.equal(await capacity.count(), 2, "Repository capacity uses file and storage meters");
    assert.equal(await capacityValues.count(), 2, "Repository capacity shows meter values beside their labels");
    assert.equal(await capacityValues.nth(0).textContent(), "2 / 10000");
    assert.match(await capacityValues.nth(1).textContent(), /^\d+\.\d \/ 256 MiB$/);
    assert.equal(await capacity.nth(0).getAttribute("value"), "2");
    assert.equal(await capacity.nth(0).getAttribute("max"), "10000");
    assert.equal(await capacity.nth(0).getAttribute("title"), "2 / 10000");
    assert.ok(Number(await capacity.nth(1).getAttribute("value")) > 0);
    assert.equal(await capacity.nth(1).getAttribute("max"), "268435456");
    assert.match(await capacity.nth(1).getAttribute("title"), /^\d+\.\d \/ 256 MiB$/);
    assert.match(await github.locator(".bucket-source-actions").evaluate(element => getComputedStyle(element).justifyContent), /^(?:flex|flow)-end$/);
    await sources.locator(":scope > summary").click();
    assert.equal(await sources.getAttribute("open"), null, "Repository sources can be collapsed");
    await sources.locator(":scope > summary").click();
    await page.locator(".sidebar-session").getByText("2 activities · 2 files", { exact: true }).waitFor();
    const selection = async () => (await page.locator(".sidebar-session").getAttribute("title")).split("Selected: ")[1];
    const selected = await selection();
    await gitlab.getByRole("button", { name: "Refresh…", exact: true }).click();
    assert.match(await repository.inputValue(), /gitlab.com\/acorn-test\/bucket/);
    assert.equal(await reference.inputValue(), "main");
    revision = "b".repeat(40);
    await load.click();
    await gitlab.locator(".bucket-source-provenance").filter({ hasText: /bbbbbbbbbbbb/ }).waitFor();
    assert.equal(await rows.count(), 2);
    assert.match(await github.textContent(), /aaaaaaaaaaaa/);
    assert.equal(await selection(), selected);
    await persisted(2, revision);
    await page.reload();
    await gitlab.locator(".bucket-source-provenance").filter({ hasText: /bbbbbbbbbbbb/ }).waitFor();
    assert.equal(await rows.count(), 2, "Both bucket identities restore from IndexedDB");
    assert.equal(await selection(), selected);
    await gitlab.getByRole("button", { name: "Remove bucket", exact: true }).click();
    await page.locator(".sidebar-session").getByText("1 activity · 1 file", { exact: true }).waitFor();
    assert.equal(await rows.count(), 1);
    assert.equal(await selection(), selected);
    await persisted(1);
    await page.reload();
    await github.waitFor();
    assert.equal(await rows.count(), 1);
    await github.getByRole("button", { name: "Remove bucket", exact: true }).click();
    await page.locator(".sidebar-session").getByText("0 activities · 0 files", { exact: true }).waitFor();
    await persisted(0);
    await page.reload();
    await page.locator(".sidebar-session").getByText("0 activities · 0 files", { exact: true }).waitFor();
    assert.equal(await rows.count(), 0, "Removing the final bucket persists the empty workspace");
    await page.locator(".remote-entry > summary").click();
    const preview = page.getByRole("region", { name: "Configured buckets" });
    const loadConfigured = page.getByRole("button", { name: "Load 2 buckets", exact: true });
    await page.getByRole("group", { name: "Load" }).getByRole("button", { name: "ACRE", exact: true }).click();
    serveAcre = true;
    await repository.fill("https://github.com/acorn-test/bucket/blob/main/.acorn.yaml");
    await page.getByRole("button", { name: "Preview ACRE buckets", exact: true }).click();
    await preview.getByText(".acorn.yaml", { exact: true }).waitFor();
    await preview.getByText("· 2 loadable · 1 unsupported").waitFor();
    serveAcre = false;
    assert.equal(await rows.count(), 0, "Previewing a configuration URL adds no bucket");
    await page.getByRole("button", { name: "Clear", exact: true }).click();
    const chooser = page.waitForEvent("filechooser");
    await page.locator("#home-source-trigger").click();
    await page.locator("#loader-choices").getByRole("button", { name: "Files", exact: true }).click();
    await (await chooser).setFiles(configuration);
    await preview.getByText("acre-buckets.acorn.yaml", { exact: true }).waitFor();
    await page.locator('[role="status"]').filter({ hasText: "acre-buckets.acorn.yaml is an ACRE configuration, so it was not loaded as a file." }).waitFor({ state: "attached" });
    assert.equal(await rows.count(), 0, "Opening a configuration file does not load it into the workspace");
    await preview.getByText("· 2 loadable · 1 unsupported").waitFor();
    assert.equal(await preview.locator('li[data-loadable="true"]').count(), 2);
    assert.match(await preview.locator('li[data-loadable="false"]').textContent(), /file:\.\/local-bucket.*Local paths and file: sources cannot be loaded in the browser\./);
    failGitLab = true;
    const failedStart = requests.length;
    await loadConfigured.click();
    await page.locator('.remote-loader [role="alert"]').getByText(/^Loading stopped at Bucket 2 of 2: gitlab-bucket\. No bucket from this configuration was added\./).waitFor();
    assert.ok(requests.slice(failedStart).some(url => url.startsWith("https://api.github.com/repos/acorn-test/bucket")), "The first configured bucket was requested before the failure");
    await page.locator(".sidebar-session").getByText("0 activities · 0 files", { exact: true }).waitFor();
    assert.equal(await rows.count(), 0, "A failed batch leaves the workspace unchanged");
    await persisted(0);
    failGitLab = false;
    const batchStart = requests.length;
    await loadConfigured.click();
    await page.locator(".notifications .notification-text").getByText("Loaded 2 configured entries · 2 buckets · 2 files · 0 entries skipped · 1 unsupported entries not loaded.", { exact: true }).waitFor();
    await page.locator(".sidebar-session").getByText("2 activities · 2 files", { exact: true }).waitFor();
    assert.equal(await rows.count(), 2);
    assert.equal(await preview.count(), 0, "A committed batch clears the preview");
    await persisted(2);
    assert.ok(requests.slice(batchStart).some(url => url.startsWith("https://gitlab.com/") && url.includes("/repository/commits/main")), "The configured GitLab revision is requested");
    assert.ok(requests.slice(batchStart).some(url => url.startsWith("https://api.github.com/repos/acorn-test/bucket")), "The configured GitHub bucket is requested in the batch");
    assert.ok(requests.every(url => !url.includes("local-bucket")), "The local entry is never requested");
    assert.ok(requests.some(url => url.includes("/raw?ref=" + "b".repeat(40))));
    // Storage modes: load as "Fetch each visit", edit, reload online, promote to a local copy, reload offline, demote again.
    // The edit is kept locally in every mode; only a kept mode stores repository bodies.
    for (let remaining = await rows.count(); remaining > 0; remaining -= 1) {
        await rows.first().getByRole("button", { name: "Remove bucket", exact: true }).click();
        await page.waitForFunction((count) => document.querySelectorAll(".bucket-source").length === count, remaining - 1);
    }
    await persisted(0);
    const stored = () => page.evaluate(async () => {
        const db = await new Promise((resolve, reject) => { const request = indexedDB.open("acorn.workspace", 3); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
        const all = (name) => new Promise((resolve, reject) => { const request = db.transaction(name).objectStore(name).getAll(); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
        try {
            const [files, blobs, manifests] = await Promise.all([all("files"), all("blobs"), all("manifests")]);
            return { files: Object.fromEntries(files.map((file) => [file.path.split("/").slice(1).join("/"), file.blob ? "pointer" : file.content])), blobs: blobs.length, modes: manifests.map((manifest) => manifest.mode) };
        } finally { db.close(); }
    });
    const until = async (check, message) => {
        for (let attempt = 0; attempt < 100; attempt += 1) {
            const state = await stored();
            if (check(state)) return state;
            await page.waitForTimeout(100);
        }
        const state = await stored();
        assert.fail(`${message}: ${JSON.stringify({ ...state, files: Object.fromEntries(Object.entries(state.files).map(([path, body]) => [path, body.length > 40 ? `${body.length} chars` : body])) })}`);
    };
    const keep = (row, mode) => row.getByRole("group", { name: "Keep" }).getByRole("button", { name: mode, exact: true });
    const twoFiles = page.locator(".sidebar-session").getByText(/ · 2 files$/);
    if (await page.locator(".remote-entry").getAttribute("open") === null) await page.locator(".remote-entry > summary").click();
    await page.getByRole("group", { name: "Load" }).getByRole("button", { name: "Bucket", exact: true }).click();
    await keep(page.locator(".remote-storage"), "Fetch each visit").click();
    serveNotes = true;
    await repository.fill("acorn-test/bucket");
    await load.click();
    await page.locator(".notifications .notification-text").getByText("1 buckets · 2 files · 0 entries skipped · 0 downloads unavailable.", { exact: true }).waitFor();
    const bucket = rows.first();
    assert.equal(await keep(bucket, "Fetch each visit").getAttribute("aria-pressed"), "true", "the bucket shows the mode it was loaded with");
    await until((state) => state.modes[0] === "remote" && Object.keys(state.files).length === 0 && state.blobs === 0, "a remote bucket stores no body");
    assert.match(await selection(), /\/activity\.json$/);
    await page.locator('nav a[title="Review"]').click();
    await page.locator(".code-editor.cm-ready").first().waitFor();
    await page.locator("#content-editor").press("ControlOrMeta+End");
    await page.keyboard.insertText("\n");
    await page.locator("#tool-save:not([disabled])").click();
    const edited = await page.locator("#content").inputValue();
    assert.notEqual(edited, content);
    await until((state) => state.files["activity.json"] === edited && state.blobs === 0, "the edit is stored in the overlay");
    await page.locator('nav a[title="Home"]').click();
    let fetched = raws.length;
    await page.reload();
    await twoFiles.waitFor();
    assert.deepEqual(raws.slice(fetched).map((url) => url.split("/").at(-1)), ["notes.md"], "a reload fetches only unchanged bodies");
    await bucket.getByText(/\d+ KiB kept locally/).waitFor();
    await keep(bucket, "Keep a local copy").click();
    await until((state) => state.modes[0] === "saved" && state.files["notes.md"] === "pointer" && state.files["activity.json"] === edited && state.blobs === 1, "promotion stores every body and keeps the edit");
    offline = true;
    fetched = raws.length;
    await page.reload();
    await twoFiles.waitFor();
    assert.equal(raws.length - fetched, 0, "a kept bucket reloads without the network");
    assert.equal(await page.locator(".startup-recovery-warning").count(), 0);
    await keep(bucket, "Fetch each visit").click();
    await until((state) => state.modes[0] === "remote" && JSON.stringify(state.files) === JSON.stringify({ "activity.json": edited }) && state.blobs === 0, "demotion collects bodies and keeps the edit");
    await page.reload();
    await page.locator(".startup-recovery-warning").getByText(/^1 files in bucket-\d+ are unavailable\./).waitFor();
    await page.locator(".sidebar-session").getByText(/ · 1 file$/).waitFor();
    offline = false;
    serveNotes = false;
    assert.deepEqual(unexpected, []);
    assert.deepEqual(errors, []);
    console.log("Multi-bucket Chromium: add two providers, refresh pinned revision, preserve sibling selection, reload, remove one/all, persist empty workspace, preview an ACRE file URL, offer an opened ACRE file, refuse a failed ACRE batch unchanged, load an ACRE batch once passed, and move a bucket from remote to saved and back with its edit kept and an offline reload.");
} finally {
    await browser.close();
    await new Promise(resolve => { server.close(resolve); server.closeAllConnections(); });
}
