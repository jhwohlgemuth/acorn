// SPDX-License-Identifier: MIT
const sync = window.acornWindowSync ?? await window.acornWindowSyncReady;
const unsubscribe = sync.subscribe(__acornArgs, message => dioxus.send(message));
const stopRefresh = sync.onDirect(({ data, source }) => {
    if (source?.opener !== window) return;
    if (data?.type === 'acorn-editor-state-refresh' && data.topic === __acornArgs && Number.isSafeInteger(data.after)) {
        dioxus.send({ type: 'refresh', after: data.after });
    }
});
if (window.name.startsWith('acorn-editor:')) {
    try {
        const [topic, message] = JSON.parse(window.sessionStorage.getItem('acorn.v1.handoff.editor'));
        if (topic === __acornArgs && message?.type === 'state') {
            window.sessionStorage.removeItem('acorn.v1.handoff.editor');
            dioxus.send(message);
        }
    } catch {}
}
await dioxus.recv();
stopRefresh();
unsubscribe();
