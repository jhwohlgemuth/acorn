(() => {
    let onClose;
    let previousOverflow;
    let trigger;
    // Phase requested by a Phase Tracker item, applied once the drawer has opened and drawn it.
    let pendingPhase = "";
    let pendingLine = 0;
    let requestedAt = 0;
    let openedAt = 0;
    // Plan source line of the phase last navigated to, revealed when the Source tab opens.
    let phaseLine = 0;
    // Until the reader drags the grip, the drawer follows 45% of the window.
    let width;
    const preferredWidth = () => Math.round(innerWidth * 0.45);
    const widest = () => Math.max(360, Math.round(innerWidth * 0.9));
    const dialog = () => document.getElementById("details-drawer");
    function resize(panel, requested, remember = true) {
        if (remember) width = Math.round(Math.max(360, Math.min(requested, widest())));
        const size = Math.min(width ?? Math.max(360, preferredWidth()), innerWidth);
        panel.style.setProperty("--details-width", `${size}px`);
        const grip = panel.querySelector(".details-resize");
        grip.setAttribute("aria-valuenow", String(size));
        grip.setAttribute("aria-valuemax", String(Math.min(widest(), innerWidth)));
        grip.setAttribute("aria-valuemin", String(Math.min(360, innerWidth)));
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
    function setup(panel) {
        if (panel.dataset.ready) return;
        panel.dataset.ready = "true";
        panel.addEventListener("focusin", event => {
            const line = Number(event.target.closest?.(".plan-phase-section")?.dataset.line);
            if (line > 0) phaseLine = line;
        });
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
            // The asset slideshow handles its own Escape, closing only itself.
            if (event.key === "Escape" && !event.target.closest?.(".asset-slideshow")) {
                event.preventDefault();
                event.stopPropagation();
                panel.close();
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
            if (previousOverflow !== undefined) document.documentElement.style.overflow = previousOverflow;
            previousOverflow = undefined;
            if (trigger?.isConnected) trigger.focus({ preventScroll: true });
            trigger = undefined;
            onClose?.();
        });
    }
    window.acornDetails = {
        close(restore = true) { if (!restore) trigger = undefined; dialog()?.close(); },
        connect(callback) { onClose = callback; },
        open() {
            const panel = dialog();
            if (!panel?.querySelector("#details-title")) return;
            setup(panel);
            resize(panel, width, false);
            if (!panel.open) {
                previousOverflow = document.documentElement.style.overflow;
                document.documentElement.style.overflow = "hidden";
                panel.showModal();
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
