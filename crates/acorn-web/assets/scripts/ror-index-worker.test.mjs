import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";
import test from "node:test";

const source = await readFile(new URL("./ror-index-worker.js", import.meta.url), "utf8");

test("ROR worker sends only requested records and fetches without credentials", async () => {
    const messages = [];
    const requests = [];
    const index = {
        version: "fixture",
        date: "fixture",
        source: "fixture",
        sourceSha256: "fixture",
        license: "CC0-1.0",
        shards: ["01q", "04a"],
    };
    const shard = {
            "https://ror.org/01qz5mb56": { name: "Requested", locations: [] },
    };
    const bytes = new TextEncoder().encode(JSON.stringify(index));
    const shardBytes = new TextEncoder().encode(JSON.stringify(shard));
    const self = { postMessage: (message) => messages.push(message) };
    runInNewContext(source, {
        self,
        TextDecoder,
        URL,
        fetch: async (url, options) => {
            requests.push({ url, options });
            return { ok: true, arrayBuffer: async () => url.endsWith("01q.json") ? shardBytes.buffer : bytes.buffer };
        },
    });
    await self.onmessage({ data: { url: "https://example.test/geospatial/ror-locations.json", identifiers: ["https://ror.org/01qz5mb56", "https://ror.org/missing"] } });
    assert.deepEqual(JSON.parse(JSON.stringify(requests)), [
        { url: "https://example.test/geospatial/ror-locations.json", options: { credentials: "omit", redirect: "error" } },
        { url: "https://example.test/geospatial/ror-shards/01q.json", options: { credentials: "omit", redirect: "error" } },
    ]);
    const metadata = { ...index };
    delete metadata.shards;
    assert.deepEqual(JSON.parse(JSON.stringify(messages[0].index)), { ...metadata, organizations: shard });
});

test("ROR worker rejects an oversized local index before parsing", async () => {
    const messages = [];
    const self = { postMessage: (message) => messages.push(message) };
    runInNewContext(source, {
        self,
        TextDecoder,
        fetch: async () => ({ ok: true, arrayBuffer: async () => ({ byteLength: 33554433 }) }),
    });
    await self.onmessage({ data: { url: "/ror-locations.json", identifiers: [] } });
    assert.match(messages[0].error, /Local registry manifest too large/);
});

test("ROR worker fails closed when a requested shard is unavailable", async () => {
    const messages = [];
    const self = { postMessage: (message) => messages.push(message) };
    const manifest = new TextEncoder().encode(JSON.stringify({ version: "fixture", shards: ["01q"] }));
    const requests = [];
    runInNewContext(source, {
        self,
        TextDecoder,
        fetch: async (url) => {
            requests.push(url);
            return requests.length === 1 ? { ok: true, arrayBuffer: async () => manifest.buffer } : { ok: false };
        },
    });
    await self.onmessage({ data: { url: "/acorn/assets/geospatial/ror-locations.json", identifiers: ["https://ror.org/01qz5mb56"] } });
    assert.deepEqual(requests, ["/acorn/assets/geospatial/ror-locations.json", "/acorn/assets/geospatial/ror-shards/01q.json"]);
    assert.match(messages[0].error, /Local registry shard unavailable/);
    assert.equal(messages[0].index, undefined);
});
