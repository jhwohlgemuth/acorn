import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium, webkit } from "playwright";
import { renderDesktopAsk } from "./assistant-service.mjs";

const root = resolve(process.argv[2]);
const engine = process.argv[3] ?? "chromium";
const prefix = `/${(process.argv[4] ?? "").replace(/^\/+|\/+$/g, "")}`.replace(/\/$/, "");
const formatFixture = JSON.stringify(JSON.parse(await readFile(new URL("../assets/examples/publications.json", import.meta.url), "utf8")));
const runPortableFormat = async (page) => {
  const editor = page.locator("#content-editor");
  await editor.fill("");
  await editor.fill(formatFixture);
  await page.getByRole("button", { name: "Format", exact: true }).click();
  await page.getByText("Formatted", { exact: true }).waitFor();
  return page.locator("#content").inputValue();
};
const screenshots = process.env.ACORN_UI_SCREENSHOT_DIR;
if (screenshots) await mkdir(screenshots, {recursive:true});
assert.ok(["chromium", "webkit"].includes(engine), "Use chromium or webkit");
const types = {
  ".css": "text/css",
  ".html": "text/html",
  ".js": "text/javascript",
  ".json": "application/json",
  ".svg": "image/svg+xml",
  ".wasm": "application/wasm",
};
const initialHtml = await readFile(`${root}/index.html`, "utf8");
const configuration = JSON.parse(
  await readFile(new URL("../../acorn-desktop/tauri.conf.json", import.meta.url), "utf8"),
);
const scriptHashes = [...initialHtml.matchAll(/<script(?:\s[^>]*)?>([\s\S]*?)<\/script>/g)]
  .filter((match) => match[1].trim())
  .map((match) => `'sha256-${createHash("sha256").update(match[1].replace(/\r\n?/g, "\n")).digest("base64")}'`)
  .join(" ");
const csp = configuration.app.security.csp.replace("script-src ", `script-src ${scriptHashes} `);
const server = createServer(async (request, response) => {
  const path = new URL(request.url, "http://localhost").pathname;
  const file = resolve(root, `.${path.startsWith(`${prefix}/`) ? path.slice(prefix.length) : path}`);
  if (file === root || file.startsWith(`${root}${sep}`)) {
    const bytes = await readFile(file).catch(() => null);
    response.writeHead(200, {
      "Content-Security-Policy": csp,
      "Content-Type": bytes ? (types[extname(file)] ?? "application/octet-stream") : "text/html",
    });
    response.end(bytes ?? (await readFile(`${root}/index.html`)));
  } else {
    response.writeHead(403).end();
  }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const browser = await ({ chromium, webkit })[engine].launch();
try {
  const webPage = await browser.newPage();
  await webPage.goto(`http://127.0.0.1:${server.address().port}${prefix}/home`);
  await webPage.locator(".sidebar").getByRole("link", {name: "Install", exact: true}).waitFor();
  assert.equal(await webPage.locator(".sidebar").getByRole("link", {name: "Desktop", exact: true}).count(), 0);
  assert.equal(await webPage.locator(".sidebar").getByRole("link", {name:"Bot",exact:true}).count(), 0);
  assert.equal(await webPage.locator("#app-version").count(), 0, "The browser hides the version badge");
  await webPage.close();
  const page = await browser.newPage();
  const choice = (label, value) => page.getByRole("group", {name: label, exact: true}).locator(`button[data-value="${value}"]`);
  const desktopTab = (name) => page.getByRole("tablist", { name: "Desktop section", exact: true }).getByRole("tab", {name, exact: true});
  const category = (name) => page.getByRole("group", {name: "Categories to run", exact: true}).getByRole("button", {name, exact: true});
  const selectedChoice = (label) => page.getByRole("group", {name: label, exact: true}).locator('button[aria-pressed="true"]').getAttribute("data-value");
  const loadFile = async (file, others = []) => {
    await page.evaluate(({ file, others }) => {
      const channel = new BroadcastChannel("acorn.v1.message.workspace");
      channel.postMessage({sender: "desktop-smoke", payload: {files: [file, ...others], selected: file.path, validations: {}, skipped: 0}});
      channel.close();
    }, { file, others });
  };
  const errors = [];
  // WebKit reports this benign spec notice as a page error; observers still receive the deferred notifications next frame.
  const benign = (message) => message === "ResizeObserver loop completed with undelivered notifications.";
  page.on("pageerror", (error) => { if (!benign(error.message)) errors.push(error.message); });
  page.on("console", (message) => {
    if (message.type() === "error" && /Content Security Policy|Refused/.test(message.text()))
      errors.push(message.text());
  });
  // The open chat covers half of the page. At the bottom, it leaves room to scroll Settings above it.
  await page.addInitScript(() => localStorage.setItem("acorn.v1.appearance.oakley-dock", "bottom"));
  await page.addInitScript(() => {
    window.__TAURI_INTERNALS__ = {};
    window.desktopCalls = [];
    window.rendererReady = false;
    window.exportId = 0;
    window.credentialStored = false;
    window.credentialUnavailable = false;
    window.formatTools = new Map();
    Object.defineProperty(document, "modelContext", { configurable: true, value: {
      async registerTool(tool, { signal }) {
        window.formatTools.set(tool.name, tool);
        signal.addEventListener("abort", () => window.formatTools.delete(tool.name), { once: true });
      },
    } });
    window.__TAURI__ = {
      core: {
        invoke: (name, payload) => {
          window.desktopCalls.push({ name, payload });
          let result;
          if (name === "save_text") {
            if (window.saveTextFailure) result = Promise.reject(new Error("synthetic-private-save-path"));
            else result = Promise.resolve(!window.saveTextCancelled);
          }
          else if (name === "fetch_file") {
            if (window.fetchPending) result = new Promise(() => {});
            else if (window.fetchFailure) result = new Promise((_resolve, reject) => { setTimeout(() => reject(window.fetchFailure), 200); });
            else result = Promise.resolve({content: btoa('{"from":"url"}'), contentType: "application/json"});
          }
          else if (name === "cancel_fetch") result = Promise.resolve();
          else if (name === "save_snapshot") {
            if (window.snapshotFailure) result = Promise.reject("Snapshot save worker stopped");
            else result = Promise.resolve(window.snapshotCancelled ? null : {name: "acorn-snapshot-fixture"});
          }
          else if (name === "save_skill_archive") {
            if (window.skillArchiveFailure) result = Promise.reject(new Error("synthetic-private-archive-path"));
            else result = Promise.resolve(!window.skillArchiveCancelled);
          }
          else if (["credential_status", "save_credential", "delete_credential"].includes(name)) {
            if (window.credentialUnavailable) result = Promise.reject(new Error("synthetic-secret-must-not-echo"));
            else {
              if (name === "save_credential") window.credentialStored = true;
              else if (name === "delete_credential") window.credentialStored = false;
              result = Promise.resolve({scope: payload.scope ?? payload.request.scope, handle: "fixture-handle", stored: window.credentialStored});
            }
          }
          else if (name === "renderer_status") result = Promise.resolve(window.rendererReady);
          else if (name === "prepare_export") {
            if (window.cancelReference) {window.cancelReference = false; result = Promise.reject(new Error("Reference selection cancelled"));}
            else result = Promise.resolve({id: ++window.exportId, name: `acorn-export.${payload.request.format === "powerpoint" ? "pptx" : payload.request.format}`, bytes: 1024});
          }
          else if (name === "save_export") result = Promise.resolve(false);
          else if (name === "discard_export") result = Promise.resolve();
          else if (name === "run_local" && payload.request.kind === "configuration") {
            if (window.formatPending) result = new Promise((_resolve, reject) => { window.cancelFormat = () => reject("Configuration formatting failed, timed out or was cancelled. Check the ACRE syntax and required fields."); });
            else if (window.formatFailure) result = Promise.reject("The ACORN CLI companion is unavailable.");
            else result = Promise.resolve({ content: '{\n  "offline": true\n}', changed: true });
          }
          else if (name === "run_local" && payload.request.kind === "enrich") {
            if (window.enrichmentFailure) result = Promise.reject("Save an OpenAlex API key in the selected credential profile.");
            else result = Promise.resolve({ content: payload.request.request.content.replace('"identifier":', '"identifier": '), changed: true, diagnostics: "Fixture lookup completed.", review: payload.request.request.assistant ? window.assistedReview : window.lookupReview });
          }
          else if (name === "run_local" && window.localCancelled) result = Promise.resolve(null);
          else if (name === "run_local" && window.localFailure) result = Promise.reject("Selected Vale folder must contain an executable vale and a .vale.ini file.");
          else if (name === "run_local") result = Promise.resolve({checks: [{category: "schema", success: true}], execution: {version: 1, categories: [{category: "schema", state: "executed"}, {category: "link", state: "skipped", reason: "offline"}, {category: "crosswalk", state: "unsupported"}]}, fixes: {}});
          else if (name === "select_mcp_configuration") result = Promise.resolve(window.cancelMcpSelection ? null : {id:1, name:"fixture.acorn.json", servers:[{name:"fixture", tools:["echo"], transport:"streamable-http", origin:"https://fixture.invalid"}]});
          else if (name === "run_mcp") {
            if (window.mcpFailure) result = Promise.reject(new Error("synthetic-private-mcp-token"));
            else if (window.mcpPending) result = new Promise((_resolve, reject) => {window.rejectDesktop = reject;});
            else result = Promise.resolve(payload.request.operation.kind === "list" ? [{name:"echo"}] : {content:[{type:"text",text:"MCP fixture reply"}], isError:false});
          }
          else if (name === "control_bot") {
            if (payload.request.kind === "connect") window.botState = {active:true,message:"Connected",snapshot:null};
            else if (payload.request.kind === "disconnect") window.botState = {active:false,message:"Disconnected",snapshot:null};
            result = Promise.resolve(window.botState ?? {active:false,message:"Not connected",snapshot:null});
          }
          else if (name === "companion_status") result = Promise.resolve("0.8.1");
          else if (name === "open_folder") result = Promise.resolve(null);
          else if (name === "open_text") result = Promise.resolve(window.nextDesktopFile ?? { path: "example.json", content: "{}" });
          else if (name === "cancel_ask") {
            if (window.cancelFormat) {
              window.cancelFormat();
              window.cancelFormat = null;
            } else if (window.slowCompanion) setTimeout(window.rejectDesktop, 600, "Cancelled by user");
            else window.rejectDesktop?.(new Error("Cancelled by user"));
            result = Promise.resolve();
          }
          else result = new Promise((resolveReply, rejectReply) => {
            window.resolveDesktop = resolveReply;
            window.rejectDesktop = rejectReply;
          });
          return result;
        },
      },
    };
  });
  await page.goto(`http://127.0.0.1:${server.address().port}${prefix}/home`);
  const launcher = page.getByRole("button", { name: "Chat with Oakley" });
  await launcher.waitFor();
  const version = await page.locator("#app-version .version-value").textContent();
  assert.equal(await page.locator("a#app-version").getAttribute("href"), `https://code.ornl.gov/metascience/acorn/-/releases/v${version}`);
  assert.equal(await page.locator(".page-toolbar").getByRole("button", {name: /^Open (file|folder)$/}).count(), 0);
  assert.equal(await page.locator(".sidebar").getByRole("link", {name: "Install", exact: true}).count(), 0);
  await page.getByRole("button", {name: "Open file or folder", exact: false}).click();
  const picker = page.waitForEvent("filechooser");
  await page.getByRole("button", {name: "Files", exact: true}).click();
  await (await picker).setFiles({name: "example.json", mimeType: "application/json", buffer: Buffer.from("{}")});
  const defaultViewport = page.viewportSize();
  await page.setViewportSize({ width: 1920, height: 1080 });
  const oakleySettings = page.locator("#assistant-settings");
  // The open chat covers part of Settings, which the keyboard still reaches.
  const press = async (control) => {
    await control.focus();
    await page.keyboard.press("Enter");
  };
  const openOakleySettings = async () => {
    await page.locator(".sidebar").getByRole("link", {name: "Settings", exact: true}).click();
    await oakleySettings.waitFor();
    if (!(await oakleySettings.evaluate((node) => node.open))) await oakleySettings.locator(":scope > summary").click();
    await oakleySettings.locator(".oakley-settings").waitFor();
  };
  await openOakleySettings();
  assert.equal(await page.locator("#oakley-chat").isVisible(), false, "Opening Settings leaves the chat closed");
  await launcher.click();
  await page.waitForFunction(() => document.activeElement?.id === "oakley-message");
  assert.equal(await page.locator("#oakley-chat .oakley-settings, #oakley-settings").count(), 0, "The chat panel has no settings of its own");
  await press(page.getByRole("group", {name: "Share what is loaded in the workspace", exact: true}).getByRole("button", {name: "ON", exact: true}));
  await press(page.getByText("Review content to share", { exact: true }));
  await oakleySettings.locator("pre").filter({ hasText: "example.json" }).waitFor();
  // Sharing that is turned off and on again starts with a closed preview, which opens as before.
  for (const name of ["OFF", "ON"]) await press(page.getByRole("group", {name: "Share what is loaded in the workspace", exact: true}).getByRole("button", {name, exact: true}));
  assert.equal(await oakleySettings.locator("pre").filter({ hasText: "example.json" }).count(), 0);
  await press(page.getByText("Review content to share", { exact: true }));
  await oakleySettings.locator("pre").filter({ hasText: "example.json" }).waitFor();
  await press(page.getByRole("group", {name: "Share what is loaded in the workspace", exact: true}).getByRole("button", {name: "OFF", exact: true}));
  await page.locator("#oakley-message").fill("Explain my metadata");
  const send = page.getByRole("button", { name: "Send", exact: true });
  assert.equal(await send.isDisabled(), true);
  assert.equal(
    await page.evaluate(() => window.desktopCalls.filter((call) => call.name === "ask").length),
    0,
  );
  await page
    .getByRole("group", {name: "Allow this agent to receive my messages and what I share", exact: true}).getByRole("button", {name: "ON", exact: true}).click();
  await send.click();
  await page.getByText("Oakley is thinking…", { exact: true }).waitFor();
  const request = await page.evaluate(() =>
    window.desktopCalls.find((call) => call.name === "ask"),
  );
  assert.equal(request.name, "ask");
  const sent = JSON.parse(request.payload.request.context);
  assert.equal(sent.context, "", "Nothing loaded is sent while sharing is off");
  assert.deepEqual(sent.steps, []);
  assert.ok(sent.capabilities.some(({ name }) => name === "open_page") && !sent.capabilities.some(({ name }) => name === "read_file"), "Without sharing, no offered action returns loaded content");
  assert.equal(request.payload.request.message, "Explain my metadata");
  assert.equal(request.payload.request.consent, true);
  // The native side is simulated here, so check that the real command accepts what the page sends to each agent.
  for (const agent of ["claude", "codex", "copilot", "opencode"]) {
    const rendered = await renderDesktopAsk({ ...request.payload.request, agent });
    assert.ok(rendered.includes("Explain my metadata") && rendered.includes("open_page"), `acorn renders the request for ${agent}`);
  }
  await page.getByRole("button", { name: "Close Oakley chat" }).click();
  await page.evaluate(() =>
    window.resolveDesktop({ text: JSON.stringify({ text: "On my way.", grounding: "general", references: [], actions: [{ name: "open_page", input: { page: "graph" } }] }), provenance: { agent: "opencode" } }),
  );
  // The agent's answer names an action. The page runs it and asks again with the result.
  await page.waitForFunction(() => window.desktopCalls.filter((call) => call.name === "ask").length === 2);
  await page.getByRole("heading", { name: "Research Graph" }).or(page.getByRole("heading", { name: "Graph", exact: true })).first().waitFor();
  const followUp = JSON.parse(await page.evaluate(() => window.desktopCalls.filter((call) => call.name === "ask").at(-1).payload.request.context));
  assert.deepEqual(followUp.steps.map(({ name, ok }) => [name, ok]), [["open_page", true]]);
  await page.evaluate(() => window.resolveDesktop({ text: "Fixture grounded response", provenance: { agent: "opencode" } }));
  await page.locator(".oakley-dock[data-oakley-state=news]").waitFor();
  assert.equal(await page.locator("#oakley-state").textContent(), "New reply");
  await openOakleySettings();
  await launcher.click();
  await page.waitForFunction(() => document.activeElement?.id === "oakley-message");
  await page.getByText("Fixture grounded response", { exact: false }).waitFor();
  const chatViewport = page.viewportSize();
  for (const viewport of [{ width: 1440, height: 900 }, { width: 390, height: 500 }]) {
    await page.setViewportSize(viewport);
    await page.locator(".oakley-dock").evaluate(dock => Promise.all(dock.getAnimations({ subtree: true }).filter(({ effect }) => Number.isFinite(effect.getComputedTiming().endTime)).map(slide => slide.finished.catch(() => null))));
    const conversation = page.locator("#oakley-conversation");
    assert.ok((await conversation.boundingBox()).height >= 70, "The reply area keeps usable scrolling space on short screens");
    assert.equal(await conversation.evaluate(element => {
      const bounds = element.getBoundingClientRect();
      return element.contains(document.elementFromPoint(bounds.x + bounds.width / 2, bounds.y + 8));
    }), true, "Conversation with replies stays visible");
  }
  await page.setViewportSize(chatViewport);
  await press(page.getByRole("group", {name: "Allow this agent to receive my messages and what I share", exact: true}).getByRole("button", {name: "ON", exact: true}));
  await page.getByRole("group", {name: "Oakley connection", exact: true}).getByRole("button", {name: "Agent", exact: true}).click();
  assert.ok((await page.locator('[role="log"]').textContent()).includes("Fixture grounded response"), "Selecting the active slider option preserves the conversation");
  await page.locator("#oakley-message").fill("Cancel this request");
  await send.click();
  await page.waitForFunction(
    () => window.desktopCalls.filter((call) => call.name === "ask").length === 3,
  );
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  await page.getByRole("alert").filter({ hasText: "Cancelled" }).waitFor();
  // The companion takes one request at a time and needs a moment to end a cancelled one.
  await page.evaluate(() => {
    const { core } = window.__TAURI__;
    const { invoke } = core;
    window.slowCompanion = true;
    window.overlaps = 0;
    let running = false;
    core.invoke = (name, payload) => {
      if (name !== "ask") return invoke(name, payload);
      if (running) {
        window.overlaps += 1;
        return Promise.reject("A chat request is already running");
      }
      running = true;
      const reply = invoke(name, payload);
      reply.catch(() => {}).finally(() => { running = false; });
      return reply;
    };
    window.restoreInvoke = () => { core.invoke = invoke; window.slowCompanion = false; };
  });
  const asked = () => page.evaluate(() => window.desktopCalls.filter((call) => call.name === "ask").length);
  await page.locator("#oakley-message").fill("Cancel and send again");
  await send.click();
  await page.waitForFunction(() => window.desktopCalls.filter((call) => call.name === "ask").length === 4);
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  assert.equal(await page.locator("#oakley-message").inputValue(), "Cancel and send again");
  await page.locator("#oakley-message").press("Control+Enter");
  assert.equal(await asked(), 4, "The next request waits until the cancelled one has ended");
  await page.waitForFunction(() => window.desktopCalls.filter((call) => call.name === "ask").length === 5);
  assert.equal(await page.evaluate(() => window.overlaps), 0);
  await page.evaluate(() => window.resolveDesktop({ text: "Answered after a cancel", provenance: { agent: "opencode" } }));
  await page.locator('[role="log"]').getByText("Answered after a cancel").waitFor();
  await page.evaluate(() => window.restoreInvoke());
  await choice("Agent", "copilot").click();
  await page.locator(".oakley-agent-setup pre").filter({ hasText: "npm install -g @github/copilot" }).waitFor();
  await page.locator(".oakley-agent-setup").filter({ hasText: "The agent answers without its tools" }).waitFor();
  await choice("Agent", "codex").click();
  await page.locator(".oakley-agent-setup pre").filter({ hasText: "npm install -g @agentclientprotocol/codex-acp" }).waitFor();
  assert.equal(await send.isDisabled(), true, "Changing agent resets consent");
  await page.locator("#oakley-chat").getByRole("group", {name: "Allow Oakley to receive messages", exact: true}).getByRole("button", {name: "Allow", exact: true}).click();
  assert.equal(await page.getByRole("group", {name: "Allow this agent to receive my messages and what I share", exact: true}).getByRole("button", {name: "ON", exact: true}).getAttribute("aria-pressed"), "true", "Allowing in the chat grants the same consent as Settings");
  assert.equal(await page.locator("#oakley-chat").getByRole("group", {name: "Allow Oakley to receive messages", exact: true}).count(), 0, "The chat stops asking once allowed");
  await page.getByRole("button", { name: "New conversation" }).click();
  assert.equal(await page.locator('[role="log"]').textContent(), "");
  await page.getByRole("group", {name: "Oakley connection", exact: true}).getByRole("button", {name: "Endpoint", exact: true}).click();
  await page.getByLabel("Oakley endpoint origin", {exact: true}).fill("http://localhost:11434");
  await page.getByLabel("Oakley model", {exact: true}).fill("fixture-model");
  await page.getByLabel("Oakley endpoint profile", {exact: true}).fill("local");
  await page.getByRole("group", {name: "Offline (local endpoints only)", exact: true}).getByRole("button", {name: "ON", exact: true}).click();
  await page.locator("#oakley-message").fill("Explain the endpoint fixture");
  assert.equal(await send.isDisabled(), true);
  await press(page.getByRole("group", {name: "Allow this agent to receive my messages and what I share", exact: true}).getByRole("button", {name: "ON", exact: true}));
  await send.click();
  await page.waitForFunction(() => window.desktopCalls.filter((call) => call.name === "ask").length === 6);
  const endpointRequest = await page.evaluate(() => window.desktopCalls.filter((call) => call.name === "ask").at(-1).payload.request);
  assert.deepEqual(endpointRequest.endpoint, {origin:"http://localhost:11434", model:"fixture-model", mode:"chat-completions", profile:"local", use_saved_credential:false});
  assert.equal(endpointRequest.offline, true);
  assert.equal(JSON.parse(endpointRequest.context).context, "");
  await page.evaluate(() => window.resolveDesktop({text:"Local endpoint reply", provenance:{backend:"openai"}, finish_reason:"stop"}));
  await page.getByText("Local endpoint reply", {exact:false}).waitFor();
  await page.getByLabel("Oakley endpoint profile", {exact:true}).fill("other");
  assert.equal(await page.getByRole("group", {name: "Allow this agent to receive my messages and what I share", exact: true}).getByRole("button", {name: "ON", exact: true}).getAttribute("aria-pressed"), "false");
  assert.equal(await page.locator('[role="log"]').textContent(), "");
  await page.getByRole("group", {name: "Use saved endpoint credential", exact: true}).getByRole("button", {name: "ON", exact: true}).click();
  assert.equal(await page.getByRole("group", {name: "Allow this agent to receive my messages and what I share", exact: true}).getByRole("button", {name: "ON", exact: true}).getAttribute("aria-pressed"), "false");
  await page.getByRole("group", {name: "Oakley connection", exact: true}).getByRole("button", {name: "Agent", exact: true}).click();
  await page.locator("#oakley-message").fill("Must remain local");
  await press(page.getByRole("group", {name: "Allow this agent to receive my messages and what I share", exact: true}).getByRole("button", {name: "ON", exact: true}));
  assert.equal(await send.isDisabled(), true, "Offline policy prevents starting an installed ACP agent");
  await page.getByRole("group", {name: "Offline (local endpoints only)", exact: true}).getByRole("button", {name: "OFF", exact: true}).click();
  if (process.env.ACORN_ACCEPT_DEFERRED_NEEDLE === "1") {
  await page.getByRole("group", {name: "Oakley connection", exact: true}).getByRole("button", {name: "Needle", exact: true}).click();
  assert.equal(await send.isDisabled(), true);
  await page.locator("#oakley-message").fill("Preview a local validation route");
  await press(page.getByRole("group", {name: "Allow this agent to receive my messages and what I share", exact: true}).getByRole("button", {name: "ON", exact: true}));
  await send.click();
  await page.waitForFunction(() => window.desktopCalls.filter(call => call.name === "ask").at(-1).payload.request.needle === true);
  const needleRequest = await page.evaluate(() => window.desktopCalls.filter(call => call.name === "ask").at(-1).payload.request);
  assert.equal(needleRequest.offline, true);
  assert.equal(needleRequest.endpoint, null);
  assert.equal(needleRequest.context, "");
  assert.deepEqual(needleRequest.turns, []);
  await page.evaluate(() => window.resolveDesktop({text:"Route preview only", provenance:{backend:"needle", preview:true}, finish_reason:"preview"}));
  await page.getByText("Route preview only", {exact:false}).waitFor();
  await page.getByRole("button", { name: "New conversation" }).click();
  }
  await page.locator("#oakley-message").press("Escape");
  assert.equal(await launcher.getAttribute("aria-expanded"), "false");
  await page.setViewportSize(defaultViewport);
  const navigation = await page.locator(".sidebar a.nav-item").evaluateAll(nodes => nodes.map(node => node.getAttribute("aria-label")));
  assert.equal(navigation[navigation.indexOf("Desktop") + 1], "Bot");
  const botLink = page.locator(".sidebar").getByRole("link", {name:"Bot",exact:true});
  assert.equal(await botLink.locator("svg.bot-icon .legacy-icon > *").count() > 0, true);
  await botLink.click();
  await page.getByRole("heading", {name:"Bot",exact:true}).waitFor();
  const botTab = (name) => page.getByRole("tablist", { name: "Bot section", exact: true }).getByRole("tab", {name,exact:true});
  for (const [name, heading] of [["Status","Bot status"],["Setup","Persistent GitLab bot"],["Services","Local daemon"]]) {
    await botTab(name).click();
    const panel = page.getByRole("tabpanel", {name,exact:true});
    await panel.waitFor();
    assert.equal(await panel.locator(":scope > details").first().evaluate(node => node.open), true);
    await panel.getByRole("heading", {name:heading,exact:true}).waitFor();
    if (name === "Services") assert.equal(await panel.locator(":scope > details").nth(1).evaluate(node => node.open), false);
    if (screenshots) await page.screenshot({path:resolve(screenshots, `${engine}-bot-${name.toLowerCase()}.png`),fullPage:true,animations:"disabled"});
  }
  assert.equal(await page.evaluate(() => window.desktopCalls.filter(call => call.name === "control_bot" && call.payload.request.kind === "connect").length), 0);
  await botTab("Status").click();
  const observation = page.getByRole("tabpanel", {name:"Status",exact:true});
  await observation.getByLabel("Bot origin", {exact:true}).fill("https://private-bot.example");
  await observation.getByLabel("Credential profile", {exact:true}).fill("observation");
  await botTab("Setup").click();
  await botTab("Status").click();
  assert.equal(await observation.getByLabel("Credential profile", {exact:true}).inputValue(), "observation");
  const connectBot = observation.getByRole("button", {name:"Connect / reconnect",exact:true});
  assert.equal(await connectBot.isDisabled(), true);
  await choice("Connect to this bot using the selected observation credential", "on").click();
  await connectBot.click();
  await observation.getByRole("status").filter({hasText:/^Connected$/}).waitFor();
  assert.deepEqual(await page.evaluate(() => window.desktopCalls.find(call => call.name === "control_bot" && call.payload.request.kind === "connect").payload.request), {kind:"connect",origin:"https://private-bot.example",profile:"observation",consent:true});
  await observation.getByRole("button", {name:"Disconnect",exact:true}).click();
  await page.getByRole("link", { name: "Desktop", exact: true }).click();
  assert.equal(await page.locator(".desktop-settings select, .desktop-settings input[type=checkbox]").count(), 0);
  const sections = page.locator(".desktop-settings > [role=tabpanel] > details.desktop-section");
  assert.equal(await sections.count(), 12);
  assert.equal(await page.getByRole("heading", {name:"Bot status",exact:true,includeHidden:true}).count(), 0);
  assert.equal(await page.getByRole("heading", {name:"Roadmap", exact:true, includeHidden:true}).count(), 0);
  assert.equal(await desktopTab("Files").getAttribute("aria-selected"), "true");
  for (const name of ["Files", "Models", "Integrations", "Automation"]) {
    await desktopTab(name).click();
    await page.getByRole("tabpanel", {name, exact:true}).waitFor();
    assert.equal(await desktopTab(name).getAttribute("aria-selected"), "true");
    assert.equal(await page.locator(".desktop-settings > [role=tabpanel]:visible").count(), 1);
    if (screenshots) await page.screenshot({path:resolve(screenshots, `${engine}-desktop-${name.toLowerCase()}.png`),fullPage:true,animations:"disabled"});
    const visibleSections = await sections.filter({visible:true}).all();
    for (const [index, section] of visibleSections.entries()) {
      const initiallyOpen = visibleSections.length <= 2 && index === 0;
      assert.equal(await section.evaluate(node => node.open), initiallyOpen, `${name}: only the first section in a small tab starts open`);
      if (!initiallyOpen) await section.locator(":scope > summary").click();
    }
    assert.deepEqual(await page.locator(".desktop-settings :is(summary,h2,h3,h4):visible").evaluateAll(nodes =>
      nodes.filter(node => !node.querySelector("svg.nav-icon .legacy-icon > *")).map(node => node.textContent.trim())), [], "Every visible section title has an icon");
    await page.setViewportSize({width: 390, height: 844});
    await page.waitForFunction(() => document.documentElement.scrollWidth <= window.innerWidth);
    await page.setViewportSize({width: 1280, height: 720});
  }
  assert.equal(await desktopTab("About").count(), 0);
  await desktopTab("Integrations").click();
  await page.getByRole("heading", {name: "CLI Companion", exact: true}).waitFor();
  assert.equal(await page.locator(".desktop-settings pre code:visible").textContent(), "acorn --version");
  assert.equal(await page.evaluate(() => window.desktopCalls.filter((call) => call.name === "companion_status").length), 0);
  await page.getByRole("button", { name: "Verify companion", exact: true }).click();
  await page.getByRole("status").filter({ hasText: "version and integrity verified" }).waitFor();
  await desktopTab("Files").click();
  await choice("Check standard", "raid").focus();
  await page.keyboard.press("Enter");
  await page.locator('[data-choice-group="Check standard"] button[data-value="raid"][aria-pressed="true"]').waitFor();
  await choice("Check standard", "rads").click();
  for (const section of await sections.filter({visible:true}).all()) {
    await section.locator(":scope > summary").click();
    assert.equal(await section.getAttribute("open"), null);
    await section.locator(":scope > summary").click();
  }
  assert.equal(await selectedChoice("Check standard"), "rads", "Collapsing sections preserves options");
  await page.setViewportSize({width: 390, height: 844});
  await page.waitForFunction(() => document.documentElement.scrollWidth <= window.innerWidth);
  await page.setViewportSize({width: 1280, height: 720});
  for (const [label, value] of [["Check standard", "rads"], ["Check source format", "json"]]) {
    assert.equal(await selectedChoice(label), value, `${label} displays its actual default on first mount`);
  }
  await desktopTab("Models").click();
  await desktopTab("Files").focus();
  await page.keyboard.press("Enter");
  assert.equal(await selectedChoice("Check standard"), "rads", "Switching tabs preserves entered options");
  for (const standard of ["acre", "cff", "czml", "datacite", "dcat", "dcmi", "huwise", "invenio", "kitfile", "modelkit", "rads", "raid", "text"]) {
    await choice("Check standard", standard).click();
    assert.equal(await category("Schema").isEnabled(), true, standard);
  }
  await choice("Check standard", "rads").click();
  assert.equal(await category("Crosswalk").isDisabled(), true);
  assert.equal(await category("Prose").getAttribute("aria-pressed"), "false");
  await category("All").click();
  assert.equal(await category("Prose").getAttribute("aria-pressed"), "true");
  assert.equal(await category("Crosswalk").getAttribute("aria-pressed"), "false");
  await category("All").click();
  await page.waitForFunction(() => [...document.querySelectorAll('[aria-label="Categories to run"] button')].every(button => button.getAttribute("aria-pressed") !== "true"));
  assert.equal(await page.locator('[aria-label="Categories to run"] button[aria-pressed="true"]').count(), 0);
  await category("All").click();
  await category("Prose").focus();
  await page.keyboard.press("Space");
  assert.equal(await category("Prose").getAttribute("aria-pressed"), "false");
  assert.equal(await category("Schema").getAttribute("aria-pressed"), "true");
  await page.getByRole("button", { name: "Check selected content", exact: true }).click();
  await page.getByText('"checks":', { exact: false }).waitFor();
  for (const state of ["executed", "skipped", "unsupported"]) {
    assert.ok((await page.locator('details:has(> summary:text-is("CLI report"))').textContent()).includes(`"state": "${state}"`));
  }
  const local = await page.evaluate(() => window.desktopCalls.find((call) => call.name === "run_local"));
  assert.deepEqual(local.payload.request.skip, ["prose", "crosswalk"]);
  assert.equal(local.payload.request.offline, true);
  assert.equal(local.payload.request.content, "{}");
  const report = page.locator('details:has(> summary:text-is("CLI report"))');
  const staleReport = page.getByRole("status").filter({hasText: "Check report is stale"});
  for (const file of [{path: "second.json", content: "{}"}, {path: "second.json", content: '{"changed":true}'}]) {
    await loadFile(file);
    await staleReport.waitFor();
    assert.equal(await report.count(), 0, "Changed selection or bytes hide the previous findings");
    await page.getByRole("button", {name: "Check selected content", exact: true}).click();
    await report.waitFor();
    assert.ok((await report.textContent()).includes(file.path), "Report identifies its original source");
  }
  await choice("Check source format", "jsonc").click();
  await staleReport.waitFor();
  assert.equal(await report.count(), 0, "Changed check settings hide the previous findings");
  await choice("Check source format", "json").click();
  await report.waitFor();
  await choice("Offline checks", "off").click();
  await staleReport.waitFor();
  assert.equal(await report.count(), 0, "Changing network mode invalidates the report");
  await choice("Offline checks", "on").click();
  await report.waitFor();
  const pickerExtensions = ["cff", "json", "jsonc", "jsonld", "json-ld", "md", "markdown", "rdf", "rdfxml", "rdf-xml", "toml", "ttl", "turtle", "txt", "yaml", "yml", "zonf"];
  assert.ok(pickerExtensions.length > 0);
  for (const extension of pickerExtensions) {
    const file = {path: `picker.${extension}`, content: "{}"};
    await loadFile(file);
    await page.getByText(`Selected: ${file.path}`, {exact: true}).first().waitFor();
  }
  await page.getByRole("button", {name: "Run local diagnostics", exact: true}).click();
  await report.waitFor();
  await loadFile({path: "example.json", content: "{}"});
  await page.getByText("Selected: example.json", {exact: true}).first().waitFor();
  assert.equal(await report.count(), 1, "Diagnostics remain independent of the selected file");
  assert.equal(await staleReport.count(), 0);
  await category("Prose").click();
  await page.evaluate(() => {window.localCancelled = true;});
  await page.getByRole("button", {name:"Check selected content", exact:true}).click();
  await report.filter({hasText:"Cancelled"}).waitFor();
  await page.evaluate(() => {window.localCancelled = false; window.localFailure = true;});
  await page.getByRole("button", {name:"Check selected content", exact:true}).click();
  await page.getByRole("alert").filter({hasText:"Selected Vale folder must contain"}).waitFor();
  await page.evaluate(() => {window.localFailure = false;});
  await category("Prose").click();
  await page.getByRole("button", {name:"Check selected content", exact:true}).click();
  await report.waitFor();
  await choice("Offline checks", "off").click();
  assert.equal(await page.getByRole("button", { name: "Check selected content", exact: true }).isDisabled(), true);
  await choice("Allow network checks using links in the selected content", "on").click();
  assert.equal(await page.getByRole("button", { name: "Check selected content", exact: true }).isEnabled(), true);
  await choice("Check source format", "yaml").click();
  assert.equal(await page.getByRole("button", { name: "Check selected content", exact: true }).isDisabled(), true, "Changed check options invalidate network consent");
  await desktopTab("Integrations").click();
  const selectMcp = page.getByRole("button", {name:"Select MCP configuration", exact:true});
  assert.equal(await selectMcp.isDisabled(), true);
  const trustMcp = choice("Trust this configuration to launch its configured processes or contact its servers", "on");
  await trustMcp.click();
  await page.evaluate(() => {window.cancelMcpSelection = true;});
  await selectMcp.click();
  await page.getByRole("status").filter({hasText:"MCP configuration selection cancelled"}).waitFor();
  await page.evaluate(() => {window.cancelMcpSelection = false;});
  await trustMcp.click();
  await selectMcp.click();
  await page.getByText("Configuration: fixture.acorn.json", {exact:true}).waitFor();
  const listMcp = page.getByRole("button", {name:"List MCP tools", exact:true});
  const callMcp = page.getByRole("button", {name:"Call MCP tool", exact:true});
  const consentMcp = choice("Allow this MCP server to receive the displayed tool arguments", "on");
  assert.equal(await listMcp.isDisabled(), true);
  await choice("MCP offline mode", "off").click();
  await consentMcp.click();
  await listMcp.click();
  const mcpReport = page.locator('details:has(> summary:text-is("MCP result"))');
  await mcpReport.waitFor();
  await page.getByLabel("MCP arguments", {exact:true}).fill('{"query":"fixture"}');
  assert.equal(await callMcp.isDisabled(), true, "Changed arguments require fresh MCP consent");
  assert.equal(await mcpReport.count(), 0);
  await choice("Use saved MCP endpoint credential", "on").click();
  await page.getByLabel("MCP credential profile", {exact:true}).fill("work");
  await consentMcp.click();
  await callMcp.click();
  await mcpReport.filter({hasText:"MCP fixture reply"}).waitFor();
  const mcpRequest = await page.evaluate(() => window.desktopCalls.filter(call => call.name === "run_mcp").at(-1).payload.request);
  assert.deepEqual(mcpRequest, {id:1, consent:true, offline:false, credential_profile:"work", operation:{kind:"call",server:"fixture",tool:"echo",arguments:{query:"fixture"}}});
  await page.evaluate(() => {window.mcpFailure = true;});
  await callMcp.click();
  await page.getByRole("alert").filter({hasText:"MCP operation failed"}).waitFor();
  assert.equal((await page.locator("body").textContent()).includes("synthetic-private-mcp-token"), false);
  await page.evaluate(() => {window.mcpFailure = false; window.mcpPending = true;});
  await callMcp.click();
  await page.getByRole("status").filter({hasText:"Running MCP operation"}).waitFor();
  await page.getByRole("button", {name:"Cancel MCP operation", exact:true}).click();
  await page.getByRole("alert").filter({hasText:"MCP operation failed"}).waitFor();
  await page.evaluate(() => {window.mcpPending = false;});
  await page.getByRole("link", {name: "Export", exact: true}).click();
  await page.getByRole("heading", {name: "Input", exact: true}).waitFor();
  await page.getByRole("heading", {name: "Results", exact: true}).waitFor();
  const exportContent = page.locator(".loaded-tree");
  await exportContent.locator(":scope > summary").click();
  for (const name of ["Choose file", "From URL", "From Template"]) {
    await exportContent.getByRole("button", {name, exact: false}).waitFor();
  }
  await exportContent.getByRole("button", {name: "From URL", exact: false}).click();
  await exportContent.getByLabel("File URL", {exact: true}).waitFor();
  await exportContent.getByRole("button", {name: "From Template", exact: false}).click();
  await exportContent.getByRole("region", {name: "Project templates"}).waitFor();
  await exportContent.locator(":scope > summary").click();
  const exportSettings = page.locator(".tool-settings");
  assert.equal(await exportSettings.getAttribute("open"), null);
  const preparePdf = page.getByRole("button", {name: "Prepare export", exact: true});
  assert.equal(await preparePdf.isEnabled(), true, "PDF can be prepared without opening Settings or manually checking the renderer");
  assert.equal(await choice("Output", "pdf").isVisible(), true);
  assert.equal(await choice("Output", "powerpoint").isVisible(), true);
  if (screenshots) await page.screenshot({path:resolve(screenshots, `${engine}-export.png`),fullPage:true,animations:"disabled"});
  await page.setViewportSize({width:390,height:844});
  await page.waitForFunction(() => getComputedStyle(document.querySelector("main")).marginLeft === "0px");
  if (screenshots) await page.screenshot({path:resolve(screenshots, `${engine}-export-narrow.png`),fullPage:true,animations:"disabled"});
  const widths = await page.evaluate(() => ({page:document.documentElement.scrollWidth, viewport:innerWidth}));
  assert.ok(widths.page <= widths.viewport, `Export fits a narrow screen: ${JSON.stringify(widths)}`);
  await page.setViewportSize({width:1280,height:720});
  await preparePdf.click();
  await page.getByRole("button", {name: "Save prepared export", exact: true}).waitFor();
  assert.equal(await page.evaluate(() => window.desktopCalls.filter(call => call.name === "renderer_status").length), 0);
  await exportSettings.locator(":scope > summary").click();
  for (const [label, value] of [["Output", "pdf"], ["Source", "json"], ["Document", "fact-sheet"]]) {
    assert.equal(await selectedChoice(label), value);
  }
  assert.equal(await preparePdf.isEnabled(), true);
  await page.getByRole("button", {name: "Check PDF renderer", exact: true}).click();
  await page.getByRole("status").filter({hasText: "No supported renderer"}).waitFor();
  assert.equal(await preparePdf.isEnabled(), true, "Optional renderer diagnostics do not gate native preparation");
  await page.evaluate(() => {window.rendererReady = true;});
  await page.getByRole("button", {name: "Check PDF renderer", exact: true}).click();
  await page.getByRole("status").filter({hasText: "Installed Chrome"}).waitFor();
  await preparePdf.click();
  const savePdf = page.getByRole("button", {name: "Save prepared export", exact: true});
  await savePdf.waitFor();
  assert.equal(await savePdf.isEnabled(), true);
  const exportRequest = await page.evaluate(() => window.desktopCalls.find(call => call.name === "prepare_export").payload.request);
  assert.equal(exportRequest.content, "{}");
  assert.equal(exportRequest.target, "fact-sheet");
  assert.equal(exportRequest.since, null);
  assert.equal(Object.hasOwn(exportRequest, "path"), false);
  await choice("ASPECT labels", "on").click();
  assert.equal(await savePdf.isDisabled(), true, "Changed export options invalidate the prepared snapshot");
  await preparePdf.click();
  await savePdf.click();
  await page.getByRole("status").filter({hasText: "Save cancelled"}).waitFor();
  assert.equal(await savePdf.count(), 0);
  await preparePdf.click();
  await page.getByRole("button", {name: "Discard prepared export", exact: true}).click();
  assert.equal(await savePdf.count(), 0);
  assert.equal(await page.evaluate(() => window.desktopCalls.filter(call => call.name === "discard_export").length), 1);
  await choice("Output", "docx").click();
  assert.equal(await selectedChoice("Document"), "updates");
  await page.getByLabel("Updates since", {exact: true}).fill("2020-01-01T00:00:00Z");
  await preparePdf.click();
  await savePdf.waitFor();
  const docx = await page.evaluate(() => window.desktopCalls.filter(call => call.name === "prepare_export").at(-1).payload.request);
  assert.equal(docx.format, "docx");
  assert.equal(docx.target, "updates");
  assert.equal(docx.show_aspect_labels, false);
  assert.equal(await page.getByRole("button", {name: "Check PDF renderer"}).count(), 0);
  await choice("Output", "powerpoint").click();
  await page.getByText("Prepare export opens a native picker", {exact:false}).waitFor();
  assert.equal(await selectedChoice("Document"), "fact-sheet");
  assert.equal(await savePdf.isDisabled(), true);
  await preparePdf.click();
  await savePdf.waitFor();
  await page.evaluate(() => {window.cancelReference = true;});
  await preparePdf.click();
  await page.getByRole("alert").filter({hasText: "Reference selection cancelled"}).waitFor();
  assert.equal(await savePdf.count(), 0);
  await preparePdf.click();
  await savePdf.waitFor();
  const pptx = await page.evaluate(() => window.desktopCalls.filter(call => call.name === "prepare_export").at(-1).payload.request);
  assert.equal(pptx.format, "powerpoint");
  assert.equal(Object.hasOwn(pptx, "reference"), false);
  await exportSettings.locator(":scope > summary").click();
  const yaml = "meta:\n  identifier: yaml-export-fixture\n";
  await loadFile({path:"activity.yaml", content:yaml});
  await page.waitForFunction(() => document.querySelector('[data-choice-group="Source"] button[data-value="yaml"][aria-pressed="true"]'));
  for (const format of ["pdf", "powerpoint"]) {
    await choice("Output", format).click();
    assert.equal(await exportSettings.getAttribute("open"), null);
    await preparePdf.click();
    await savePdf.waitFor();
    const request = await page.evaluate(() => window.desktopCalls.filter(call => call.name === "prepare_export").at(-1).payload.request);
    assert.equal(request.source_format, "yaml");
    assert.equal(request.content, yaml);
    assert.equal(request.format, format);
  }
  const projectFiles = [
    {path: "project/index.json", content: '{"meta":{"identifier":"snapshot-fixture"}}'},
    {path: "project/notes.md", content: "# Snapshot fixture\n"},
  ];
  await page.evaluate((files) => {
    const channel = new BroadcastChannel("acorn.v1.message.workspace");
    channel.postMessage({sender: "desktop-smoke", payload: {files, selected: files[0].path, validations: {}, skipped: 0}});
    channel.close();
  }, projectFiles);
  await page.locator(".sidebar").getByRole("link", {name: "Settings", exact: true}).click();
  const projectData = page.locator("#app-data");
  await projectData.waitFor();
  if (!(await projectData.evaluate((node) => node.open))) await projectData.locator(":scope > summary").click();
  await projectData.getByText("2 files", {exact: false}).waitFor();
  await projectData.getByRole("button", {name: "Download open workspace", exact: true}).waitFor();
  assert.equal(await projectData.getByRole("button", {name: "Download current project ZIP"}).count(), 0, "Desktop offers no browser ZIP download, which its webview may cancel");
  await projectData.getByRole("link", {name: "Save project folder", exact: false}).click();
  await page.getByRole("heading", {name: "Workspace folder", exact: true}).waitFor();
  const snapshot = page.locator("section.card").filter({has: page.getByRole("heading", {name: "Workspace folder", exact: true})});
  await snapshot.getByText("Review snapshot files", {exact: true}).click();
  assert.deepEqual(await snapshot.locator("li").allTextContents(), projectFiles.map(({path}) => path));
  const snapshotCalls = () => page.evaluate(() => window.desktopCalls.filter(({name}) => name === "save_snapshot").map(({payload}) => payload));
  const saveSnapshot = snapshot.getByRole("button", {name: "Save snapshot folder…", exact: true});
  const confirmSnapshot = choice("Save these reviewed files as a new local snapshot", "on");
  assert.equal(await saveSnapshot.isDisabled(), true, "Saving a project needs explicit confirmation");
  assert.equal((await snapshotCalls()).length, 0, "Reviewing project files never opens a native dialog");
  await confirmSnapshot.click();
  await saveSnapshot.click();
  await snapshot.getByRole("status").filter({hasText: "Saved captured snapshot in acorn-snapshot-fixture"}).waitFor();
  assert.deepEqual((await snapshotCalls()).map(({files}) => files.map(({path, content}) => ({path, content}))), [projectFiles], "Every loaded file reaches the native save");
  await page.evaluate(() => {window.snapshotCancelled = true;});
  await confirmSnapshot.click();
  await saveSnapshot.click();
  await snapshot.getByRole("status").filter({hasText: "Snapshot save cancelled"}).waitFor();
  await page.evaluate(() => {window.snapshotCancelled = false; window.snapshotFailure = true;});
  await confirmSnapshot.click();
  await saveSnapshot.click();
  await snapshot.getByRole("alert").filter({hasText: "Snapshot save worker stopped"}).waitFor();
  assert.equal(await snapshot.getByRole("status").count(), 0, "A failed save never reports success");
  await page.evaluate(() => {window.snapshotFailure = false;});
  // The shell gives a popout window the Tauri globals but no permission to call anything.
  await page.context().addInitScript(() => {
    if (window.opener) {
      window.__TAURI_INTERNALS__ = {};
      window.deniedCalls = [];
      window.__TAURI__ = {core: {invoke: (name) => { window.deniedCalls.push(name); return Promise.reject(new Error("not allowed on window main-created-0")); }}};
    }
  });
  await page.locator(".sidebar").getByRole("link", {name: "Review", exact: true}).click();
  await page.locator("#content-editor").waitFor();
  const popoutOpened = page.waitForEvent("popup");
  await page.locator(".code-editor:has(#content)").getByRole("button", {name: "Open code editor in new window", exact: true}).click();
  const popout = await popoutOpened;
  popout.on("pageerror", (error) => { if (!benign(error.message)) errors.push(error.message); });
  await popout.locator("#content-editor").waitFor();
  await page.getByText("Code editor is open in another window.", {exact: true}).waitFor();
  assert.equal(await popout.getByRole("button", {name: /Open code editor in new/}).count(), 0, "A popout cannot open another window, so it offers none");
  assert.equal(await popout.getByRole("button", {name: "From URL", exact: false}).count(), 0, "URL loading stays in the main window");
  await popout.locator("#content-editor").fill('{"popout": "edited"}');
  await page.waitForFunction(() => document.getElementById("content")?.value === '{"popout": "edited"}');
  await popout.evaluate(() => window.acornDownload("popout bytes", "popout.json"));
  await page.waitForFunction(() => window.desktopCalls.some(({name, payload}) => name === "save_text" && payload.content === "popout bytes"));
  assert.deepEqual(await popout.evaluate(() => window.deniedCalls), [], "A popout never calls a native command itself");
  await popout.close();
  await page.locator(".editor-popout-placeholder").waitFor({state: "detached"});
  assert.equal(await page.locator("#content").inputValue(), '{"popout": "edited"}', "Closing the popout keeps its edits in the main window");
  const fetches = () => page.evaluate(() => window.desktopCalls.filter(({name}) => name === "fetch_file").map(({payload}) => payload.url));
  const urlSource = page.locator("details.loaded-tree");
  if (await urlSource.getAttribute("open") === null) await urlSource.locator(":scope > summary").click();
  await urlSource.getByRole("button", {name: "From URL", exact: false}).click();
  await urlSource.locator(".source-tips > summary").click();
  await urlSource.getByText("The link must lead straight to the file, without a redirect.", {exact: false}).waitFor();
  await urlSource.getByLabel("File URL", {exact: true}).fill("https://example.org/activity.json");
  assert.deepEqual(await fetches(), [], "Typing a URL fetches nothing");
  for (const failure of ["Remote document exceeds 2 MiB", "Remote document fetch failed; verify the URL, origin and access. Redirects are refused."]) {
    await page.evaluate((message) => {window.fetchFailure = message;}, failure);
    await urlSource.getByLabel("File URL", {exact: true}).press("Enter");
    await urlSource.getByRole("alert").filter({hasText: `${failure.replace(/\.$/, "")}. Current content is unchanged.`}).waitFor();
    assert.equal(await page.locator("#content").inputValue(), '{"popout": "edited"}', "A failed load keeps the current content");
    await page.waitForFunction(() => document.activeElement === document.querySelector(".url-file-loader input"), null, {timeout: 5000});
  }
  await page.evaluate(() => {window.fetchFailure = ""; window.fetchPending = true;});
  await urlSource.getByRole("button", {name: "Load URL", exact: true}).click();
  await urlSource.locator(".url-file-loader").getByRole("button", {name: "Cancel", exact: true}).click();
  await urlSource.getByRole("status").filter({hasText: "cancelled"}).waitFor();
  assert.equal(await page.evaluate(() => window.desktopCalls.at(-1).name), "cancel_fetch", "Cancel stops the native fetch without waiting for its answer");
  await page.evaluate(() => {window.fetchPending = false;});
  await urlSource.getByRole("button", {name: "Load URL", exact: true}).click();
  await page.waitForFunction(() => document.getElementById("content")?.value === '{"from":"url"}');
  assert.deepEqual(await fetches(), Array(4).fill("https://example.org/activity.json"));
  await page.getByRole("link", {name: "Desktop", exact: true}).click();
  await desktopTab("Integrations").click();
  await page.locator(".desktop-section > summary").evaluateAll(nodes => nodes.forEach(node => { node.parentElement.open = true; }));
  const credential = page.getByLabel("Protected credential", {exact: true});
  const saveCredential = page.getByRole("button", {name: "Save or replace credential", exact: true});
  const deleteCredential = page.getByRole("button", {name: "Delete credential", exact: true});
  assert.equal(await page.evaluate(() => window.desktopCalls.filter(call => call.name === "credential_status").length), 0);
  await page.getByRole("button", {name: "Check credential status", exact: true}).click();
  await page.getByRole("status").filter({hasText: "No protected credential is stored"}).waitFor();
  assert.equal(await credential.getAttribute("type"), "password");
  assert.equal(await deleteCredential.isDisabled(), true);
  await credential.fill("synthetic-secret-must-not-echo");
  assert.equal(await saveCredential.isDisabled(), true);
  await choice("Store or replace this credential for the displayed provider, origin and profile", "on").click();
  await saveCredential.click();
  await page.getByRole("status").filter({hasText: "Credential saved in the protected store"}).waitFor();
  assert.equal(await credential.inputValue(), "");
  assert.equal(await deleteCredential.isEnabled(), true);
  assert.equal((await page.locator("body").textContent()).includes("synthetic-secret-must-not-echo"), false);
  assert.equal(await page.evaluate(() => JSON.stringify({...localStorage,...sessionStorage}).includes("synthetic-secret-must-not-echo")), false);
  await page.getByLabel("Credential origin", {exact: true}).fill("https://other.example");
  assert.equal(await deleteCredential.isDisabled(), true, "Changing scope invalidates saved status");
  assert.equal(await saveCredential.isDisabled(), true);
  await page.getByLabel("Credential origin", {exact: true}).fill("https://github.com");
  await deleteCredential.click();
  await page.getByRole("status").filter({hasText: "Credential deleted from the protected store"}).waitFor();
  await page.evaluate(() => {window.credentialUnavailable = true;});
  await credential.fill("synthetic-secret-must-not-echo");
  await choice("Store or replace this credential for the displayed provider, origin and profile", "on").click();
  await saveCredential.click();
  await page.getByRole("alert").filter({hasText: "Credential save failed"}).waitFor();
  assert.equal((await page.locator("body").textContent()).includes("synthetic-secret-must-not-echo"), false);
  assert.equal(await credential.inputValue(), "");
  await page.goto(`http://127.0.0.1:${server.address().port}${prefix}/skill`);
  const openInstall = async () => {
    const card = page.getByRole("tabpanel").locator(".skill-install");
    if (!(await card.evaluate((details) => details.open))) await card.locator(":scope > summary").click();
  };
  await openInstall();
  const saveSkill = page.getByRole("button", {name: "Download SKILL.md", exact: true});
  await saveSkill.waitFor();
  await page.evaluate(() => {
    window.skillNotices = [];
    window.acornChrome.notifications.notify = (message, kind) => window.skillNotices.push({message, kind});
  });
  await saveSkill.click();
  await page.waitForFunction(() => window.skillNotices.some(({message}) => message === "Saved selected file."));
  const expectedSkill = await readFile(`${root}/skills/acorn/SKILL.md`, "utf8");
  assert.deepEqual(await page.evaluate(() => window.desktopCalls.find(({name}) => name === "save_text").payload), {content: expectedSkill, filename: "SKILL.md"});
  await page.evaluate(() => {window.skillNotices = []; window.saveTextCancelled = true;});
  await saveSkill.click();
  await page.waitForFunction(() => window.desktopCalls.filter(({name}) => name === "save_text").length === 2);
  assert.deepEqual(await page.evaluate(() => window.skillNotices), [], "Cancelled native save produces no success notice");
  await page.evaluate(() => {window.saveTextCancelled = false; window.saveTextFailure = true;});
  await saveSkill.click();
  await page.waitForFunction(() => window.skillNotices.length === 1);
  assert.deepEqual(await page.evaluate(() => window.skillNotices), [{message: "Save unavailable. Copy the result instead.", kind: "warning"}]);
  assert.equal((await page.locator("body").textContent()).includes("synthetic-private-save-path"), false);
  const skillManifest = JSON.parse(await readFile(`${root}/skills/acorn/manifest.json`, "utf8"));
  const saveArchive = page.getByRole("button", {name: "Download skill folder", exact: true});
  await page.evaluate(() => {window.skillNotices = [];});
  await saveArchive.click();
  await page.waitForFunction(() => window.skillNotices.some(({message}) => message.startsWith("Skill archive saved.")));
  assert.deepEqual(await page.evaluate(() => window.desktopCalls.find(({name}) => name === "save_skill_archive").payload), {
    skill: "acorn", version: skillManifest.appVersion, sha256: skillManifest.archive.sha256,
  });
  await page.evaluate(() => {window.skillNotices = []; window.skillArchiveCancelled = true;});
  await saveArchive.click();
  await page.waitForFunction(() => window.desktopCalls.filter(({name}) => name === "save_skill_archive").length === 2);
  assert.deepEqual(await page.evaluate(() => window.skillNotices), [], "Cancelled archive save produces no success notice");
  await page.evaluate(() => {window.skillArchiveCancelled = false; window.skillArchiveFailure = true;});
  await saveArchive.click();
  await page.waitForFunction(() => window.skillNotices.length === 1);
  assert.deepEqual(await page.evaluate(() => window.skillNotices), [{message: "Could not export the bundled Skill archive. Reload the matching app and try again.", kind: "warning"}]);
  await page.evaluate(() => {window.skillArchiveFailure = false; window.skillNotices = [];});
  const diagramsTab = page.getByRole("tab", {name: "Diagrams", exact: true});
  await page.getByRole("tab", {name: "ACORN", exact: true}).focus();
  await page.keyboard.press("End");
  assert.equal(await diagramsTab.getAttribute("aria-selected"), "true");
  await page.getByRole("heading", {name: "🚦 Example workflow map"}).waitFor();
  const diagramsManifest = JSON.parse(await readFile(`${root}/skills/diagrams/manifest.json`, "utf8"));
  await openInstall();
  await saveArchive.click();
  await page.waitForFunction(() => window.desktopCalls.some(({name, payload}) => name === "save_skill_archive" && payload.skill === "diagrams"));
  assert.deepEqual(await page.evaluate(() => window.desktopCalls.findLast(({name}) => name === "save_skill_archive").payload), {
    skill: "diagrams", version: diagramsManifest.appVersion, sha256: diagramsManifest.archive.sha256,
  });
  const praxisTab = page.getByRole("tab", {name: "Praxis", exact: true});
  await diagramsTab.focus();
  await page.keyboard.press("ArrowLeft");
  assert.equal(await praxisTab.getAttribute("aria-selected"), "true");
  await page.getByRole("heading", {name: "📏 Rubric rules"}).waitFor();
  const praxisManifest = JSON.parse(await readFile(`${root}/skills/praxis/manifest.json`, "utf8"));
  await openInstall();
  await saveArchive.click();
  await page.waitForFunction(() => window.desktopCalls.some(({name, payload}) => name === "save_skill_archive" && payload.skill === "praxis"));
  assert.deepEqual(await page.evaluate(() => window.desktopCalls.findLast(({name}) => name === "save_skill_archive").payload), {
    skill: "praxis", version: praxisManifest.appVersion, sha256: praxisManifest.archive.sha256,
  });
  const web = await browser.newPage();
  await web.goto(`http://127.0.0.1:${server.address().port}${prefix}/host`);
  await web.getByRole("heading", { name: "Desktop features unavailable in this browser" }).waitFor();
  assert.equal(await web.getByRole("button", { name: "Verify companion" }).count(), 0);
  await web.goto(`http://127.0.0.1:${server.address().port}${prefix}/bot`);
  await web.getByText("Bot controls require the ACORN desktop application.", {exact:true}).waitFor();
  assert.equal(await web.getByRole("heading", {name:"Bot status",exact:true}).count(), 0);
  assert.equal(await web.locator(".sidebar").getByRole("link", {name:"Bot",exact:true}).count(), 0);
  await web.goto(`http://127.0.0.1:${server.address().port}${prefix}/format`);
  const portable = await runPortableFormat(web);
  assert.equal(await web.getByRole("region", { name: "Desktop formatting" }).count(), 0);
  await web.close();

  await page.locator('.sidebar a[title="Desktop"]').click();
  await desktopTab("Files").click();
  assert.equal(await page.getByRole("heading", { name: "Format configuration", exact: true }).count(), 0);
  await page.getByRole("link", { name: "Format configuration or enrich metadata" }).click();
  assert.equal(new URL(page.url()).pathname, `${prefix}/format`);
  const desktopFormat = page.getByRole("region", { name: "Desktop formatting" });
  const configurationCard = desktopFormat.locator("details").filter({ has: page.getByRole("heading", { name: "Format configuration", exact: true }) });
  const enrichmentCard = desktopFormat.locator("details").filter({ has: page.getByRole("heading", { name: "Enrich metadata", exact: true }) });
  // The editor finishes loading and the new page's heading takes the focus first, so that the key reaches the section.
  await page.locator(".code-editor.cm-ready").first().waitFor();
  await page.waitForFunction(() => document.activeElement?.matches("h1.page-title"));
  await configurationCard.locator(":scope > summary").press("Enter");
  await configurationCard.getByRole("button", { name: "Use selected content" }).waitFor();
  await enrichmentCard.locator(":scope > summary").click();
  assert.equal(await runPortableFormat(page), portable);
  await page.waitForFunction(() => window.formatTools.has("acorn_format_metadata"));
  const webmcp = await page.evaluate(async (content) => {
    const before = window.desktopCalls.length;
    const tool = window.formatTools.get("acorn_format_metadata");
    const request = { content, standard: "research-activity-data", format: "json" };
    const denied = await tool.execute({ ...request, destination: "native.json" });
    const formatted = await tool.execute(request);
    return { denied, formatted, calls: window.desktopCalls.slice(before), readOnly: tool.annotations.readOnlyHint };
  }, formatFixture);
  assert.equal(webmcp.denied.error.code, "invalid_arguments");
  assert.equal(webmcp.formatted.result.content.replaceAll("\r\n", "\n"), portable);
  assert.deepEqual(webmcp.calls, []);
  assert.equal(webmcp.readOnly, true);

  const configurationSource = { path: "fixture.acorn.json", content: '{"offline":true}' };
  const configurationInput = configurationCard.getByRole("textbox", { name: "Configuration", exact: true });
  const useSelected = configurationCard.getByRole("button", { name: "Use selected content" });
  const previewConfig = configurationCard.getByRole("button", { name: "Preview formatting" });
  const saveConfig = configurationCard.getByRole("button", { name: "Save formatted copy…" });
  await loadFile(configurationSource);
  await enrichmentCard.getByText(`Source: ${configurationSource.path}`, { exact: true }).waitFor();
  await useSelected.click();
  await configurationCard.getByText(`Source: ${configurationSource.path}`, { exact: true }).waitFor();
  assert.equal(await configurationInput.inputValue(), configurationSource.content);
  await page.evaluate(() => { window.formatPending = true; });
  await previewConfig.click();
  await page.waitForFunction(() => typeof window.cancelFormat === "function");
  await configurationCard.getByRole("button", { name: "Cancel formatting" }).click();
  await configurationCard.getByRole("status").filter({ hasText: "Configuration formatting cancelled." }).waitFor();
  assert.equal(await saveConfig.count(), 0);
  await page.evaluate(() => { window.formatPending = false; window.formatFailure = true; });
  await previewConfig.click();
  await configurationCard.getByRole("alert").filter({ hasText: "companion is unavailable" }).waitFor();
  await page.evaluate(() => { window.formatFailure = false; });
  await previewConfig.click();
  await saveConfig.waitFor();
  assert.equal(await saveConfig.isDisabled(), true);
  assert.deepEqual(await page.evaluate(() => window.desktopCalls.filter(({ name, payload }) => name === "run_local" && payload.request.kind === "configuration").at(-1).payload), {
    request: { kind: "configuration", request: { content: configurationSource.content, format: "json" } },
  });
  await choice("Accept this formatted copy", "on").click();
  await loadFile({ ...configurationSource, content: '{"offline":false}' });
  await configurationCard.getByRole("status").filter({ hasText: "The selected source changed" }).waitFor();
  assert.equal(await saveConfig.count(), 0);
  assert.equal(await previewConfig.isDisabled(), true);
  await loadFile({ ...configurationSource, path: "second.acorn.json" });
  await enrichmentCard.getByText("Source: second.acorn.json", { exact: true }).waitFor();
  await useSelected.click();
  await previewConfig.click();
  await choice("Accept this formatted copy", "on").click();
  await page.evaluate(() => { window.skillNotices = []; window.saveTextFailure = false; window.saveTextCancelled = true; });
  await saveConfig.click();
  assert.deepEqual(await page.evaluate(() => window.desktopCalls.filter(({ name }) => name === "save_text").at(-1).payload), { content: '{\n  "offline": true\n}', filename: "acorn-formatted.json" });
  assert.equal(await configurationInput.inputValue(), configurationSource.content);
  assert.deepEqual(await page.evaluate(() => window.skillNotices), [], "Cancelling native Save produces no success notice");
  await page.evaluate(() => { window.saveTextCancelled = false; });
  await saveConfig.click();
  await page.waitForFunction(() => window.skillNotices.some(({ message }) => message === "Saved selected file."));

  const researchSource = { path: "fixture-rad.json", content: formatFixture };
  await loadFile(researchSource);
  await enrichmentCard.getByText(`Source: ${researchSource.path}`, { exact: true }).waitFor();
  await enrichmentCard.getByRole("button", { name: "OpenAlex", exact: true }).click();
  await enrichmentCard.getByText("Save the OpenAlex API key", { exact: false }).waitFor();
  const profile = enrichmentCard.getByRole("textbox", { name: "OpenAlex profile" });
  const allowLookups = choice("Allow these provider lookups and CLI cache/audit updates", "on");
  const previewEnrichment = enrichmentCard.getByRole("button", { name: "Preview enrichment" });
  const addEnriched = enrichmentCard.getByRole("button", { name: "Add enriched copy" });
  const saveEnriched = enrichmentCard.getByRole("button", { name: "Save enriched copy…" });
  assert.equal(await previewEnrichment.isDisabled(), true);
  await allowLookups.click();
  await profile.fill("fixture");
  assert.equal(await previewEnrichment.isDisabled(), true);
  await page.evaluate(() => { window.enrichmentFailure = true; });
  await allowLookups.click();
  await previewEnrichment.click();
  await enrichmentCard.getByRole("alert").filter({ hasText: "Save an OpenAlex API key" }).waitFor();
  await page.evaluate(() => {
    const report = {
      decisions: [],
      invalid: [],
      steps: [
        { capability: "vocabulary", changed: ["meta.technology"], conflicts: [], failures: [] },
        { capability: "ror", changed: [], conflicts: ["Fixture value differs"], failures: ["Fixture service is down"] },
      ],
      unresolved: [{ path: "sections.mission", reason: "missing" }],
    };
    const proposal = { path: "sections.mission", values: ["maps river levels to warn towns about floods"], confidence: "quoted", excerpt: "The team maps river levels to warn towns about floods." };
    window.enrichmentFailure = false;
    window.lookupReview = { assistance: "not-requested", nextActions: [], report };
    window.assistedReview = { assistance: { answered: { proposals: [proposal], rejected: [] } }, nextActions: [], report };
  });
  await allowLookups.click();
  await previewEnrichment.click();
  await addEnriched.waitFor();
  assert.equal(await addEnriched.isDisabled(), true);
  assert.equal(await saveEnriched.isDisabled(), true);
  assert.deepEqual(await page.evaluate(() => window.desktopCalls.filter(({ name, payload }) => name === "run_local" && payload.request.kind === "enrich").at(-1).payload), {
    request: { kind: "enrich", request: { content: researchSource.content, format: "json", providers: ["ror", "openalex"], consent: true, openalex_profile: "fixture", orcid_profile: null, assistant: null } },
  });
  for (const text of ["vocabulary: meta.technology", "ror: Fixture value differs", "ror: Fixture service is down", "sections.mission"])
    await enrichmentCard.getByRole("listitem").filter({ hasText: text }).waitFor();
  assert.equal(await enrichmentCard.getByText("Proposals from the model").count(), 0, "No model is used unless it is turned on");
  await choice("Accept this enriched copy", "on").click();
  await profile.fill("changed");
  await enrichmentCard.getByRole("status").filter({ hasText: "Source, provider or model selection changed" }).waitFor();
  assert.equal(await addEnriched.count(), 0);
  await allowLookups.click();
  await previewEnrichment.click();
  await choice("Accept this enriched copy", "on").click();
  await saveEnriched.click();
  assert.deepEqual(await page.evaluate(() => window.desktopCalls.filter(({ name }) => name === "save_text").at(-1).payload), {
    content: researchSource.content.replace('"identifier":', '"identifier": '), filename: "enriched-copy.json",
  });
  // A proposal stays out of the copy until it is accepted, and changing that choice withdraws the acceptance.
  const mission = "maps river levels to warn towns about floods";
  const draft = JSON.parse(researchSource.content);
  draft.sections = { mission: "", challenge: "", approach: [], impact: [], research: { focus: "", areas: [] } };
  const draftSource = { path: "draft-rad.json", content: JSON.stringify(draft, null, 2) };
  await loadFile(draftSource, [{ path: "notes.txt", content: `The team ${mission}.` }]);
  await enrichmentCard.getByText(`Source: ${draftSource.path}`, { exact: true }).waitFor();
  await choice("Ask a model about empty text fields", "on").click();
  const allowModel = choice("Allow these provider lookups and CLI cache/audit updates, and share the evidence with the displayed model", "on");
  assert.equal(await allowModel.isDisabled(), true, "A model needs a name and an evidence document");
  await enrichmentCard.getByLabel("Evidence document").selectOption("notes.txt");
  await enrichmentCard.getByRole("textbox", { name: "Model", exact: true }).fill("fixture-model");
  await allowModel.click();
  await previewEnrichment.click();
  await enrichmentCard.getByText("Proposals from the model").waitFor();
  assert.deepEqual(await page.evaluate(() => window.desktopCalls.filter(({ name, payload }) => name === "run_local" && payload.request.kind === "enrich").at(-1).payload.request.request.assistant), {
    endpoint: { origin: "http://127.0.0.1:11434", model: "fixture-model", mode: "chat-completions", offline: true }, evidence: `The team ${mission}.`, profile: null,
  });
  await choice("Accept this enriched copy", "on").click();
  await saveEnriched.click();
  const savedCopy = async () => JSON.parse(await page.evaluate(() => window.desktopCalls.filter(({ name }) => name === "save_text").at(-1).payload.content));
  assert.equal((await savedCopy()).sections.mission, "");
  await choice("Accept this mission", "on").click();
  assert.equal(await saveEnriched.isDisabled(), true, "Accepting a proposal needs a new review of the copy");
  await choice("Accept this enriched copy", "on").click();
  await saveEnriched.click();
  assert.equal((await savedCopy()).sections.mission, mission);
  await choice("Accept this mission", "off").click();
  await choice("Accept this enriched copy", "on").click();
  await saveEnriched.click();
  assert.equal((await savedCopy()).sections.mission, "");
  if (screenshots) await enrichmentCard.screenshot({ path: `${screenshots}/desktop-enrichment-${engine}.png` });
  await addEnriched.click();
  await enrichmentCard.getByRole("status").filter({ hasText: /Added \d{4}-\d{2}-\d{2}\/enriched-copy(\/index)?\.json/ }).waitFor();
  await page.setViewportSize({ width: 390, height: 700 });
  // The sidebar slides away across the narrow breakpoint; measure once its transitions finish.
  await page.waitForFunction(() => document.getAnimations().filter((animation) => animation instanceof CSSTransition).every((animation) => animation.playState !== "running"));
  const overflow = await page.evaluate(() => ({ page: document.documentElement.scrollWidth, viewport: innerWidth, region: Math.ceil(document.querySelector('[aria-label="Desktop formatting"]').getBoundingClientRect().right) }));
  assert.ok(overflow.page <= overflow.viewport && overflow.region <= overflow.viewport, `Desktop Format fits a narrow viewport: ${JSON.stringify(overflow)}`);
  assert.deepEqual(errors, []);
  console.log(
    "Desktop fixture smoke passed: Oakley consent/reply/cancel, companion status, file loading and workspace updates, sliding choices and keyboard selection, responsive Desktop tabs and section icons, preserved tab state, JSON/YAML document exports without opening Settings, responsive layout, sidebar visibility and release link, category controls, local report source/content/settings freshness, diagnostics independence, consent freshness, export readiness/staleness/cancel/discard, DOCX options, PowerPoint reference cancellation, protected credential consent/scope/delete/redaction, native Skill bytes/cancel/failure, desktop Format review and browser/WebMCP isolation.",
  );
} finally {
  await browser.close();
  await new Promise((done) => server.close(done));
}
