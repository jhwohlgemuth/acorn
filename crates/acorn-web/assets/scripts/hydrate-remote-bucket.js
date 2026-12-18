// SPDX-License-Identifier: MIT
if (!window.acornRemote) {
    await new Promise(resolve => window.addEventListener('acorn-remote-ready', resolve, { once: true }));
}
const [source, entries] = __acornArgs;
let result;
try {
    const { files, unavailable } = await window.acornRemote.hydrate(source, entries, progress => dioxus.send({ progress }));
    // Storage keeps verified bodies by blob id in memory, so a later restore or another window's revert needs no fetch.
    window.acornWorkspaceStorage?.stageUpstream(files.map(file => ({ blob: file.blob, content: file.content })));
    result = { files: files.map(file => ({ path: file.path, content: file.content })), unavailable };
} catch (error) {
    result = { files: [], unavailable: entries.map(entry => ({ path: entry.path, reason: error.message })) };
}
dioxus.send(result);
