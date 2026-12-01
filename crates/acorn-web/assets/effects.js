// Explicit user-mediated output effects; no content leaves the browser.
const safeFilename = (filename) => filename.replace(/[^a-zA-Z0-9._-]/g, "_").slice(0, 100) || "acorn-result.txt";
// Whether this window holds only an editor or Oakley's chat.
const isPopout = () => Boolean(window.acornInitialEditorId || window.acornInitialOakleyWindow);
// The desktop app's native commands. A popout has none of its own, so the main window that opened it runs them.
function nativeHost() {
    try { return (isPopout() && window.opener?.__TAURI__) || window.__TAURI__; }
    catch { return window.__TAURI__; }
}
window.acornNativeHost = nativeHost;
// Save text through the desktop app's dialog.
function saveNative(text, filename) {
    nativeHost().core.invoke("save_text", { content: text, filename: safeFilename(filename) }).then((saved) => {
        if (saved) window.acornChrome?.notifications.notify("Saved selected file.", "info");
    }).catch(() => window.acornChrome?.notifications.notify("Save unavailable. Copy the result instead.", "warning"));
}
// Save the Blob that `create` makes as a browser download, reporting `failure` when that is refused.
function saveBlob(create, filename, failure) {
    let url;
    try {
        url = URL.createObjectURL(create());
        const link = document.createElement("a");
        link.href = url;
        link.download = filename;
        link.click();
        setTimeout(() => URL.revokeObjectURL(url), 1000);
    } catch {
        if (url) URL.revokeObjectURL(url);
        window.acornChrome?.notifications.notify(failure, "warning");
    }
}
window.acornDownload = (text, filename = "acorn-result.json", mime = "application/json;charset=utf-8") => {
    if (window.__TAURI__?.core) saveNative(text, filename);
    else saveBlob(() => new Blob([text], { type: ["application/json;charset=utf-8", "application/json-patch+json;charset=utf-8", "text/html;charset=utf-8", "text/plain;charset=utf-8", "text/turtle;charset=utf-8"].includes(mime) ? mime : "text/plain;charset=utf-8" }), safeFilename(filename), "Download unavailable. Copy the result instead.");
};
// Save a workspace file under its own name. An image or PDF is held as an asset reference or a `data:` URL and saved as its
// bytes; one whose bytes are gone is reported, never saved as its reference. The desktop dialog only saves text.
window.acornDownloadFile = (content, filename, mime) => {
    const binary = /^(?:image\/(?:png|jpeg|webp)|application\/pdf)$/.test(mime);
    if (window.__TAURI__?.core && !binary) saveNative(content, filename);
    else saveBlob(() => {
        const blob = binary ? workspaceAssets.blob(workspaceAssets.fromDataUrl(content)) : new Blob([content], { type: `${mime};charset=utf-8` });
        if (!blob) throw new Error("The file's bytes are not loaded.");
        return blob;
    }, filename, `Could not download ${filename}.`);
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
            // Oakley runs the same tools, also in browsers without a model context.
            window.acornWebMcp = adapter;
            window.dispatchEvent(new Event("acorn-webmcp-ready"));
            const installation = adapter.install();
            showWebMcpStatus(await installation.ready);
            window.addEventListener("pagehide", (event) => {
                if (!event.persisted) installation.dispose();
            });
        } catch (error) {
            // Whoever waits for the tools goes on without them.
            window.acornWebMcpSettled = true;
            window.dispatchEvent(new Event("acorn-webmcp-ready"));
            showWebMcpStatus("failed");
            console.error(`WebMCP installation failed: ${error?.stack ?? error}`);
        }
    }
}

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
    window.acornWebMcpState = state;
    window.dispatchEvent(new Event("acorn-webmcp-state"));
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

function createGridTitleGlitch(environment, schedule = setTimeout, cancel = clearTimeout, random = Math.random) {
    let nextTimer;
    let clearTimer;
    let activeTitle;
    const nextDelay = () => 7300 + Math.floor(random() * 9000);

    const stop = () => {
        if (nextTimer !== undefined) cancel(nextTimer);
        if (clearTimer !== undefined) cancel(clearTimer);
        activeTitle?.classList.remove("grid-title-glitch");
        nextTimer = undefined;
        clearTimer = undefined;
        activeTitle = undefined;
    };
    const sync = () => {
        if (environment.enabled()) {
            if (nextTimer === undefined) nextTimer = schedule(tick, nextDelay());
        } else stop();
    };
    const tick = () => {
        nextTimer = undefined;
        if (environment.enabled()) {
            activeTitle = environment.find();
            if (activeTitle) {
                activeTitle.classList.add("grid-title-glitch");
                clearTimer = schedule(() => {
                    activeTitle?.classList.remove("grid-title-glitch");
                    activeTitle = undefined;
                    clearTimer = undefined;
                }, 320);
            }
            nextTimer = schedule(tick, nextDelay());
        }
    };
    return { stop, sync };
}
const notificationDuration = 6000;
const notificationOffscreen = "translateX(calc(100% + 24px))";
function createNotifier(show, schedule = setTimeout, cancel = clearTimeout) {
    const timers = new Map();
    let nextId = 0;
    const dismiss = (id) => {
        for (const [key, timer] of timers) {
            if (id !== undefined && key !== id) continue;
            cancel(timer);
            timers.delete(key);
            show("", "info", key, 0);
        }
    };
    return {
        dismiss,
        notify(message, kind = "info") {
            const id = ++nextId;
            show(message, kind, id, notificationDuration);
            timers.set(id, schedule(() => dismiss(id), notificationDuration));
            return id;
        },
    };
}
function createTheme(preference, apply, storage = () => window.localStorage, override = "", notify = () => {}) {
    let systemDark = preference;
    const accents = window.acornThemes.flatMap((theme) => theme.accents.map((accent) => accent.id));
    const modes = [...window.acornThemes.map((theme) => theme.id), "system"];
    const syntaxChoices = ["acorn-light", "auto", "dracula", "github", "gruvbox", "material-dark", "night-owl", "nord", "one-dark", "solarized", "uswds", "vscode"];
    const readSaved = () => {
        let mode = "system";
        let accent = "tron";
        let syntax = "auto";
        try {
            const saved = storage();
            const savedMode = saved.getItem("acorn.v1.appearance.theme");
            const savedAccent = saved.getItem("acorn.v1.appearance.grid-accent");
            const savedSyntax = saved.getItem("acorn.v1.appearance.syntax-theme");
            if (modes.includes(savedMode)) mode = savedMode;
            if (accents.includes(savedAccent)) accent = savedAccent;
            if (syntaxChoices.includes(savedSyntax)) syntax = savedSyntax;
        } catch {}
        return { mode, accent, syntax };
    };
    let { mode, accent, syntax } = readSaved();
    let fromUrl = window.acornThemes.some((theme) => theme.id === override);
    if (fromUrl) mode = override;
    const changed = (kind) => { sync(); notify(kind); };

    const rendered = () => mode === "system" ? systemDark ? "dark" : "light" : mode;
    const save = () => { try { storage().setItem("acorn.v1.appearance.theme", mode); } catch {} };
    const sync = () => apply(rendered(), mode, fromUrl, accent, syntax);
    return {
        choose(choice) { if (modes.includes(choice)) { mode = choice; fromUrl = false; save(); changed("theme"); } },
        chooseAccent(choice) { if (accents.includes(choice)) { accent = choice; mode = "grid"; fromUrl = false; try { storage().setItem("acorn.v1.appearance.grid-accent", accent); } catch {} save(); changed("theme"); } },
        chooseSyntax(choice) { if (syntaxChoices.includes(choice)) { syntax = choice; try { storage().setItem("acorn.v1.appearance.syntax-theme", syntax); } catch {} changed("syntax"); } },
        refresh(followTheme = false) { const saved = readSaved(); if (!fromUrl || followTheme) { mode = saved.mode; fromUrl = false; } accent = saved.accent; syntax = saved.syntax; sync(); },
        reset() { mode = "system"; accent = "tron"; syntax = "auto"; fromUrl = false; try { storage().removeItem("acorn.v1.appearance.theme"); storage().removeItem("acorn.v1.appearance.grid-accent"); storage().removeItem("acorn.v1.appearance.syntax-theme"); } catch {} changed("theme"); },
        sync,
        toggle() { mode = rendered() === "dark" ? "light" : "dark"; fromUrl = false; save(); changed("theme"); },
        update(dark) { systemDark = dark; sync(); },
    };
}
function createSectionMemory(storage = () => window.localStorage) {
    const key = "acorn.v1.state.settings-sections.open";
    const read = () => {
        try {
            const raw = storage().getItem(key);
            const saved = raw && raw.length <= 2048 ? JSON.parse(raw) : null;
            return saved && typeof saved === "object" && !Array.isArray(saved) ? saved : {};
        } catch { return {}; }
    };
    return {
        clear() { try { storage().removeItem(key); return true; } catch { return false; } },
        restore(section, settle = (done) => requestAnimationFrame(() => requestAnimationFrame(done))) {
            const open = read()[section.id];
            if (typeof open === "boolean" && section.open !== open) {
                section.dataset.restoring = "";
                section.open = open;
                settle(() => { delete section.dataset.restoring; });
            }
        },
        save(section) { try { storage().setItem(key, JSON.stringify({ ...read(), [section.id]: section.open })); return true; } catch { return false; } },
    };
}
function installSectionMemory() {
    const memory = createSectionMemory();
    const selector = ".info-page[data-page=settings] > details.settings-section[id]";
    const restored = new WeakSet();
    const restore = () => document.querySelectorAll(selector).forEach((section) => {
        if (!restored.has(section)) { restored.add(section); memory.restore(section); }
    });
    document.addEventListener("toggle", (event) => { if (restored.has(event.target)) memory.save(event.target); }, true);
    restore();
    if (typeof MutationObserver === "function") new MutationObserver(restore).observe(document.documentElement, { childList: true, subtree: true });
    window.acornSettingsSections = memory;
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
                    ["[data-template-trigger]", "Start a new record", "No files yet? Start from a Research Activity Data template, fill it in, then check it in Review."],
                    [".remote-entry > summary", "Load a repository bucket", "Open a GitHub or GitLab bucket by URL. Private repositories can use a token saved for this tab."],
                    ...(environment.mobile() ? [
                        ["#nav-toggle", "Explore the workspace", "Open this menu to reach Portfolio, Review, discovery, conversion, the map and graph, and app settings."],
                    ] : [
                        [".sidebar-session", "Your workspace at a glance", "See how many activities and files are loaded. Select this summary to open Portfolio."],
                        ['#workspace-navigation a[aria-label="Portfolio"]', "Explore your portfolio", "Browse loaded files and validated research activities, then select an item to inspect."],
                        ['#workspace-navigation a[aria-label="Review"]', "Review metadata", "Validate Research Activity Data, check other standards, assess FAIR principles, or measure readability."],
                        ['#workspace-navigation a[aria-label="Format metadata"]', "Tidy up metadata", "Clean up citation and repository metadata, such as CFF or DataCite, and preview the formatted result."],
                        ['#workspace-navigation a[aria-label="Discover identifiers"]', "Find and inspect identifiers", "Discover persistent identifiers for research outputs, then inspect a known identifier."],
                        ['#workspace-navigation a[aria-label="Compare"]', "Compare content", "Compare two documents as a unified diff or JSON Patch."],
                        ['#workspace-navigation a[aria-label="Convert"]', "Convert metadata", "Map metadata between supported standards and review conversion warnings."],
                        ['#workspace-navigation a[aria-label="Geospatial"]', "Map research organizations", "See where the organizations in your validated activities are located on an interactive globe. Locations come from a built-in index."],
                        ['#workspace-navigation a[aria-label="Graph"]', "See how research connects", "Explore how activities, people, organizations, and projects link together. Select any point to see its details."],
                        ['#workspace-navigation a[aria-label="Software"]', "Analyze software", "Review research software and compare the algorithmic complexity of code."],
                        ['#workspace-navigation a[aria-label="Settings"]', "Manage your workspace", "Choose a theme, check saved workspace status, or clear data when you are finished."],
                        ['#workspace-navigation a[aria-label="About"]', "Your data stays private", 'Learn how <abbr title="Accessible Content Optimization for Research Needs">ACORN</abbr> works. Tools run on this device, remote sources load only when you ask, and nothing is tracked.'],
                    ]),
                    ...(window.acornThemes.find((theme) => theme.id === environment.theme())?.group !== "ACORN" ? [] : [["#theme-toggle", "Switch appearance", "Switch between light and dark themes. Choose other themes in Settings."]]),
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
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
    const themeChannel = typeof BroadcastChannel === "function" ? new BroadcastChannel("acorn.v1.message.theme") : null;
    const titleGlitch = createGridTitleGlitch({
        enabled: () => window.acornThemes.find((theme) => theme.id === document.documentElement.dataset.theme)?.effect === "grid-glitch" && !reducedMotion.matches,
        find: () => document.querySelector(".workspace main h1.page-title, .workspace main h1.home-subtitle"),
    });
    const theme = createTheme(preference.matches, (rendered, mode, fromUrl, accent, syntax) => {
        const currentWorkspace = document.querySelector(".workspace") || workspace;
        const descriptor = window.acornThemes.find((theme) => theme.id === rendered);
        currentWorkspace.dataset.theme = rendered;
        currentWorkspace.dataset.colorScheme = descriptor.colorScheme;
        currentWorkspace.dataset.branding = descriptor.branding;
        currentWorkspace.dataset.defaultSyntax = descriptor.defaultSyntax;
        currentWorkspace.dataset.gridAccent = accent;
        currentWorkspace.dataset.syntaxTheme = syntax;
        window.acornInitialTheme = rendered;
        window.acornInitialGridAccent = accent;
        window.acornInitialSyntaxTheme = syntax;
        document.documentElement.dataset.theme = rendered;
        document.documentElement.dataset.colorScheme = descriptor.colorScheme;
        document.documentElement.dataset.branding = descriptor.branding;
        document.documentElement.dataset.gridAccent = accent;
        document.documentElement.dataset.syntaxTheme = syntax;
        const favicon = document.getElementById("app-favicon");
        if (favicon) favicon.href = descriptor.branding === "grid" ? favicon.getAttribute(`data-grid-${accent}-icon`) : favicon.dataset[`${descriptor.branding}Icon`];
        const button = document.getElementById("theme-toggle");
        if (button) button.hidden = descriptor.group !== "ACORN";
        button?.setAttribute("aria-label", `Switch to ${rendered === "dark" ? "light" : "dark"} theme (current: ${mode === "system" ? `System ${rendered}` : descriptor.label})`);
        if (descriptor.group !== "ACORN") button?.removeAttribute("aria-pressed");
        else button?.setAttribute("aria-pressed", String(rendered === "dark"));
        const staticLabel = document.querySelector(".theme-static-package");
        if (staticLabel) { staticLabel.textContent = descriptor.label; staticLabel.hidden = descriptor.group === "ACORN" || descriptor.branding === "grid" || descriptor.branding === "uswds"; }
        const label = document.getElementById("theme-label");
        if (label) label.textContent = descriptor.label;
        for (const choice of [...window.acornThemes.map((theme) => theme.id), "system"]) {
            document.querySelector(`[data-theme-choice="${choice}"]`)?.setAttribute("aria-pressed", String(choice === mode));
        }
        const grid = document.querySelector(".theme-selector-grid-theme");
        if (grid) grid.dataset.gridAccent = accent;
        for (const choice of window.acornThemes.flatMap((theme) => theme.accents.map((accent) => accent.id))) {
            document.querySelectorAll(`[data-grid-accent-choice="${choice}"]`).forEach((button) => button.setAttribute("aria-pressed", String(choice === accent)));
        }
        document.querySelectorAll("[data-syntax-theme-choice]").forEach((button) => button.setAttribute("aria-pressed", String(button.dataset.syntaxThemeChoice === syntax)));
        const modeLabel = document.getElementById("theme-mode");
        if (modeLabel) {
            modeLabel.textContent = mode === "system" ? "Following your system preference." : descriptor.description;
            if (fromUrl) modeLabel.textContent = "Using the theme from this URL.";
        }
        titleGlitch.sync();
    }, () => window.localStorage, window.acornThemeOverride, (kind) => themeChannel?.postMessage(kind));
    const notifications = createNotifier((message, kind, id, duration) => {
        const stack = document.getElementById("notifications");
        const template = document.getElementById("notification-template");
        const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
        if (!stack || !template) return;
        if (!message) {
            const leaving = stack.querySelector(`[data-notification-id="${id}"]`);
            if (!leaving || still) { leaving?.remove(); return; }
            leaving.removeAttribute("data-notification-id");
            leaving.getAnimations().forEach((animation) => animation.cancel());
            leaving.animate([{ transform: "translateX(0)", maxHeight: `${leaving.offsetHeight}px`, offset: 0, easing: "cubic-bezier(.4,0,1,1)" }, { transform: notificationOffscreen, maxHeight: `${leaving.offsetHeight}px`, paddingBlock: "16px", marginTop: "0px", offset: 0.45, easing: "ease-out" }, { transform: notificationOffscreen, maxHeight: "0px", paddingBlock: "0px", marginTop: "-8px", offset: 1 }], { duration: 200, fill: "forwards" })
                .finished.finally(() => leaving.remove());
            setTimeout(() => leaving.remove(), 350);
            return;
        }
        const region = template.cloneNode(true);
        region.removeAttribute("id");
        region.hidden = false;
        region.dataset.notificationId = String(id);
        region.dataset.kind = ["error", "success", "warning"].includes(kind) ? kind : "info";
        if (kind === "error") region.setAttribute("role", "alert");
        region.querySelector(".notification-text").textContent = message;
        region.querySelector("button").addEventListener("click", () => notifications.dismiss(id));
        const progress = document.createElement("span");
        progress.className = "notification-progress";
        progress.setAttribute("aria-hidden", "true");
        region.append(progress);
        stack.append(region);
        if (!still) {
            region.animate([{ transform: notificationOffscreen }, { transform: "translateX(0)" }], { duration: 320, easing: "cubic-bezier(.2,.8,.2,1)" });
            progress.animate([{ transform: "scaleX(1)" }, { transform: "scaleX(0)" }], { duration, fill: "forwards" });
        }
    });
    const tourKey = "acorn.v1.state.tour.completed";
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
        reducedMotion: () => reducedMotion.matches,
        reset: () => setTourCompleted(false),
        theme: () => document.querySelector(".workspace")?.dataset.theme ?? workspace.dataset.theme,
    });
    window.acornChrome = { notifications, theme, tour };
    theme.sync();
    themeChannel?.addEventListener("message", (event) => theme.refresh(isPopout() && event.data === "theme"));
    window.addEventListener("storage", (event) => {
        if (event.key === null || ["acorn.v1.appearance.grid-accent", "acorn.v1.appearance.syntax-theme", "acorn.v1.appearance.theme"].includes(event.key)) {
            theme.refresh(isPopout() && (event.key === null || event.key === "acorn.v1.appearance.theme"));
        }
    });
    installNavHighlight();
    installSectionMemory();
    preference.addEventListener("change", (event) => theme.update(event.matches));
    reducedMotion.addEventListener("change", () => titleGlitch.sync());
    window.addEventListener("pageshow", () => titleGlitch.sync());
    window.addEventListener("resize", () => {
        const toggle = document.getElementById("nav-toggle");
        if (toggle?.getAttribute("aria-expanded") === "true" && window.getComputedStyle(toggle.parentElement).display === "none") {
            // Close through Dioxus so drawer state, aria-expanded and main inertness agree.
            toggle.click();
        }
    });
    window.addEventListener("pagehide", (event) => { titleGlitch.stop(); tour.cancel(); notifications.dismiss(); if (!event.persisted) themeChannel?.close(); });
}
function installNavHighlight() {
    if (typeof MutationObserver !== "function") return;
    let nav;
    let workspace;
    let markers = [];
    let previous;
    const sync = (rebound = false) => {
        if (!nav) return;
        const active = nav.querySelector(".nav-item.active");
        const children = Array.from(nav.children);
        const activeIndex = children.indexOf(active);
        const section = activeIndex < 0 ? -1 : children.slice(0, activeIndex).filter((child) => child.classList.contains("nav-heading")).length - 1;
        markers.forEach((marker, index) => { if (index !== section) marker.classList.remove("is-active"); });
        const marker = markers[section];
        if (marker && active) {
            marker.style.left = `${active.offsetLeft}px`;
            marker.style.width = `${active.offsetWidth}px`;
            marker.style.height = `${active.offsetHeight}px`;
            if (rebound && previous?.section === section && previous.top !== active.offsetTop) {
                marker.style.transform = `translateY(${previous.top}px)`;
                marker.classList.add("is-active");
                marker.getBoundingClientRect();
            }
            marker.style.transform = `translateY(${active.offsetTop}px)`;
            marker.classList.add("is-active");
            previous = { section, top: active.offsetTop };
        }
    };
    const resizeObserver = typeof ResizeObserver === "function" ? new ResizeObserver(() => sync()) : null;
    const observer = new MutationObserver((records) => {
        if (records.some((record) => record.target === workspace || record.target.classList?.contains("nav-item"))) sync();
    });
    const bind = () => {
        const nextNav = document.querySelector("#workspace-navigation nav");
        const nextWorkspace = document.querySelector(".workspace");
        const nextMarkers = Array.from(nextNav?.querySelectorAll(".nav-slide-highlight") ?? []);
        // One marker per section heading; wait until the nav has rendered them all.
        const sections = nextNav?.querySelectorAll(".nav-heading").length ?? 0;
        if (nextNav && nextWorkspace && sections > 0 && nextMarkers.length === sections && nextNav !== nav) {
            observer.disconnect();
            resizeObserver?.disconnect();
            nav = nextNav;
            workspace = nextWorkspace;
            markers = nextMarkers;
            sync(true);
            nav.dataset.navHighlightReady = "true";
            observer.observe(nav, { attributes: true, attributeFilter: ["class", "aria-current"], subtree: true });
            observer.observe(workspace, { attributes: true, attributeFilter: ["class"] });
            resizeObserver?.observe(nav);
        }
    };
    bind();
    const replacements = new MutationObserver(() => { if (!nav?.isConnected || !workspace?.isConnected) bind(); });
    replacements.observe(document.documentElement, { childList: true, subtree: true });
    window.addEventListener("resize", () => sync());
    window.addEventListener("pagehide", () => { observer.disconnect(); replacements.disconnect(); resizeObserver?.disconnect(); });
}
if (document.querySelector(".workspace")) installChrome();
else if (typeof MutationObserver === "function" && document.documentElement) {
    const observer = new MutationObserver(() => {
        if (document.querySelector(".workspace")) { observer.disconnect(); installChrome(); }
    });
    observer.observe(document.documentElement, { childList: true, subtree: true });
}

const workspaceLimits = { configuration: 1024 * 1024, count: 10000, depth: 20, entries: 100000, file: 16 * 1024 * 1024, total: 256 * 1024 * 1024 };
function createWorkspaceInput() {
    let subscriber;
    let generation = 0;
    let picker;
    let pendingRefresh;
    // Folders of the last read, remembered once the app accepts its files.
    let opened;
    const reading = () => subscriber?.("reading");
    const cancel = () => { generation += 1; picker?.remove(); picker = undefined; opened = undefined; window.acornRemote?.cancel(); };
    const deliver = async (work) => {
        window.acornRemote?.cancel();
        const request = ++generation;
        try {
            const { records, result } = await work;
            if (request === generation) {
                opened = records;
                subscriber?.({ read: result });
            }
        } catch { if (request === generation) subscriber?.({ read: { files: [], skipped: 1 } }); }
    };
    // Choose a folder: a directory handle where the browser offers one, so it can be read again later; otherwise a
    // one-time folder input. Calls `chosen` before reading. Resolves to null when the user cancels.
    const chooseFolder = async (mode, chosen = () => {}) => {
        if (window.showDirectoryPicker) {
            try {
                const handle = await window.showDirectoryPicker({ id: `acorn-${mode}`, mode: "read" });
                chosen();
                return { records: [{ root: handle.name, mode, handle }], result: await readWorkspaceHandles([handle], mode) };
            } catch (error) {
                if (error?.name === "AbortError") return null;
                throw error;
            }
        }
        const picked = await chooseFiles(mode);
        if (picked) chosen();
        const root = picked?.[0]?.path.split("/")[0];
        return picked && { records: root ? [{ root, mode, handle: null }] : [], result: await readPicked(picked, mode) };
    };
    const chooseFiles = (mode) => new Promise((resolve) => {
        const input = document.createElement("input");
        input.type = "file"; input.multiple = true; input.accept = ".json,.jsonc,.yaml,.yml,.toml,.zonf,.ron,.md,.txt,.svg,.png,.jpg,.jpeg,.webp,.pdf,.pikchr,.jsonl,.ndjson,.csv,.py,.sh,.diff,.patch,.html,.htm";
        if (mode === "folder" || mode === "wiki") {
            if (!("webkitdirectory" in input)) { window.acornChrome?.notifications.notify("Folder selection is unavailable in this browser. Choose files instead.", "warning"); resolve(null); return; }
            input.webkitdirectory = true;
        }
        input.hidden = true; document.body.append(input); picker = input;
        input.addEventListener("cancel", () => { input.remove(); if (picker === input) picker = undefined; resolve(null); }, { once: true });
        input.addEventListener("change", () => {
            const current = picker === input;
            input.remove(); if (current) picker = undefined;
            resolve(current ? Array.from(input.files || []).map((file) => ({ path: file.webkitRelativePath || file.name, file })) : null);
        }, { once: true });
        input.click();
    });
    return {
        cancel,
        connect(callback) { cancel(); subscriber = callback; },
        // The app accepted the files last read: remember their folders, so that Home can refresh them.
        async rememberOpened() {
            const records = opened;
            opened = undefined;
            if (records) await localSourceStore.replace(records);
        },
        // Complete a refresh only after the combined Rust workspace accepts the selection.
        async finishLocalRefresh(root, accepted) {
            const pending = pendingRefresh;
            pendingRefresh = undefined;
            if (!pending || pending.root !== root) return { Err: "The folder refresh is no longer pending. The loaded folder is unchanged." };
            if (!accepted) return { Ok: null };
            try {
                await localSourceStore.swap(root, pending.next);
                return { Ok: null };
            } catch (error) {
                return { Err: `Could not remember ${root}: ${error?.message || error}. The loaded folder is unchanged.` };
            }
        },
        drop(event) {
            // Capture entry and handle references synchronously while the drop's data store is readable.
            const items = Array.from(event.dataTransfer?.items || []);
            const handles = items.map((item) => item.getAsFileSystemHandle?.()).filter(Boolean);
            const entries = items.map((item) => item.webkitGetAsEntry?.()).filter(Boolean);
            const files = Array.from(event.dataTransfer?.files || []);
            const remembered = (roots) => roots.filter((root) => root.isDirectory || root.kind === "directory").map((root) => ({ root: root.name, mode: "folder", handle: root.kind ? root : null }));
            const plain = () => entries.length
                ? readWorkspaceEntries(entries).then((result) => ({ records: remembered(entries), result }))
                : readWorkspaceFiles(files.slice(0, workspaceLimits.entries).map((file) => ({ path: file.name, file })), Math.max(0, files.length - workspaceLimits.entries)).then((result) => ({ records: [], result }));
            // A file that is not on disk, such as one dragged from another app, has no handle but can still be read.
            const work = handles.length
                ? Promise.all(handles.map((handle) => handle.catch(() => null))).then(async (roots) => roots.every(Boolean)
                    ? { records: remembered(roots), result: await readWorkspaceHandles(roots, "folder") }
                    : plain())
                : plain();
            reading();
            void deliver(work);
        },
        // Stop remembering a folder removed from the workspace; nothing on the device changes.
        async forgetLocal(root) { await localSourceStore.forget(root); },
        // Stop remembering every folder; false when the browser's database refuses.
        async forgetAllLocal() { return await localSourceStore.clear(); },
        // Folders loaded from this device that can be refreshed; `live` folders re-read without a picker.
        async localSources() {
            return (await localSourceStore.list()).map(({ root, mode, handle }) => ({ root, mode, live: Boolean(handle) }));
        },
        pick(mode) {
            cancel();
            const request = generation;
            void (async () => {
                if (mode === "folder" || mode === "wiki") {
                    const chosen = await chooseFolder(mode, reading).catch(() => ({ records: [], result: { files: [], skipped: 1 } }));
                    if (chosen && request === generation) void deliver(Promise.resolve(chosen));
                } else {
                    const picked = await chooseFiles(mode);
                    if (!picked || request !== generation) return;
                    reading();
                    void deliver(readPicked(picked, mode).then((result) => ({ records: [], result })));
                }
            })();
        },
        // Read a remembered folder again: from its handle after the browser grants read access, otherwise by asking
        // the user to choose it again. The record follows the folder actually read.
        async refreshLocal(root) {
            try {
                const record = (await localSourceStore.list()).find((item) => item.root === root);
                if (!record) return { Err: `${root} was not loaded from this device in this browser. Load it again from Home.` };
                let chosen = null;
                if (record.handle) {
                    const state = (await record.handle.queryPermission?.({ mode: "read" })) === "granted" ? "granted" : await record.handle.requestPermission?.({ mode: "read" });
                    if (state !== "granted") return { Err: `Permission to read ${root} was not granted. The loaded folder is unchanged.` };
                    chosen = { records: [record], result: await readWorkspaceHandles([record.handle], record.mode) };
                } else chosen = await chooseFolder(record.mode);
                if (!chosen) return { Err: "Refresh cancelled. The loaded folder is unchanged." };
                const [next] = chosen.records;
                if (next) pendingRefresh = { root, next };
                return { Ok: { root: next?.root || root, selection: { files: chosen.result.files, skipped: chosen.result.skipped } } };
            } catch (error) {
                return { Err: `Could not read ${root}: ${error?.message || error}. The loaded folder is unchanged.` };
            }
        },
    };
}
// Remembered local folders: root name, load mode and, where the browser supports it, a read-only directory handle.
const localSourceStore = (() => {
    const open = () => new Promise((resolve, reject) => {
        const request = window.indexedDB.open("acorn.local-sources", 1);
        request.onupgradeneeded = () => request.result.createObjectStore("sources", { keyPath: "root" });
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
    });
    const run = async (access, work) => {
        const db = await open();
        try {
            return await new Promise((resolve, reject) => {
                const transaction = db.transaction("sources", access);
                const request = work(transaction.objectStore("sources"));
                transaction.oncomplete = () => resolve(request?.result);
                transaction.onerror = () => reject(transaction.error);
                transaction.onabort = () => reject(transaction.error);
            });
        } finally { db.close(); }
    };
    return {
        async list() { try { return (await run("readonly", (store) => store.getAll())) || []; } catch { return []; } },
        async replace(records) { try { await run("readwrite", (store) => { store.clear(); records.forEach((record) => store.put(record)); }); } catch {} },
        async swap(root, record) { await run("readwrite", (store) => { store.delete(root); store.put(record); }); },
        async forget(root) { try { await run("readwrite", (store) => store.delete(root)); } catch {} },
        async clear() { try { await run("readwrite", (store) => store.clear()); return true; } catch { return false; } },
    };
})();
// Picked files with relative paths, filtered and capped as a load.
function readPicked(picked, mode) {
    const skippedFolders = workspaceSkippedFolders();
    const kept = picked.filter(({ path }) => !inSkippedFolder(path, skippedFolders));
    // Planning files go first so the entry and file caps drop other content before any plan.
    const all = (mode === "wiki" ? wikiCandidates(kept) : kept).sort(byWorkspacePriority);
    return readWorkspaceFiles(all.slice(0, workspaceLimits.entries), Math.max(0, all.length - workspaceLimits.entries));
}
// Walk directory handles like dropped entries, then read them as a folder or wiki load.
async function readWorkspaceHandles(handles, mode) {
    const skippedFolders = workspaceSkippedFolders();
    const candidates = [];
    let skipped = 0;
    let visited = 0;
    const visit = async (handle, prefix = "") => {
        visited += 1;
        const path = prefix + handle.name;
        if (visited > workspaceLimits.entries || path.split("/").length > workspaceLimits.depth) { skipped += 1; return; }
        try {
            if (handle.kind === "file") candidates.push({ path, file: await handle.getFile() });
            else {
                const children = [];
                for await (const child of handle.values()) children.push(child);
                const ordered = children.filter((child) => !(child.kind === "directory" && skippedFolders.has(child.name)))
                    .sort((a, b) => Number(b.name === ".wiki") - Number(a.name === ".wiki"));
                for (const child of ordered) {
                    if (visited >= workspaceLimits.entries) { skipped += 1; break; }
                    await visit(child, path + "/");
                }
            }
        } catch { skipped += 1; }
    };
    for (const handle of handles) await visit(handle);
    const all = (mode === "wiki" ? wikiCandidates(candidates) : candidates).sort(byWorkspacePriority);
    return readWorkspaceFiles(all.slice(0, workspaceLimits.entries), skipped + Math.max(0, all.length - workspaceLimits.entries));
}
async function readWorkspaceEntries(entries) {
    const skippedFolders = workspaceSkippedFolders();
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
                    // Visit `.wiki` first and skip the folders named in Settings, such as version control, dependencies and build output.
                    const ordered = children.filter((child) => !(child.isDirectory && skippedFolders.has(child.name)))
                        .sort((a, b) => Number(b.name === ".wiki") - Number(a.name === ".wiki"));
                    for (const child of ordered) {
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
// One top-level file that could be an ACRE configuration also crosses as `configuration`, so Home can offer its buckets and wikis
// instead of loading it; the workspace path rules would otherwise drop RON before Rust sees it.
async function workspaceConfiguration(candidates, skipped) {
    const [single] = candidates;
    const eligible = candidates.length === 1 && !skipped && !single.path.includes("/") && /\.(jsonc?|ya?ml|toml|ron)$/i.test(single.path) && single.file.size <= workspaceLimits.configuration;
    try { return eligible ? { path: single.path, content: new TextDecoder("utf-8", { fatal: true }).decode(await single.file.arrayBuffer()) } : undefined; }
    catch { return undefined; }
}
async function readWorkspaceFiles(candidates, skipped = 0) {
    const configuration = await workspaceConfiguration(candidates, skipped);
    const files = [];
    const paths = new Set();
    let bytes = 0;
    for (const { path, file } of [...candidates].sort(byWorkspacePriority)) {
        if (!validWorkspacePath(path) || paths.has(path) || files.length >= workspaceLimits.count || file.size > workspaceLimits.file || bytes + file.size > workspaceLimits.total) { skipped += 1; continue; }
        try {
            const buffer = await file.arrayBuffer();
            if (buffer.byteLength > workspaceLimits.file || bytes + buffer.byteLength > workspaceLimits.total) { skipped += 1; continue; }
            const binary = workspaceAssetMime(path);
            const content = binary ? workspaceAssetContent(path, buffer) : new TextDecoder("utf-8", { fatal: true }).decode(buffer);
            const storedBytes = buffer.byteLength;
            if (bytes + storedBytes > workspaceLimits.total) { skipped += 1; continue; }
            files.push({ path, content }); paths.add(path); bytes += storedBytes;
        } catch { skipped += 1; }
    }
    return configuration ? { files, skipped, configuration } : { files, skipped };
}

// Folder names skipped while loading; Settings saves the list under `acorn.v1.settings.loader`.
// Settings reads it up to the same length: `LOADER_LIMIT` in `src/view_memory.rs`.
const skippedFoldersLimit = 16384;
const defaultSkippedFolders = [".git", "node_modules", "target"];
function workspaceSkippedFolders() {
    try {
        const raw = window.localStorage.getItem("acorn.v1.settings.loader") || "{}";
        const saved = raw.length <= skippedFoldersLimit ? JSON.parse(raw)?.skippedFolders : undefined;
        return new Set(typeof saved === "string" ? saved.split(/[,\n]/).map((name) => name.trim()).filter(Boolean) : defaultSkippedFolders);
    } catch { return new Set(defaultSkippedFolders); }
}
function inSkippedFolder(path, skipped) {
    return path.split("/").slice(0, -1).some((part) => skipped.has(part));
}
function inWiki(path) {
    return path.split("/").slice(0, -1).includes(".wiki");
}
// `.wiki` files first, then path order.
function byWorkspacePriority(a, b) {
    return Number(inWiki(b.path)) - Number(inWiki(a.path)) || (a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
}
// Keep only files inside `.wiki` folders; a chosen folder without one is itself the wiki, as `<folder>/.wiki/…`.
function wikiCandidates(candidates) {
    const wiki = candidates.filter(({ path }) => inWiki(path));
    return wiki.length ? wiki : candidates.map(({ path, file }) => {
        const [root, ...rest] = path.split("/");
        return { path: rest.length ? [root, ".wiki", ...rest].join("/") : `.wiki/${path}`, file };
    });
}
function validWorkspacePath(path) {
    const parts = path.split("/");
    // oxlint-disable-next-line no-control-regex -- Reject control characters in workspace paths.
    return !/[\\:\x00-\x1f\x7f]/.test(path) && parts.length <= workspaceLimits.depth
        && parts.every((part) => part && part !== "." && part !== "..")
        && (/\.(cff|jsonc?|jsonld|rdf|ttl|toml|ya?ml|zonf|md|txt|svg|png|jpe?g|webp)$/i.test(path) || workspacePlanningAsset(path));
}
// PDF, Pikchr and text-like files (JSON Lines, CSV, Python, shell, diffs and HTML, kept as text) are planning assets,
// accepted only inside a `.wiki` directory.
function workspacePlanningAsset(path) {
    return /\.(pdf|pikchr|jsonl|ndjson|csv|py|sh|diff|patch|html?)$/i.test(path) && inWiki(path);
}
// Image and PDF bytes stay in JS as Blobs. Workspace files carry a short `workspace-asset:<mime>;<size>;<hash>`
// reference instead, so the bytes never cross into WASM memory or the storage update payload.
// `settle` receives the open workspace's references from Rust and `retain` those storage last held. A reference registered
// by a load that never reaches the workspace (a rejected or abandoned load) is released once `graceMs` has passed.
function createWorkspaceAssets(urls = globalThis.URL, { graceMs = 5 * 60 * 1000, now = () => Date.now(), schedule = null } = {}) {
    const prefix = "workspace-asset:";
    const assets = new Map();
    // References registered but not yet seen in the workspace or storage, with when they were registered, so an in-flight load survives.
    const pending = new Map();
    let live = null;
    let retained = new Set();
    const pattern = /^workspace-asset:(image\/(?:png|jpeg|webp)|application\/pdf);(\d+);([0-9a-f]{32})$/;
    // Two seeded 64-bit-state mixes of the bytes: a content identity, not a security boundary.
    const mix = (bytes, seed) => {
        let left = 0xdeadbeef ^ seed;
        let right = 0x41c6ce57 ^ seed;
        for (let index = 0; index < bytes.length; index += 1) {
            left = Math.imul(left ^ bytes[index], 2654435761);
            right = Math.imul(right ^ bytes[index], 1597334677);
        }
        left = Math.imul(left ^ (left >>> 16), 2246822507) ^ Math.imul(right ^ (right >>> 13), 3266489909);
        right = Math.imul(right ^ (right >>> 16), 2246822507) ^ Math.imul(left ^ (left >>> 13), 3266489909);
        return (right >>> 0).toString(16).padStart(8, "0") + (left >>> 0).toString(16).padStart(8, "0");
    };
    const parse = (reference) => {
        const match = typeof reference === "string" ? pattern.exec(reference) : null;
        return match ? { mime: match[1], size: Number(match[2]) } : null;
    };
    const base64 = (bytes) => {
        const parts = [];
        for (let start = 0; start < bytes.length; start += 32768) parts.push(String.fromCharCode(...bytes.subarray(start, start + 32768)));
        return btoa(parts.join(""));
    };
    const registry = {
        prefix,
        parse,
        is: (content) => typeof content === "string" && content.startsWith(prefix),
        register(mime, data) {
            const bytes = data instanceof Uint8Array ? data : new Uint8Array(data);
            const reference = `${prefix}${mime};${bytes.length};${mix(bytes, 0)}${mix(bytes, 1)}`;
            if (!assets.has(reference)) assets.set(reference, { blob: new Blob([bytes], { type: mime }), url: "" });
            pending.set(reference, now());
            return reference;
        },
        // Register a stored Blob under the reference saved with it, without reading its bytes.
        adopt(reference, blob) {
            const parsed = parse(reference);
            if (!parsed || !(blob instanceof Blob) || blob.size !== parsed.size) return null;
            if (!assets.has(reference)) assets.set(reference, { blob: blob.type === parsed.mime ? blob : blob.slice(0, blob.size, parsed.mime), url: "" });
            pending.set(reference, now());
            return reference;
        },
        blob: (reference) => assets.get(reference)?.blob ?? null,
        url(reference) {
            const asset = assets.get(reference);
            if (asset && !asset.url) asset.url = urls.createObjectURL(asset.blob);
            return asset?.url ?? "";
        },
        async dataUrl(reference) {
            const blob = assets.get(reference)?.blob;
            return blob ? `data:${blob.type};base64,${base64(new Uint8Array(await blob.arrayBuffer()))}` : reference;
        },
        // Convert a stored or legacy `data:` URL for a supported kind into a reference; other content is returned unchanged.
        fromDataUrl(content) {
            const match = typeof content === "string" ? /^data:(image\/(?:png|jpeg|webp)|application\/pdf);base64,/.exec(content) : null;
            if (!match) return content;
            try { return registry.register(match[1], Uint8Array.from(atob(content.slice(match[0].length)), (character) => character.charCodeAt(0))); }
            catch { return content; }
        },
        // A copy of `value` with every reference replaced by a `data:` URL, for boundaries that need the bytes.
        async inline(value) {
            if (registry.is(value)) return registry.dataUrl(value);
            if (Array.isArray(value)) return Promise.all(value.map((item) => registry.inline(item)));
            if (value && typeof value === "object") return Object.fromEntries(await Promise.all(Object.entries(value).map(async ([key, item]) => [key, await registry.inline(item)])));
            return value;
        },
        // Drop assets no longer referenced by the saved workspace and revoke their object URLs.
        // Storage holds `references`; release what neither storage, the open workspace nor a recent load still uses.
        retain(references) {
            retained = references;
            registry.release();
        },
        // The open workspace holds `references`.
        settle(references) {
            live = references;
            registry.release();
        },
        release() {
            const time = now();
            for (const [reference, registered] of pending) {
                const claimed = retained.has(reference) || Boolean(live?.has(reference));
                if (claimed || time - registered > graceMs) pending.delete(reference);
            }
            for (const [reference, asset] of assets) {
                if (retained.has(reference) || live?.has(reference) || pending.has(reference)) continue;
                if (asset.url) urls.revokeObjectURL(asset.url);
                assets.delete(reference);
            }
        },
        get size() { return assets.size; },
    };
    schedule?.(() => registry.release(), graceMs);
    return registry;
}
// Only a real page releases abandoned loads on a timer; test harnesses stub `document` without event listeners.
const workspaceAssets = createWorkspaceAssets(globalThis.URL, {
    schedule: typeof document !== "undefined" && document.addEventListener && typeof setInterval === "function" ? (release, ms) => setInterval(release, ms) : null,
});
window.acornAssets = workspaceAssets;
function workspaceAssetContent(path, buffer) {
    if (workspaceImageMime(path)) return workspaceImageContent(path, buffer);
    const bytes = new Uint8Array(buffer);
    if (![37, 80, 68, 70, 45].every((byte, index) => bytes[index] === byte)) throw new Error("PDF bytes do not start with a PDF header.");
    return workspaceAssets.register("application/pdf", bytes);
}
function workspaceAssetMime(path) {
    return workspaceImageMime(path) || (workspacePlanningAsset(path) && /\.pdf$/i.test(path) ? "application/pdf" : "");
}
function workspaceImageContent(path, buffer) {
    const bytes = new Uint8Array(buffer);
    // Trust the bytes, not the extension: repositories often hold JPEGs named .png and vice versa.
    const mime = workspaceImageMime(path) ? workspaceImageSniff(bytes) : "";
    if (!mime) throw new Error("Image bytes are not a PNG, JPEG or WebP image.");
    return workspaceAssets.register(mime, bytes);
}
function workspaceImageSniff(bytes) {
    const png = [137, 80, 78, 71, 13, 10, 26, 10].every((byte, index) => bytes[index] === byte);
    const jpeg = bytes[0] === 255 && bytes[1] === 216 && bytes[2] === 255;
    const webp = [82, 73, 70, 70].every((byte, index) => bytes[index] === byte) && [87, 69, 66, 80].every((byte, index) => bytes[index + 8] === byte);
    return png ? "image/png" : jpeg ? "image/jpeg" : webp ? "image/webp" : "";
}
function workspaceImageMime(path) {
    if (/\.png$/i.test(path)) return "image/png";
    if (/\.jpe?g$/i.test(path)) return "image/jpeg";
    if (/\.webp$/i.test(path)) return "image/webp";
    return "";
}
window.acornWorkspace = { ...createWorkspaceInput(), validPath: validWorkspacePath, assetMime: workspaceAssetMime, assetContent: workspaceAssetContent, imageMime: workspaceImageMime, imageContent: workspaceImageContent };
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
    const clearDropTargets = (except) => document.querySelectorAll("[data-workspace-drop][data-drag-over]").forEach((zone) => { if (zone !== except) zone.removeAttribute("data-drag-over"); });
    document.addEventListener("dragover", (event) => {
        const zone = event.target.closest?.("[data-workspace-drop]");
        clearDropTargets(zone);
        if (zone) {
            event.preventDefault();
            if (event.dataTransfer) event.dataTransfer.dropEffect = "copy";
            zone.setAttribute("data-drag-over", "true");
        }
    });
    document.addEventListener("dragleave", (event) => {
        const zone = event.target.closest?.("[data-workspace-drop]");
        if (!event.relatedTarget) clearDropTargets();
        else if (zone && !zone.contains(event.relatedTarget)) zone.removeAttribute("data-drag-over");
    });
    document.addEventListener("dragend", () => clearDropTargets());
    document.addEventListener("drop", (event) => {
        clearDropTargets();
        if (event.target.closest?.("[data-workspace-drop]")) { event.preventDefault(); window.acornWorkspace.drop(event); }
    });
}

const SKILL_IDS = ["acorn", "diagrams", "planning", "praxis"];
async function verifySkill(manifest, definition, archive, version, hash, id = "acorn", expected = null) {
    const compatible = id === "acorn" ? manifest.compatibility?.cli === version : typeof manifest.compatibility?.agents === "string";
    if (!SKILL_IDS.includes(id) || manifest.schemaVersion !== 1 || manifest.appVersion !== version || !compatible
        || (manifest.id !== undefined && manifest.id !== id)
        || manifest.definition?.file !== "SKILL.md" || manifest.archive?.file !== `${id}-skill.zip`
        || !/^[a-f0-9]{64}$/.test(manifest.skillRevision || "")
        || manifest.files?.["SKILL.md"] !== manifest.definition?.sha256) throw new Error("The bundled skill does not match this app. Reload the matching app release before exporting.");
    if (expected && (expected.archive?.sha256 !== manifest.archive.sha256 || expected.definition?.sha256 !== manifest.definition.sha256 || expected.skillRevision !== manifest.skillRevision)) throw new Error("The bundled skill does not match its catalog. Reload or reinstall the matching app release before exporting.");
    if (await hash(definition) !== manifest.definition.sha256 || await hash(archive) !== manifest.archive.sha256) throw new Error("The bundled skill failed its integrity check. Reload or reinstall the matching app release before exporting.");
    return { manifest, definition: new TextDecoder("utf-8", { fatal: true }).decode(definition) };
}
function verifySkillCatalog(catalog, version) {
    const ids = (catalog?.skills || []).map((entry) => entry.id);
    if (catalog?.schemaVersion !== 1 || catalog.appVersion !== version || ids.length !== SKILL_IDS.length || SKILL_IDS.some((id) => !ids.includes(id))) throw new Error("The bundled skill catalog does not match this app. Reload the matching app release.");
    return catalog;
}
const skillBundles = new Map();
// SHA-256 round constants and initial state: fractional bits of the cube and square roots of the first primes.
const SHA256_PRIMES = Array.from({ length: 312 }, (_, n) => n).filter((n) => n > 1 && Array.from({ length: n - 2 }, (_, i) => i + 2).every((d) => n % d));
const sha256Bits = (value) => ((value - Math.floor(value)) * 0x100000000) >>> 0;
const SHA256_K = Uint32Array.from(SHA256_PRIMES.slice(0, 64), (prime) => sha256Bits(Math.cbrt(prime)));
const SHA256_H = Uint32Array.from(SHA256_PRIMES.slice(0, 8), (prime) => sha256Bits(Math.sqrt(prime)));
// Browsers expose crypto.subtle only in secure contexts (HTTPS, localhost). A dev server reached by LAN
// address over plain HTTP, as on a phone or tablet, has none, so the skill check falls back to this.
function sha256Hex(input) {
    const bytes = ArrayBuffer.isView(input) ? new Uint8Array(input.buffer, input.byteOffset, input.byteLength) : new Uint8Array(input);
    const padded = new Uint8Array(((bytes.length + 72) >>> 6) << 6);
    padded.set(bytes);
    padded[bytes.length] = 0x80;
    const view = new DataView(padded.buffer);
    view.setUint32(padded.length - 8, Math.floor(bytes.length / 0x20000000));
    view.setUint32(padded.length - 4, (bytes.length << 3) >>> 0);
    const rotate = (value, bits) => (value >>> bits) | (value << (32 - bits));
    const state = Uint32Array.from(SHA256_H);
    const words = new Uint32Array(64);
    for (let offset = 0; offset < padded.length; offset += 64) {
        for (let i = 0; i < 16; i += 1) words[i] = view.getUint32(offset + i * 4);
        for (let i = 16; i < 64; i += 1) {
            const low = words[i - 15];
            const high = words[i - 2];
            words[i] = words[i - 16] + (rotate(low, 7) ^ rotate(low, 18) ^ (low >>> 3)) + words[i - 7] + (rotate(high, 17) ^ rotate(high, 19) ^ (high >>> 10));
        }
        let [a, b, c, d, e, f, g, h] = state;
        for (let i = 0; i < 64; i += 1) {
            const first = (h + (rotate(e, 6) ^ rotate(e, 11) ^ rotate(e, 25)) + ((e & f) ^ (~e & g)) + SHA256_K[i] + words[i]) | 0;
            const second = ((rotate(a, 2) ^ rotate(a, 13) ^ rotate(a, 22)) + ((a & b) ^ (a & c) ^ (b & c))) | 0;
            [h, g, f, e, d, c, b, a] = [g, f, e, (d + first) | 0, c, b, a, (first + second) | 0];
        }
        [a, b, c, d, e, f, g, h].forEach((value, index) => { state[index] += value; });
    }
    return Array.from(state, (value) => value.toString(16).padStart(8, "0")).join("");
}
const skillHash = async (bytes) => {
    const subtle = globalThis.crypto?.subtle;
    return subtle ? Array.from(new Uint8Array(await subtle.digest("SHA-256", bytes)), (byte) => byte.toString(16).padStart(2, "0")).join("") : sha256Hex(bytes);
};
// Shared with the drone render loader, which must also work without a secure context.
window.acornSha256 = skillHash;
window.acornSkill = {
    // base is the bundled skills/ catalog directory; id selects one declared skill.
    async load(base, version, id = "acorn") {
        const url = new URL(base + "/", document.baseURI);
        if (url.origin !== location.origin) throw new Error("The skill must be bundled with this app.");
        const key = `${url.href}:${version}:${id}`;
        if (!skillBundles.has(key)) {
            const fetchBytes = async (name) => {
                const response = await fetch(new URL(name, url), { credentials: "omit", redirect: "error" });
                if (!response.ok) throw new Error("The bundled skill is missing. Rebuild or reload this app release.");
                const bytes = await response.arrayBuffer();
                if (bytes.byteLength > 8 * 1024 * 1024) throw new Error("The bundled skill exceeds its size limit.");
                return bytes;
            };
            const promise = fetchBytes("catalog.json").then(async (catalogBytes) => {
                const catalog = verifySkillCatalog(JSON.parse(new TextDecoder().decode(catalogBytes)), version);
                const entry = catalog.skills.find((skill) => skill.id === id);
                if (!entry) throw new Error("The bundled skill catalog does not list this skill.");
                const [metadata, definition, archive] = await Promise.all([fetchBytes(`${id}/manifest.json`), fetchBytes(`${id}/SKILL.md`), fetchBytes(`${id}/${id}-skill.zip`)]);
                // The asset pipeline may minify JSON, so the manifest is matched to its catalog entry by content, not bytes.
                const result = await verifySkill(JSON.parse(new TextDecoder().decode(metadata)), definition, archive, version, skillHash, id, entry);
                return { ...result, archive, catalog: { appVersion: catalog.appVersion, sourceDirty: catalog.sourceDirty, sourceRevision: catalog.sourceRevision } };
            });
            skillBundles.set(key, promise);
            promise.catch(() => skillBundles.delete(key));
        }
        const { manifest, definition, catalog } = await skillBundles.get(key);
        return { manifest, definition, catalog };
    },
    // Text of one file from the verified archive, which holds its files uncompressed.
    async read(base, version, id, file) {
        const { manifest, definition } = await this.load(base, version, id);
        if (file === "SKILL.md") return definition;
        if (!Object.hasOwn(manifest.files, file)) throw new Error(`This skill has no file ${file}. It has: ${Object.keys(manifest.files).filter((name) => name.endsWith(".md")).join(", ")}.`);
        const { archive } = await skillBundles.get(`${new URL(base + "/", document.baseURI).href}:${version}:${id}`);
        const view = new DataView(archive);
        const text = (start, length) => new TextDecoder().decode(new Uint8Array(archive, start, length));
        for (let offset = 0; offset + 30 <= view.byteLength && view.getUint32(offset, true) === 0x04034b50;) {
            const [size, nameLength, extra] = [view.getUint32(offset + 18, true), view.getUint16(offset + 26, true), view.getUint16(offset + 28, true)];
            const start = offset + 30 + nameLength + extra;
            if (text(offset + 30, nameLength) === `${id}/${file}` && view.getUint16(offset + 8, true) === 0) return text(start, size);
            offset = start + size;
        }
        throw new Error("The bundled skill could not be read.");
    },
    async download(base, version, id = "acorn") {
        try {
            await this.load(base, version, id);
            const url = new URL(base + "/", document.baseURI);
            const { archive, manifest } = await skillBundles.get(`${url.href}:${version}:${id}`);
            if (window.__TAURI__?.core) {
                const saved = await window.__TAURI__.core.invoke("save_skill_archive", { skill: id, version, sha256: manifest.archive.sha256 });
                if (saved) window.acornChrome?.notifications.notify("Skill archive saved. Review it before adding it to your agent environment.", "success");
            } else {
            const objectUrl = URL.createObjectURL(new Blob([archive], { type: "application/zip" }));
            const link = document.createElement("a"); link.href = objectUrl; link.download = `${id}-skill-${version}.zip`; link.click();
            setTimeout(() => URL.revokeObjectURL(objectUrl), 1000);
            window.acornChrome?.notifications.notify("Skill archive downloaded. Review it before adding it to your agent environment.", "success");
            }
        } catch { window.acornChrome?.notifications.notify("Could not export the bundled Skill archive. Reload the matching app and try again.", "warning"); }
    },
};

function isLocalMapUrl(url, page) {
    const loopback = (hostname) => ["127.0.0.1", "localhost"].includes(hostname);
    return url.origin === page.origin || (url.protocol === "http:" && page.protocol === "http:" && ((loopback(url.hostname) && loopback(page.hostname)) || (url.hostname === page.hostname && url.port === "8083")));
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
    function post(message) {
        const target = disabled ? undefined : worker ?? start();
        next += 1;
        const id = next;
        return target
            ? new Promise((settle) => { pending.set(id, settle); target.postMessage({ id, message }); })
            : Promise.resolve({ unavailable: "The operation worker is unavailable." });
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

    function stop(reply) {
        worker?.terminate();
        worker = undefined;
        pending.forEach((settle) => settle(reply));
        pending.clear();
    }
    return { run: (message) => post(message), warm: () => { void post(null); }, status };
}
function spawnOperationWorker(url, loader) {
    const worker = typeof Worker === "function" && url && loader ? new Worker(url, { type: "module" }) : undefined;
    worker?.postMessage({ loader });
    return worker;
}
// Fullscreen for the graph canvases and the globe. iPhone Safari cannot make an element fullscreen and older iPadOS only
// has the webkit-prefixed API, so when the request is missing, disabled or rejected the element fills the window instead
// (`.is-pseudo-fullscreen`). Every change fires `acorn-fullscreenchange` on document.
function installFullscreen() {
    const native = () => document.fullscreenElement ?? document.webkitFullscreenElement ?? null;
    const announce = () => document.dispatchEvent(new Event("acorn-fullscreenchange"));
    // The native request still awaiting an outcome. A native change or an exit settles it, so leaving fullscreen before
    // the fallback timer runs cannot fill the window again.
    let pending = null;
    const settle = () => { pending = null; announce(); };
    const fill = (element, on) => {
        element.classList.toggle("is-pseudo-fullscreen", on);
        document.documentElement.classList.toggle("pseudo-fullscreen-open", on);
        announce();
        window.dispatchEvent(new Event("resize"));
    };
    const active = (element) => Boolean(element) && (native() === element || element.classList.contains("is-pseudo-fullscreen"));
    const enter = (element) => {
        const request = element.requestFullscreen ?? element.webkitRequestFullscreen;
        const enabled = document.fullscreenEnabled ?? document.webkitFullscreenEnabled ?? false;
        // The prefixed API reports failure only through an event, so also fall back if nothing went fullscreen.
        const attempt = {};
        const fallback = () => {
            if (pending === attempt) {
                pending = null;
                if (native() !== element) fill(element, true);
            }
        };
        if (!request || !enabled) fill(element, true);
        else { pending = attempt; Promise.resolve().then(() => request.call(element)).catch(fallback); setTimeout(fallback, 600); }
    };
    const exit = (element) => {
        pending = null;
        if (element.classList.contains("is-pseudo-fullscreen")) fill(element, false);
        else Promise.resolve().then(() => (document.exitFullscreen ?? document.webkitExitFullscreen)?.call(document)).catch(() => {});
    };
    document.addEventListener("fullscreenchange", settle);
    document.addEventListener("webkitfullscreenchange", settle);
    document.addEventListener("keydown", (event) => {
        const open = event.key === "Escape" && document.querySelector(".is-pseudo-fullscreen");
        if (open) { event.preventDefault(); fill(open, false); }
    });
    window.acornFullscreen = { active, exit, toggle: (element) => { if (element) (active(element) ? exit : enter)(element); } };
}
if (typeof document !== "undefined" && document.addEventListener) installFullscreen();
const operationWorker = typeof document !== "undefined" ? document.currentScript?.dataset?.worker : undefined;
window.acornOperations = createOperations(() => spawnOperationWorker(operationWorker, document.querySelector('script[src*="acorn-web"]')?.src));

if (window.dispatchEvent) window.dispatchEvent(new Event("acorn-effects-ready"));
