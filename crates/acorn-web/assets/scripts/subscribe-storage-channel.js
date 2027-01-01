// SPDX-License-Identifier: MIT
const sync = window.acornWindowSync ?? await window.acornWindowSyncReady;
const unsubscribe = sync.subscribeStorage(__acornArgs, value => dioxus.send(value ?? ""));
await dioxus.recv();
unsubscribe();
