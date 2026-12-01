import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";
import test from "node:test";
const source = await readFile(new URL("remote.js", import.meta.url), "utf8");
function setup(fetcher) {
    const context = { window: {}, URL, TextDecoder, TextEncoder, Uint8Array, AbortController, setTimeout, clearTimeout, atob, Event, fetch: fetcher };
    runInNewContext(source, context);
    return context.createBotObserver(fetcher);
}
const token = "a".repeat(32);
const request = { kind: "connect", origin: "https://bot.example", token, consent: true };
test("bot connection requires consent and an exact origin before requests", async () => {
    let count = 0;
    const bot = setup(async () => { count++; throw new Error("unexpected"); });
    for (const changed of [{ consent: false }, { origin: "https://bot.example/events" }, { origin: "https://user:pass@bot.example" }, { origin: "http://remote.example" }, { token: "short" }]) {
        await assert.rejects(bot.control({ ...request, ...changed }));
    }
    assert.equal(count, 0);
});
test("bot stream uses a header, refuses redirects and retains only projected state", async () => {
    const seen = [];
    let stream;
    const bot = setup(async (url, options) => {
        seen.push({ url, options });
        return new Response(new ReadableStream({ start(controller) { stream = controller; } }), { headers: { "content-type": "text/event-stream" } });
    });
    await bot.control(request);
    const value = { after: "cursor", poll_count: 2, processed_count: 3, last_error: "secret-in-error", webhook: { ready: true, accepting: true, active_claims: 1 }, other: token };
    stream.enqueue(new TextEncoder().encode(`event: state\r\ndata: ${JSON.stringify(value)}\r\n\r\n`));
    await new Promise(resolve => setTimeout(resolve, 10));
    const status = await bot.control({ kind: "status" });
    assert.equal(status.snapshot.processed_count, 3);
    assert.equal(JSON.stringify(status).includes(token), false);
    assert.equal(JSON.stringify(status).includes("secret-in-error"), false);
    assert.equal(seen[0].url, "https://bot.example/events");
    assert.equal(seen[0].options.headers.Authorization, `Bearer ${token}`);
    assert.equal(seen[0].options.redirect, "error");
    assert.equal(seen[0].options.credentials, "omit");
    const stopped = await bot.control({ kind: "disconnect" });
    assert.equal(stopped.active, false);
    stream.close();
});
test("oversized bot frames stop the connection without exposing their contents", async () => {
    const bot = setup(async () => new Response(new ReadableStream({ start(controller) { controller.enqueue(new TextEncoder().encode("x".repeat(65537))); controller.close(); } }), { headers: { "content-type": "text/event-stream" } }));
    await bot.control(request);
    await new Promise(resolve => setTimeout(resolve, 10));
    const status = await bot.control({ kind: "status" });
    assert.equal(status.active, false);
    assert.equal(status.snapshot, null);
});
