// Draws Pikchr and Mermaid sources as SVG with the vendored renderers (assets/vendor/pikchr, 0BSD, and
// assets/vendor/mermaid, MIT), each loaded with the first diagram that needs it. Plan details and presentations share
// this one step; acorn-web's build.rs copies it for the page. There,
// window.acornDiagram.draw(language, source, { dark }) resolves to { svg }, a standalone SVG document with its own size,
// or to { error } with one plain-text message. It never rejects.
// Changing a renderer version or setting here means changing the matching text in src/deck/diagram/mod.rs, so saved
// drawings are drawn again.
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
const PIKCHR_PLAINTEXT_ERRORS = 0x0001;
const PIKCHR_DARK_MODE = 0x0002;
// Largest source drawn; Emscripten's default 64 KiB stack holds the UTF-8 copy with room to spare.
const PIKCHR_SOURCE_LIMIT = 16_384;
// Flags for one drawing: plain-text errors always, inverted colours on dark themes.
function pikchrFlags(dark) {
    return PIKCHR_PLAINTEXT_ERRORS | (dark ? PIKCHR_DARK_MODE : 0);
}
// pikchr() reports an error with a negative width and the message in place of the SVG.
// Its SVG has a viewBox but no size, which an image or a saved file needs, so the size it reports is written on the root.
function pikchrResult(width, height, text) {
    return width < 0 ? { error: text.trim() || "This diagram could not be drawn." } : { svg: text.replace("<svg", `<svg width="${width}" height="${height}"`) };
}
// Returns draw(language, source, options). `paths` holds the folder of each vendored renderer. A page that may not load
// files, such as the CLI's, runs the renderer scripts first and passes `pikchr` as the WebAssembly bytes.
function diagramRenderer(paths) {
    const renderers = {};
    let queue = Promise.resolve();
    let count = 0;
    // Mermaid measures text in the live page, so its diagrams render one at a time.
    async function drawMermaid(mermaid, text) {
        count += 1;
        const id = `acorn-mermaid-${count}`;
        try {
            const { svg } = await mermaid.render(id, text);
            return { svg: mermaidImage(svg) };
        } catch (error) {
            document.getElementById(id)?.remove();
            document.getElementById(`d${id}`)?.remove();
            return { error: mermaidError(error) };
        }
    }
    // A WebAssembly trap leaves the module unusable, so the next diagram loads a new one.
    function drawPikchr(render, text, dark) {
        try {
            return render(text, pikchrFlags(dark));
        } catch {
            delete renderers.pikchr;
            return { error: "This diagram could not be drawn." };
        }
    }
    // A renderer that failed to load is forgotten, so the next diagram tries again.
    async function renderer(language, load) {
        renderers[language] ||= load(paths[language]);
        try {
            return await renderers[language];
        } catch {
            delete renderers[language];
            return null;
        }
    }
    async function draw(language, text, { dark = false } = {}) {
        const mermaid = language === "mermaid";
        const refused = mermaid ? mermaidCheck(text) : pikchrCheck(text);
        if (refused) return refused;
        const loaded = await renderer(language, mermaid ? loadMermaid : loadPikchr);
        if (!loaded) return { error: `The ${mermaid ? "Mermaid" : "Pikchr"} renderer could not load.`, unavailable: true };
        if (!mermaid) return drawPikchr(loaded, text, dark);
        const drawing = queue.then(() => drawMermaid(loaded, text));
        queue = drawing;
        return drawing;
    }
    return draw;
}
// Loads the vendored build once, on the first diagram, and returns the initialized mermaid object.
async function loadMermaid(base) {
    if (!window.mermaid) {
        if (!base) throw new Error("No Mermaid module path");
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
// Loads the vendored Emscripten module once and returns render(text, flags) -> { svg } | { error }.
async function loadPikchr(base) {
    if (!base) throw new Error("No Pikchr module path");
    if (typeof base !== "string") return pikchrModule(base);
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
    return pikchrModule(await response.arrayBuffer());
}
async function pikchrModule(wasmBinary) {
    const module = await window.initPikchrModule({ wasmBinary });
    return (text, flags) => pikchrRender(module, text, flags);
}
// ccall copies the text onto the module stack, so an oversized source is refused before the call.
function pikchrCheck(text) {
    return text.length > PIKCHR_SOURCE_LIMIT ? { error: `Diagrams over ${PIKCHR_SOURCE_LIMIT} characters are not drawn.` } : null;
}
// Call pikchr(zText, zClass, mFlags, &width, &height).
function pikchrRender(module, text, flags) {
    const stack = module.stackSave();
    const size = module.stackAlloc(8);
    const output = module.ccall("pikchr", "string", ["string", "string", "number", "number", "number"], [text, "pikchr", flags, size, size + 4]);
    const width = module.getValue(size, "i32");
    const height = module.getValue(size + 4, "i32");
    module.stackRestore(stack);
    return pikchrResult(width, height, output || "");
}
if (typeof document !== "undefined") {
    const { mermaid, pikchr } = document.currentScript?.dataset ?? {};
    window.acornDiagram = { draw: diagramRenderer({ mermaid, pikchr }) };
    window.dispatchEvent(new Event("acorn-diagram-ready"));
}
