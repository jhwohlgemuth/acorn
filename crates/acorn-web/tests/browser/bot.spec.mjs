// The Desktop page that observes a bot, against a stand-in bot with real cross-origin requests and an event stream: consent, a
// credential that the page never holds, disconnecting, a stream that ends, and refused credentials and origins.
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { test as base } from "./support/test.mjs";

const token = "private-network-fixture-token-0123456789";
const test = base.extend({
  /** A bot that streams its state to the page. `mode` and `polls` change what it answers; `requests` and `streams` are what it got. */
  bot: async ({ app }, use) => {
    const bot = { mode: "ready", polls: 2, requests: [], streams: new Set() };
    const server = createServer((request, response) => {
      bot.requests.push({ method: request.method, path: request.url, headers: request.headers });
      if (bot.mode !== "cors-denied") {
        response.setHeader("Access-Control-Allow-Origin", app.origin);
        response.setHeader("Access-Control-Allow-Headers", "Authorization");
        response.setHeader("Access-Control-Allow-Methods", "GET");
      }
      if (request.method === "OPTIONS") response.writeHead(204).end();
      else if (bot.mode === "unauthorized") response.writeHead(401).end(token);
      else if (request.url !== "/events" || request.headers.authorization !== `Bearer ${token}`)
        response.writeHead(403).end();
      else {
        const state = {
          after: "2026-11-30T00:00:00Z",
          poll_count: bot.polls,
          processed_count: 3,
          last_error: token,
          webhook: { ready: true, accepting: true, active_claims: 1 },
          private: token,
        };
        response.writeHead(200, {
          "Content-Type": "text/event-stream",
          "Cache-Control": "no-store",
        });
        response.write(`event: state\ndata: ${JSON.stringify(state)}\n\n`);
        bot.streams.add(response);
        response.on("close", () => bot.streams.delete(response));
      }
    });
    await new Promise((ready, failed) =>
      server.once("error", failed).listen(0, "127.0.0.1", ready),
    );
    bot.origin = `http://127.0.0.1:${server.address().port}`;
    await use(bot);
    await new Promise((closed) => {
      server.close(closed);
      server.closeAllConnections();
    });
  },
});

test("The Bot page observes a bot only after consent and never shows its credential", async ({
  app: { origin, prefix },
  bot,
  browser,
}) => {
  test.setTimeout(60_000);
  const page = await browser.newPage();
  page.setDefaultTimeout(15000);
  const unexpected = [];
  page.on("request", (request) => {
    if (
      /^https?:/.test(request.url()) &&
      ![origin, bot.origin].some((known) => request.url().startsWith(known + "/"))
    )
      unexpected.push(request.url());
  });
  await page.addInitScript(() => {
    window.__TAURI_INTERNALS__ = {};
  });
  await page.goto(`${origin}${prefix}/bot`);
  await page.getByRole("heading", { name: "Bot status", exact: true }).waitFor();
  await page.evaluate((token) => {
    const control = window.acornBot.control;
    window.botRequests = [];
    window.acornBot.control = (request) => {
      window.botRequests.push(request);
      const supplied = request.kind === "connect" ? { ...request, token } : request;
      return control(supplied);
    };
  }, token);
  const panel = page
    .locator("details.desktop-section")
    .filter({ has: page.getByRole("heading", { name: "Bot status", exact: true }) });
  const connect = panel.getByRole("button", { name: "Connect / reconnect", exact: true });
  const consent = panel.getByRole("group", {
    name: "Connect to this bot using the selected observation credential",
    exact: true,
  });
  const credential = panel.getByLabel("Credential profile", { exact: true });
  const start = async () => {
    await credential.fill("observation");
    await consent.getByRole("button", { name: "ON", exact: true }).click();
    await connect.click();
    assert.equal(await credential.inputValue(), "observation");
    assert.equal(
      await page.evaluate(() =>
        window.botRequests
          .filter((request) => request.kind === "connect")
          .every(
            (request) => request.profile === "observation" && !Object.hasOwn(request, "token"),
          ),
      ),
      true,
      "The UI passes only a protected credential profile",
    );
  };
  await test.step("Wait for consent before connecting", async () => {
    await panel.getByLabel("Bot origin", { exact: true }).fill(bot.origin);
    await credential.fill("observation");
    assert.equal(bot.requests.length, 0, "No connection before consent");
    assert.equal(await connect.isDisabled(), true);
  });
  await test.step("Connect with a protected credential profile", async () => {
    await start();
    await panel
      .getByRole("status", { name: "" })
      .filter({ hasText: /^Connected$/ })
      .waitFor();
    assert.equal(
      await panel
        .locator("dt")
        .filter({ hasText: /^Polling cycles$/ })
        .evaluate((node) => node.nextElementSibling.textContent),
      "2",
    );
    assert.ok(
      bot.requests.some((request) => request.method === "OPTIONS"),
      "Real browser CORS preflight occurred",
    );
    const first = bot.requests.find((request) => request.method === "GET");
    assert.equal(first.path, "/events");
    assert.equal(first.headers.authorization, `Bearer ${token}`);
    assert.equal(first.headers.cookie, undefined);
    assert.equal(first.headers.referer, undefined);
    assert.equal(first.headers.origin, origin);
    assert.equal((await panel.textContent()).includes(token), false);
    assert.equal(
      await page.evaluate(
        (secret) =>
          JSON.stringify({ local: { ...localStorage }, session: { ...sessionStorage } }).includes(
            secret,
          ),
        token,
      ),
      false,
    );
  });
  await test.step("Disconnect, reconnect and see the stream end", async () => {
    await panel.getByRole("button", { name: "Disconnect", exact: true }).click();
    await panel
      .getByText("Last received snapshot; this connection is not live.", { exact: true })
      .waitFor();
    await panel.getByRole("status").filter({ hasText: "Disconnected" }).waitFor();
    bot.polls = 7;
    await start();
    await page.waitForFunction(
      () =>
        [...document.querySelectorAll("dt")].find((node) => node.textContent === "Polling cycles")
          ?.nextElementSibling?.textContent === "7",
    );
    for (const response of bot.streams) response.end();
    await panel.getByRole("status").filter({ hasText: "Stream ended" }).waitFor();
  });
  await test.step("Explain a refused credential and a refused origin", async () => {
    bot.mode = "unauthorized";
    await start();
    await panel
      .getByRole("alert")
      .filter({ hasText: "rejected the observation credential" })
      .waitFor();
    assert.equal((await panel.textContent()).includes(token), false);
    bot.mode = "cors-denied";
    await start();
    await panel.getByRole("alert").filter({ hasText: "browser-origin allowlist" }).waitFor();
    assert.equal((await panel.textContent()).includes(token), false);
  });
  await test.step("Forget the connection after a reload", async () => {
    assert.deepEqual(unexpected, []);
    await page.reload();
    assert.equal(await credential.inputValue(), "default");
    assert.equal(await panel.getByLabel("Bot origin", { exact: true }).inputValue(), "");
  });
});
