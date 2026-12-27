// Shows Mermaid diagrams in plan details, drawn by acorn-export's assets/diagram.js only when a page holds a Mermaid fence. Diagrams
// show as an <img> of the generated SVG, so diagram text never runs as markup in the page.
function observeMermaid() {
    const drawn = new WeakMap();
    let frame = 0;
    // Resolves to a decoded image, or null when the browser cannot load the SVG.
    async function load(svg) {
        const image = new Image();
        image.src = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
        const loaded = await new Promise((resolve) => {
            image.addEventListener("load", () => resolve(true), { once: true });
            image.addEventListener("error", () => resolve(false), { once: true });
        });
        URL.revokeObjectURL(image.src);
        return loaded ? image : null;
    }
    function show(host, result) {
        const canvas = host.querySelector(".plan-detail-mermaid-canvas");
        const error = host.querySelector(".plan-detail-mermaid-error");
        const source = host.querySelector(".plan-detail-mermaid-source");
        const image = result.image;
        if (image && canvas) {
            image.alt = canvas.getAttribute("aria-label") || "Mermaid diagram";
            canvas.replaceChildren(image);
        }
        if (error) error.textContent = image ? "" : result.error;
        if (source && !image) source.open = true;
        host.dataset.mermaidState = image ? "ready" : result.unavailable ? "unavailable" : "error";
    }
    async function draw(host, text) {
        host.dataset.mermaidState = "drawing";
        const { draw: drawDiagram } = await mermaidDrawing();
        const result = await drawDiagram("mermaid", text);
        const image = result.svg ? await load(result.svg) : null;
        // A diagram left behind while Mermaid loaded is not shown; forgetting it lets it draw if shown again.
        if (!host.isConnected) drawn.delete(host);
        else if (image) show(host, { image });
        else if (result.unavailable) show(host, { unavailable: true, error: `${result.error} The diagram source is shown below.` });
        else show(host, { error: result.error ?? "This diagram could not be drawn." });
    }
    // Draw every diagram whose source changed since it was last drawn, including Dioxus re-renders. Dark themes invert
    // the finished image in CSS, so a theme change needs no new drawing.
    function discover() {
        frame = 0;
        document.querySelectorAll(".plan-detail-mermaid").forEach((host) => {
            const text = host.querySelector(".plan-detail-mermaid-source code")?.textContent || "";
            host.toggleAttribute("data-mermaid-dark", getComputedStyle(host).colorScheme.split(/\s+/).includes("dark"));
            if (drawn.get(host) === text) return;
            drawn.set(host, text);
            draw(host, text);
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
function mermaidDrawing() {
    if (window.acornDiagram) return Promise.resolve(window.acornDiagram);
    return new Promise((resolve) => window.addEventListener("acorn-diagram-ready", () => resolve(window.acornDiagram), { once: true }));
}
if (typeof document !== "undefined") observeMermaid();
