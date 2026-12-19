// SPDX-License-Identifier: MIT
if (!window.acornRemote) {
    await new Promise(resolve => window.addEventListener('acorn-remote-ready', resolve, { once: true }));
}
const [url, reference, scope, held] = __acornArgs;
let result;
try {
    // The manifest and the files a refresh did not fetch again travel beside the loaded selection, which accepts only files
    // and the download summary.
    const { manifest, reused, ...ok } = await window.acornRemote.load(url, reference, progress => dioxus.send({ progress }), scope, held);
    result = { ok, manifest, reused };
} catch (error) {
    result = { diagnostic: error.diagnostic ?? null, error: error.message };
}
dioxus.send({ ...result, history: window.acornRemote.history.read() });
