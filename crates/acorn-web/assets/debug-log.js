// SPDX-License-Identifier: MIT
// Debug log: records script errors, rejected promises, console errors, main-thread stalls and slow details drawer
// opens from page load, and shows them in a panel when turned on in Settings. Useful where no developer console is at
// hand, such as Safari on an iPad.
(() => {
    const KEY = "acorn.v1.state.debug-log.open";
    const LIMIT = 200;
    const entries = [];
    let panel;
    const saved = () => { try { return localStorage.getItem(KEY) === "true"; } catch { return false; } };
    const stamp = () => new Date().toTimeString().slice(0, 8);
    const describe = value => value instanceof Error ? (value.stack || `${value.name}: ${value.message}`) : typeof value === "object" && value !== null ? safeJson(value) : String(value);
    function safeJson(value) { try { return JSON.stringify(value); } catch { return String(value); } }
    function render() {
        const body = panel?.querySelector(".debug-log-body");
        if (!body) return;
        body.textContent = entries.length ? entries.join("\n") : "Nothing recorded yet.";
        body.scrollTop = body.scrollHeight;
    }
    // The tap being timed, from its click until the drawer has painted; `marks` are milliseconds since the click.
    let tap = null;
    const since = () => Math.round(performance.now() - tap.started);
    function record(kind, text) {
        if (tap && kind !== "tap") tap.marks.push(`${kind} ${String(text).split(/[\s:(]/)[0]}@${since()}`);
        entries.push(`${stamp()} ${kind}: ${String(text).slice(0, 2000)}`);
        if (entries.length > LIMIT) entries.splice(0, entries.length - LIMIT);
        render();
    }
    function button(label, onclick) {
        const element = document.createElement("button");
        element.type = "button";
        element.textContent = label;
        element.addEventListener("click", onclick);
        return element;
    }
    // Inside the app root, where the theme's colours are defined; the root may be re-created, so this repeats.
    function attach() {
        const root = document.querySelector(".workspace") || document.body;
        if (panel && panel.parentElement !== root) root.append(panel);
    }
    function build() {
        panel = document.createElement("section");
        panel.className = "debug-log";
        panel.setAttribute("aria-label", "Debug log");
        const header = document.createElement("header");
        const title = document.createElement("strong");
        title.textContent = "Debug log";
        header.append(title,
            button("Copy", () => navigator.clipboard?.writeText(entries.join("\n")).then(() => record("info", "Log copied."), error => record("error", `Copy failed: ${describe(error)}`))),
            button("Clear", () => { entries.length = 0; render(); }),
            button("Close", () => api.show(false)));
        const body = document.createElement("pre");
        body.className = "debug-log-body";
        panel.append(header, body);
        attach();
        render();
    }
    const api = {
        shown: () => Boolean(panel),
        show(shown) {
            try { localStorage.setItem(KEY, String(shown)); } catch {}
            if (shown && !panel) build();
            if (!shown && panel) { panel.remove(); panel = undefined; }
            window.dispatchEvent(new CustomEvent("acorn-debug-log-change", { detail: shown }));
        },
        record,
    };
    window.acornDebugLog = api;
    window.dispatchEvent(new Event("acorn-debug-log-ready"));

    addEventListener("error", event => record("error", event.error ? describe(event.error) : `${event.message} @ ${event.filename}:${event.lineno}:${event.colno}`), true);
    addEventListener("unhandledrejection", event => record("rejection", describe(event.reason)));
    const consoleError = console.error;
    console.error = (...args) => { record("console.error", args.map(describe).join(" ")); consoleError.apply(console, args); };
    const consoleWarn = console.warn;
    console.warn = (...args) => { record("console.warn", args.map(describe).join(" ")); consoleWarn.apply(console, args); };
    // A timer that fires late means the main thread was busy; Safari has no long-task API to report it.
    let tick = performance.now();
    setInterval(() => {
        const now = performance.now();
        const stalled = now - tick - 500;
        if (stalled > 1000 && document.visibilityState === "visible") record("stall", `main thread blocked for about ${Math.round(stalled)} ms`);
        tick = now;
        attach();
    }, 500);
    // Every details drawer open and close, with the caller for closes, to spot a drawer that shuts as soon as it opens.
    const trace = () => (new Error().stack || "").split("\n").slice(2, 6).map(line => line.trim()).join(" ← ");
    const showModal = HTMLDialogElement.prototype.showModal;
    HTMLDialogElement.prototype.showModal = function () {
        if (this.id === "details-drawer") record("drawer", `open: ${this.querySelector("#details-title")?.textContent?.trim().slice(0, 60) ?? "(no title)"}`);
        const timed = this.id === "details-drawer" && tap;
        const before = performance.now();
        try { return showModal.call(this); } catch (error) { record("drawer", `showModal failed: ${describe(error)}`); throw error; }
        finally { if (timed) finishTap(Math.round(before - tap.started), Math.round(performance.now() - before)); }
    };
    const close = HTMLDialogElement.prototype.close;
    HTMLDialogElement.prototype.close = function (...args) {
        if (this.id === "details-drawer" && this.open) record("drawer", `close called at ${location.pathname}${location.search} by ${trace()}`);
        return close.apply(this, args);
    };
    document.addEventListener("close", event => { if (event.target.id === "details-drawer") record("drawer", "closed"); }, true);
    document.addEventListener("cancel", event => { if (event.target.id === "details-drawer") record("drawer", "cancelled by the browser"); }, true);
    document.addEventListener("click", event => { if (event.target.closest?.("#details-drawer .details-close")) record("drawer", "close button pressed"); }, true);
    document.addEventListener("keydown", event => { if (event.key === "Escape" && document.getElementById("details-drawer")?.open) record("drawer", "Escape pressed"); }, true);
    for (const method of ["pushState", "replaceState"]) {
        const original = history[method];
        history[method] = function (...args) {
            const from = `${location.pathname}${location.search}`;
            const result = original.apply(this, args);
            const to = `${location.pathname}${location.search}`;
            if (to !== from) record("route", `${method} ${from} → ${to}`);
            return result;
        };
    }
    // The drawer script's open steps, wrapped once it loads, to show where an open stops.
    const wrapDetails = () => {
        const details = window.acornDetails;
        if (!details || details.traced) return;
        details.traced = true;
        record("drawer", `script loaded: version ${details.version ?? "unversioned (old copy)"}`);
        const request = details.request;
        details.request = function (...args) { record("drawer", `open requested (${(details.requests?.() ?? 0) + 1})`); return request?.apply(this, args); };
        const open = details.open;
        details.open = function (...args) {
            const panel = document.getElementById("details-drawer");
            record("drawer", `open step: panel=${Boolean(panel)} title=${Boolean(panel?.querySelector("#details-title"))} alreadyOpen=${Boolean(panel?.open)}`);
            try { return open.apply(this, args); } catch (error) { record("drawer", `open step failed: ${describe(error)}`); throw error; }
        };
    };
    wrapDetails();
    addEventListener("acorn-details-ready", wrapDetails);
    addEventListener("popstate", () => record("route", `popstate to ${location.pathname}${location.search}`));
    // One line per timed tap: when each step happened, from the click until the drawer has painted.
    function finishTap(opened, took) {
        const current = tap;
        requestAnimationFrame(() => requestAnimationFrame(() => {
            const painted = Math.round(performance.now() - current.started);
            if (tap === current) tap = null;
            record("tap", `showModal at ${opened} ms (took ${took} ms), painted at ${painted} ms; steps ${current.marks.join(" ")}`);
        }));
    }
    // Clicks that should open the details drawer, timed until it opens.
    document.addEventListener("click", event => {
        const target = event.target.closest?.("[aria-haspopup=dialog], .catalog-activity-card, .catalog-activity-row, .tree-file, .details-related");
        if (!target || target.closest("#details-drawer")) return;
        const started = performance.now();
        tap = { started, marks: [] };
        const name = (target.dataset.path || target.textContent || target.className).trim().slice(0, 80);
        const poll = () => {
            const elapsed = Math.round(performance.now() - started);
            if (document.getElementById("details-drawer")?.open) { if (elapsed > 500) record("slow", `details opened ${elapsed} ms after tapping ${name}`); }
            else if (elapsed > 30000) record("details", `drawer still shut ${elapsed} ms after tapping ${name}; title rendered=${Boolean(document.querySelector("#details-title"))}`);
            else setTimeout(poll, 100);
        };
        setTimeout(poll, 100);
    }, true);

    const start = () => { if (saved() && !panel) build(); };
    if (document.body) start(); else addEventListener("DOMContentLoaded", start, { once: true });
})();
