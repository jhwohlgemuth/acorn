// Code editors in tabs or windows of their own. window-sync.js opens them, watches them and carries the messages.
export function createEditorPopouts(environment = window) {
    const { document, location } = environment;
    const popouts = new Map();
    const popoutId = environment.acornInitialEditorId || new URLSearchParams(location.search).get("acorn-editor") || /^acorn-editor:([^:]+):/.exec(environment.name)?.[1];
    if (popoutId) document.body.classList.add("editor-popout");
    const route = () => location.pathname;
    const key = (id, page = route()) => `${page}:${id}`;
    const sync = () => environment.acornWindowSync;
    function forget(name, popup) {
        const record = popouts.get(name);
        if (record?.popup !== popup) return;
        record.unwatch();
        popouts.delete(name);
        refreshAll();
    }
    function keep(name, record) {
        popouts.get(name)?.unwatch();
        popouts.set(name, { ...record, unwatch: sync().watch(record.popup, () => forget(name, record.popup)) });
    }
    function refresh(host) {
        const id = host.querySelector("textarea")?.id;
        if (!id) return;
        const record = popouts.get(key(id));
        const active = record && !record.popup.closed && record.route === route();
        const placeholder = host.querySelector(".editor-popout-placeholder");
        if (!active) {
            host.classList.remove("is-popped-out");
            placeholder?.remove();
            return;
        }
        host.classList.add("is-popped-out");
        if (placeholder) return;
        const panel = document.createElement("div");
        panel.className = "editor-popout-placeholder";
        panel.setAttribute("role", "status");
        const message = document.createElement("p");
        const place = environment.__TAURI_INTERNALS__ ? "window" : "tab";
        message.textContent = `Code editor is open in another ${place}.`;
        const link = document.createElement("a");
        link.href = record.url;
        link.target = "_blank";
        link.textContent = `Open code editor ${place} ↗`;
        link.addEventListener("click", event => {
            if (record.popup.closed) return;
            event.preventDefault();
            record.popup.focus();
        });
        panel.append(message, link);
        host.append(panel);
        sync().post(record.popup, { type: "acorn-editor-input-request", id, route: route() });
    }
    function refreshAll() {
        document.querySelectorAll(".code-editor").forEach(refresh);
    }
    function open(id, state) {
        const source = document.getElementById(id);
        const host = source?.closest(".code-editor");
        if (!host || !sync()) return;
        const existing = popouts.get(key(id));
        if (existing && !existing.popup.closed) { existing.popup.focus(); return; }
        const url = new URL(location.href);
        url.searchParams.set("acorn-editor", id);
        try { if (state) environment.sessionStorage.setItem("acorn.v1.handoff.editor", state); } catch {}
        const popup = sync().open(url.href, `acorn-editor:${id}`);
        try { environment.sessionStorage.removeItem("acorn.v1.handoff.editor"); } catch {}
        if (!popup) return;
        keep(key(id), { popup, route: route(), url: url.href });
        refresh(host);
    }
    function reveal(id, line, character, endLine, endCharacter) {
        const record = popouts.get(key(id));
        const active = Boolean(record && !record.popup.closed && record.route === route());
        if (active) {
            sync().post(record.popup, { type: "acorn-editor-reveal", id, route: route(), line, character, endLine, endCharacter });
            record.popup.focus();
        }
        return active;
    }
    // The window that opened an editor has the conversation with Oakley, so it does what was decided. Returns whether it could be told.
    function decideFix(fix, accepted) {
        if (!popoutId) document.dispatchEvent(new CustomEvent("acorn-editor-fix", { detail: { accepted, fix } }));
        else if (sync()?.hasOwner()) sync().postToOpener({ type: "acorn-editor-fix", id: popoutId, route: route(), fix, accepted });
        else {
            showFixes([]);
            environment.acornChrome?.notifications.notify("The workspace that opened this editor is closed, so Oakley's fixes are no longer available here.", "warning");
            return false;
        }
        return true;
    }
    function postFixes(popup, fixes) {
        sync().post(popup, { type: "acorn-editor-fixes", fixes });
    }
    // Gives Oakley's fixes to the editors that this window opened, whatever page it shows.
    function shareFixes(fixes = environment.acornEditorFixes ?? []) {
        for (const { popup } of popouts.values()) postFixes(popup, fixes);
    }
    // Keeps the fixes for when this page starts to listen.
    function showFixes(fixes) {
        environment.acornEditorFixes = fixes;
        document.dispatchEvent(new CustomEvent("acorn-editor-fixes", { detail: fixes }));
    }
    function sendInput(id, value) {
        const record = popouts.get(key(id));
        if (record) sync().post(record.popup, { type: "acorn-editor-input", id, route: route(), value });
    }
    function connect() {
        let applyingInput = false;
        document.addEventListener("input", event => {
            const input = event.target;
            const id = input?.id;
            if (applyingInput || input?.tagName !== "TEXTAREA" || !id || !input.closest(".code-editor")) return;
            const message = { type: "acorn-editor-input", id, route: route(), value: input.value };
            if (popoutId === id && environment.opener) sync().postToOpener(message);
            else sendInput(id, input.value);
        });
        if (popoutId && environment.opener) {
            const opened = () => sync().postToOpener({ type: "acorn-editor-opened", id: popoutId, route: route(), url: location.href });
            environment.addEventListener("pageshow", opened);
            // The page can finish loading before window-sync.js does.
            if (document.readyState === "complete") opened();
            environment.addEventListener("pagehide", () => sync().postToOpener({ type: "acorn-editor-closed", id: popoutId, route: route() }));
        } else {
            // Nobody can decide about the fixes once the conversation is gone.
            environment.addEventListener("pagehide", () => shareFixes([]));
            environment.addEventListener("pageshow", ({ persisted }) => { if (persisted) shareFixes(); });
        }
        sync().onDirect(event => {
            if (event.data?.type === "acorn-editor-opened" && event.source?.opener === environment) {
                keep(key(event.data.id, event.data.route), { popup: event.source, route: event.data.route, url: event.data.url });
                refreshAll();
                postFixes(event.source, environment.acornEditorFixes ?? []);
            } else if (event.data?.type === "acorn-editor-fixes") {
                // Other workspaces have conversations of their own.
                if (popoutId && event.source === environment.opener && Array.isArray(event.data.fixes)) showFixes(event.data.fixes);
            } else if (event.data?.type === "acorn-editor-closed") {
                forget(key(event.data.id, event.data.route), event.source);
            } else if (event.data?.type === "acorn-editor-input-request" && popoutId === event.data.id && event.data.route === route() && event.source === environment.opener) {
                const input = document.getElementById(popoutId);
                if (input?.tagName === "TEXTAREA") sync().postToOpener({ type: "acorn-editor-input", id: popoutId, route: route(), value: input.value });
            } else if (event.data?.type === "acorn-editor-reveal" && popoutId === event.data.id && event.data.route === route() && event.source === environment.opener) {
                const { id, line, character, endLine, endCharacter } = event.data;
                environment.acornEditors?.reveal(id, line, character, endLine, endCharacter, true);
            } else if (event.data?.type === "acorn-editor-fix") {
                const { id, fix, accepted } = event.data;
                const isPaired = popouts.get(key(id, event.data.route))?.popup === event.source;
                if (isPaired && typeof fix === "string" && typeof accepted === "boolean") decideFix(fix, accepted);
            } else if (event.data?.type === "acorn-editor-input") {
                const { id, value } = event.data;
                const record = popouts.get(key(id, event.data.route));
                const paired = event.data.route === route() && (popoutId ? id === popoutId && event.source === environment.opener : record?.popup === event.source);
                const input = paired && document.getElementById(id);
                if (input?.tagName === "TEXTAREA" && input.closest(".code-editor") && typeof value === "string" && input.value !== value) {
                    applyingInput = true;
                    try {
                        environment.acornEditors?.sync(id, value, input.closest(".code-editor").dataset.language, input.getAttribute("aria-label"));
                        input.value = value;
                        input.dispatchEvent(new Event("input", { bubbles: true }));
                    } finally { applyingInput = false; }
                }
            }
        });
    }
    if (environment.acornWindowSync) connect();
    else environment.addEventListener("acorn-window-sync-ready", connect, { once: true });
    return { decideFix, isPopout: id => popoutId === id, open, refresh, reveal, sendInput, shareFixes };
}
