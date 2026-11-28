// Explicit user-mediated output effects; no content leaves the browser.
window.acornDownload = (text, filename = "acorn-result.json", mime = "application/json;charset=utf-8") => {
    let url;
    try {
        url = URL.createObjectURL(new Blob([text], { type: ["application/json;charset=utf-8", "application/json-patch+json;charset=utf-8", "text/plain;charset=utf-8", "text/turtle;charset=utf-8"].includes(mime) ? mime : "text/plain;charset=utf-8" }));
        const link = document.createElement("a");
        link.href = url;
        link.download = filename.replace(/[^a-zA-Z0-9._-]/g, "_").slice(0, 100) || "acorn-result.txt";
        link.click();
        setTimeout(() => URL.revokeObjectURL(url), 1000);
    } catch {
        if (url) URL.revokeObjectURL(url);
        window.acornChrome?.notifications.notify("Download unavailable. Copy the result instead.", "warning");
    }
};
window.acornCopy = async (text) => {
    const status = document.getElementById("output-status");
    const report = (message, kind) => {
        if (status) status.textContent = message;
        window.acornChrome?.notifications.notify(message, kind);
    };
    try { await navigator.clipboard.writeText(text); report("Copied to clipboard.", "success"); }
    catch { report("Clipboard unavailable. Select and copy the code manually.", "warning"); }
};
window.acornCelebrate = (() => {
    let celebrated = false;
    return () => {
        const heading = document.getElementById("result-heading");
        if (celebrated || !heading) return;
        celebrated = true;
        const burst = document.createElement("span");
        burst.className = "acorn-celebration";
        burst.setAttribute("aria-hidden", "true");
        const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
        for (const index of Array.from({ length: reduced ? 4 : 48 }, (_, index) => index)) {
            const angle = (-50 + ((index * 7) % 12) * 4) * Math.PI / 180;
            const radius = 42 + Math.floor(index / 12) * 27 + (index * 5) % 15;
            const piece = document.createElement("span");
            piece.className = "celebration-piece";
            piece.dataset.shape = ["circle", "square", "triangle", "strip"][index % 4];
            piece.style.setProperty("--x", `${Math.cos(angle) * radius}px`);
            piece.style.setProperty("--y", `${Math.sin(angle) * radius}px`);
            piece.style.setProperty("--rotation", `${index * 71}deg`);
            piece.style.setProperty("--delay", `${index % 6 * 20}ms`);
            piece.style.setProperty("--size", `${5 + index % 4}px`);
            piece.style.setProperty("--still-x", `${index % 4 * 12}px`);
            burst.append(piece);
        }
        heading.append(burst);
        setTimeout(() => burst.remove(), 1700);
    };
})();
let webMcpInstallationStarted = false;
let webMcpStatus;
function renderWebMcpStatus(status) {
    let label = status.querySelector(".webmcp-label");
    let state = status.querySelector(".webmcp-state");
    let icon = status.querySelector(".webmcp-icon");
    let reason = status.querySelector(".webmcp-reason");
    if ((!label || !state || !icon || !reason) && webMcpStatus) {
        label = document.createElement("span");
        label.className = "webmcp-label";
        label.textContent = "WebMCP";
        state = document.createElement("span");
        state.className = "webmcp-state";
        icon = document.createElement("span");
        icon.className = "webmcp-icon";
        icon.setAttribute("aria-hidden", "true");
        reason = document.createElement("span");
        reason.className = "webmcp-reason";
        state.append(icon, reason);
        status.replaceChildren(label, " ", state);
    }
    if (icon && reason && webMcpStatus) {
        if (status.dataset.state !== webMcpStatus.state) status.dataset.state = webMcpStatus.state;
        if (icon.textContent !== webMcpStatus.icon) icon.textContent = webMcpStatus.icon;
        if (reason.textContent !== webMcpStatus.reason) reason.textContent = webMcpStatus.reason;
    }
}
function showWebMcpStatus(state) {
    webMcpStatus = {
        state,
        icon: state === "installed" ? "✔ " : "❌ ",
        reason: state === "failed" ? "failed (manual tools available)" : state,
    };
    const status = document.getElementById("webmcp-status");
    if (status) renderWebMcpStatus(status);
}
async function installWebMcp() {
    const status = document.getElementById("webmcp-status");
    const moduleScript = document.querySelector('script[type="module"][src*="acorn-web"]');
    if (status && moduleScript && !webMcpInstallationStarted) {
        webMcpInstallationStarted = true;
        try {
            const [adapterModule, bindings] = await Promise.all([
                import(status.dataset.adapter), import(moduleScript.src),
            ]);
            const adapter = adapterModule.createAcornWebMcpAdapter(bindings);
            const installation = adapter.install();
            showWebMcpStatus(await installation.ready);
            window.addEventListener("pagehide", (event) => {
                if (!event.persisted) installation.dispose();
            });
        } catch (error) {
            showWebMcpStatus("failed");
            console.error(`WebMCP installation failed: ${error?.stack ?? error}`);
        }
    }
}
if (document.getElementById("webmcp-status")) void installWebMcp();
if (typeof MutationObserver === "function" && document.documentElement) {
    const observer = new MutationObserver(() => {
        const status = document.getElementById("webmcp-status");
        if (status && webMcpStatus) {
            renderWebMcpStatus(status);
        } else if (status && !webMcpInstallationStarted) void installWebMcp();
    });
    observer.observe(document.documentElement, { childList: true, subtree: true });
}

function createNotifier(show, schedule = setTimeout, cancel = clearTimeout) {
    const timers = new Map();
    let nextId = 0;
    const dismiss = (id) => {
        for (const [key, timer] of timers) {
            if (id !== undefined && key !== id) continue;
            cancel(timer);
            timers.delete(key);
            show("", "info", key);
        }
    };
    return {
        dismiss,
        notify(message, kind = "info") {
            const id = ++nextId;
            show(message, kind, id);
            timers.set(id, schedule(() => dismiss(id), 6000));
            return id;
        },
    };
}
function createTheme(preference, apply, storage = () => window.localStorage, override = "") {
    let systemDark = preference;
    let mode = "system";
    try {
        const saved = storage().getItem("acorn.theme.v1");
        if (["dark", "light", "system", "uswds"].includes(saved)) mode = saved;
    } catch {}
    let fromUrl = ["dark", "light", "uswds"].includes(override);
    if (fromUrl) mode = override;
    const rendered = () => mode === "system" ? systemDark ? "dark" : "light" : mode;
    const save = () => { try { storage().setItem("acorn.theme.v1", mode); } catch {} };
    const sync = () => apply(rendered(), mode, fromUrl);
    return {
        choose(choice) { if (["dark", "light", "system", "uswds"].includes(choice)) { mode = choice; fromUrl = false; save(); sync(); } },
        reset() { mode = "system"; fromUrl = false; try { storage().removeItem("acorn.theme.v1"); } catch {} sync(); },
        sync,
        toggle() { mode = rendered() === "dark" ? "light" : "dark"; fromUrl = false; save(); sync(); },
        update(dark) { systemDark = dark; sync(); },
    };
}
function createTour(loadDriver, environment) {
    let active;
    let generation = 0;
    let silent = false;
    const cancel = () => {
        generation += 1;
        silent = true;
        active?.destroy();
        active = undefined;
    };
    return {
        cancel,
        reset() { return environment.reset?.() ?? false; },
        async start() {
            cancel();
            const request = generation;
            const trigger = environment.find("#tour-start");
            try {
                const { driver } = await loadDriver();
                if (request !== generation) return;
                if (!trigger?.isConnected || !environment.find("#local-entry")) {
                    environment.notify("The tour is unavailable on this page. Return Home and try again.", "warning");
                    return;
                }
                const steps = [
                    ["#sample-data", "Start with an example", "Load a fictional research bucket to try Portfolio and the review tools."],
                    ["#local-entry", "Open your data", "Choose files or a folder, or drop them here. Supported files stay in this browser workspace."],
                    [".remote-entry > summary", "Load a repository bucket", "Open a GitHub or GitLab bucket by URL. Private repositories can use a token saved for this tab."],
                    ...(environment.mobile() ? [
                        ["#nav-toggle", "Explore the workspace", "Open this menu to reach Portfolio, Review, discovery, conversion, analysis, and app settings."],
                    ] : [
                        ['#workspace-navigation a[aria-label="Portfolio"]', "Explore your portfolio", "Browse loaded files and validated research activities, then select an item to inspect."],
                        ['#workspace-navigation a[aria-label="Review"]', "Review metadata", "Validate Research Activity Data, check other standards, assess FAIR principles, or measure readability."],
                        ['#workspace-navigation a[aria-label="Discover identifiers"]', "Find and inspect identifiers", "Discover persistent identifiers for research outputs, then inspect a known identifier."],
                        ['#workspace-navigation a[aria-label="Convert"]', "Convert metadata", "Map metadata between supported standards and review conversion warnings."],
                        ['#workspace-navigation a[aria-label="Content diff"]', "Compare and analyze", "Compare content changes, estimate algorithm complexity, or explore geospatial and research data tools."],
                        ['#workspace-navigation a[aria-label="Settings"]', "Manage your workspace", "Choose a theme, check saved workspace status, or clear data when you are finished."],
                    ]),
                    ...(environment.theme() === "uswds" ? [] : [["#theme-toggle", "Switch appearance", "Switch between light and dark themes. Choose USWDS in Settings."]]),
                ].filter(([element]) => environment.find(element)).map(([element, title, description]) => ({ element, popover: { title, description } }));
                silent = false;
                active = driver({
                    steps,
                    animate: !environment.reducedMotion(),
                    smoothScroll: false,
                    allowClose: true,
                    allowKeyboardControl: true,
                    disableActiveInteraction: true,
                    showProgress: true,
                    progressText: "{{current}} of {{total}}",
                    nextBtnText: "Next",
                    prevBtnText: "Back",
                    doneBtnText: "Done",
                    closeBtnLabel: "Close tour",
                    popoverClass: `acorn-tour ${environment.theme()}`,
                    onDestroyStarted(_element, _step, { reason }) {
                        active?.destroy();
                        active = undefined;
                        if (!silent) {
                            if (reason === "done") {
                                environment.complete?.();
                                (environment.find("#sample-data") ?? environment.find("#home-source-trigger"))?.focus();
                            } else if (trigger.isConnected) trigger.focus();
                            environment.notify(reason === "done" ? "Tour complete. Choose sample data or open a file." : "Tour closed. You can restart it from Home.", reason === "done" ? "success" : "info");
                        }
                    },
                });
                active.drive();
            } catch {
                if (request === generation) environment.notify("The tour could not load. All research tools remain available.", "warning");
            }
        },
    };
}
function installChrome() {
    const workspace = document.querySelector(".workspace");
    if (!workspace || !window.matchMedia) return;
    const preference = window.matchMedia("(prefers-color-scheme: dark)");
    const theme = createTheme(preference.matches, (rendered, mode, fromUrl) => {
        workspace.dataset.theme = rendered;
        window.acornInitialTheme = workspace.dataset.theme;
        document.documentElement.dataset.theme = workspace.dataset.theme;
        const favicon = document.getElementById("app-favicon");
        if (favicon) favicon.href = rendered === "dark" ? favicon.dataset.darkIcon : rendered === "uswds" ? favicon.dataset.uswdsIcon : favicon.dataset.lightIcon;
        const button = document.getElementById("theme-toggle");
        button?.setAttribute("aria-label", `Switch to ${rendered === "dark" ? "light" : "dark"} theme (current: ${mode === "system" ? `System ${rendered}` : mode === "uswds" ? "USWDS" : rendered})`);
        if (rendered === "uswds") button?.removeAttribute("aria-pressed");
        else button?.setAttribute("aria-pressed", String(rendered === "dark"));
        const label = document.getElementById("theme-label");
        if (label) label.textContent = rendered === "uswds" ? "USWDS" : rendered === "dark" ? "Dark" : "Light";
        for (const choice of ["dark", "light", "system", "uswds"]) {
            document.querySelector(`[data-theme-choice="${choice}"]`)?.setAttribute("aria-pressed", String(choice === mode));
        }
        const modeLabel = document.getElementById("theme-mode");
        if (modeLabel) {
            modeLabel.textContent = mode === "system" ? "Following your system preference." : mode === "uswds" ? "Using the USWDS appearance." : "Using your saved theme preference.";
            if (fromUrl) modeLabel.textContent = "Using the theme from this URL.";
        }
    }, () => window.localStorage, window.acornThemeOverride);
    const notifications = createNotifier((message, kind, id) => {
        const stack = document.getElementById("notifications");
        const template = document.getElementById("notification-template");
        if (!stack || !template) return;
        if (!message) { stack.querySelector(`[data-notification-id="${id}"]`)?.remove(); return; }
        const region = template.cloneNode(true);
        region.removeAttribute("id");
        region.hidden = false;
        region.dataset.notificationId = String(id);
        region.dataset.kind = ["success", "warning"].includes(kind) ? kind : "info";
        region.querySelector(".notification-text").textContent = message;
        region.querySelector("button").addEventListener("click", () => notifications.dismiss(id));
        stack.append(region);
    });
    const tourKey = "acorn.tour.completed.v1";
    const setTourCompleted = (completed) => {
        document.documentElement.dataset.acornTourComplete = String(completed);
        try {
            if (completed) window.localStorage.setItem(tourKey, "true");
            else window.localStorage.removeItem(tourKey);
            return true;
        } catch { return false; }
    };
    try { document.documentElement.dataset.acornTourComplete = String(window.localStorage.getItem(tourKey) === "true"); }
    catch { document.documentElement.dataset.acornTourComplete = "false"; }
    const tour = createTour(() => import(document.getElementById("tour-start").dataset.driver), {
        complete: () => setTourCompleted(true),
        find: (selector) => document.querySelector(selector),
        mobile: () => window.getComputedStyle(document.getElementById("workspace-navigation")).display === "none",
        notify: notifications.notify,
        reducedMotion: () => window.matchMedia("(prefers-reduced-motion: reduce)").matches,
        reset: () => setTourCompleted(false),
        theme: () => workspace.dataset.theme,
    });
    window.acornChrome = { notifications, theme, tour };
    theme.sync();
    preference.addEventListener("change", (event) => theme.update(event.matches));
    window.addEventListener("resize", () => {
        const toggle = document.getElementById("nav-toggle");
        if (toggle?.getAttribute("aria-expanded") === "true" && window.getComputedStyle(toggle.parentElement).display === "none") {
            // Close through Dioxus so drawer state, aria-expanded and main inertness agree.
            toggle.click();
        }
    });
    window.addEventListener("pagehide", () => { tour.cancel(); notifications.dismiss(); });
}
if (document.querySelector(".workspace")) installChrome();
else if (typeof MutationObserver === "function" && document.documentElement) {
    const observer = new MutationObserver(() => {
        if (document.querySelector(".workspace")) { observer.disconnect(); installChrome(); }
    });
    observer.observe(document.documentElement, { childList: true, subtree: true });
}

const workspaceLimits = { count: 500, depth: 20, entries: 10000, file: 2 * 1024 * 1024, total: 32 * 1024 * 1024 };
function validWorkspacePath(path) {
    const parts = path.split("/");
    // oxlint-disable-next-line no-control-regex -- Reject control characters in workspace paths.
    return !/[\\:\x00-\x1f\x7f]/.test(path) && parts.length <= workspaceLimits.depth
        && parts.every((part) => part && part !== "." && part !== "..") && /\.(cff|json|jsonld|rdf|ttl|ya?ml|md|txt|svg|png|jpe?g|webp)$/i.test(path);
}
function workspaceImageMime(path) {
    if (/\.png$/i.test(path)) return "image/png";
    if (/\.jpe?g$/i.test(path)) return "image/jpeg";
    if (/\.webp$/i.test(path)) return "image/webp";
    return "";
}
function workspaceImageContent(path, buffer) {
    const mime = workspaceImageMime(path);
    const bytes = new Uint8Array(buffer);
    const valid = mime === "image/png" ? [137, 80, 78, 71, 13, 10, 26, 10].every((byte, index) => bytes[index] === byte)
        : mime === "image/jpeg" ? bytes[0] === 255 && bytes[1] === 216 && bytes[2] === 255
            : mime === "image/webp" && [82, 73, 70, 70].every((byte, index) => bytes[index] === byte)
                && [87, 69, 66, 80].every((byte, index) => bytes[index + 8] === byte);
    if (!valid) throw new Error("Image bytes do not match the file extension.");
    const parts = [];
    for (let start = 0; start < bytes.length; start += 32768) parts.push(String.fromCharCode(...bytes.subarray(start, start + 32768)));
    return `data:${mime};base64,${btoa(parts.join(""))}`;
}
async function readWorkspaceFiles(candidates, skipped = 0) {
    const files = [];
    const paths = new Set();
    let bytes = 0;
    for (const { path, file } of [...candidates].sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0)) {
        if (!validWorkspacePath(path) || paths.has(path) || files.length >= workspaceLimits.count || file.size > workspaceLimits.file || bytes + file.size > workspaceLimits.total) { skipped += 1; continue; }
        try {
            const buffer = await file.arrayBuffer();
            if (buffer.byteLength > workspaceLimits.file || bytes + buffer.byteLength > workspaceLimits.total) { skipped += 1; continue; }
            const image = workspaceImageMime(path);
            const content = image ? workspaceImageContent(path, buffer) : new TextDecoder("utf-8", { fatal: true }).decode(buffer);
            const storedBytes = image ? content.length : buffer.byteLength;
            if (bytes + storedBytes > workspaceLimits.total) { skipped += 1; continue; }
            files.push({ path, content }); paths.add(path); bytes += storedBytes;
        } catch { skipped += 1; }
    }
    return { files, skipped };
}
async function readWorkspaceEntries(entries) {
    const candidates = [];
    let skipped = 0;
    let visited = 0;
    const visit = async (entry, prefix = "") => {
        visited += 1;
        const path = prefix + entry.name;
        if (visited > workspaceLimits.entries || path.split("/").length > workspaceLimits.depth) { skipped += 1; return; }
        try {
            if (entry.isFile) candidates.push({ path, file: await new Promise((resolve, reject) => entry.file(resolve, reject)) });
            else if (entry.isDirectory) {
                const reader = entry.createReader();
                let children;
                do {
                    children = await new Promise((resolve, reject) => reader.readEntries(resolve, reject));
                    for (const child of children) {
                        if (visited >= workspaceLimits.entries) { skipped += 1; break; }
                        await visit(child, path + "/");
                    }
                } while (children.length && visited < workspaceLimits.entries);
            } else skipped += 1;
        } catch { skipped += 1; }
    };
    for (const entry of entries) {
        if (visited >= workspaceLimits.entries) { skipped += 1; break; }
        await visit(entry);
    }
    return readWorkspaceFiles(candidates, skipped);
}
function createWorkspaceInput() {
    let subscriber;
    let generation = 0;
    let picker;
    const cancel = () => { generation += 1; picker?.remove(); picker = undefined; window.acornRemote?.cancel(); };
    const deliver = async (work) => {
        window.acornRemote?.cancel();
        const request = ++generation;
        try {
            const result = await work;
            if (request === generation) subscriber?.(result);
        } catch { if (request === generation) subscriber?.({ files: [], skipped: 1 }); }
    };
    return {
        cancel,
        connect(callback) { cancel(); subscriber = callback; },
        disconnect() { cancel(); subscriber = undefined; },
        pick(mode) {
            cancel();
            const input = document.createElement("input");
            input.type = "file"; input.multiple = true; input.accept = ".json,.yaml,.yml,.md,.txt,.svg,.png,.jpg,.jpeg,.webp";
            if (mode === "folder") {
                if (!("webkitdirectory" in input)) { window.acornChrome?.notifications.notify("Folder selection is unavailable in this browser. Choose files instead.", "warning"); return; }
                input.webkitdirectory = true;
            }
            input.hidden = true; document.body.append(input); picker = input;
            input.addEventListener("cancel", () => { input.remove(); if (picker === input) picker = undefined; }, { once: true });
            input.addEventListener("change", () => {
                if (picker !== input) return;
                const all = Array.from(input.files || []);
                const candidates = all.slice(0, workspaceLimits.entries).map((file) => ({ path: file.webkitRelativePath || file.name, file }));
                input.remove(); if (picker === input) picker = undefined;
                void deliver(readWorkspaceFiles(candidates, Math.max(0, all.length - workspaceLimits.entries)));
            }, { once: true });
            input.click();
        },
        drop(event) {
            // Capture entry references synchronously while the drop's data store is readable.
            const entries = Array.from(event.dataTransfer?.items || []).map((item) => item.webkitGetAsEntry?.()).filter(Boolean);
            const files = Array.from(event.dataTransfer?.files || []);
            void deliver(entries.length ? readWorkspaceEntries(entries) : readWorkspaceFiles(files.slice(0, workspaceLimits.entries).map((file) => ({ path: file.name, file })), Math.max(0, files.length - workspaceLimits.entries)));
        },
    };
}
window.acornWorkspace = { ...createWorkspaceInput(), validPath: validWorkspacePath, imageMime: workspaceImageMime, imageContent: workspaceImageContent };
if (document.addEventListener) {
    document.addEventListener("keydown", (event) => {
        if ((!event.metaKey && !event.ctrlKey) || event.altKey || event.repeat || (event.code !== "Backslash" && event.key !== "\\" && !(event.shiftKey && event.key === "|"))) return;
        const selector = event.shiftKey ? ".graph-panel-toggle, .editor-popout .results-toggle" : "#nav-toggle, .nav-controls button.collapse";
        const toggle = [...document.querySelectorAll(selector)].find(button => button.getClientRects().length && getComputedStyle(button).visibility !== "hidden");
        if (toggle) { event.preventDefault(); event.stopPropagation(); toggle.click(); }
    }, true);
    const dismissibleDetails = ".workflow-menu[open], .import-seeds-help[open]";
    document.addEventListener("click", (event) => {
        document.querySelectorAll(dismissibleDetails).forEach((popup) => { if (!popup.contains(event.target)) popup.removeAttribute("open"); });
    });
    document.addEventListener("keydown", (event) => {
        if (event.key === "Escape") document.querySelectorAll(dismissibleDetails).forEach((popup) => { popup.removeAttribute("open"); popup.querySelector("summary").focus(); });
    });
    document.addEventListener("dragover", (event) => { if (event.target.closest?.("[data-workspace-drop]")) event.preventDefault(); });
    document.addEventListener("drop", (event) => {
        if (event.target.closest?.("[data-workspace-drop]")) { event.preventDefault(); window.acornWorkspace.drop(event); }
    });
}

async function verifySkill(manifest, definition, archive, version, hash) {
    if (manifest.schemaVersion !== 1 || manifest.appVersion !== version || manifest.compatibility?.cli !== version
        || manifest.definition?.file !== "SKILL.md" || manifest.archive?.file !== "acorn-skill.zip"
        || !/^[a-f0-9]{64}$/.test(manifest.skillRevision || "")
        || manifest.files?.["SKILL.md"] !== manifest.definition?.sha256) throw new Error("The bundled skill does not match this app. Reload the matching app release before exporting.");
    if (await hash(definition) !== manifest.definition.sha256 || await hash(archive) !== manifest.archive.sha256) throw new Error("The bundled skill failed its integrity check. Reload or reinstall the matching app release before exporting.");
    return { manifest, definition: new TextDecoder("utf-8", { fatal: true }).decode(definition) };
}
const skillBundles = new Map();
window.acornSkill = {
    async load(base, version) {
        const url = new URL(base + "/", document.baseURI);
        if (url.origin !== location.origin) throw new Error("The skill must be bundled with this app.");
        const key = `${url.href}:${version}`;
        if (!skillBundles.has(key)) {
            const fetchBytes = async (name) => {
                const response = await fetch(new URL(name, url), { credentials: "omit", redirect: "error" });
                if (!response.ok) throw new Error("The bundled skill is missing. Rebuild or reload this app release.");
                const bytes = await response.arrayBuffer();
                if (bytes.byteLength > 8 * 1024 * 1024) throw new Error("The bundled skill exceeds its size limit.");
                return bytes;
            };
            const promise = Promise.all([fetchBytes("manifest.json"), fetchBytes("SKILL.md"), fetchBytes("acorn-skill.zip")]).then(async ([metadata, definition, archive]) => {
                const hash = async (bytes) => Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))).map((byte) => byte.toString(16).padStart(2, "0")).join("");
                const result = await verifySkill(JSON.parse(new TextDecoder().decode(metadata)), definition, archive, version, hash);
                return { ...result, archive };
            });
            skillBundles.set(key, promise);
            promise.catch(() => skillBundles.delete(key));
        }
        const { manifest, definition } = await skillBundles.get(key);
        return { manifest, definition };
    },
    async download(base, version) {
        try {
            await this.load(base, version);
            const url = new URL(base + "/", document.baseURI);
            const { archive } = await skillBundles.get(`${url.href}:${version}`);
            const objectUrl = URL.createObjectURL(new Blob([archive], { type: "application/zip" }));
            const link = document.createElement("a"); link.href = objectUrl; link.download = `acorn-skill-${version}.zip`; link.click();
            setTimeout(() => URL.revokeObjectURL(objectUrl), 1000);
            window.acornChrome?.notifications.notify("Skill archive downloaded. Review it before adding it to your agent environment.", "success");
        } catch (error) { window.acornChrome?.notifications.notify(error.message, "warning"); }
    },
};

function isLocalMapUrl(url, page) {
    const loopback = (hostname) => ["127.0.0.1", "localhost"].includes(hostname);
    return url.origin === page.origin || (url.protocol === "http:" && page.protocol === "http:" && loopback(url.hostname) && loopback(page.hostname));
}
window.acornMap = (() => {
    let bridge;
    let observer;
    let generation = 0;
    let state = { markers: [], selected: null, theme: "dark" };
    const theme = () => document.querySelector(".workspace")?.dataset.theme || "dark";
    return {
        update(next) { state = { ...next, theme: theme() }; bridge?.update(state); },
        async connect(moduleUrl, cssUrl, notify) {
            const request = ++generation;
            try {
                const host = document.getElementById("geospatial-map");
                const url = new URL(moduleUrl, document.baseURI);
                if (!isLocalMapUrl(url, location)) throw new Error("Map assets must be local to this app.");
                if (cssUrl && !document.querySelector("link[data-map-style]")) {
                    const link = document.createElement("link"); link.rel = "stylesheet"; link.href = cssUrl; link.dataset.mapStyle = "true"; document.head.append(link);
                }
                const module = await import(url.href);
                if (request !== generation || !host?.isConnected) return;
                bridge = module.mount(host, { ...state, theme: theme() }, notify);
                observer = new MutationObserver(() => bridge?.update({ ...state, theme: theme() }));
                const workspace = document.querySelector(".workspace");
                if (workspace) observer.observe(workspace, { attributes: true, attributeFilter: ["data-theme"] });
            } catch (error) {
                // The Dioxus development log bridge accepts only string arguments; an Error object arrives as {}.
                console.error(`Local map initialization failed: ${error?.message ?? error}\n${error?.stack ?? ""}`);
                if (request === generation) notify({ type: "error", message: "Map unavailable. Organization data remains available in the table." });
            }
        },
        disconnect() { generation += 1; observer?.disconnect(); bridge?.dispose(); bridge = undefined; observer = undefined; state = { markers: [], selected: null, theme: "dark" }; },
    };
})();

// Operations run in one module worker over the shared release payload; an unavailable worker means callers run in-thread.
function createOperations(spawn) {
    let worker;
    let disabled = false;
    let next = 0;
    const pending = new Map();
    const status = { served: 0 };
    function stop(reply) {
        worker?.terminate();
        worker = undefined;
        pending.forEach((settle) => settle(reply));
        pending.clear();
    }
    function receive({ data }) {
        const settle = pending.get(data.id);
        pending.delete(data.id);
        if (data.stage === "load") {
            disabled = true;
            settle?.({ unavailable: data.failed });
            stop({ unavailable: data.failed });
        } else if (data.stage === "run") {
            // A trapped WASM instance cannot be reused; the next request starts a fresh worker.
            const error = { error: "The operation stopped unexpectedly. Try a smaller input or reload the app." };
            settle?.(error);
            stop(error);
        } else {
            if (data.reply !== null) status.served += 1;
            settle?.({ reply: data.reply });
        }
    }
    function start() {
        try { worker = spawn(); } catch { worker = undefined; }
        if (worker) {
            worker.onmessage = receive;
            worker.onerror = (event) => { event.preventDefault?.(); disabled = true; stop({ unavailable: event.message || "The operation worker failed to start." }); };
        } else disabled = true;
        return worker;
    }
    function post(message) {
        const target = disabled ? undefined : worker ?? start();
        next += 1;
        const id = next;
        return target
            ? new Promise((settle) => { pending.set(id, settle); target.postMessage({ id, message }); })
            : Promise.resolve({ unavailable: "The operation worker is unavailable." });
    }
    return { run: (message) => post(message), warm: () => { void post(null); }, status };
}
function spawnOperationWorker(url, loader) {
    const worker = typeof Worker === "function" && url && loader ? new Worker(url, { type: "module" }) : undefined;
    worker?.postMessage({ loader });
    return worker;
}
const operationWorker = typeof document !== "undefined" ? document.currentScript?.dataset?.worker : undefined;
window.acornOperations = createOperations(() => spawnOperationWorker(operationWorker, document.querySelector('script[src*="acorn-web"]')?.src));

if (window.dispatchEvent) window.dispatchEvent(new Event("acorn-effects-ready"));
