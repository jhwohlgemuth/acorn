// Installed only by the native visual fixture driver after a real packaged launch.
window.installNativeResponses = function installNativeResponses(configuration) {
  if (!window.__TAURI_INTERNALS__ || !window.__TAURI__?.core?.invoke) throw new Error("A real packaged Tauri webview is required");
  if (!configuration || typeof configuration.responses !== "object") throw new Error("Missing native response fixture");
  const calls = [];
  const blocked = [];
  const pending = new Map();
  const nativeBridge = window.__TAURI_INTERNALS__.invoke;
  const invoke = async (command, payload) => {
    if (command === "__mth_fixture_probe") return { intercepted: true };
    calls.push({ command, payload });
    const response = Object.hasOwn(configuration.responses, command) ? configuration.responses[command] : null;
    if (!response) {
      blocked.push(command);
      throw new Error("Unconfigured native visual fixture: " + command);
    }
    for (const cancelled of response.cancel ?? []) {
      pending.get(cancelled)?.reject(new Error("Cancelled by visual fixture"));
      pending.delete(cancelled);
    }
    if (response.kind === "pending") return new Promise((resolve, reject) => pending.set(command, { resolve, reject }));
    if (response.kind === "reject") throw new Error(response.message);
    if (response.kind !== "resolve") throw new Error("Unknown native fixture response kind");
    return structuredClone(response.value);
  };
  window.__TAURI__.core = { ...window.__TAURI__.core, invoke };
  if (window.__TAURI__.core.invoke !== invoke || window.__TAURI_INTERNALS__.invoke !== nativeBridge) throw new Error("Native response interception failed");
  window.acornVisualFixture = { blocked, calls, configuration, pending };
  return { installed: true, nativeBridgeIntact: true, commands: Object.keys(configuration.responses).sort() };
};
