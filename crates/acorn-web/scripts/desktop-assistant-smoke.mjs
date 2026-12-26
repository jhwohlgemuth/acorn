// Desktop Oakley with the assistant service: consent, reviewed changes and saving the approved draft.
//
//   node crates/acorn-web/scripts/desktop-assistant-smoke.mjs <public-dir> [chromium|webkit]
//
// Serves a release bundle built for `/` under Desktop's own content security policy and starts `acorn serve assistant` with its fixture
// provider (see assistant-service.mjs). A stand-in for the native commands sends each request to that service from Node, as ACORN Desktop does
// from Rust. It records what the page asks it to save and writes no file.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium, webkit } from "playwright";
import { startAssistant } from "./assistant-service.mjs";

const root = resolve(process.argv[2]);
const engine = process.argv[3] ?? "chromium";
assert.ok(["chromium", "webkit"].includes(engine), "Use chromium or webkit");
const ACCESS = "desktop-smoke-access-bearer-0123456789";
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm" };
const initialHtml = await readFile(`${root}/index.html`, "utf8");
const configuration = JSON.parse(await readFile(new URL("../../acorn-desktop/tauri.conf.json", import.meta.url), "utf8"));
const scriptHashes = [...initialHtml.matchAll(/<script(?:\s[^>]*)?>([\s\S]*?)<\/script>/g)]
  .filter((match) => match[1].trim())
  .map((match) => `'sha256-${createHash("sha256").update(match[1].replace(/\r\n?/g, "\n")).digest("base64")}'`)
  .join(" ");
const csp = configuration.app.security.csp.replace("script-src ", `script-src ${scriptHashes} `);
const server = createServer(async (request, response) => {
  const file = resolve(root, `.${new URL(request.url, "http://localhost").pathname}`);
  const bytes = file.startsWith(`${root}${sep}`) ? await readFile(file).catch(() => null) : null;
  response.writeHead(200, { "Content-Security-Policy": csp, "Content-Type": bytes ? (types[extname(file)] ?? "application/octet-stream") : "text/html" });
  response.end(bytes ?? initialHtml);
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const origin = `http://127.0.0.1:${server.address().port}`;
// The origin the Desktop setup steps write. No page has it, so only a request without an origin can get through.
const service = await startAssistant({ access: ACCESS, assistant: { origins: ["http://127.0.0.1:8787"], provider: { type: "fixture" }, limits: { deadlineMs: 7000 } } })
  .catch((error) => { server.close(); throw error; });
const browser = await { chromium, webkit }[engine].launch();
try {
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, reducedMotion: "reduce" });
  const errors = [];
  const external = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("request", (request) => { if (/^https?:/.test(request.url()) && !request.url().startsWith(origin)) external.push(request.url()); });
  let controller = null;
  const relayed = [];
  await page.exposeFunction("nativeRelay", async (request) => {
    relayed.push(request);
    controller = new AbortController();
    const { signal } = controller;
    if (request.offline && !/^http:\/\/(127\.0\.0\.1|localhost|\[::1\])(:|$)/.test(request.origin)) return { error: "offline" };
    const headers = { authorization: `Bearer ${request.bearer}`, "content-type": "application/json" };
    return fetch(request.origin + request.path, { method: "POST", redirect: "error", headers, body: JSON.stringify(request.body), signal })
      .then(async (response) => ({ reply: { status: response.status, body: await response.json().catch(() => null) } }))
      .catch(() => ({ error: signal.aborted ? "cancelled" : "unreachable" }));
  });
  await page.exposeFunction("nativeCancel", () => controller?.abort());
  await page.addInitScript(() => {
    window.__TAURI_INTERNALS__ = {};
    window.saves = [];
    window.nativeCalls = [];
    const commands = {
      ask_service: async ({ request }) => {
        const { error, reply } = await window.nativeRelay(request);
        if (error) throw error;
        return reply;
      },
      cancel_ask: () => window.nativeCancel(),
      companion_status: async () => "0.0.0",
      save_draft: async (request) => {
        window.saves.push(request);
        if (typeof window.saveResult === "string") throw window.saveResult;
        return window.saveResult;
      },
    };
    window.__TAURI__ = { core: { invoke: async (name, payload) => {
      window.nativeCalls.push(name);
      if (!commands[name]) throw `No stand-in for ${name}`;
      return commands[name](payload);
    } } };
  });
  await page.goto(`${origin}/home`);
  await page.getByRole("button", { name: "Try Sample Data" }).click();
  await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
  await page.locator('nav a[title="Settings"]').click();
  const settings = page.locator("#assistant-settings");
  await settings.waitFor();
  if (!(await settings.evaluate((node) => node.open))) await settings.locator(":scope > summary").click();
  const oakley = settings.locator(".oakley-settings");
  const group = (name) => oakley.getByRole("group", { name, exact: true });
  const connection = group("Oakley connection").getByRole("button");
  assert.deepEqual(await connection.allInnerTexts(), ["Agent", "Endpoint", "Needle", "Service"]);
  assert.equal(await oakley.getByLabel("Oakley service origin").count(), 0, "The service settings wait for that choice");
  await page.getByRole("button", { name: "Chat with Oakley", exact: true }).click();
  const panel = page.getByRole("region", { name: "Oakley metadata chat" });
  assert.equal(await panel.getByRole("note", { name: "Assistant service required" }).count(), 0, "An agent needs no service");

  await connection.filter({ hasText: "Service" }).focus();
  await page.keyboard.press("Enter");
  await panel.getByRole("note", { name: "Assistant service required" }).waitFor();
  await oakley.getByText("Set up an assistant service", { exact: true }).click();
  assert.equal(await oakley.locator(".oakley-setup-steps pre").filter({ hasText: "acorn serve assistant" }).innerText(), "acorn serve assistant", "Desktop needs no settings");
  assert.deepEqual(relayed, [], "Nothing is sent before Connect");
  const fill = async (serviceOrigin, access) => {
    await oakley.getByLabel("Oakley service origin").fill(serviceOrigin);
    await oakley.getByLabel("Oakley access bearer").fill(access);
    await oakley.getByRole("button", { name: "Connect", exact: true }).click();
  };
  const offline = group("Offline (local endpoints only)");
  await offline.getByRole("button", { name: "ON", exact: true }).click();
  await fill("https://assistant.example.org", ACCESS);
  await oakley.getByText("Offline allows only an assistant service on this computer.").waitFor();
  await fill(service.origin, "wrong-access-bearer-0123456789abcdef");
  await oakley.getByText("The access bearer was refused.").waitFor();
  await fill(service.origin, ACCESS);
  await oakley.getByText(/^Connected · /).waitFor();
  await offline.getByRole("button", { name: "OFF", exact: true }).click();

  const summary = oakley.locator(".oakley-shared-summary");
  await summary.filter({ hasText: /^json · sha256:[0-9a-f]{64} · \d+ bytes · \d+ of \d+ findings$/ }).waitFor();
  const fingerprint = (await summary.innerText()).match(/sha256:[0-9a-f]{64}/)[0];
  const message = page.locator("#oakley-message");
  const send = panel.getByRole("button", { name: "Send", exact: true });
  await message.fill("fixture:general What is a research activity?");
  assert.equal(await send.isDisabled(), true, "Send waits for consent");
  const allow = () => panel.getByRole("group", { name: "Allow Oakley to receive messages" }).getByRole("button", { name: "Allow", exact: true }).click();
  await allow();
  await send.click();
  await panel.getByText("Fixture general reply.").waitFor();

  await message.fill("fixture:slow Please wait");
  await send.click();
  await panel.getByRole("status").filter({ hasText: "Oakley is thinking" }).waitFor();
  await panel.getByRole("button", { name: "Cancel", exact: true }).click();
  await panel.getByRole("alert").filter({ hasText: "Cancelled" }).waitFor();

  const accept = async () => {
    await message.fill("fixture:proposal Suggest a fix");
    await send.click();
    await panel.getByRole("button", { name: /^Accept proposed change/ }).last().click();
  };
  await accept();
  const draft = panel.getByRole("region", { name: "Review draft" });
  await draft.getByText("Preview draft").click();
  const reviewed = await draft.locator("pre").textContent();
  const save = draft.getByRole("button", { name: "Save draft", exact: true });
  assert.equal(await draft.getByRole("button", { name: "Download draft" }).count(), 0, "Desktop saves instead");
  assert.deepEqual(await page.evaluate(() => window.saves), [], "Accepting saves nothing");

  await page.evaluate(() => { window.saveResult = null; });
  await save.focus();
  await page.keyboard.press("Enter");
  await page.waitForFunction(() => window.saves.length === 1);
  await page.waitForFunction(() => document.activeElement?.textContent?.includes("Save draft") && document.activeElement.getAttribute("aria-busy") !== "true");
  await page.evaluate(() => { window.saveResult = "That file is not the version Oakley reviewed, so it was not replaced."; });
  await save.click();
  await panel.getByRole("alert").filter({ hasText: "not the version Oakley reviewed" }).waitFor();
  await page.evaluate(() => { window.saveResult = false; });
  await save.click();
  await page.locator("#notifications").getByText("Draft saved as a new file. The loaded file is unchanged.").waitFor();
  assert.equal((await summary.innerText()).includes(fingerprint), true, "The loaded file is unchanged so far");
  assert.equal(await panel.getByRole("alert").count(), 0, "A later save clears the earlier error");

  // Reconnecting starts a new conversation that numbers its messages again. The draft stays, and its earlier decision does not carry over.
  await fill(service.origin, ACCESS);
  await oakley.getByText(/^Connected · /).waitFor();
  await allow();
  await message.fill("fixture:proposal Suggest a fix");
  await send.click();
  await panel.getByRole("button", { name: /^Accept proposed change .* in message 2$/ }).waitFor();
  assert.equal(await draft.locator("pre").textContent(), reviewed, "The draft outlives the conversation");

  await page.evaluate(() => { window.saveResult = true; });
  await save.click();
  await page.locator("#notifications").getByText("Draft saved. The workspace now holds the saved version.").waitFor();
  await draft.waitFor({ state: "detached" });
  const saves = await page.evaluate(() => window.saves);
  assert.equal(saves.length, 4);
  for (const saved of saves) {
    assert.deepEqual(Object.keys(saved).sort(), ["content", "filename", "original"], "The page names no folder");
    assert.equal(saved.content, reviewed);
    assert.equal(saved.original, fingerprint);
    assert.match(saved.filename, /^[^/\\]+\.json$/);
  }
  const saved = `sha256:${createHash("sha256").update(reviewed).digest("hex")}`;
  await summary.filter({ hasText: saved }).waitFor();

  await connection.filter({ hasText: "Agent" }).click();
  assert.equal(await oakley.getByLabel("Oakley service origin").count(), 0);
  assert.equal(await page.evaluate(() => window.nativeCalls.includes("ask")), false, "No message reached an agent");
  assert.deepEqual(external, [], "The page itself contacts no other host");
  const stored = await page.evaluate(() => JSON.stringify([{ ...localStorage }, { ...sessionStorage }]));
  assert.ok(relayed.length > 5 && relayed.every((request) => !stored.includes(request.bearer)), "No bearer is stored");
  assert.ok(!service.logs.join("\n").includes(ACCESS), "The service logs no bearer");
  assert.deepEqual(errors, []);
  console.log(`Desktop assistant smoke passed in ${engine}: connection, offline, consent, cancel, reviewed draft, native save and workspace update`);
} finally {
  await browser.close();
  await service.stop();
  await new Promise((done) => server.close(done));
}
