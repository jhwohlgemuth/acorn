import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";
import test from "node:test";
const context = {};
runInNewContext(await readFile(new URL("pikchr.js", import.meta.url), "utf8"), context);
test("flags always ask for plain-text errors and invert colours only on dark themes", () => {
    assert.equal(context.pikchrFlags(false), 0x0001);
    assert.equal(context.pikchrFlags(true), 0x0003);
});
test("a negative width marks the text as an error message, not SVG", () => {
    assert.deepEqual({ ...context.pikchrResult(40, "<svg></svg>") }, { svg: "<svg></svg>" });
    assert.deepEqual({ ...context.pikchrResult(-1, "  syntax error\n") }, { error: "syntax error" });
    assert.deepEqual({ ...context.pikchrResult(-1, "") }, { error: "This diagram could not be drawn." });
});
test("the vendored module draws SVG and reports errors with a negative width", async () => {
    const glue = await readFile(new URL("vendor/pikchr/pikchr.js", import.meta.url), "utf8");
    const wasmBinary = await readFile(new URL("vendor/pikchr/pikchr.wasm", import.meta.url));
    const module = { exports: {} };
    new Function("module", "exports", glue)(module, module.exports);
    const pikchr = await module.exports({ wasmBinary });
    const drawn = context.pikchrRender(pikchr, 'box "Plan"; arrow; box "Done"', context.pikchrFlags(false));
    assert.match(drawn.svg, /^<svg[^>]*class="pikchr"/);
    assert.match(drawn.svg, />Plan</);
    const failed = context.pikchrRender(pikchr, "box nonsense ((", context.pikchrFlags(false));
    assert.ok(failed.error && !failed.svg, JSON.stringify(failed));
    assert.ok(!/</.test(failed.error), failed.error);
    assert.match(context.pikchrRender(pikchr, "x".repeat(16_385), 0).error, /not drawn/);
});
