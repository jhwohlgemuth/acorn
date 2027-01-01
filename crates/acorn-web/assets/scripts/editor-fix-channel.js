// SPDX-License-Identifier: MIT
const report = event => dioxus.send(event.detail);
document.addEventListener('acorn-editor-fix', report);
await dioxus.recv();
document.removeEventListener('acorn-editor-fix', report);
