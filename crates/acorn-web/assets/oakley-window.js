// SPDX-License-Identifier: MIT
// The link between ACORN's window and the tab or window that holds only Oakley's chat. Both run this script; window-sync.js does the work.
(async () => {
    const sync = window.acornWindowSync ?? await window.acornWindowSyncReady;
    const home = (search = "") => new URL(`./${search}`, location.href).href;
    const link = sync.link({
        isChild: window.acornInitialOakleyWindow === true,
        lastWords: () => document.getElementById("oakley-message")?.value ?? null,
        name: "acorn-oakley",
        type: "acorn-oakley",
        url: () => home("?acorn-oakley=chat"),
    });
    window.acornOakleyWindow = Object.freeze({
        ...link,
        // Turns what was the chat's window into an ordinary one.
        restart: () => {
            window.name = "";
            location.assign(home());
        },
    });
    window.dispatchEvent(new Event("acorn-oakley-window-ready"));
})();
