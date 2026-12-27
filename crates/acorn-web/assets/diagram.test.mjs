import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";
import test from "node:test";
const LIBRARIES = new URL("../../acorn-export/assets/", import.meta.url);
const context = {};
runInNewContext(await readFile(new URL("diagram.js", LIBRARIES), "utf8"), context);
test("diagrams render in strict mode with the shared diagrams palette, ink and font", () => {
    const config = context.mermaidConfig();
    assert.equal(config.securityLevel, "strict");
    assert.equal(config.startOnLoad, false);
    assert.equal(config.theme, "base");
    assert.equal(config.fontFamily, "Arial, Helvetica, sans-serif");
    assert.equal(config.themeVariables.fontFamily, config.fontFamily);
    assert.equal(config.themeVariables.primaryTextColor, "#183C43");
    assert.equal(config.themeVariables.lineColor, "#00662C");
    assert.equal(config.themeVariables.background, "#FFFFFF");
});
test("the workspace applies the diagrams skill's ORNL brand Mermaid configuration", async () => {
    const standalone = JSON.parse(await readFile(new URL("../../../.agents/skills/diagrams/assets/brands/ornl/mermaid.config.json", import.meta.url), "utf8"));
    const config = context.mermaidConfig();
    for (const [key, value] of Object.entries(standalone)) assert.deepEqual(JSON.parse(JSON.stringify(config[key])), value, key);
});
test("oversized sources are refused before Mermaid sees them", () => {
    assert.equal(context.mermaidCheck("flowchart LR\n  A --> B"), null);
    assert.match(context.mermaidCheck("x".repeat(50_001)).error, /not drawn/);
});
test("errors become one plain-text line", () => {
    assert.equal(context.mermaidError(new Error("Parse error on line 2:\n...A -->\n---^")), "Parse error on line 2:");
    assert.equal(context.mermaidError("Lexical error"), "Lexical error");
    assert.equal(context.mermaidError({ str: "Expecting 'NODE_STRING'" }), "Expecting 'NODE_STRING'");
    assert.equal(context.mermaidError(undefined), "This diagram could not be drawn.");
});
test("the vendored build is Mermaid 11.6.0 with the hash recorded in NOTICE.md", async () => {
    const bundle = await readFile(new URL("vendor/mermaid/mermaid.min.js", LIBRARIES));
    const notice = await readFile(new URL("vendor/NOTICE.md", LIBRARIES), "utf8");
    // A Windows checkout may hold CRLF line endings; the recorded hash is of the LF file git stores.
    const stored = Buffer.from(bundle.toString("latin1").replaceAll("\r\n", "\n"), "latin1");
    assert.ok(notice.includes(createHash("sha256").update(stored).digest("hex")));
    assert.match(bundle.toString("utf8"), /"11\.6\.0"/);
});
test("flags always ask for plain-text errors and invert colours only on dark themes", () => {
    assert.equal(context.pikchrFlags(false), 0x0001);
    assert.equal(context.pikchrFlags(true), 0x0003);
});
test("a negative width marks the text as an error message, not SVG", () => {
    assert.deepEqual({ ...context.pikchrResult(40, 20, "<svg></svg>") }, { svg: '<svg width="40" height="20"></svg>' });
    assert.deepEqual({ ...context.pikchrResult(-1, 0, "  syntax error\n") }, { error: "syntax error" });
    assert.deepEqual({ ...context.pikchrResult(-1, 0, "") }, { error: "This diagram could not be drawn." });
});
test("the vendored module draws SVG and reports errors with a negative width", async () => {
    const glue = await readFile(new URL("vendor/pikchr/pikchr.js", LIBRARIES), "utf8");
    const wasmBinary = await readFile(new URL("vendor/pikchr/pikchr.wasm", LIBRARIES));
    const module = { exports: {} };
    new Function("module", "exports", glue)(module, module.exports);
    const pikchr = await module.exports({ wasmBinary });
    const drawn = context.pikchrRender(pikchr, 'box "Plan"; arrow; box "Done"', context.pikchrFlags(false));
    assert.match(drawn.svg, /^<svg width="[1-9]\d*" height="[1-9]\d*"[^>]*class="pikchr"/);
    assert.match(drawn.svg, />Plan</);
    const failed = context.pikchrRender(pikchr, "box nonsense ((", context.pikchrFlags(false));
    assert.ok(failed.error && !failed.svg, JSON.stringify(failed));
    assert.ok(!/</.test(failed.error), failed.error);
    assert.match(context.pikchrCheck("x".repeat(16_385)).error, /not drawn/);
});
test("a renderer that cannot load is reported and tried again", async () => {
    const draw = context.diagramRenderer({});
    const failed = await draw("pikchr", 'box "A"');
    assert.deepEqual({ ...failed }, { error: "The Pikchr renderer could not load.", unavailable: true });
    assert.equal((await draw("mermaid", "flowchart LR")).unavailable, true);
    assert.equal((await draw("mermaid", "x".repeat(50_001))).unavailable, undefined);
});
test("saved drawings name the renderer versions and settings used here", async () => {
    const source = await readFile(new URL("../../acorn-export/src/deck/diagram/mod.rs", import.meta.url), "utf8");
    const settings = JSON.stringify([context.mermaidConfig(), context.pikchrFlags(false)]);
    // When this hash changes, raise "settings" in acorn-export's Language::renderer so saved drawings are drawn again.
    assert.match(source, /mermaid 11\.6\.0; settings 1/);
    assert.match(source, /pikchr 60ea982af992; settings 1/);
    assert.equal(createHash("sha256").update(settings).digest("hex"), "f4338af6d269fc503c4b8323e4d1ae6830049d1b575abf74ba967a9a71d83f2a");
});
