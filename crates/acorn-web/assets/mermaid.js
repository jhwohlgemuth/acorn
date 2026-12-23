// Draws Mermaid diagrams in plan details with the vendored Mermaid build (assets/vendor/mermaid, MIT), loaded only
// when a page holds a Mermaid fence. Diagrams show as an <img> of the generated SVG, so diagram text never runs as
// markup in the page, and Mermaid renders in its strict security level.
// Largest source drawn; Mermaid's own default limit.
const MERMAID_SOURCE_LIMIT = 50_000;
// The shared presentation standard of the diagrams skill (.agents/skills/diagrams/references/style.md). A diagram's
// own %%{init}%% directive still applies on top of it.
const MERMAID_FONT = "Arial, Helvetica, sans-serif";
function mermaidConfig() {
    return {
        flowchart: { curve: "linear", htmlLabels: true },
        fontFamily: MERMAID_FONT,
        maxTextSize: MERMAID_SOURCE_LIMIT,
        securityLevel: "strict",
        startOnLoad: false,
        suppressErrorRendering: true,
        theme: "base",
        themeVariables: {
            background: "#FFFFFF",
            fontFamily: MERMAID_FONT,
            fontSize: "16px",
            lineColor: "#00662C",
            primaryBorderColor: "#183C43",
            primaryColor: "#E8F1FB",
            primaryTextColor: "#183C43",
            textColor: "#183C43",
        },
    };
}
// A source over the limit is refused before Mermaid sees it.
function mermaidCheck(text) {
    return text.length > MERMAID_SOURCE_LIMIT ? { error: `Diagrams over ${MERMAID_SOURCE_LIMIT} characters are not drawn.` } : null;
}
// Mermaid reports parse failures as an Error, a string, or an object with a message; keep the first line as plain text.
function mermaidError(error) {
    const text = typeof error === "string" ? error : error?.message ?? error?.str ?? "";
    return String(text).trim().split("\n")[0] || "This diagram could not be drawn.";
}
// Mermaid returns SVG for an HTML page: line breaks in labels are unclosed <br> tags, which make a standalone SVG image
// fail to load, and its width is relative. Reparse it as HTML, set the size of its viewBox and write it as XML.
function mermaidImage(markup) {
    const svg = new DOMParser().parseFromString(markup, "text/html").querySelector("svg");
    const { width, height } = svg.viewBox.baseVal ?? {};
    if (width > 0 && height > 0) {
        svg.setAttribute("width", width);
        svg.setAttribute("height", height);
    }
    return new XMLSerializer().serializeToString(svg);
}
function observeMermaid(script) {
    const drawn = new WeakMap();
    let renderer = null;
    let queue = Promise.resolve();
    let count = 0;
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
    // Mermaid measures text in the live page, so diagrams render one at a time.
    function render(mermaid, text) {
        const refused = mermaidCheck(text);
        if (refused) return Promise.resolve(refused);
        count += 1;
        const id = `plan-mermaid-${count}`;
        return mermaid.render(id, text).then(
            async ({ svg }) => {
                const image = await load(mermaidImage(svg));
                return image ? { image } : { error: mermaidError() };
            },
            (error) => {
                document.getElementById(id)?.remove();
                document.getElementById(`d${id}`)?.remove();
                return { error: mermaidError(error) };
            },
        );
    }
    async function draw(host, text) {
        host.dataset.mermaidState = "drawing";
        try {
            renderer ||= loadMermaid(script?.dataset.mermaid);
            const mermaid = await renderer;
            const result = await (queue = queue.then(() => render(mermaid, text)));
            // A diagram left behind while Mermaid loaded is not drawn; forgetting it lets it draw if shown again.
            if (host.isConnected) show(host, result);
            else drawn.delete(host);
        } catch {
            renderer = null;
            queue = Promise.resolve();
            show(host, { unavailable: true, error: "The Mermaid renderer could not load; the diagram source is shown below." });
        }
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
// Loads the vendored build once, on the first diagram, and returns the initialized mermaid object.
async function loadMermaid(base) {
    if (!base) throw new Error("No Mermaid module path");
    if (!window.mermaid) {
        await new Promise((resolve, reject) => {
            const bundle = document.createElement("script");
            bundle.src = `${base}/mermaid.min.js`;
            bundle.addEventListener("load", resolve, { once: true });
            bundle.addEventListener("error", reject, { once: true });
            document.head.append(bundle);
        });
    }
    if (!window.mermaid) throw new Error("Mermaid did not load");
    window.mermaid.initialize(mermaidConfig());
    return window.mermaid;
}
if (typeof document !== "undefined") observeMermaid(document.currentScript);
