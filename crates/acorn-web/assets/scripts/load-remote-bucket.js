// SPDX-License-Identifier: MIT
if (!window.acornRemote) {
    await new Promise(resolve => window.addEventListener('acorn-remote-ready', resolve, { once: true }));
}
const [url, reference, scope] = __acornArgs;
let result;
try {
    // The manifest travels beside the loaded selection, which accepts only files and the download summary.
    const { manifest, ...ok } = await window.acornRemote.load(url, reference, progress => dioxus.send({ progress }), scope);
    result = { ok, manifest };
} catch (error) {
    result = { diagnostic: error.diagnostic ?? null, error: error.message };
}
dioxus.send({ ...result, history: window.acornRemote.history.read() });
