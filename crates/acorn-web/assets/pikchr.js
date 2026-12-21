// Draws Pikchr diagrams in plan details with the vendored Pikchr WebAssembly build (assets/vendor/pikchr, 0BSD).
// Diagrams show as an <img> of the generated SVG, so diagram text never runs as markup in the page.
const PIKCHR_PLAINTEXT_ERRORS = 0x0001;
const PIKCHR_DARK_MODE = 0x0002;
// Largest source drawn; Emscripten's default 64 KiB stack holds the UTF-8 copy with room to spare.
const PIKCHR_SOURCE_LIMIT = 16_384;
// Flags for one drawing: plain-text errors always, inverted colours on dark themes.
function pikchrFlags(dark) {
    return PIKCHR_PLAINTEXT_ERRORS | (dark ? PIKCHR_DARK_MODE : 0);
}
// pikchr() reports an error with a negative width and the message in place of the SVG.
function pikchrResult(width, text) {
    return width < 0 ? { error: text.trim() || "This diagram could not be drawn." } : { svg: text };
}
function observePikchr(script) {
    const drawn = new WeakMap();
    let renderer = null;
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
        try {
            renderer ||= loadRenderer(script?.dataset.pikchr);
            const render = await renderer;
            // A diagram left behind while the renderer loaded is not drawn: its image would load detached, and an
            // aborted load never revokes its object URL. Forgetting it lets the diagram draw if it is shown again.
            if (host.isConnected) show(host, render(text, pikchrFlags(dark)));
            else drawn.delete(host);
        } catch {
            renderer = null;
            show(host, { unavailable: true, error: "The Pikchr renderer could not load; the diagram source is shown below." });
        }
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
// Loads the vendored Emscripten module once and returns render(text, flags) -> { svg } | { error }.
async function loadRenderer(base) {
    if (!base) throw new Error("No Pikchr module path");
    await new Promise((resolve, reject) => {
        const glue = document.createElement("script");
        glue.src = `${base}/pikchr.js`;
        glue.addEventListener("load", resolve, { once: true });
        glue.addEventListener("error", reject, { once: true });
        document.head.append(glue);
    });
    // The Fossil glue names a cache-busting file (pikchr-v<n>.wasm); hand it the vendored bytes instead.
    const response = await fetch(`${base}/pikchr.wasm`);
    if (!response.ok) throw new Error(`Pikchr module: HTTP ${response.status}`);
    const module = await window.initPikchrModule({ wasmBinary: await response.arrayBuffer() });
    return (text, flags) => pikchrRender(module, text, flags);
}
// Call pikchr(zText, zClass, mFlags, &width, &height). ccall copies the text onto the module stack, so oversized
// sources are refused before the call.
function pikchrRender(module, text, flags) {
    if (text.length > PIKCHR_SOURCE_LIMIT) return { error: `Diagrams over ${PIKCHR_SOURCE_LIMIT} characters are not drawn.` };
    const stack = module.stackSave();
    const size = module.stackAlloc(8);
    const output = module.ccall("pikchr", "string", ["string", "string", "number", "number", "number"], [text, "pikchr", flags, size, size + 4]);
    const width = module.getValue(size, "i32");
    module.stackRestore(stack);
    return pikchrResult(width, output || "");
}
if (typeof document !== "undefined") observePikchr(document.currentScript);
