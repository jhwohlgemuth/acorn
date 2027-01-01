// Copy a browser release built for `/` into a site that any static file server can host.
//
// GitHub Pages answers unknown paths with the application. acorn.ornl.gov has no such fallback, so every page of the
// workspace gets its own entry file. The book was once published at the root of acorn.ornl.gov, so its old addresses
// forward to `/docs/`, and the ontology files keep a copy at their old address.
import assert from "node:assert/strict";
import { cp, mkdir, readdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { basename, dirname, join, relative, resolve } from "node:path";

const [source, output] = process.argv.slice(2).map((path) => resolve(path));
assert.ok(source && output, "Pass the built public directory and the site directory to write");
assert.equal(basename(output), "site", "The site directory is replaced, so it must be named `site`");
const exists = (path) => stat(path).then(() => true, () => false);
const application = await readFile(join(source, "index.html"), "utf8");
// Dioxus writes the base path `/` as `/./`.
assert.match(application, /<link id="initial-app-stylesheet" rel="stylesheet" href="\/(?:\.\/)?assets\//, "Build the browser with WEB_BASE_PATH=/");
assert.ok(await exists(join(source, "docs/index.html")), "Build the book with make web-pages");
// The server adds a slash to a folder's address. The router would then drop the `#tab`, so the slash goes before it starts.
const trim = `<script>history.replaceState(null, "", location.pathname.replace(/\\/+$/, "") + location.search + location.hash);</script>`;
const entry = application.replace(/<head>/, (head) => head + trim);
assert.notEqual(entry, application, "The application must have a head element");
const pages = JSON.parse(await readFile(new URL("site-pages.json", import.meta.url), "utf8"));
const walk = async (path) => (await Promise.all((await readdir(path, { withFileTypes: true })).map((entry) => entry.isDirectory() ? walk(join(path, entry.name)) : [join(path, entry.name)]))).flat();
const forward = (address) => `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>This page moved</title>
<link rel="canonical" href="${address}">
<script>location.replace("${address}" + location.search + location.hash);</script>
<noscript><meta http-equiv="refresh" content="0; url=${address}"></noscript>
</head>
<body><p>This page moved to <a href="${address}">${address}</a>.</p></body>
</html>
`;
async function add(path, content) {
    const file = join(output, path);
    assert.ok(!(await exists(file)), `${path} is already part of the site`);
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, content);
}
await rm(output, { force: true, recursive: true });
await cp(source, output, { recursive: true });
for (const page of pages) await add(`${page}/index.html`, entry);
const book = join(source, "docs");
const moved = (await walk(book))
    .map((path) => relative(book, path).replaceAll("\\", "/"))
    .filter((path) => path.endsWith(".html") && !["404.html", "index.html", "toc.html"].includes(path));
for (const path of moved) await add(path, forward(`/docs/${path.replace(/(^|\/)index\.html$/, "$1")}`));
await cp(join(book, "_assets/ontology"), join(output, "_assets/ontology"), { recursive: true });
console.log(`Site written to ${output}: ${pages.length} workspace pages and ${moved.length} forwarded book addresses.`);
