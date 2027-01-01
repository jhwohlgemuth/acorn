(() => {
    let onClose;
    // Open requests so far; each close reports the count it saw, so the app ignores a close a newer open superseded.
    let requests = 0;
    // Inline styles of the page while the drawer locks its scrolling and takes the room of its scrollbar.
    let unlocked;
    // Page scroll when the drawer locked it; iOS Safari jumps to the top when the root's overflow changes.
    let lockedScroll;
    let trigger;
    // Phase requested by a Phase Tracker item, applied once the drawer has opened and drawn it.
    let pendingPhase = "";
    let pendingLine = 0;
    let requestedAt = 0;
    let openedAt = 0;
    // Plan source line of the phase last navigated to, revealed when the Source tab opens.
    let phaseLine = 0;
    // Narrowest drawer that keeps its tables, tabs and diagrams readable, matching `--details-width` in app.css.
    const narrowest = 560;
    // Until the reader drags the grip, the drawer follows 45% of the window, up to a width whose lines are still easy to read.
    const comfortable = 760;
    let width;
    const preferredWidth = () => Math.min(comfortable, Math.max(narrowest, Math.round(innerWidth * 0.45)));
    const widest = () => Math.max(narrowest, Math.round(innerWidth * 0.9));
    const dialog = () => document.getElementById("details-drawer");
    // Beside the page on desktop widths the drawer is non-modal: the page stays usable and scrollable, and opening it
    // does not make every element inert, which restyled the whole document (about 100 ms beside a 1,000-row table).
    // Phones, upright or sideways, where the drawer covers the page as app.css sizes it, keep the modal dialog.
    const phone = "(max-width: 720px), (max-height: 500px) and (max-width: 1000px)";
    // A full-screen element (native, in the top layer, or the pseudo-fullscreen fallback) covers a non-modal drawer, so the
    // drawer opens modally above it.
    const fullscreen = () => document.fullscreenElement ?? document.webkitFullscreenElement ?? document.querySelector(".is-pseudo-fullscreen");
    // Return the page to `place` now and over the next two frames, which outlasts Safari's deferred jump.
    function keepScroll(place) {
        const keep = () => { if (scrollX !== place.x || scrollY !== place.y) window.scrollTo(place.x, place.y); };
        keep();
        requestAnimationFrame(() => { keep(); requestAnimationFrame(keep); });
    }
    function resize(panel, requested, remember = true) {
        if (remember) width = Math.round(Math.max(narrowest, Math.min(requested, widest())));
        const size = Math.min(width ?? preferredWidth(), innerWidth);
        // On the root, so that Oakley's dock can stand beside the drawer.
        document.documentElement.style.setProperty("--details-width", `${size}px`);
        const grip = panel.querySelector(".details-resize");
        grip.setAttribute("aria-valuenow", String(size));
        grip.setAttribute("aria-valuemax", String(Math.min(widest(), innerWidth)));
        grip.setAttribute("aria-valuemin", String(Math.min(narrowest, innerWidth)));
        grip.setAttribute("aria-valuetext", `${size} pixels`);
    }
    function showPhase(panel) {
        const section = [...panel.querySelectorAll(".plan-phase-section")].find(item => item.dataset.phase === pendingPhase);
        if (!section) return false;
        pendingPhase = "";
        (section.querySelector('[tabindex="-1"]') || section).focus({ preventScroll: true });
        section.scrollIntoView({ block: "start" });
        return true;
    }
    // The explanation of an ASPECT quarter moves to the other side of the chart when it would be cut off.
    function placeExplanation(popup) {
        const area = popup.closest(".details-body")?.getBoundingClientRect();
        if (!area) return;
        const figure = popup.parentElement.getBoundingClientRect();
        const rooms = { above: figure.top - area.top, below: area.bottom - figure.bottom };
        const [side, other] = popup.getBoundingClientRect().top < figure.top ? ["above", "below"] : ["below", "above"];
        if (rooms[side] < popup.offsetHeight + 6 && rooms[other] > rooms[side]) popup.dataset.side = other;
    }
    function setup(panel) {
        if (panel.dataset.ready) return;
        panel.dataset.ready = "true";
        panel.addEventListener("focusin", event => {
            const line = Number(event.target.closest?.(".plan-phase-section")?.dataset.line);
            if (line > 0) phaseLine = line;
        });
        new MutationObserver(() => {
            const popup = panel.querySelector(".aspect-popup:not([data-placed])");
            if (!popup) return;
            popup.dataset.placed = "true";
            placeExplanation(popup);
        }).observe(panel, { childList: true, subtree: true });
        const grip = panel.querySelector(".details-resize");
        let drag;
        grip.addEventListener("pointerdown", event => {
            if (event.button !== 0 || !event.isPrimary) return;
            event.preventDefault();
            grip.focus();
            drag = { x: event.clientX, width: panel.getBoundingClientRect().width };
            grip.setPointerCapture(event.pointerId);
        });
        grip.addEventListener("pointermove", event => {
            if (drag && grip.hasPointerCapture(event.pointerId)) resize(panel, drag.width + drag.x - event.clientX);
        });
        grip.addEventListener("pointerup", event => { if (grip.hasPointerCapture(event.pointerId)) grip.releasePointerCapture(event.pointerId); });
        grip.addEventListener("lostpointercapture", () => { drag = undefined; });
        grip.addEventListener("keydown", event => {
            if (!['ArrowLeft', 'ArrowRight'].includes(event.key)) return;
            event.preventDefault();
            resize(panel, (width ?? preferredWidth()) + (event.key === 'ArrowLeft' ? 24 : -24));
        });
        panel.addEventListener("keydown", event => {
            // A full-screen slideshow handles its own Escape, closing only itself.
            if (event.key === "Escape" && !event.target.closest?.(".slideshow")) {
                event.preventDefault();
                event.stopPropagation();
                // An open explanation of the ASPECT chart closes first.
                const popup = panel.querySelector(".aspect-popup");
                if (popup) popup.click(); else panel.close();
            }
        }, true);
        panel.addEventListener("keydown", event => {
            const tab = event.target.closest('[role="tab"]');
            if (!tab || !['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
            event.preventDefault();
            const tabs = [...panel.querySelectorAll('[role="tab"]')];
            const index = tabs.indexOf(tab);
            const next = event.key === 'Home' ? 0 : event.key === 'End' ? tabs.length - 1 : (index + (event.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length;
            tabs[next].click(); tabs[next].focus();
        });
        panel.addEventListener("click", event => {
            const rect = panel.getBoundingClientRect();
            if (event.target === panel && (event.clientX < rect.left || event.clientX > rect.right || event.clientY < rect.top || event.clientY > rect.bottom)) panel.close();
        });
        panel.addEventListener("close", () => {
            if (panel.open) return;
            delete window.acornPendingEditorReveal;
            if (unlocked) Object.assign(document.documentElement.style, unlocked);
            unlocked = undefined;
            if (lockedScroll) keepScroll(lockedScroll);
            lockedScroll = undefined;
            if (trigger?.isConnected) trigger.focus({ preventScroll: true });
            trigger = undefined;
            onClose?.(requests);
        });
    }
    window.acornDetails = {
        // `restore = false` is for closes that leave the page, which keep neither the trigger's focus nor its scroll place.
        close(restore = true) { if (!restore) { trigger = undefined; lockedScroll = undefined; } dialog()?.close(); },
        connect(callback) { onClose = callback; },
        // Open once the drawer's content is drawn. Browsers order timers and frames differently (Safari can run
        // either before the app draws), so both are tried, and drawing is awaited for up to 5 s.
        request() {
            requests += 1;
            const id = requests;
            const started = performance.now();
            let done = false;
            const attempt = () => {
                if (done || id !== requests) return;
                const ready = Boolean(dialog()?.querySelector("#details-title"));
                if (ready) { done = true; window.acornDetails.open(); }
                else if (performance.now() - started < 5000) setTimeout(attempt, 50);
                else { done = true; window.acornDebugLog?.record("drawer", "gave up: content never drawn"); }
            };
            setTimeout(attempt, 0);
            requestAnimationFrame(attempt);
        },
        requests: () => requests,
        // Changes whenever the open logic does, so the debug log shows which copy a device is running.
        version: "open-nonmodal-2",
        open() {
            const panel = dialog();
            if (!panel?.querySelector("#details-title")) return;
            setup(panel);
            resize(panel, width, false);
            if (!panel.open && !matchMedia(phone).matches && !fullscreen()) panel.show();
            else if (!panel.open) {
                lockedScroll = { x: scrollX, y: scrollY };
                const { overflow, scrollbarGutter } = document.documentElement.style;
                unlocked = { overflow, scrollbarGutter };
                Object.assign(document.documentElement.style, { overflow: "hidden", scrollbarGutter: "auto" });
                panel.showModal();
                keepScroll(lockedScroll);
            }
            panel.querySelector(".details-body")?.scrollTo(0, 0);
            panel.querySelector(".details-close")?.focus({ preventScroll: true });
            openedAt = performance.now();
            phaseLine = pendingPhase ? pendingLine : 0;
            if (pendingPhase) showPhase(panel);
        },
        // Show the Plan tab and focus phase `id`, at source `line`, once the drawer opened for this request has drawn it;
        // gives up after 3 s.
        focusPhase(id, line) {
            pendingPhase = id;
            pendingLine = line;
            phaseLine = line;
            requestedAt = performance.now();
            const attempt = () => {
                const panel = dialog();
                if (pendingPhase !== id) return;
                // The open for this click may run just before or after this request reaches the page.
                const opened = panel?.open && openedAt >= requestedAt - 1000;
                const plan = opened && [...panel.querySelectorAll('[role="tab"]')].find(tab => tab.textContent.trim() === "Plan");
                if (plan && plan.getAttribute("aria-selected") !== "true") plan.click();
                else if (opened && showPhase(panel)) return;
                if (performance.now() - requestedAt < 3000) setTimeout(attempt, 100);
                else pendingPhase = "";
            };
            setTimeout(attempt, 0);
        },
        // Select the last navigated phase's line in the plan source editor `id`, keeping focus where it is.
        revealPhaseSource(id) {
            const line = phaseLine;
            const started = performance.now();
            const attempt = () => {
                const input = document.getElementById(id);
                const host = input?.closest(".code-editor");
                const entry = host?.closest("[data-entry]")?.dataset.entry;
                if (!line || entry === "false") return;
                if (!host?.classList.contains("cm-ready") || !window.acornEditors) {
                    if (performance.now() - started < 3000) setTimeout(attempt, 100);
                    return;
                }
                const focused = document.activeElement;
                window.acornEditors.reveal(id, line, 1, line + 1, 1, true);
                if (focused?.isConnected) focused.focus({ preventScroll: true });
            };
            setTimeout(attempt, 0);
        },
        rememberFocus() { if (!dialog()?.open) trigger = document.activeElement; },
    };
    window.addEventListener("resize", () => { const panel = dialog(); if (panel?.open) resize(panel, width, false); });
    window.dispatchEvent(new Event("acorn-details-ready"));
})();
