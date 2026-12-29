// SPDX-License-Identifier: MIT
// STORAGE.md lists every value that the app keeps in the browser, so that none is added without deciding what removes it.
import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const documented = await readFile(resolve(root, "STORAGE.md"), "utf8");
/** Text of the app's source files in `folder`, without tests and generated files. */
const sources = async (folder, types) => {
    const entries = await readdir(resolve(root, folder), { recursive: true, withFileTypes: true });
    const files = entries.filter((entry) => entry.isFile() && types.test(entry.name) && !/[\\/](?:generated|tests)(?:[\\/]|$)/.test(entry.parentPath) && !/\.test\.mjs$|^tests\.rs$/.test(entry.name));
    return Promise.all(files.map((file) => readFile(resolve(file.parentPath, file.name), "utf8")));
};
const code = [
    await readFile(resolve(root, "index.html"), "utf8"),
    ...await sources("assets", /\.m?js$/),
    ...await sources("geospatial/src", /\.ts$/),
    ...await sources("src", /\.rs$/),
    await readFile(resolve(root, "../acorn-schema/src/util/constants/workspace/keys.rs"), "utf8"),
].join("\n");
const named = /["'`](acorn\.(?:v\d+\.[a-z.-]+|[a-z.-]+\.v\d+))["'`]/g;
// A key without a version is found by the call that reads or writes it.
const called = /(?:localStorage|sessionStorage)\.(?:get|set|remove)Item\(["'`]([^"'`]+)["'`]/g;
const found = new Set([...code.matchAll(named), ...code.matchAll(called)].map(([, key]) => key));

test("every stored key in the code is in STORAGE.md", () => {
    assert.ok(found.size > 20, `Found only ${found.size} keys`);
    // A key that ends in a name chosen at run time is listed with a placeholder, such as `acorn.v1.message.tool.<tool>`.
    const isListed = (key) => documented.includes(`\`${key}\``) || documented.includes(`\`${key}.<`);
    assert.deepEqual([...found].filter((key) => !isListed(key)).toSorted(), []);
});
test("every key is in a namespace that STORAGE.md describes", () => {
    const [, names] = documented.split(/^## Names$/m);
    const namespaces = [...names.split(/^## /m)[0].matchAll(/^\| `([a-z]+)` \|/gm)].map(([, name]) => name);
    const current = [...found].filter((key) => key.startsWith("acorn.v1."));
    assert.deepEqual(current.filter((key) => !namespaces.includes(key.split(".")[2])), []);
    assert.deepEqual(namespaces.filter((name) => !code.includes(`acorn.v1.${name}.`)), []);
});
test("STORAGE.md lists no key that the code does not use", () => {
    const listed = [...documented.matchAll(/^\| `(acorn[.-][a-z\d.-]+)`/gm)].map(([, key]) => key);
    assert.ok(listed.length > 20, `STORAGE.md lists only ${listed.length} keys`);
    assert.deepEqual(listed.filter((key) => !code.includes(key)), []);
});
