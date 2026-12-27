// Shows Pikchr diagrams in plan details, drawn by acorn-export's assets/diagram.js. Diagrams show as an <img> of the generated SVG, so
// diagram text never runs as markup in the page.
function observePikchr() {
    const drawn = new WeakMap();
    let frame = 0;
    function show(host, result) {
        const canvas = host.querySelector(".plan-detail-pikchr-canvas");
        const error = host.querySelector(".plan-detail-pikchr-error");
        const source = host.querySelector(".plan-detail-pikchr-source");
        const image = result.svg ? new Image() : null;
        if (image && canvas) {
            image.alt = canvas.getAttribute("aria-label") || "Pikchr diagram";
            image.src = URL.createObjectURL(new Blob([result.svg], { type: "image/svg+xml" }));
            image.addEventListener("load", () => URL.revokeObjectURL(image.src), { once: true });
            canvas.replaceChildren(image);
        }
        if (error) error.textContent = image ? "" : result.error;
        if (source && !image) source.open = true;
        host.dataset.pikchrState = image ? "ready" : result.unavailable ? "unavailable" : "error";
    }
    async function draw(host, text, dark) {
        host.dataset.pikchrState = "drawing";
        const { draw: drawDiagram } = await pikchrDrawing();
        const result = await drawDiagram("pikchr", text, { dark });
        // A diagram left behind while the renderer loaded is not shown: its image would load detached, and an aborted
        // load never revokes its object URL. Forgetting it lets the diagram draw if it is shown again.
        if (!host.isConnected) drawn.delete(host);
        else if (result.unavailable) show(host, { unavailable: true, error: `${result.error} The diagram source is shown below.` });
        else show(host, result);
    }
    // Draw every diagram whose source or theme changed since it was last drawn, including Dioxus re-renders.
    function discover() {
        frame = 0;
        document.querySelectorAll(".plan-detail-pikchr").forEach((host) => {
            const text = host.querySelector(".plan-detail-pikchr-source code")?.textContent || "";
            const dark = getComputedStyle(host).colorScheme.split(/\s+/).includes("dark");
            const key = `${dark}\n${text}`;
            if (drawn.get(host) === key) return;
            drawn.set(host, key);
            draw(host, text, dark);
        });
    }
    function schedule() {
        // A timer, not an animation frame, so diagrams in background tabs are ready when the tab is shown.
        frame ||= setTimeout(discover, 0);
    }
    new MutationObserver(schedule).observe(document.documentElement, {
        attributeFilter: ["data-theme"],
        characterData: true,
        childList: true,
        subtree: true,
    });
    schedule();
}
// The drawing step is a separate script that may run after this one.
function pikchrDrawing() {
    if (window.acornDiagram) return Promise.resolve(window.acornDiagram);
    return new Promise((resolve) => window.addEventListener("acorn-diagram-ready", () => resolve(window.acornDiagram), { once: true }));
}
if (typeof document !== "undefined") observePikchr();
