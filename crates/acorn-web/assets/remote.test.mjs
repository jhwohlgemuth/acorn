import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";
import test from "node:test";
const sessionValues = new Map();
const sessionStorage = { getItem: key => sessionValues.get(key) ?? null, setItem: (key, value) => sessionValues.set(key, value), removeItem: key => sessionValues.delete(key) };
const imageContent = (path, bytes) => {
    const mime = imageMime(path);
    if (!mime || !bytes.length || (mime === "image/png" && bytes[0] !== 137)) throw new Error("Image bytes do not match the file extension.");
    return `data:${mime};base64,${Buffer.from(bytes).toString("base64")}`;
};

const imageMime = (path) => /\.png$/i.test(path) ? "image/png" : /\.jpe?g$/i.test(path) ? "image/jpeg" : /\.webp$/i.test(path) ? "image/webp" : "";
const planningAsset = (path) => /\.(pdf|pikchr)$/i.test(path) && path.split("/").slice(0, -1).includes(".wiki");
const assetMime = (path) => imageMime(path) || (planningAsset(path) && /\.pdf$/i.test(path) ? "application/pdf" : "");
const assetContent = (path, bytes) => {
    if (imageMime(path)) return imageContent(path, bytes);
    if (Buffer.from(bytes.subarray(0, 5)).toString("latin1") !== "%PDF-") throw new Error("PDF bytes do not start with a PDF header.");
    return `data:application/pdf;base64,${Buffer.from(bytes).toString("base64")}`;
};
const validPath = (path) => !path.split("/").some((part) => [".", "..", ""].includes(part)) && (/\.(cff|jsonc?|jsonld|rdf|ttl|toml|ya?ml|zonf|md|txt|svg|png|jpe?g|webp)$/i.test(path) || planningAsset(path));
const context = { window: { isSecureContext: true, sessionStorage, acornWorkspace: { validPath, assetMime, assetContent, imageMime, imageContent } }, URL, TextDecoder, TextEncoder, Uint8Array, AbortController, setTimeout, clearTimeout, atob, Event, fetch, Response };
runInNewContext(await readFile(new URL("remote.js", import.meta.url), "utf8"), context);
const sha = "a".repeat(40);
const response = (data, status = 200) => new Response(typeof data === "string" ? data : JSON.stringify(data), { status });
// Tokenless GitHub reads come from raw.githubusercontent.com at the commit; token reads return API blob JSON.
const raw = (url) => url.startsWith("https://raw.githubusercontent.com/");
const githubBlob = (url, bytes) => raw(url) ? new Response(bytes) : response({ encoding: "base64", content: Buffer.from(bytes).toString("base64") });
test("legacy app credentials are ignored until replaced with a host-scoped token", async () => {
    sessionStorage.setItem("acorn.repository-credential.v1", JSON.stringify({ scope: "app", token: "legacy-token" }));
    context.window.acornWorkspace.cancel = () => {};
    const seen = [];
    context.fetch = async (url, options) => { seen.push({ url, options }); return response({ message: "401 Unauthorized" }, 401); };
    const loader = context.createRemoteLoader();
    assert.equal(loader.credentialStatus(), "");
    await assert.rejects(loader.load("https://code.ornl.gov/group/first", ""), /requires authentication/);
    assert.equal(Object.hasOwn(seen[0].options.headers, "Authorization"), false);
    seen.length = 0;
    assert.equal(loader.setCredential("https://code.ornl.gov/group/first", "host-token"), "code.ornl.gov");
    assert.equal(loader.credentialStatus("https://code.ornl.gov/group/second"), "code.ornl.gov");
    await assert.rejects(loader.load("https://code.ornl.gov/group/second", ""), /rejected the configured token/);
    assert.equal(seen[0].options.headers.Authorization, "Bearer host-token");
    assert.equal(loader.clearCredential("https://code.ornl.gov/group/second"), true);
    assert.equal(sessionValues.has("acorn.repository-credential.v1"), false);
    assert.equal(sessionValues.has("acorn.v1.credentials.repository"), false);
});
test("bucket history persists recent unique inputs, bounds suggestions and clears only its own key", () => {
    const values = new Map([["unrelated", "keep"]]);
    const storage = { getItem: (key) => values.get(key) ?? null, setItem: (key, value) => values.set(key, value), removeItem: (key) => values.delete(key) };
    const history = context.createBucketHistory(() => storage);
    for (let index = 0; index < 25; index += 1) history.remember(` owner/repo-${index} `, `release/${index}`);
    history.remember("owner/repo-24", "release/24");
    history.remember("", "  ");
    const reopened = context.createBucketHistory(() => storage).read();
    assert.equal(reopened.repositories.length, 20);
    assert.equal(reopened.refs.length, 20);
    assert.equal(reopened.repositories[0], "owner/repo-24");
    assert.equal(reopened.repositories.at(-1), "owner/repo-5");
    assert.equal(reopened.refs[0], "release/24");
    assert.equal(history.clear(), true);
    assert.equal(history.read().repositories.length, 0);
    assert.equal(values.get("unrelated"), "keep");
});
test("bucket history tolerates unavailable storage and malformed saved values", () => {
    const unavailable = context.createBucketHistory(() => { throw new Error("disabled"); });
    assert.equal(unavailable.read().repositories.length, 0);
    assert.doesNotThrow(() => { unavailable.remember("owner/repo", "main"); assert.equal(unavailable.clear(), false); });
    const full = context.createBucketHistory(() => ({ getItem: () => null, setItem() { throw new Error("quota"); } }));
    assert.doesNotThrow(() => full.remember("owner/repo", "main"));
    for (const malformed of ["{", "null", "[]", '{"repositories":17,"refs":{}}']) {
        const history = context.createBucketHistory(() => ({ getItem: () => malformed }));
        assert.equal(history.read().repositories.length, 0);
        assert.equal(history.read().refs.length, 0);
    }
    const mixed = context.createBucketHistory(() => ({ getItem: () => JSON.stringify({ repositories: [null, {}, 4, " ", "owner/repo", "x".repeat(2049)], refs: [" main ", "main"] }) }));
    assert.deepEqual(Array.from(mixed.read().repositories), ["owner/repo"]);
    assert.deepEqual(Array.from(mixed.read().refs), ["main"]);
});
test("bucket progress reports listing stages and completed files including skipped content", async () => {
    const updates = [];
    const result = await context.loadRemoteBucket(context.parseRemoteBucket("https://gitlab.com/a/b"), new AbortController().signal, async url => {
        if (url.endsWith("/a%2Fb")) return response({ default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.includes("/repository/tree?")) return response([{type:"blob",path:"a.json"},{type:"blob",path:"b.json"}]);
        return url.includes("b.json") ? new Response(new Uint8Array([255])) : response("{}");
    }, "", update => updates.push(JSON.parse(JSON.stringify(update))));
    assert.equal(result.files.length, 1);
    assert.equal(result.skipped, 1);
    assert.ok(updates.some(update => update.stage.includes("page 1")));
    assert.ok(updates.some(update => update.stage === "Downloading research files · batch 1 of 1"));
    assert.deepEqual(updates.filter(update => update.total !== undefined).map(update => [update.completed, update.total]), [[0,2],[0,2],[1,2],[2,2]]);
});
test("bucket refresh retains effective references and file routes while downloads stay commit-pinned", async () => {
    for (const provider of ["github", "gitlab"]) {
        const root = provider === "github" ? "https://github.com/a/b" : "https://gitlab.com/a/b";
        const route = provider === "github" ? "/" : "/-/";
        for (const [suffix, override, reference, file, refreshed] of [
            ["", "", "", false, ""],
            [`${route}tree/main/data`, "", "main", false, `${route}tree/main/data`],
            [`${route}blob/main/data/project.json`, "", "main", true, `${route}blob/main/data/project.json`],
            [`${route}raw/main/data/project.json`, "", "main", true, `${route}blob/main/data/project.json`],
            [`${route}tree/feature/research/data`, "feature/research", "feature/research", false, `${route}tree/feature%2Fresearch/data`],
            [`${route}tree/main/data`, "release", "release", false, `${route}tree/release/data`],
            [`${route}tree/${sha}/data`, "", sha, false, `${route}tree/${sha}/data`],
        ]) {
            const commitRequests = [];
            const listingRequests = [];
            const fileRequests = [];
            let revision = sha;
            let defaultBranch = "main";
            const fetcher = async (url) => {
                let result;
                if (url.includes("/commits/")) {
                    commitRequests.push(decodeURIComponent(url.split("/commits/")[1]));
                    result = response(provider === "github" ? { sha: revision } : { id: revision });
                }
                else if (url.includes("/git/trees/") || url.includes("/repository/tree?")) {
                    listingRequests.push(url);
                    const entries = [{ type: "blob", path: "data/project.json", sha }];
                    result = response(provider === "github" ? { tree: entries } : entries);
                }
                else if (url.includes("/git/blobs/") || url.includes("/repository/files/") || raw(url)) {
                    fileRequests.push(url);
                    result = provider === "github" ? githubBlob(url, revision) : response(revision);
                }
                else result = response({ default_branch: defaultBranch });
                return result;
            };
            const initial = await context.loadRemoteBucket(context.parseRemoteBucket(root + suffix, override), new AbortController().signal, fetcher);
            assert.equal(initial.reference, reference);
            assert.equal(initial.file, file);
            assert.equal(initial.source.revision, sha);
            // The Rust bucket URL tests cover the persisted metadata -> URL half of this round trip.
            const restored = JSON.parse(JSON.stringify(initial));
            revision = reference === sha ? sha : "b".repeat(40);
            defaultBranch = "develop";
            const updated = await context.loadRemoteBucket(context.parseRemoteBucket(root + refreshed, restored.reference), new AbortController().signal, fetcher);
            assert.deepEqual(commitRequests, [reference || "main", reference || "develop"]);
            assert.equal(updated.files[0].content, revision);
            assert.equal(updated.source.revision, revision);
            assert.equal(updated.file, file);
            if (provider === "gitlab") {
                assert.equal(listingRequests.length, file ? 0 : 2);
                assert.ok(fileRequests[0].includes(`ref=${sha}`));
                assert.ok(fileRequests[1].includes(`ref=${revision}`));
            }
        }
    }
});
test("file loader cancels and supersedes requests without returning stale content", async () => {
    const loader = context.createRemoteFileLoader(async (url, { signal }) => url.endsWith("slow.txt") ? new Promise((resolve, reject) => signal.addEventListener("abort", () => reject(signal.reason), { once: true })) : response("new"));
    const cancelled = loader.load("https://example.org/slow.txt", 10);
    loader.cancel();
    await assert.rejects(cancelled, /cancelled.*Current content is unchanged/);
    const previous = loader.load("https://example.org/slow.txt", 10);
    const rejected = assert.rejects(previous, /cancelled/);
    const next = await loader.load("https://example.org/new.txt", 10);
    await rejected;
    assert.equal(next.content, "new");
    await assert.rejects(loader.load("https://example.org/file.exe", 10, true), /supported image/);
});
test("desktop file loads go through the shell and explain its refusals", async () => {
    const calls = [];
    let answer = async () => ({ content: btoa('{"a":1}'), contentType: "application/json" });
    context.crypto = globalThis.crypto;
    context.window.__TAURI__ = { core: { invoke: async (name, input) => { calls.push([name, input]); return name === "fetch_file" ? answer() : null; } } };
    try {
        const loader = context.createRemoteFileLoader();
        assert.equal(calls.length, 0, "Nothing is fetched before a load");
        const file = await loader.load("https://example.org/data?download=1", 100);
        assert.deepEqual([file.path, file.content], ["data.json", '{"a":1}']);
        assert.equal(calls[0][0], "fetch_file");
        assert.equal(calls[0][1].url, "https://example.org/data?download=1");
        answer = async () => { throw "Remote document exceeds 2 MiB"; };
        await assert.rejects(loader.load("https://example.org/big.txt", 100), /exceeds 2 MiB\. Current content is unchanged/);
        await assert.rejects(loader.load("http://example.org/plain.txt", 100), /HTTPS/);
        assert.equal(calls.length, 2, "A refused URL never reaches the shell");
        answer = () => new Promise(() => {});
        const cancelled = assert.rejects(loader.load("https://example.org/slow.txt", 100), /cancelled/);
        loader.cancel();
        assert.equal(calls.at(-1)[0], "cancel_fetch");
        assert.equal(calls.at(-1)[1].id, calls.at(-2)[1].id);
        await cancelled;
        const ids = calls.filter(([name]) => name === "fetch_file").map(([, { id }]) => id);
        assert.ok(ids.every(Number.isSafeInteger));
        assert.equal(new Set(ids).size, ids.length, "Every fetch has its own number");
    } finally { delete context.crypto; delete context.window.__TAURI__; }
});
test("file loading bounds UTF-8 bytes and omits credentials and referrers", async () => {
    const signal = new AbortController().signal;
    const file = await context.loadRemoteFile("https://example.org/data?download=1", 4, signal, async (url, options) => {
        assert.equal(url, "https://example.org/data?download=1");
        assert.equal(options.credentials, "omit");
        assert.equal(options.referrerPolicy, "no-referrer");
        assert.equal(options.redirect, "follow");
        return new Response('"é"', { headers: { "Content-Type": "application/json" } });
    });
    assert.equal(file.path, "data.json");
    assert.equal(file.content, '"é"');
    assert.equal((await context.loadRemoteFile("https://example.org/empty.txt", 4, signal, async () => response(""))).content, "");
    await assert.rejects(context.loadRemoteFile("https://example.org/file.txt", 3, signal, async () => response('"é"')), /size limit/);
    await assert.rejects(context.loadRemoteFile("https://example.org/file.txt", 4, signal, async () => new Response("ok", { headers: { "content-length": "5" } })), /size limit/);
    await assert.rejects(context.loadRemoteFile("https://example.org/file.txt", 4, signal, async () => new Response(new Uint8Array([255]))), /UTF-8/);
    await assert.rejects(context.loadRemoteFile("https://example.org/file.txt", 4, signal, async () => response("missing", 404)), /HTTP 404/);
    const encoded = await context.loadRemoteFile("https://example.org/a%2fb.txt", 4, signal, async () => response("safe"));
    assert.equal(encoded.path, "download.txt");
});
test("file URLs normalize repository links, retain queries and reject credentials or non-HTTPS schemes", () => {
    const parse = context.parseFileUrl;
    assert.equal(parse(" https://github.com/owner/repo/blob/main/data/file.json ").href, "https://raw.githubusercontent.com/owner/repo/main/data/file.json");
    assert.equal(parse("https://code.ornl.gov/group/repo/-/blob/main/file.yaml").pathname, "/group/repo/-/raw/main/file.yaml");
    assert.equal(parse("https://example.org/file.txt?download=1#part").href, "https://example.org/file.txt?download=1");
    for (const url of ["not a URL", "http://example.org/file.txt", "file:///tmp/data.json", "data:text/plain,hi", "https://user:secret@example.org/file.txt", "https://github.com/owner/repo"]) assert.throws(() => parse(url), url);
});
test("GitHub loads bounded supported files at the resolved commit without credentials", async () => {
    const seen = [];
    const result = await context.loadRemoteBucket(context.parseRemoteBucket("a/b"), new AbortController().signal, async (url, options) => {
        seen.push(url); assert.equal(options.credentials, "omit"); assert.equal(options.redirect, "follow");
        if (url.endsWith("/a/b")) return response({ default_branch: "main" });
        if (url.endsWith("/commits/main")) return response({ sha });
        if (url.includes("/git/trees/")) return response({ tree: [{ type: "blob", path: "rad.json", sha, size: 2 }, { type: "blob", path: "ignored.bin", sha }] });
        return githubBlob(url, "{}");
    });
    assert.equal(result.files[0].content, "{}"); assert.equal(result.skipped, 1); assert.ok(seen[2].includes(sha));
    assert.equal(seen[3], `https://raw.githubusercontent.com/a/b/${sha}/rad.json`, "tokenless files are read at the commit outside the API");
    assert.equal(result.reasons.unsupported, 1);
});
test("GitLab accepts only same-host tree cursors from the next link", () => {
    const origin = "https://code.ornl.gov";
    const next = `<${origin}/api/v4/projects/23285/repository/tree?page_token=opaque%3D>; rel="next"`;
    assert.equal(context.nextGitLabPageToken(next, origin), "opaque=");
    assert.equal(context.nextGitLabPageToken(null, origin), "");
    assert.throws(() => context.nextGitLabPageToken('<https://other.example.org/repository/tree?page_token=opaque>; rel="next"', origin), /invalid listing cursor/);
    assert.throws(() => context.nextGitLabPageToken(`<${origin}/api/v4/projects/23285/repository/tree>; rel="next"`, origin), /invalid listing cursor/);
});
test("GitLab discovers and batches file contents through GraphQL at a pinned commit", async () => {
    const png = Buffer.from([137, 80, 78, 71]);
    const posts = [];
    const raws = [];
    const listing = ["data/huge.txt", "data/lfs.png", "data/link.json", "data/logo.png", "data/rad.json"].map((path) => ({ path, type: "blob", mode: path.includes("link") ? "120000" : "100644" }));
    const result = await context.loadRemoteBucket(context.parseRemoteBucket("https://code.ornl.gov/group/repo/-/tree/main/data"), new AbortController().signal, async (url, options) => {
        if (!url.endsWith("/api/graphql")) { raws.push(url); return new Response(png); }
        const body = JSON.parse(options.body);
        posts.push({ url, options, body });
        if (body.query.includes("commit(ref")) {
            const after = body.variables.after;
            return response({ data: { project: { id: "gid://gitlab/Project/42", repository: { rootRef: "main", commit: { sha }, tree: { blobs: { pageInfo: { hasNextPage: !after, endCursor: after ? "second" : "first" }, nodes: after ? listing.slice(3) : listing.slice(0, 3) } } } } } });
        }
        return response({ data: { project: { repository: {
            text: { nodes: [{ path: "data/huge.txt", rawSize: String(16 * 1024 * 1024 + 1), rawTextBlob: "" }, { path: "data/rad.json", rawSize: "12", rawTextBlob: '{"id":"rad"}' }] },
            images: { nodes: [{ path: "data/lfs.png", rawSize: "4096", base64EncodedBlob: Buffer.from("version https://git-lfs").toString("base64") }, { path: "data/logo.png", rawSize: String(png.length), base64EncodedBlob: png.toString("base64") }] },
        } } } });
    }, "private-demo-token");
    assert.deepEqual(Array.from(result.files, (file) => file.path), ["data/lfs.png", "data/logo.png", "data/rad.json"]);
    assert.equal(result.files[2].content, '{"id":"rad"}');
    assert.equal(result.files[1].content, `data:image/png;base64,${png.toString("base64")}`);
    assert.deepEqual(JSON.parse(JSON.stringify(result.rejected)), [{ path: "data/huge.txt", reason: "larger than 16 MiB" }]);
    assert.equal(result.source.revision, sha);
    assert.equal(posts.length, 3);
    assert.ok(posts.every(({ url, options }) => url === "https://code.ornl.gov/api/graphql" && options.method === "POST" && options.headers.Authorization === "Bearer private-demo-token"));
    assert.deepEqual(JSON.parse(JSON.stringify(posts.slice(0, 2).map(({ body }) => body.variables))), [
        { project: "group/repo", ref: "main", path: "data", after: null, listing: true },
        { project: "group/repo", ref: sha, path: "data", after: "first", listing: true },
    ]);
    assert.deepEqual(JSON.parse(JSON.stringify(posts[2].body.variables)), { project: "group/repo", ref: sha, text: ["data/huge.txt", "data/rad.json"], images: ["data/lfs.png", "data/logo.png"] });
    assert.deepEqual(raws, [`https://code.ornl.gov/api/v4/projects/42/repository/files/data%2Flfs.png/raw?ref=${sha}&lfs=true`]);
});
test("GitLab falls back to paced raw downloads when GraphQL batching fails", async () => {
    const seen = [];
    let active = 0;
    let peak = 0;
    const result = await context.loadRemoteBucket(context.parseRemoteBucket("https://code.ornl.gov/group/repo"), new AbortController().signal, async (url) => {
        seen.push(url);
        if (url.endsWith("/projects/group%2Frepo")) return response({ id: 42, default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.endsWith("/api/graphql")) return response({ errors: [{ message: "Query has complexity of 300, which exceeds max complexity of 250" }] });
        if (url.includes("/tree?")) return response(Array.from({ length: 60 }, (_, index) => ({ type: "blob", path: `${String(index).padStart(2, "0")}.json` })));
        active += 1;
        peak = Math.max(peak, active);
        await new Promise((resolve) => setTimeout(resolve, 2));
        active -= 1;
        return response("{}");
    });
    assert.equal(result.files.length, 60);
    assert.equal(peak, 2);
    assert.equal(seen.filter((url) => url.endsWith("/api/graphql")).length, 3);
    assert.equal(seen.filter((url) => url.includes("/repository/files/")).length, 60);
});
test("GitLab identifies the failing listing page", async () => {
    const source = context.parseRemoteBucket("https://code.ornl.gov/research-enablement/buckets/nssd");
    const next = `<https://code.ornl.gov/api/v4/projects/23285/repository/tree?page_token=opaque>; rel="next"`;
    await assert.rejects(context.loadRemoteBucket(source, new AbortController().signal, async (url) => {
        if (url.endsWith("/projects/research-enablement%2Fbuckets%2Fnssd")) return response({ default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.includes("page_token=")) throw new TypeError("Failed to fetch");
        return new Response(JSON.stringify([{ type: "tree", path: "folder" }]), { headers: { Link: next } });
    }), /file listing.*Listing page 2/);
});
test("GitLab identifies the request stage when network access fails", async () => {
    const source = context.parseRemoteBucket("https://code.ornl.gov/research-enablement/buckets/nssd");
    await assert.rejects(context.loadRemoteBucket(source, new AbortController().signal, async () => { throw new TypeError("Failed to fetch"); }, "private-demo-token"), (error) => {
        assert.match(error.message, /project details.*saved token was configured.*before transmitting/i);
        assert.deepEqual(JSON.parse(JSON.stringify(error.diagnostic)), {
            classification: "host-unreachable",
            host: "code.ornl.gov",
            origin: "unknown",
            provider: "GitLab",
            stage: "Project details",
            tokenConfigured: true,
        });
        return true;
    });
});
test("GitLab distinguishes a blocked authenticated preflight from an unreachable host", async () => {
    const source = context.parseRemoteBucket("https://code.ornl.gov/research-enablement/buckets/nssd");
    const seen = [];
    await assert.rejects(context.loadRemoteBucket(source, new AbortController().signal, async (url, options) => {
        seen.push({ url, options });
        if (options.headers.Authorization) throw new TypeError("Failed to fetch");
        return response({ message: "404 Not Found" }, 404);
    }, "private-demo-token"), (error) => {
        assert.equal(error.diagnostic.classification, "authenticated-request-blocked");
        assert.match(error.message, /reachable.*authenticated request/i);
        return true;
    });
    assert.equal(seen.length, 2);
    assert.equal(seen[0].options.headers.Authorization, "Bearer private-demo-token");
    assert.equal(Object.hasOwn(seen[1].options.headers, "Authorization"), false);
});
test("GitLab keeps available files when one raw request fails", async () => {
    const source = context.parseRemoteBucket("https://code.ornl.gov/research-enablement/buckets/nssd");
    const result = await context.loadRemoteBucket(source, new AbortController().signal, async (url) => {
        if (url.endsWith("/projects/research-enablement%2Fbuckets%2Fnssd")) return response({ default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.includes("/tree?")) return response([{ type: "blob", path: "bad.json" }, { type: "blob", path: "good.json" }]);
        if (url.includes("bad.json")) throw new TypeError("Failed to fetch");
        return response("{}");
    }, "private-demo-token");
    assert.deepEqual(Array.from(result.files, (file) => file.path), ["good.json"]);
    assert.equal(result.skipped, 1);
    assert.equal(result.unavailable, 1);
    assert.equal(result.reasons.unavailable, 1);
});
test("GitLab loads files above the old limit and skips oversized files", async () => {
    const result = await context.loadRemoteBucket(context.parseRemoteBucket("https://code.ornl.gov/research-enablement/buckets/nssd"), new AbortController().signal, async (url) => {
        if (url.endsWith("/projects/research-enablement%2Fbuckets%2Fnssd")) return response({ default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.includes("/tree?")) return response([
            { type: "blob", path: "data/large.txt" },
            { type: "blob", path: "data/small.json" },
            { type: "blob", path: "data/too-large.txt" },
        ]);
        if (url.includes("too-large.txt")) return new Response("too large", { headers: { "content-length": String(16 * 1024 * 1024 + 1) } });
        return response(url.includes("large.txt") ? "x".repeat(300 * 1024) : "{}");
    });
    assert.deepEqual(Array.from(result.files, (file) => file.path), ["data/large.txt", "data/small.json"]);
    assert.equal(result.files[0].content.length, 300 * 1024);
    assert.equal(result.skipped, 1);
    assert.equal(result.reasons.fileLimit, 1);
    assert.deepEqual(JSON.parse(JSON.stringify(result.rejected)), [{ path: "data/too-large.txt", reason: "larger than 16 MiB" }]);
});
test("GitLab paginates and loads raw files at a pinned commit", async () => {
    const seen = [];
    const cursor = "eyJmaWxlX25hbWUiOiIuZHZjIiwidHJlZV9vaWQiOiJmNzY1MzYxZDUwZDJhMWE4OTFkOGFiZGFhOGRjYjdjMzBkZjRlOTQxIn0=";
    const result = await context.loadRemoteBucket(context.parseRemoteBucket("https://gitlab.com/a/b/-/tree/main/data"), new AbortController().signal, async (url) => {
        seen.push(url);
        if (url.endsWith("/projects/a%2Fb")) return response({ default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.includes("/tree?")) return url.includes("page_token=")
            ? response([{ type: "blob", path: "data/rad.json" }])
            : new Response(JSON.stringify(Array.from({ length: 100 }, (_, i) => ({ id: sha, type: "tree", path: `data/${i}` }))), { headers: { Link: `<https://gitlab.com/api/v4/projects/a%2Fb/repository/tree?page_token=${encodeURIComponent(cursor)}&pagination=keyset>; rel="next"` } });
        return response('{}');
    });
    assert.equal(result.files.length, 1); assert.ok(seen.some((url) => url.includes(`page_token=${encodeURIComponent(cursor)}`))); assert.ok(seen.at(-1).endsWith(`ref=${sha}&lfs=true`));
});
test("GitLab requests LFS image content and skips invalid image bytes", async () => {
    const seen = [];
    const source = context.parseRemoteBucket("https://code.ornl.gov/group/repo");
    const result = await context.loadRemoteBucket(source, new AbortController().signal, async (url) => {
        seen.push(url);
        if (url.endsWith("/projects/group%2Frepo")) return response({ id: 42, default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.includes("/tree?")) return response([{ type: "blob", path: "bad.png" }, { type: "blob", path: "rad.json" }]);
        return response(url.includes("bad.png") ? "version https://git-lfs.github.com/spec/v1" : "{}");
    });
    assert.deepEqual(Array.from(result.files, (file) => file.path), ["rad.json"]);
    assert.equal(result.skipped, 1);
    assert.equal(result.unavailable, 0);
    assert.equal(result.reasons.invalidContent, 1);
    assert.ok(seen.filter((url) => url.includes("/repository/files/")).every((url) => url.endsWith(`ref=${sha}&lfs=true`)));
});
test("GitLab retries a failed path download through its pinned blob", async () => {
    const seen = [];
    const source = context.parseRemoteBucket("https://code.ornl.gov/research-enablement/buckets/nssd");
    const result = await context.loadRemoteBucket(source, new AbortController().signal, async (url) => {
        seen.push(url);
        if (url.endsWith("/projects/research-enablement%2Fbuckets%2Fnssd")) return response({ default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.includes("/tree?")) return response([{ id: sha, type: "blob", path: "data/rad.json" }]);
        if (url.includes("/repository/files/")) throw new TypeError("Failed to fetch");
        return response("{}");
    }, "private-demo-token");
    assert.equal(result.files[0].content, "{}");
    assert.equal(result.unavailable, 0);
    assert.ok(seen.some((url) => url.endsWith(`/repository/blobs/${sha}/raw`)));
});
test("GitLab sends no further requests after a blocked GraphQL request", async () => {
    const seen = [];
    await assert.rejects(context.loadRemoteBucket(context.parseRemoteBucket("https://code.ornl.gov/group/repo"), new AbortController().signal, async (url) => {
        seen.push(url);
        if (url.endsWith("/projects/group%2Frepo")) return response({ id: 42, default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.includes("/tree?")) return response(Array.from({ length: 30 }, (_, index) => ({ type: "blob", path: `${index}.json` })));
        throw new TypeError("Failed to fetch");
    }), /project details/);
    assert.deepEqual(seen, ["https://code.ornl.gov/api/graphql"]);
});
test("GitLab stops requesting files after a transport failure", async () => {
    const seen = [];
    const result = await context.loadRemoteBucket(context.parseRemoteBucket("https://code.ornl.gov/group/repo"), new AbortController().signal, async (url) => {
        seen.push(url);
        if (url.endsWith("/projects/group%2Frepo")) return response({ id: 42, default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.includes("/tree?")) return response(Array.from({ length: 20 }, (_, index) => ({ type: "blob", path: `${String(index).padStart(2, "0")}.json` })));
        if (url.includes("01.json")) throw new TypeError("Failed to fetch");
        return response("{}");
    });
    assert.ok(seen.filter((url) => url.includes("/repository/files/")).length <= 4);
    assert.equal(result.unavailable, result.skipped);
    assert.equal(result.files.length + result.unavailable, 20);
    assert.ok(result.rejected.every((entry) => entry.reason === "download unavailable"));
});
test("GitLab uses the resolved numeric project ID for repository requests", async () => {
    const seen = [];
    const source = context.parseRemoteBucket("https://code.ornl.gov/research-enablement/buckets/nssd");
    const result = await context.loadRemoteBucket(source, new AbortController().signal, async (url) => {
        seen.push(url);
        if (url.endsWith("/projects/research-enablement%2Fbuckets%2Fnssd")) return response({ id: 42, default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.includes("/tree?")) return response([{ type: "blob", path: "rad.json" }]);
        return response("{}");
    });
    assert.equal(result.files[0].content, "{}");
    assert.ok(seen.filter((url) => !url.endsWith("/api/graphql")).slice(1).every((url) => url.startsWith("https://code.ornl.gov/api/v4/projects/42/")));
});
test("nested GitLab project 401 distinguishes a rejected token from an unmatched host", async () => {
    const project = "https://code.ornl.gov/research-enablement/buckets/nssd";
    const seen = [];
    context.window.acornWorkspace.cancel = () => {};
    context.fetch = async (url, options) => { seen.push({ url, options }); return response({ message: "401 Unauthorized" }, 401); };
    const loader = context.createRemoteLoader();
    assert.equal(loader.setCredential(project, "  legacy-pat  "), "code.ornl.gov");
    await assert.rejects(loader.load(project, ""), /configured token \(401\) while reading project details/);
    assert.equal(seen[0].url, "https://code.ornl.gov/api/graphql");
    assert.equal(JSON.parse(seen[0].options.body).variables.project, "research-enablement/buckets/nssd");
    assert.equal(seen[0].options.headers.Authorization, "Bearer legacy-pat");
    seen.length = 0;
    await assert.rejects(loader.load("https://other.example.org/research-enablement/buckets/other", ""), /requires authentication \(401\)/);
    assert.equal(Object.hasOwn(seen[0].options.headers, "Authorization"), false);
    loader.clearCredential(project);
});
test("GitLab identifies visible 403 authorization failures", async () => {
    const source = context.parseRemoteBucket("https://code.ornl.gov/research-enablement/buckets/nssd");
    await assert.rejects(
        context.loadRemoteBucket(source, new AbortController().signal, async () => response({ message: "403 Forbidden" }, 403), "private-demo-token"),
        /denied access \(403\).*token scope and repository access/i,
    );
});
test("GitHub identifies visible authenticated 401 and 403 failures", async () => {
    const source = context.parseRemoteBucket("acorn-test/private");
    await assert.rejects(
        context.loadRemoteBucket(source, new AbortController().signal, async () => response({ message: "401 Unauthorized" }, 401), "private-demo-token"),
        /GitHub rejected the configured token \(401\).*Contents read/i,
    );
    await assert.rejects(
        context.loadRemoteBucket(source, new AbortController().signal, async () => response({ message: "403 Forbidden" }, 403), "private-demo-token"),
        /GitHub denied access \(403\).*repository access/i,
    );
});
test("pinned GitHub and GitLab imports keep PDF and Pikchr planning assets only inside .wiki", async () => {
    const pdf = Buffer.from("%PDF-1.4\n%%EOF\n");
    const contents = { "project/.wiki/_assets/brief.pdf": pdf, "project/.wiki/_assets/flow.pikchr": Buffer.from("box \"Plan\""), "project/.wiki/fake.pdf": Buffer.from("not a pdf"), "project/.wiki-other/brief.pdf": pdf, "project/docs/brief.pdf": pdf, "project/.wiki/plan.md": Buffer.from("# Plan") };
    const paths = Object.keys(contents);
    const shas = paths.map((_, index) => String(index + 1).repeat(40));
    for (const kind of ["github", "gitlab"]) {
        const source = context.parseRemoteBucket(kind === "github" ? "a/b" : "https://gitlab.com/a/b");
        const result = await context.loadRemoteBucket(source, new AbortController().signal, async (url) => {
            if (url.endsWith("/a/b") || url.endsWith("/projects/a%2Fb")) return response({ default_branch: "main" });
            if (url.includes("/commits/")) return response(kind === "github" ? { sha } : { id: sha });
            if (url.includes("/git/trees/")) return response({ tree: paths.map((path, index) => ({ type: "blob", path, sha: shas[index] })) });
            if (url.includes("/repository/tree?")) return response(paths.map((path) => ({ type: "blob", path })));
            if (url.includes("/graphql")) return response({});
            const path = kind === "github" ? decodeURIComponent(url.split(`/${sha}/`)[1]) : decodeURIComponent(url.split("/repository/files/")[1].split("/raw")[0]);
            return kind === "github" ? githubBlob(url, contents[path]) : new Response(contents[path]);
        });
        const loaded = Object.fromEntries(result.files.map((file) => [file.path, file.content]));
        assert.deepEqual(Object.keys(loaded).sort(), ["project/.wiki/_assets/brief.pdf", "project/.wiki/_assets/flow.pikchr", "project/.wiki/plan.md"], kind);
        assert.equal(loaded["project/.wiki/_assets/brief.pdf"], `data:application/pdf;base64,${pdf.toString("base64")}`);
        assert.equal(loaded["project/.wiki/_assets/flow.pikchr"], 'box "Plan"');
        assert.equal(result.reasons.unsupported, 2);
        assert.equal(result.reasons.invalidContent, 1);
        assert.ok(result.rejected.some((entry) => entry.path === "project/.wiki/fake.pdf" && entry.reason === "not a PDF document"));
    }
});
test("pinned GitHub and GitLab imports retain image bytes for the catalog", async () => {
    const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/RZkAAAAASUVORK5CYII=", "base64");
    for (const kind of ["github", "gitlab"]) {
        const source = context.parseRemoteBucket(kind === "github" ? "a/b" : "https://gitlab.com/a/b");
        const result = await context.loadRemoteBucket(source, new AbortController().signal, async (url) => {
            if (url.endsWith("/a/b") || url.endsWith("/projects/a%2Fb")) return response({ default_branch: "main" });
            if (url.includes("/commits/")) return response(kind === "github" ? { sha } : { id: sha });
            if (url.includes("/git/trees/")) return response({ tree: [{ type: "blob", path: "project/cover.png", sha }] });
            if (url.includes("/repository/tree?")) return response([{ type: "blob", path: "project/cover.png" }]);
            return kind === "github" ? githubBlob(url, png) : new Response(png);
        });
        assert.equal(result.files[0].path, "project/cover.png");
        assert.equal(result.files[0].content, `data:image/png;base64,${png.toString("base64")}`);
        assert.equal(result.source.revision, sha);
    }
});
test("private GitLab load keeps its token on the selected host and redacts failures", async () => {
    context.window.acornWorkspace.cancel = () => {};
    const calls = [];
    context.fetch = async (url, options) => {
        calls.push({ url, options });
        if (url.endsWith("/projects/a%2Fb")) return response({ default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.includes("/repository/tree?")) return response([{ type: "blob", path: "rad.json" }]);
        return response("{}");
    };
    const loader = context.createRemoteLoader();
    loader.setCredential("https://gitlab.com/a/b", "private-demo-token");
    const loaded = await loader.load("https://gitlab.com/a/b", "");
    assert.equal(loaded.source.revision, sha);
    assert.equal(loaded.files[0].path, "rad.json");
    assert.ok(calls.every(({ url, options }) => (url === "https://gitlab.com/api/graphql" || url.startsWith("https://gitlab.com/api/v4/projects/a%2Fb")) && options.headers.Authorization === "Bearer private-demo-token" && options.redirect === "follow"));
    context.fetch = async () => { throw new Error("private-demo-token rejected"); };
    await assert.rejects(loader.load("https://gitlab.com/a/b", ""), (error) => !error.message.includes("private-demo-token") && error.message.includes("[redacted]"));
    loader.clearCredential("https://gitlab.com/a/b");
    assert.equal(sessionValues.has("acorn.v1.credentials.repository"), false);
});
test("remote failures, truncated trees, oversized streams and cancellation reject atomically", async () => {
    await assert.rejects(context.readRemoteBytes(response("denied", 403), 10), /rate limit/);
    await assert.rejects(context.readRemoteBytes(response("missing", 404), 10), /save a repository token/);
    await assert.rejects(context.readRemoteBytes(response("12345"), 4), /size limit/);
    await assert.rejects(context.loadRemoteBucket(context.parseRemoteBucket("a/b"), new AbortController().signal, async (url) => response(url.endsWith("/a/b") ? { default_branch: "main" } : url.includes("/commits/") ? { sha } : { truncated: true, tree: [] })), /too large/);
    const controller = new AbortController(); controller.abort();
    await assert.rejects(context.loadRemoteBucket(context.parseRemoteBucket("a/b"), controller.signal, () => { throw Error("should not fetch"); }), /abort/i);
});
test("repository credentials persist per provider host without crossing host boundaries", async () => {
    const seen = [];
    context.window.acornWorkspace.cancel = () => {};
    context.fetch = async (url, options) => {
        seen.push({ url, options });
        if (url.endsWith("/a/b") || url.endsWith("/a/c") || url.endsWith("/projects/a%2Fb") || url.endsWith("/projects/a%2Fc")) return response({ default_branch: "main" });
        if (url.includes("/commits/")) return response(url.includes("api.github.com") ? { sha } : { id: sha });
        if (url.includes("/git/trees/")) return response({ tree: [{ type: "blob", path: "rad.json", sha }] });
        if (url.includes("/repository/tree?")) return response([{ type: "blob", path: "rad.json" }]);
        return url.includes("api.github.com") ? response({ encoding: "base64", content: "e30=" }) : response("{}");
    };
    const loader = context.createRemoteLoader();
    assert.equal(loader.setCredential("a/b", "github-secret"), "github.com");
    assert.equal(loader.setCredential("https://gitlab.com/a/b", "gitlab-secret"), "gitlab.com");
    assert.equal(loader.setCredential("https://code.ornl.gov/a/b", "ornl-secret"), "code.ornl.gov");
    assert.equal(context.createRemoteLoader().credentialStatus(), "3 repository hosts", "same-tab reload reads session storage");
    await loader.load("a/b", "");
    assert.ok(seen.every(({ options }) => options.headers.Authorization === "Bearer github-secret"));
    seen.length = 0;
    await loader.load("a/c", "");
    assert.ok(seen.every(({ options }) => options.headers.Authorization === "Bearer github-secret"), "a second GitHub repository shares its provider host token");
    seen.length = 0;
    await loader.load("https://gitlab.com/a/b", "");
    assert.ok(seen.every(({ url, options }) => !url.includes("gitlab-secret") && options.headers.Authorization === "Bearer gitlab-secret" && options.redirect === "follow"));
    seen.length = 0;
    await loader.load("https://gitlab.com/a/c", "");
    assert.ok(seen.every(({ options }) => options.headers.Authorization === "Bearer gitlab-secret"));
    seen.length = 0;
    await loader.load("https://code.ornl.gov/a/b", "");
    assert.ok(seen.every(({ options }) => options.headers.Authorization === "Bearer ornl-secret"), "the host-scoped token follows only its selected repository host");
    loader.clearCredential();
    assert.equal(loader.credentialStatus(), "");
    assert.equal(sessionValues.has("acorn.v1.credentials.repository"), false);
    assert.equal(loader.history.read().repositories.includes("github-secret"), false);
});
test("repository parser handles GitHub shortcuts, GitLab groups and slash refs", () => {
    const parse = context.parseRemoteBucket;
    assert.equal(parse("owner/repo").project, "owner/repo");
    const source = parse("https://code.ornl.gov/group/nested/bucket/-/tree/release/v1/data", "release/v1");
    assert.equal(source.project, "group/nested/bucket"); assert.equal(source.ref, "release/v1"); assert.equal(source.path, "data");
    assert.equal(parse("https://github.com/a/b/blob/main/rad.json").file, true);
    for (const url of ["http://github.com/a/b", "https://token@github.com/a/b", "https://github.com/a/b?token=x", "https://127.0.0.1/a/b", "https://github.com/a/b/issues", "https://github.com/a/b/tree"]) assert.throws(() => parse(url), url);
});
test("repository requests accept same-origin redirects and reject another host", async () => {
    const source = context.parseRemoteBucket("https://code.ornl.gov/group/repo");
    const fetcher = async (url, options) => {
        assert.equal(options.redirect, "follow");
        if (url.endsWith("/projects/group%2Frepo")) return redirected("https://code.ornl.gov/api/v4/projects/42", { id: 42, default_branch: "main" });
        if (url.includes("/commits/")) return response({ id: sha });
        if (url.includes("/tree?")) return response([{ type: "blob", path: "rad.json" }]);
        return response("{}");
    };

    const redirected = (url, data) => {
        const result = response(data);
        Object.defineProperty(result, "url", { value: url });
        return result;
    };
    const result = await context.loadRemoteBucket(source, new AbortController().signal, fetcher, "private-demo-token");
    assert.equal(result.files[0].content, "{}");
    await assert.rejects(context.loadRemoteBucket(source, new AbortController().signal, async () => redirected("https://other.example.org/api/v4/projects/42", { id: 42, default_branch: "main" }), "private-demo-token"), /redirected to another host/);
});
test("repository token is header-only and redirects can be followed", async () => {
    const source = context.parseRemoteBucket("a/b");
    const seen = [];
    const load = (token) => context.loadRemoteBucket(source, new AbortController().signal, async (url, options) => {
        seen.push({ url, options });
        if (url.endsWith("/a/b")) return response({ default_branch: "main" });
        if (url.endsWith("/commits/main")) return response({ sha });
        if (url.includes("/git/trees/")) return response({ tree: [{ type: "blob", path: "rad.json", sha }] });
        return response({ encoding: "base64", content: "e30=" });
    }, token);
    await load("secret-value");
    assert.ok(seen.every(({ url, options }) => !url.includes("secret-value") && options.headers.Authorization === "Bearer secret-value" && options.redirect === "follow"));
    seen.length = 0;
    await load("");
    assert.ok(seen.every(({ options }) => !Object.hasOwn(options.headers, "Authorization")));
});
test("repository tokens require secure session storage", () => {
    const credentials = context.createRepositoryCredentials(() => sessionStorage, () => false);
    assert.throws(() => credentials.set("gitlab", "code.ornl.gov", "secret"), /secure browser context/);
    assert.equal(credentials.read("gitlab", "code.ornl.gov"), null);
    const unavailable = context.createRepositoryCredentials(() => { throw new Error("denied"); }, () => true);
    assert.equal(unavailable.read("gitlab", "code.ornl.gov"), null);
    assert.throws(() => unavailable.set("gitlab", "code.ornl.gov", "secret"), /Session storage is unavailable/);
    sessionStorage.setItem("acorn.v1.credentials.repository", "{bad json");
    assert.equal(context.createRepositoryCredentials(() => sessionStorage, () => true).read("gitlab", "code.ornl.gov"), null);
    sessionStorage.removeItem("acorn.v1.credentials.repository");
});
test("workspace image URLs retain bytes while text-tool URLs reject binary input", async () => {
    const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/RZkAAAAASUVORK5CYII=", "base64");
    const loader = context.createRemoteFileLoader(async () => new Response(png));
    const loaded = await loader.load("https://example.org/cover.png", 262144, true);
    assert.equal(loaded.content, `data:image/png;base64,${png.toString("base64")}`);
    await assert.rejects(loader.load("https://example.org/cover.png", 262144), /UTF-8/);
});
test("acre scope accepts only a configuration file URL", () => {
    const at = (input) => context.acreBucketSource(context.parseRemoteBucket(input));
    assert.equal(at("https://github.com/a/b/blob/main/.acorn.ron").path, ".acorn.ron");
    assert.equal(at("https://gitlab.com/g/p/-/blob/main/config/.acorn.yaml").acre, true);
    assert.throws(() => at("https://github.com/a/b"), /needs a file URL/);
    assert.throws(() => at("https://github.com/a/b/blob/main/README.md"), /ACRE configuration file/);
});
test("acre scope downloads the configuration file even when the workspace would not accept it", async () => {
    const source = context.acreBucketSource(context.parseRemoteBucket("https://github.com/a/b/blob/main/.acorn.ron"));
    const tree = { tree: [
        { path: ".acorn.ron", type: "blob", sha: "1".repeat(40), size: 30 },
        { path: "project/index.json", type: "blob", sha: "2".repeat(40), size: 2 },
    ] };
    const result = await context.loadRemoteBucket(source, new AbortController().signal, async (url) => {
        if (url.includes("/git/blobs/") || raw(url)) return githubBlob(url, "(schemaVersion: \"2.0.0\")");
        if (url.includes("/git/trees/")) return response(tree);
        if (url.includes("/commits/")) return response({ sha });
        return response({ default_branch: "main" });
    });
    assert.deepEqual(Array.from(result.files, (file) => file.path), [".acorn.ron"]);
    assert.equal(result.files[0].content, "(schemaVersion: \"2.0.0\")");
});
test("wiki scope targets only the .wiki folder at the repository or folder", () => {
    const at = (input) => context.wikiBucketSource(context.parseRemoteBucket(input)).path;
    assert.equal(at("a/b"), ".wiki");
    assert.equal(at("https://github.com/a/b/tree/main/projects/demo"), "projects/demo/.wiki");
    assert.equal(at("https://gitlab.com/g/p/-/tree/main/.wiki"), ".wiki");
    assert.throws(() => context.wikiBucketSource(context.parseRemoteBucket("https://github.com/a/b/blob/main/README.md")), /not a file URL/);
});
test("wiki scope downloads only files inside the target .wiki folder", async () => {
    const source = context.wikiBucketSource(context.parseRemoteBucket("a/b"));
    const tree = { tree: [
        { path: ".wiki/plan.md", type: "blob", sha: "1".repeat(40), size: 10 },
        { path: "project/index.json", type: "blob", sha: "2".repeat(40), size: 2 },
        { path: "nested/.wiki/other.md", type: "blob", sha: "3".repeat(40), size: 10 },
    ] };
    const result = await context.loadRemoteBucket(source, new AbortController().signal, async (url) => {
        if (url.includes("/git/blobs/") || raw(url)) return githubBlob(url, "# Plan");
        if (url.includes("/git/trees/")) return response(tree);
        if (url.includes("/commits/")) return response({ sha });
        return response({ default_branch: "main" });
    });
    assert.deepEqual(Array.from(result.files, (file) => file.path), [".wiki/plan.md"]);
    assert.equal(result.source.path, ".wiki");
});
// A second context with Web Crypto checks bodies against real git blob ids.
const verified = { ...context, window: { ...context.window, location: { origin: "https://acorn.test" } }, crypto: globalThis.crypto, Date, Number, Error };
runInNewContext(await readFile(new URL("remote.js", import.meta.url), "utf8"), verified);
const gitBlob = (bytes) => createHash("sha1").update(`blob ${Buffer.byteLength(bytes)}\0`).update(bytes).digest("hex");
const githubBucket = (files, onRequest = () => {}) => async (url, options) => {
    onRequest(url, options);
    if (url.endsWith("/repos/a/b")) return response({ default_branch: "main" });
    if (url.includes("/commits/")) return response({ sha });
    if (url.includes("/git/trees/")) return response({ tree: Object.entries(files).map(([path, body]) => ({ type: "blob", path, sha: gitBlob(body.upstream ?? body), size: Buffer.byteLength(body.upstream ?? body) })) });
    const path = raw(url) ? decodeURIComponent(url.split(`/${sha}/`)[1]) : Object.keys(files).find((key) => url.endsWith(`/git/blobs/${gitBlob(files[key].upstream ?? files[key])}`));
    const body = files[path];
    return githubBlob(url, body.served ?? body);
};
test("a tokenless GitHub bucket over 60 files reads bodies at the commit and returns a manifest", async () => {
    const files = Object.fromEntries(Array.from({ length: 61 }, (_, index) => [`data/rad-${String(index).padStart(2, "0")}.json`, JSON.stringify({ index })]));
    const seen = [];
    const result = await verified.loadRemoteBucket(verified.parseRemoteBucket("a/b"), new AbortController().signal, githubBucket(files, (url, options) => seen.push({ url, options })));
    const api = seen.filter(({ url }) => url.startsWith("https://api.github.com/"));
    const reads = seen.filter(({ url }) => raw(url));
    assert.equal(api.length, 3, "only details, the commit and the listing use the API");
    assert.equal(reads.length, 61);
    assert.ok(reads.every(({ url, options }) => url.startsWith(`https://raw.githubusercontent.com/a/b/${sha}/data/`) && options.cache === "no-store" && options.credentials === "omit" && !Object.keys(options.headers).length));
    assert.equal(result.files.length, 61);
    assert.deepEqual(JSON.parse(JSON.stringify(result.manifest[0])), { path: "data/rad-00.json", size: Buffer.byteLength(files["data/rad-00.json"]), blob: gitBlob(files["data/rad-00.json"]), mime: "text/plain" });
    assert.equal(result.manifest.length, 61);
});
test("a refresh fetches only files whose blob id changed and reports the rest as reused", async () => {
    const files = { "data/same.json": "{}", "data/changed.json": '{"b":2}', "data/new.json": '{"c":3}' };
    const seen = [];
    const known = new Map([
        ["data/same.json", { path: "data/same.json", size: 2, blob: gitBlob("{}"), mime: "text/plain" }],
        ["data/changed.json", { path: "data/changed.json", size: 7, blob: gitBlob('{"b":1}'), mime: "text/plain" }],
        ["data/gone.json", { path: "data/gone.json", size: 2, blob: gitBlob("[]"), mime: "text/plain" }],
    ]);
    const result = await verified.loadRemoteBucket(verified.parseRemoteBucket("a/b"), new AbortController().signal, githubBucket(files, (url) => seen.push(url)), "", () => {}, known);
    assert.deepEqual(seen.filter(raw).map((url) => url.split("/").at(-1)).sort(), ["changed.json", "new.json"]);
    assert.deepEqual(Array.from(result.files, (file) => file.path), ["data/changed.json", "data/new.json"]);
    assert.deepEqual(Array.from(result.reused), ["data/same.json"]);
    assert.deepEqual(Array.from(result.manifest, (entry) => entry.path), ["data/changed.json", "data/new.json", "data/same.json"]);
    const unchanged = await verified.loadRemoteBucket(verified.parseRemoteBucket("a/b"), new AbortController().signal, githubBucket({ "data/same.json": "{}" }), "", () => {}, known);
    assert.deepEqual([unchanged.files.length, Array.from(unchanged.reused)], [0, ["data/same.json"]], "a reload with nothing changed fetches nothing");
});
test("a body that does not match its blob id is rejected and the rest load", async () => {
    const files = { "data/good.json": "{}", "data/bad.json": { upstream: '{"a":1}', served: '{"a":2}' } };
    const result = await verified.loadRemoteBucket(verified.parseRemoteBucket("a/b"), new AbortController().signal, githubBucket(files));
    assert.deepEqual(Array.from(result.files, (file) => file.path), ["data/good.json"]);
    assert.equal(result.reasons.invalidContent, 1);
    assert.deepEqual(JSON.parse(JSON.stringify(result.rejected)), [{ path: "data/bad.json", reason: "does not match its repository blob id" }]);
    assert.deepEqual(Array.from(result.manifest, (entry) => entry.path), ["data/good.json"]);
});
test("rate limits name the reset time from GitHub headers or Retry-After", async () => {
    const reset = Date.UTC(2026, 11, 18, 18, 30) / 1000;
    const limited = new Response(JSON.stringify({ message: "API rate limit exceeded" }), { status: 403, headers: { "x-ratelimit-remaining": "0", "x-ratelimit-reset": String(reset) } });
    await assert.rejects(verified.loadRemoteBucket(verified.parseRemoteBucket("a/b"), new AbortController().signal, async () => limited.clone()), /GitHub rate limit reached\. It resets at 2026-12-18T18:30:00\.000Z\./);
    const source = { kind: "github", host: "api.github.com", project: "a/b", revision: sha };
    const [result] = await verified.fetchRemoteBlobs(source, [{ path: "rad.json", blob: gitBlob("{}") }], { fetcher: async () => new Response("", { status: 429, headers: { "retry-after": "60" } }) });
    assert.equal(result.error.name, "RemoteRateLimitError");
    assert.ok(Date.parse(result.error.reset) > Date.now());
});
test("blob fetches share in-flight requests, use the API with a token and stop after a transport failure", async () => {
    const source = { kind: "github", host: "api.github.com", project: "a/b", revision: sha };
    const entry = { path: "rad.json", blob: gitBlob("{}") };
    const seen = [];
    const fetcher = async (url, options) => { seen.push({ url, options }); await new Promise((resolve) => setTimeout(resolve, 5)); return githubBlob(url, "{}"); };
    const [first, second] = await Promise.all([verified.fetchRemoteBlobs(source, [entry], { fetcher, token: "secret" }), verified.fetchRemoteBlobs(source, [entry], { fetcher, token: "secret" })]);
    assert.equal(seen.length, 1, "one request serves both callers");
    assert.equal(seen[0].url, `https://api.github.com/repos/a/b/git/blobs/${entry.blob}`);
    assert.equal(seen[0].options.headers.Authorization, "Bearer secret");
    assert.equal(seen[0].options.cache, "no-store");
    assert.equal(Buffer.from(first[0].bytes).toString(), "{}");
    assert.equal(Buffer.from(second[0].bytes).toString(), "{}");
    let calls = 0;
    const offline = await verified.fetchRemoteBlobs(source, [entry, { path: "b.json", blob: gitBlob("[]") }, { path: "c.json", blob: gitBlob("1") }], { concurrency: 1, fetcher: async () => { calls += 1; throw new TypeError("Failed to fetch"); } });
    assert.equal(calls, 1, "no request follows a transport failure");
    assert.ok(offline.every((result) => result.error?.name === "RemoteTransportError"));
});
test("GitLab batches check blob ids and read a mismatched body again by path", async () => {
    const listing = [{ path: "data/a.json", type: "blob", mode: "100644", sha: gitBlob('{"a":1}') }, { path: "data/b.json", type: "blob", mode: "100644", sha: gitBlob('{"b":1}') }];
    const raws = [];
    const result = await verified.loadRemoteBucket(verified.parseRemoteBucket("https://code.ornl.gov/group/repo/-/tree/main/data"), new AbortController().signal, async (url, options) => {
        if (!url.endsWith("/api/graphql")) { raws.push(url); return response('{"b":1}'); }
        const body = JSON.parse(options.body);
        if (body.query.includes("commit(ref")) {
            assert.match(body.query, /nodes \{ path mode type sha \}/);
            return response({ data: { project: { id: "gid://gitlab/Project/42", repository: { rootRef: "main", commit: { sha }, tree: { blobs: { pageInfo: { hasNextPage: false, endCursor: "end" }, nodes: listing } } } } } });
        }
        return response({ data: { project: { repository: { text: { nodes: [{ path: "data/a.json", rawSize: "7", rawTextBlob: '{"a":1}' }, { path: "data/b.json", rawSize: "7", rawTextBlob: '{"b":2}' }] }, images: { nodes: [] } } } } });
    });
    assert.deepEqual(Array.from(result.files, (file) => file.content), ['{"a":1}', '{"b":1}']);
    assert.deepEqual(raws, [`https://code.ornl.gov/api/v4/projects/42/repository/files/data%2Fb.json/raw?ref=${sha}&lfs=true`]);
    assert.deepEqual(Array.from(result.manifest, (entry) => entry.blob), [listing[0].sha, listing[1].sha]);
});
test("hydrate refetches a restored bucket's bodies at the pinned commit, uncached, and marks each failure per file", async () => {
    const seen = [];
    verified.fetch = async (url, options) => {
        seen.push({ url, options });
        if (url.endsWith("/b.json")) return new Response("[1]");
        if (url.endsWith("/c.json")) return new Response("", { status: 404 });
        return new Response("{}");
    };
    const revision = "e".repeat(40);
    const source = { kind: "github", host: "api.github.com", project: "o/r", path: "data", revision };
    const entries = [{ path: "data/a.json", blob: gitBlob("{}") }, { path: "data/b.json", blob: gitBlob("[]") }, { path: "data/c.json", blob: gitBlob("1") }];
    const progress = [];
    const result = await verified.createRemoteLoader().hydrate(source, entries, (update) => progress.push(update));
    assert.deepEqual(Array.from(result.files, (file) => [file.path, file.content, file.blob]), [["data/a.json", "{}", gitBlob("{}")]]);
    assert.deepEqual(Array.from(result.unavailable, (file) => file.path), ["data/b.json", "data/c.json"]);
    assert.match(result.unavailable[0].reason, /does not match its repository blob id/);
    assert.match(result.unavailable[1].reason, /not found at the pinned commit/);
    assert.ok(seen.every(({ url, options }) => url.startsWith(`https://raw.githubusercontent.com/o/r/${revision}/data/`) && options.cache === "no-store" && options.credentials === "omit"));
    assert.deepEqual({ ...progress.at(0) }, { completed: 0, total: 3 });
    assert.deepEqual({ ...progress.at(-1) }, { completed: 3, total: 3 });
});
test("hydrate hands verified bodies to onBodies in batches of 50 and answers after every batch is kept", async () => {
    verified.fetch = async (url) => (url.endsWith("/bad.json") ? new Response("", { status: 404 }) : new Response(`{"n":"${url.split("/").at(-1)}"}`));
    const body = (index) => `{"n":"f${String(index).padStart(2, "0")}.json"}`;
    const entries = [...Array.from({ length: 51 }, (_, index) => ({ path: `f${String(index).padStart(2, "0")}.json`, blob: gitBlob(body(index)) })), { path: "bad.json", blob: gitBlob("{}") }];
    const source = { kind: "github", host: "api.github.com", project: "o/r", path: "", revision: "e".repeat(40) };
    const batches = [];
    let kept = 0;
    const result = await verified.createRemoteLoader().hydrate(source, entries, () => {}, async (batch) => {
        batches.push(batch.length);
        await new Promise((resolve) => setTimeout(resolve, 5));
        kept += batch.length;
    });
    assert.deepEqual(batches, [50, 1], "a full batch is handed over as soon as it fills, the rest when fetching ends");
    assert.equal(kept, 51, "the answer waits for every batch");
    assert.equal(result.files.length, 51);
    assert.deepEqual(Array.from(result.unavailable, (file) => file.path), ["bad.json"]);
});
test("hydrate hands over a partial batch after a second, so a stalled file does not hold back what arrived", async () => {
    let release;
    const stalled = new Promise((resolve) => { release = resolve; });
    verified.fetch = async (url) => {
        if (url.endsWith("/slow.json")) { await stalled; return new Response("{}"); }
        return new Response("[]");
    };
    const entries = [{ path: "fast.json", blob: gitBlob("[]") }, { path: "slow.json", blob: gitBlob("{}") }];
    const source = { kind: "github", host: "api.github.com", project: "o/r", path: "", revision: "e".repeat(40) };
    const batches = [];
    const hydrated = verified.createRemoteLoader().hydrate(source, entries, () => {}, (batch) => { batches.push(Array.from(batch, (file) => file.path)); });
    await new Promise((resolve) => setTimeout(resolve, 1200));
    assert.deepEqual(batches, [["fast.json"]], "the fast body is handed over while the slow one is still pending");
    release();
    const result = await hydrated;
    assert.deepEqual(batches, [["fast.json"], ["slow.json"]]);
    assert.equal(result.files.length, 2);
});
