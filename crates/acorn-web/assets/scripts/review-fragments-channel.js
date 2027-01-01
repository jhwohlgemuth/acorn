// SPDX-License-Identifier: MIT
if (!window.acornUrl) {
    await new Promise(resolve => window.addEventListener('acorn-url-ready', resolve, { once: true }));
}
const sync = window.acornWindowSync ?? await window.acornWindowSyncReady;
const initial = window.acornInitialReviewFragment;
if (initial && !window.acornUrl.getFragment()) window.acornUrl.setFragment(initial, true);
window.acornInitialReviewFragment = '';
const receive = sync.subscribe('acorn.v1.message.review', fragment => {
    if (typeof fragment === 'string' && fragment !== window.acornUrl.getFragment()) {
        window.acornUrl.setFragment(fragment, true);
    }
});
const unsubscribe = window.acornUrl.subscribe(fragment => {
    sync.publish('acorn.v1.message.review', fragment);
    dioxus.send(fragment);
});
await dioxus.recv();
unsubscribe();
receive();
