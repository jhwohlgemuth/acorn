// SPDX-License-Identifier: MIT
if (!window.acornOakleyWindow) {
    await new Promise(resolve => window.addEventListener('acorn-oakley-window-ready', resolve, { once: true }));
}
const stop = window.acornOakleyWindow.listen(message => dioxus.send(message));
await dioxus.recv();
stop();
