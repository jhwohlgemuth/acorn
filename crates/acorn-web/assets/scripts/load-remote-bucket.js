// SPDX-License-Identifier: MIT
if (!window.acornRemote) {
    await new Promise(resolve => window.addEventListener('acorn-remote-ready', resolve, { once: true }));
}
const [url, reference, scope] = __acornArgs;
let result;
try {
    result = { ok: await window.acornRemote.load(url, reference, progress => dioxus.send({ progress }), scope) };
} catch (error) {
    result = { diagnostic: error.diagnostic ?? null, error: error.message };
}
dioxus.send({ ...result, history: window.acornRemote.history.read() });
