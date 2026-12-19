// SPDX-License-Identifier: MIT
if (!window.acornRemote) {
    await new Promise(resolve => window.addEventListener('acorn-remote-ready', resolve, { once: true }));
}
const [source, entries, prefix, keep] = __acornArgs;
const storage = window.acornWorkspaceStorage;
let result;
try {
    // A `cached` or `saved` bucket writes bodies in batches as they arrive, so an interrupted fetch keeps what arrived.
    const onBodies = keep && storage?.keepFetched ? batch => storage.keepFetched(batch.map(file => ({ path: prefix + "/" + file.path, blob: file.blob, content: file.content }))) : null;
    const { files, unavailable } = await window.acornRemote.hydrate(source, entries, progress => dioxus.send({ progress }), onBodies);
    // A `remote` bucket keeps verified bodies by blob id in memory instead, so a later restore or another window's revert
    // needs no fetch.
    if (!keep) storage?.stageUpstream(files.map(file => ({ blob: file.blob, content: file.content })));
    result = { files: files.map(file => ({ path: file.path, content: file.content })), unavailable };
} catch (error) {
    result = { files: [], unavailable: entries.map(entry => ({ path: entry.path, reason: error.message })) };
}
dioxus.send(result);
