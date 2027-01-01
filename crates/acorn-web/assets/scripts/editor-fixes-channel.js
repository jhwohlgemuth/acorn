// SPDX-License-Identifier: MIT
const report = event => dioxus.send(event.detail);
document.addEventListener('acorn-editor-fixes', report);
// They can arrive before this listens.
if (window.acornEditorFixes) dioxus.send(window.acornEditorFixes);
await dioxus.recv();
document.removeEventListener('acorn-editor-fixes', report);
