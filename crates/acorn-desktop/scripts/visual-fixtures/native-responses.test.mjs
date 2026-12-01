import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import vm from "node:vm";

const source = await readFile(new URL("native-responses.js", import.meta.url), "utf8");
function fixture(configuration) {
  let nativeCalls = 0;
  const nativeInvoke = () => { nativeCalls += 1; };
  const window = { __TAURI_INTERNALS__: {}, __TAURI__: { core: { invoke: nativeInvoke } } };
  Object.defineProperty(window.__TAURI_INTERNALS__, "invoke", { value: nativeInvoke, writable: false });
  const context = vm.createContext({ configuration, structuredClone, window });
  vm.runInContext(source + "\nwindow.installNativeResponses(configuration);", context);
  return { invoke: window.__TAURI__.core.invoke, nativeCalls: () => nativeCalls, state: window.acornVisualFixture };
}

test("all unconfigured commands fail closed without native fallback", async () => {
  const capture = fixture({ responses: {} });
  await assert.rejects(capture.invoke("save_credential", { secret: "synthetic" }), /Unconfigured native visual fixture/);
  assert.equal(capture.nativeCalls(), 0);
  assert.equal(capture.state.blocked[0], "save_credential");
});
test("busy replies can be cancelled through a configured synthetic command", async () => {
  const capture = fixture({ responses: { ask: { kind: "pending" }, cancel_ask: { kind: "resolve", value: null, cancel: ["ask"] } } });
  const reply = capture.invoke("ask", { request: { message: "Synthetic fixture" } });
  const cancelled = assert.rejects(reply, /Cancelled by visual fixture/);
  await capture.invoke("cancel_ask"); await cancelled;
  assert.equal(capture.state.pending.size, 0);
  assert.equal(capture.nativeCalls(), 0);
});
test("resolved fixture values are isolated and recorded", async () => {
  const capture = fixture({ responses: { credential_status: { kind: "resolve", value: { stored: false } } } });
  const first = await capture.invoke("credential_status", { scope: "synthetic" }); first.stored = true;
  assert.equal((await capture.invoke("credential_status")).stored, false);
  assert.equal(capture.state.calls.length, 2);
  assert.equal(capture.nativeCalls(), 0);
});
test("the hook rejects a browser without an actual native bridge", () => {
  assert.throws(() => vm.runInNewContext(source + "\nwindow.installNativeResponses({responses:{}});", { window: {} }), /real packaged Tauri/);
});
