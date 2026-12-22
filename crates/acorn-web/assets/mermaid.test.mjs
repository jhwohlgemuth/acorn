import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";
import test from "node:test";
const context = {};
runInNewContext(await readFile(new URL("mermaid.js", import.meta.url), "utf8"), context);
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
    const bundle = await readFile(new URL("vendor/mermaid/mermaid.min.js", import.meta.url));
    const notice = await readFile(new URL("NOTICE.md", import.meta.url), "utf8");
    // A Windows checkout may hold CRLF line endings; the recorded hash is of the LF file git stores.
    const stored = Buffer.from(bundle.toString("latin1").replaceAll("\r\n", "\n"), "latin1");
    assert.ok(notice.includes(createHash("sha256").update(stored).digest("hex")));
    assert.match(bundle.toString("utf8"), /"11\.6\.0"/);
});
