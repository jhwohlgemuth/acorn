import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium } from "playwright";

const root = resolve(process.argv[2]);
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
  .map((match) => `'sha256-${createHash("sha256").update(match[1]).digest("base64")}'`)
  .join(" ");
const csp = configuration.app.security.csp.replace("script-src ", `script-src ${scriptHashes} `);
const server = createServer(async (request, response) => {
  const file = resolve(root, `.${new URL(request.url, "http://localhost").pathname}`);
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
const browser = await chromium.launch();
try {
  const page = await browser.newPage();
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (message.type() === "error" && /Content Security Policy|Refused/.test(message.text()))
      errors.push(message.text());
  });
  await page.addInitScript(() => {
    window.__TAURI_INTERNALS__ = {};
    window.desktopCalls = [];
    window.rendererReady = false;
    window.exportId = 0;
    window.credentialStored = false;
    window.credentialUnavailable = false;
    window.__TAURI__ = {
      core: {
        invoke: (name, payload) => {
          window.desktopCalls.push({ name, payload });
          if (name === "save_text") {
            if (window.saveTextFailure) return Promise.reject(new Error("synthetic-private-save-path"));
            return Promise.resolve(!window.saveTextCancelled);
          }
          if (["credential_status", "save_credential", "delete_credential"].includes(name)) {
            if (window.credentialUnavailable) return Promise.reject(new Error("synthetic-secret-must-not-echo"));
            if (name === "save_credential") window.credentialStored = true;
            if (name === "delete_credential") window.credentialStored = false;
            return Promise.resolve({scope: payload.scope ?? payload.request.scope, handle: "fixture-handle", stored: window.credentialStored});
          }
          if (name === "renderer_status") return Promise.resolve(window.rendererReady);
          if (name === "prepare_export") {
            if (window.cancelReference) {window.cancelReference = false; return Promise.reject(new Error("Reference selection cancelled"));}
            return Promise.resolve({id: ++window.exportId, name: `acorn-export.${payload.request.format === "powerpoint" ? "pptx" : payload.request.format}`, bytes: 1024});
          }
          if (name === "save_export") return Promise.resolve(false);
          if (name === "discard_export") return Promise.resolve();
          if (name === "run_local" && window.localCancelled) return Promise.resolve(null);
          if (name === "run_local" && window.localFailure) return Promise.reject("Selected Vale folder must contain an executable vale and a .vale.ini file.");
          if (name === "run_local") return Promise.resolve({checks: [{category: "schema", success: true}], execution: {version: 1, categories: [{category: "schema", state: "executed"}, {category: "link", state: "skipped", reason: "offline"}, {category: "crosswalk", state: "unsupported"}]}, fixes: {}});
          if (name === "select_mcp_configuration") return Promise.resolve(window.cancelMcpSelection ? null : {id:1, name:"fixture.acorn.json", servers:[{name:"fixture", tools:["echo"], transport:"streamable-http", origin:"https://fixture.invalid"}]});
          if (name === "run_mcp") {
            if (window.mcpFailure) return Promise.reject(new Error("synthetic-private-mcp-token"));
            if (window.mcpPending) return new Promise((_resolve, reject) => {window.rejectDesktop = reject;});
            return Promise.resolve(payload.request.operation.kind === "list" ? [{name:"echo"}] : {content:[{type:"text",text:"MCP fixture reply"}], isError:false});
          }
          if (name === "companion_status") return Promise.resolve("0.8.1");
          if (name === "open_folder") return Promise.resolve(null);
          if (name === "open_text") return Promise.resolve(window.nextDesktopFile ?? { path: "example.json", content: "{}" });
          if (name === "cancel_ask") {
            window.rejectDesktop?.(new Error("Cancelled by user"));
            return Promise.resolve();
          }
          return new Promise((resolveReply, rejectReply) => {
            window.resolveDesktop = resolveReply;
            window.rejectDesktop = rejectReply;
          });
        },
      },
    };
  });
  await page.goto(`http://127.0.0.1:${server.address().port}/home`);
  const launcher = page.getByRole("button", { name: "Chat with Oakley" });
  await page.getByRole("button", { name: "Open folder", exact: true }).click();
  await page.getByRole("button", { name: "Open file", exact: true }).click();
  await launcher.click();
  await page.locator("#oakley-settings > summary").click();
  await page.getByRole("group", {name: "Share selected file and its validation findings", exact: true}).getByRole("button", {name: "ON", exact: true}).click();
  await page.getByText("Review content to share", { exact: true }).click();
  await page.locator("#oakley-chat pre").filter({ hasText: "example.json" }).waitFor();
  await page.getByRole("group", {name: "Share selected file and its validation findings", exact: true}).getByRole("button", {name: "OFF", exact: true}).click();
  await page.locator("#oakley-message").fill("Explain my metadata");
  const send = page.getByRole("button", { name: "Send", exact: true });
  assert.equal(await send.isDisabled(), true);
  assert.equal(
    await page.evaluate(() => window.desktopCalls.filter((call) => call.name === "ask").length),
    0,
  );
  await page
    .getByRole("group", {name: "Allow this agent to receive my messages and the displayed context", exact: true}).getByRole("button", {name: "ON", exact: true}).click();
  await send.click();
  await page.getByText("Oakley is thinking…", { exact: true }).waitFor();
  const request = await page.evaluate(() =>
    window.desktopCalls.find((call) => call.name === "ask"),
  );
  assert.equal(request.name, "ask");
  assert.equal(request.payload.request.context, "");
  assert.equal(request.payload.request.message, "Explain my metadata");
  assert.equal(request.payload.request.consent, true);
  await page.getByRole("button", { name: "Close Oakley chat" }).click();
  await page.evaluate(() =>
    window.resolveDesktop({ text: "Fixture grounded response", provenance: { agent: "opencode" } }),
  );
  await launcher.getByText("New reply").waitFor();
  await launcher.click();
  await page.locator("#oakley-settings > summary").click();
  await page.getByText("Fixture grounded response", { exact: false }).waitFor();
  const chatViewport = page.viewportSize();
  for (const viewport of [{ width: 1440, height: 900 }, { width: 390, height: 500 }]) {
    await page.setViewportSize(viewport);
    await page.locator("#oakley-settings > summary").click();
    const conversation = page.locator(".oakley-conversation");
    const bounds = await conversation.boundingBox();
    await page.locator("#oakley-settings > summary").click();
    assert.deepEqual(await conversation.boundingBox(), bounds, "Expanding Settings keeps the reply area in place");
    assert.ok((await page.locator(".oakley-chat-body").boundingBox()).height >= 70, "Settings retain usable scrolling space on short screens");
    assert.equal(await conversation.evaluate(element => {
      const bounds = element.getBoundingClientRect();
      return element.contains(document.elementFromPoint(bounds.x + bounds.width / 2, bounds.y + 8));
    }), true, "Conversation with replies stays visible");
    await page.getByRole("group", {name: "Allow this agent to receive my messages and the displayed context", exact: true}).scrollIntoViewIfNeeded();
    assert.deepEqual(await conversation.boundingBox(), bounds, "Scrolling to the last setting keeps replies in place");
  }
  await page.setViewportSize(chatViewport);
  await page.getByRole("group", {name: "Allow this agent to receive my messages and the displayed context", exact: true}).getByRole("button", {name: "ON", exact: true}).click();
  await page.getByRole("group", {name: "Oakley connection", exact: true}).getByRole("button", {name: "Agent", exact: true}).click();
  assert.ok((await page.locator('[role="log"]').textContent()).includes("Fixture grounded response"), "Selecting the active slider option preserves the conversation");
  await page.locator("#oakley-message").fill("Cancel this request");
  await send.click();
  await page.waitForFunction(
    () => window.desktopCalls.filter((call) => call.name === "ask").length === 2,
  );
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  await page.getByRole("alert").filter({ hasText: "Cancelled" }).waitFor();
  await page.getByLabel("Agent", { exact: true }).selectOption("codex");
  assert.equal(await send.isDisabled(), true, "Changing agent resets consent");
  await page.getByRole("button", { name: "Clear conversation" }).click();
  assert.equal(await page.locator('[role="log"]').textContent(), "");
  await page.getByRole("group", {name: "Oakley connection", exact: true}).getByRole("button", {name: "Endpoint", exact: true}).click();
  await page.getByLabel("Oakley endpoint origin", {exact: true}).fill("http://localhost:11434");
  await page.getByLabel("Oakley model", {exact: true}).fill("fixture-model");
  await page.getByLabel("Oakley endpoint profile", {exact: true}).fill("local");
  await page.getByRole("group", {name: "Offline (local endpoints only)", exact: true}).getByRole("button", {name: "ON", exact: true}).click();
  await page.locator("#oakley-message").fill("Explain the endpoint fixture");
  assert.equal(await send.isDisabled(), true);
  await page.getByRole("group", {name: "Allow this agent to receive my messages and the displayed context", exact: true}).getByRole("button", {name: "ON", exact: true}).click();
  await send.click();
  await page.waitForFunction(() => window.desktopCalls.filter((call) => call.name === "ask").length === 3);
  const endpointRequest = await page.evaluate(() => window.desktopCalls.filter((call) => call.name === "ask").at(-1).payload.request);
  assert.deepEqual(endpointRequest.endpoint, {origin:"http://localhost:11434", model:"fixture-model", mode:"chat-completions", profile:"local", use_saved_credential:false});
  assert.equal(endpointRequest.offline, true);
  assert.equal(endpointRequest.context, "");
  await page.evaluate(() => window.resolveDesktop({text:"Local endpoint reply", provenance:{backend:"openai"}, finish_reason:"stop"}));
  await page.getByText("Local endpoint reply", {exact:false}).waitFor();
  await page.getByLabel("Oakley endpoint profile", {exact:true}).fill("other");
  assert.equal(await page.getByRole("group", {name: "Allow this agent to receive my messages and the displayed context", exact: true}).getByRole("button", {name: "ON", exact: true}).getAttribute("aria-pressed"), "false");
  assert.equal(await page.locator('[role="log"]').textContent(), "");
  await page.getByRole("group", {name: "Use saved endpoint credential", exact: true}).getByRole("button", {name: "ON", exact: true}).click();
  assert.equal(await page.getByRole("group", {name: "Allow this agent to receive my messages and the displayed context", exact: true}).getByRole("button", {name: "ON", exact: true}).getAttribute("aria-pressed"), "false");
  await page.getByRole("group", {name: "Oakley connection", exact: true}).getByRole("button", {name: "Agent", exact: true}).click();
  await page.locator("#oakley-message").fill("Must remain local");
  await page.getByRole("group", {name: "Allow this agent to receive my messages and the displayed context", exact: true}).getByRole("button", {name: "ON", exact: true}).click();
  assert.equal(await send.isDisabled(), true, "Offline policy prevents starting an installed ACP agent");
  await page.getByRole("group", {name: "Offline (local endpoints only)", exact: true}).getByRole("button", {name: "OFF", exact: true}).click();
  await page.getByRole("button", { name: "Clear conversation" }).click();
  await page.locator("#oakley-message").press("Escape");
  assert.equal(await launcher.getAttribute("aria-expanded"), "false");
  await page.getByRole("link", { name: "Desktop", exact: true }).click();
  assert.equal(await page.evaluate(() => window.desktopCalls.filter((call) => call.name === "companion_status").length), 0);
  await page.getByRole("button", { name: "Verify companion", exact: true }).click();
  await page.getByRole("status").filter({ hasText: "version and integrity verified" }).waitFor();
  for (const standard of ["acre", "cff", "czml", "datacite", "dcat", "dcmi", "huwise", "invenio", "kitfile", "modelkit", "rads", "raid", "text"]) {
    await page.getByLabel("Check standard", { exact: true }).selectOption(standard);
    assert.equal(await page.getByRole("checkbox", {name: "schema", exact: true}).isEnabled(), true, standard);
  }
  await page.getByLabel("Check standard", { exact: true }).selectOption("rads");
  await page.getByRole("button", { name: "Check selected content", exact: true }).click();
  await page.getByText('"checks":', { exact: false }).waitFor();
  for (const state of ["executed", "skipped", "unsupported"]) {
    assert.ok((await page.locator("details").filter({has: page.getByText("CLI report", {exact: true})}).textContent()).includes(`"state": "${state}"`));
  }
  const local = await page.evaluate(() => window.desktopCalls.find((call) => call.name === "run_local"));
  assert.deepEqual(local.payload.request.skip, ["prose", "crosswalk"]);
  assert.equal(local.payload.request.offline, true);
  assert.equal(local.payload.request.content, "{}");
  const report = page.locator("details").filter({has: page.getByText("CLI report", {exact: true})});
  const staleReport = page.getByRole("status").filter({hasText: "Check report is stale"});
  for (const file of [{path: "second.json", content: "{}"}, {path: "second.json", content: '{"changed":true}'}]) {
    await page.evaluate((next) => { window.nextDesktopFile = next; }, file);
    await page.getByRole("button", {name: "Open file", exact: true}).click();
    await staleReport.waitFor();
    assert.equal(await report.count(), 0, "Changed selection or bytes hide the previous findings");
    await page.getByRole("button", {name: "Check selected content", exact: true}).click();
    await report.waitFor();
    assert.ok((await report.textContent()).includes(file.path), "Report identifies its original source");
  }
  await page.getByLabel("Check source format", {exact: true}).selectOption("jsonc");
  await staleReport.waitFor();
  assert.equal(await report.count(), 0, "Changed check settings hide the previous findings");
  await page.getByLabel("Check source format", {exact: true}).selectOption("json");
  await report.waitFor();
  await page.getByLabel("Offline checks", {exact: true}).uncheck();
  await staleReport.waitFor();
  assert.equal(await report.count(), 0, "Changing network mode invalidates the report");
  await page.getByLabel("Offline checks", {exact: true}).check();
  await report.waitFor();
  const pickerExtensions = ["cff", "json", "jsonld", "json-ld", "md", "markdown", "rdf", "rdfxml", "rdf-xml", "ttl", "turtle", "txt", "yaml", "yml"];
  assert.ok(pickerExtensions.length > 0);
  for (const extension of pickerExtensions) {
    const file = {path: `picker.${extension}`, content: "{}"};
    await page.evaluate((next) => {window.nextDesktopFile = next;}, file);
    await page.getByRole("button", {name: "Open file", exact: true}).click();
    await page.getByText(`Selected: ${file.path}`, {exact: true}).first().waitFor();
  }
  await page.getByRole("button", {name: "Run local diagnostics", exact: true}).click();
  await report.waitFor();
  await page.evaluate(() => {window.nextDesktopFile = {path: "example.json", content: "{}"};});
  await page.getByRole("button", {name: "Open file", exact: true}).click();
  await page.getByText("Selected: example.json", {exact: true}).first().waitFor();
  assert.equal(await report.count(), 1, "Diagnostics remain independent of the selected file");
  assert.equal(await staleReport.count(), 0);
  await page.getByRole("checkbox", {name:"prose", exact:true}).check();
  await page.evaluate(() => {window.localCancelled = true;});
  await page.getByRole("button", {name:"Check selected content", exact:true}).click();
  await report.filter({hasText:"Cancelled"}).waitFor();
  await page.evaluate(() => {window.localCancelled = false; window.localFailure = true;});
  await page.getByRole("button", {name:"Check selected content", exact:true}).click();
  await page.getByRole("alert").filter({hasText:"Selected Vale folder must contain"}).waitFor();
  await page.evaluate(() => {window.localFailure = false;});
  await page.getByRole("checkbox", {name:"prose", exact:true}).uncheck();
  await page.getByRole("button", {name:"Check selected content", exact:true}).click();
  await report.waitFor();
  await page.getByLabel("Offline checks", { exact: true }).uncheck();
  assert.equal(await page.getByRole("button", { name: "Check selected content", exact: true }).isDisabled(), true);
  await page.getByLabel("Allow network checks using links in the selected content", {exact: true}).check();
  assert.equal(await page.getByRole("button", { name: "Check selected content", exact: true }).isEnabled(), true);
  await page.getByLabel("Check source format", {exact: true}).selectOption("yaml");
  assert.equal(await page.getByRole("button", { name: "Check selected content", exact: true }).isDisabled(), true, "Changed check options invalidate network consent");
  const selectMcp = page.getByRole("button", {name:"Select MCP configuration", exact:true});
  assert.equal(await selectMcp.isDisabled(), true);
  const trustMcp = page.getByLabel("Trust this configuration to launch its configured processes or contact its servers", {exact:true});
  await trustMcp.check();
  await page.evaluate(() => {window.cancelMcpSelection = true;});
  await selectMcp.click();
  await page.getByRole("status").filter({hasText:"MCP configuration selection cancelled"}).waitFor();
  await page.evaluate(() => {window.cancelMcpSelection = false;});
  await trustMcp.check();
  await selectMcp.click();
  await page.getByText("Configuration: fixture.acorn.json", {exact:true}).waitFor();
  const listMcp = page.getByRole("button", {name:"List MCP tools", exact:true});
  const callMcp = page.getByRole("button", {name:"Call MCP tool", exact:true});
  const consentMcp = page.getByLabel("Allow this MCP server to receive the displayed tool arguments", {exact:true});
  assert.equal(await listMcp.isDisabled(), true);
  await page.getByLabel("MCP offline mode", {exact:true}).uncheck();
  await consentMcp.check();
  await listMcp.click();
  const mcpReport = page.locator("details").filter({has:page.getByText("MCP result", {exact:true})});
  await mcpReport.waitFor();
  await page.getByLabel("MCP arguments", {exact:true}).fill('{"query":"fixture"}');
  assert.equal(await callMcp.isDisabled(), true, "Changed arguments require fresh MCP consent");
  assert.equal(await mcpReport.count(), 0);
  await page.getByLabel("Use saved MCP endpoint credential", {exact:true}).check();
  await page.getByLabel("MCP credential profile", {exact:true}).fill("work");
  await consentMcp.check();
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
  const preparePdf = page.getByRole("button", {name: "Prepare export", exact: true});
  assert.equal(await preparePdf.isDisabled(), true);
  await page.getByRole("button", {name: "Check PDF renderer", exact: true}).click();
  await page.getByRole("status").filter({hasText: "No supported renderer"}).waitFor();
  assert.equal(await preparePdf.isDisabled(), true);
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
  await page.getByLabel("Show ASPECT labels", {exact: true}).check();
  assert.equal(await savePdf.isDisabled(), true, "Changed export options invalidate the prepared snapshot");
  await preparePdf.click();
  await savePdf.click();
  await page.getByRole("status").filter({hasText: "Save cancelled"}).waitFor();
  assert.equal(await savePdf.count(), 0);
  await preparePdf.click();
  await page.getByRole("button", {name: "Discard prepared export", exact: true}).click();
  assert.equal(await savePdf.count(), 0);
  assert.equal(await page.evaluate(() => window.desktopCalls.filter(call => call.name === "discard_export").length), 1);
  await page.getByLabel("Export output format", {exact: true}).selectOption("docx");
  assert.equal(await page.getByLabel("Export document", {exact: true}).inputValue(), "updates");
  await page.getByLabel("Updates since", {exact: true}).fill("2020-01-01T00:00:00Z");
  await preparePdf.click();
  await savePdf.waitFor();
  const docx = await page.evaluate(() => window.desktopCalls.filter(call => call.name === "prepare_export").at(-1).payload.request);
  assert.equal(docx.format, "docx");
  assert.equal(docx.target, "updates");
  assert.equal(docx.show_aspect_labels, false);
  assert.equal(await page.getByRole("button", {name: "Check PDF renderer"}).count(), 0);
  await page.getByLabel("Export output format", {exact: true}).selectOption("powerpoint");
  await page.getByText("Prepare export opens a native picker", {exact:false}).waitFor();
  assert.equal(await page.getByLabel("Export document", {exact: true}).inputValue(), "fact-sheet");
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
  await page.getByLabel("Store or replace this credential for the displayed provider, origin and profile", {exact: true}).check();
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
  await page.getByLabel("Store or replace this credential for the displayed provider, origin and profile", {exact: true}).check();
  await saveCredential.click();
  await page.getByRole("alert").filter({hasText: "Credential save failed"}).waitFor();
  assert.equal((await page.locator("body").textContent()).includes("synthetic-secret-must-not-echo"), false);
  assert.equal(await credential.inputValue(), "");
  await page.goto(`http://127.0.0.1:${server.address().port}/skill`);
  const saveSkill = page.getByRole("button", {name: "Download SKILL.md", exact: true});
  await saveSkill.waitFor();
  await page.evaluate(() => {
    window.skillNotices = [];
    window.acornChrome.notifications.notify = (message, kind) => window.skillNotices.push({message, kind});
  });
  await saveSkill.click();
  await page.waitForFunction(() => window.skillNotices.some(({message}) => message === "Saved selected file."));
  const expectedSkill = await readFile(`${root}/acorn-skill/SKILL.md`, "utf8");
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
  const web = await browser.newPage();
  await web.goto(`http://127.0.0.1:${server.address().port}/host`);
  await web.getByRole("heading", { name: "Desktop features unavailable in this browser" }).waitFor();
  assert.equal(await web.getByRole("button", { name: "Verify companion" }).count(), 0);
  await web.close();
  assert.deepEqual(errors, []);
  console.log(
    "Desktop fixture smoke passed: Oakley consent/reply/cancel, companion status, native picker formats, category controls, local report source/content/settings freshness, diagnostics independence, consent freshness, export readiness/staleness/cancel/discard, DOCX options, PowerPoint reference cancellation, protected credential consent/scope/delete/redaction, native Skill bytes/cancel/failure and browser isolation.",
  );
} finally {
  await browser.close();
  await new Promise((done) => server.close(done));
}
