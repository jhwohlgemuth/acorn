// A design loop for slide templates: renders the sample decks, pictures every slide, and does it again on each change to
// a template, theme or the deck code. The page shows each slide now beside how it was, with its problems.
// Usage: node deck-design.mjs [--once] [--keep] [--decks=<pattern>] [--theme=<theme or all>] [--size=1280x720] [--port=8790]
import { spawn } from "node:child_process";
import { watch } from "node:fs";
import { cp, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseArgs } from "node:util";
import { chromium } from "playwright";
import { inspectSlide, measureSlide, nextSlide } from "./deck-inspect.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../../..");
const crate = resolve(root, "crates/acorn-export");
const { values: options } = parseArgs({
    options: {
        decks: { default: "^(atlas|epic|long|plan|program|project|projects)-", type: "string" },
        keep: { default: false, type: "boolean" },
        once: { default: false, type: "boolean" },
        port: { default: "8790", type: "string" },
        size: { default: "1280x720", type: "string" },
        theme: { default: "acorn-dark", type: "string" },
    },
});
const [width, height] = options.size.split("x").map(Number);
if (!(width > 0 && height > 0)) throw new Error("--size is a width and a height, such as 1280x720");
const pattern = new RegExp(options.decks);
// Pictures of another size cannot be compared, so each size has its own.
const folder = resolve(root, "target/deck-design", `${width}x${height}`);
const [decks, now, before] = ["decks", "now", "before"].map((name) => resolve(folder, name));
const state = { busy: false, error: "", size: [width, height], slides: [], version: 0 };
const listeners = new Set();
const announce = () => listeners.forEach((response) => response.write(`data: ${state.version}\n\n`));
const pictures = (directory) => readdir(directory).then((names) => names.filter((name) => name.endsWith(".png")), () => []);

/** Write the decks; the text of a compiler or template error is the reason it fails. */
const render = () => new Promise((done, fail) => {
    const cargo = spawn("cargo", ["run", "-q", "-p", "acorn-export", "--features", "embed", "--example", "render_deck", "--", decks], { cwd: root });
    let told = "";
    cargo.stderr.on("data", (text) => { told += text; });
    cargo.on("error", fail);
    cargo.on("close", (code) => (code ? fail(new Error(told.trim() || `cargo stopped with ${code}`)) : done()));
});
const pictureDeck = async (browser, name) => {
    const page = await browser.newPage({ viewport: { height, width } });
    try {
        await page.goto(pathToFileURL(resolve(decks, `${name}.html`)).href);
        await page.waitForFunction(() => window.Reveal?.isReady());
        const total = await page.evaluate(() => window.Reveal.getTotalSlides());
        const slides = [];
        for (let index = 0; index < total; index += 1) {
            const file = `${name}-${String(index + 1).padStart(3, "0")}.png`;
            const problems = await page.evaluate(inspectSlide);
            const measured = await page.evaluate(measureSlide);
            const picture = await page.screenshot({ animations: "disabled", path: resolve(now, file) });
            const earlier = await readFile(resolve(before, file)).catch(() => null);
            slides.push({ changed: !earlier?.equals(picture), deck: name, earlier: Boolean(earlier), file, problems, ...measured });
            await nextSlide(page);
        }
        return slides;
    } finally {
        await page.close();
    }
};
const keep = async () => {
    await rm(before, { force: true, recursive: true });
    await cp(now, before, { recursive: true });
    state.slides = state.slides.map((slide) => ({ ...slide, changed: false, earlier: true }));
};
const round = async (browser) => {
    state.busy = true;
    announce();
    try {
        await Promise.all([decks, now].map((directory) => rm(directory, { force: true, recursive: true }).then(() => mkdir(directory, { recursive: true }))));
        await render();
        const themed = (name) => options.theme === "all" || name.endsWith(`-${options.theme}`);
        const names = (await readdir(decks)).map((name) => name.replace(/\.html$/, "")).filter((name) => pattern.test(name) && themed(name)).sort();
        if (!names.length) throw new Error(`No deck matches ${options.decks} in the theme ${options.theme}`);
        const queue = names.slice();
        const made = {};
        const work = async () => { for (let name = queue.shift(); name; name = queue.shift()) made[name] = await pictureDeck(browser, name); };
        await Promise.all([work(), work(), work(), work()]);
        state.slides = names.flatMap((name) => made[name]);
        state.error = "";
        if (options.keep || !(await pictures(before)).length) await keep();
        options.keep = false;
    } catch (error) {
        state.error = error.message;
    }
    state.busy = false;
    state.version += 1;
    announce();
    return !state.error;
};
const report = () => {
    if (state.error) return state.error;
    const decksMade = [...new Set(state.slides.map(({ deck }) => deck))];
    const average = (values) => Math.round(values.reduce((sum, value) => sum + value, 0) / values.length);
    return decksMade.map((name) => {
        const slides = state.slides.filter(({ deck }) => deck === name);
        const lines = slides.flatMap(({ problems }, index) => problems.map((problem) => `    slide ${index + 1}: ${problem}`));
        const [across, down] = [0, 1].map((side) => average(slides.map(({ used }) => used[side])));
        return [`${name}: ${slides.length} slides, ${slides.filter(({ changed }) => changed).length} changed, content reaches ${across}% across and ${down}% down`, ...lines].join("\n");
    }).join("\n");
};
const types = { html: "text/html;charset=utf-8", json: "application/json", png: "image/png" };
const serve = async (request, response) => {
    const { pathname } = new URL(request.url, "http://localhost");
    const [, kind, name] = pathname.match(/^\/(now|before|decks)\/([\w-]+\.(?:png|html))$/) ?? [];
    const send = (body, type) => response.writeHead(200, { "Cache-Control": "no-store", "Content-Type": types[type] }).end(body);
    if (pathname === "/events") {
        response.writeHead(200, { "Cache-Control": "no-store", "Content-Type": "text/event-stream" });
        response.write(`data: ${state.version}\n\n`);
        listeners.add(response);
        request.on("close", () => listeners.delete(response));
    } else if (pathname === "/keep" && request.method === "POST" && request.headers.origin === `http://${request.headers.host}` && !state.busy) {
        await keep();
        state.version += 1;
        announce();
        send("{}", "json");
    } else if (pathname === "/state.json") send(JSON.stringify(state), "json");
    else if (pathname === "/") send(await readFile(resolve(here, "deck-design.html")), "html");
    else {
        const bytes = kind && await readFile(resolve({ before, decks, now }[kind], name)).catch(() => null);
        if (bytes) send(bytes, name.split(".").pop());
        else response.writeHead(404).end();
    }
};
const server = createServer((request, response) => serve(request, response).catch(() => response.destroy()));
await new Promise((ready, fail) => server.once("error", fail).listen(options.once ? 0 : Number(options.port), "127.0.0.1", ready));
const address = `http://127.0.0.1:${server.address().port}/`;
const browser = await chromium.launch();
if (options.once) {
    const made = await round(browser);
    if (made) {
        const page = await browser.newPage({ viewport: { height: 900, width: 1500 } });
        const sheet = async (deck) => {
            await page.goto(`${address}?deck=${deck}`);
            await page.waitForFunction(() => [...document.images].length && [...document.images].every((image) => image.complete));
            await page.screenshot({ fullPage: true, path: resolve(folder, `${deck}.png`) });
        };
        for (const deck of new Set(state.slides.map((slide) => slide.deck))) await sheet(deck);
        await writeFile(resolve(folder, "report.json"), JSON.stringify(state.slides, null, 2));
    }
    console.log(`${report()}\n${made ? `Pictures of each deck are in ${folder}` : ""}`);
    await browser.close();
    server.close();
    process.exitCode = made && !state.slides.some(({ problems }) => problems.length) ? 0 : 1;
} else {
    let waiting;
    let again = false;
    const run = async () => {
        if (state.busy) { again = true; return; }
        again = false;
        await round(browser);
        console.log(`\n${new Date().toLocaleTimeString()}\n${report()}`);
        if (again) await run();
    };
    const changed = () => { clearTimeout(waiting); waiting = setTimeout(run, 300); };
    ["assets", "examples", "src"].forEach((name) => watch(resolve(crate, name), { recursive: true }, changed));
    console.log(`Design loop at ${address}. Edit a template or theme in crates/acorn-export/assets; Ctrl+C stops it.`);
    await run();
}
