// SPDX-License-Identifier: MIT
const [id, replacement, language, label, diagnostics, source] = __acornArgs;
const normalizedReplacement = typeof replacement === 'string' ? replacement.replace(/\r\n?/g, '\n') : replacement;
const normalizedSource = source.replace(/\r\n?/g, '\n');
const versions = window.acornEditorSyncVersions ||= {};
const version = versions[id] = (versions[id] || 0) + 1;
if (!window.acornEditors) {
    await new Promise(resolve => window.addEventListener('acorn-editors-ready', resolve, { once: true }));
}
if (versions[id] === version && document.getElementById(id)?.value === normalizedSource) {
    window.acornEditors.sync(id, normalizedReplacement, language, label);
    window.acornEditors.setDiagnostics(id, diagnostics, normalizedSource);
}
