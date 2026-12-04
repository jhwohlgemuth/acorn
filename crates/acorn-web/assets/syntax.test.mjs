import assert from "node:assert/strict";
import { yaml } from "@codemirror/lang-yaml";
import { EditorState } from "@codemirror/state";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";
import test from "node:test";
import { yamlScalarHighlights } from "../editor/yaml.js";
const context = { window: {} };
runInNewContext(await readFile(new URL("vendor/prism.js", import.meta.url), "utf8"), context);
runInNewContext(await readFile(new URL("syntax.js", import.meta.url), "utf8"), context);
const highlight = (text, language) => context.highlightCode(context.Prism, text, language);
test("bounded highlighting still tokenizes content at the size and line limits", () => {
    const line = "x".repeat(511) + "\n";
    const text = line.repeat(32);
    let calls = 0;
    const prism = { languages: { markdown: {} }, highlight: (input) => { calls += 1; return input; } };
    assert.equal(context.highlightCode(prism, text, "text"), text);
    assert.equal(context.highlightCode(prism, "x".repeat(512), "text"), "x".repeat(512));
    assert.equal(calls, 2);
});
test("code highlighting escapes hostile HTML and preserves literal text", () => {
    const text = '{"title":"<script>alert(1)</script>","valid":true,"count":2}';
    const html = highlight(text, "json");
    assert.doesNotMatch(html, /<script>/);
    assert.match(html, /token property/);
    assert.match(html, /token boolean/);
    assert.match(html, /token number/);
    assert.equal(html.replace(/<[^>]*>/g, "").replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&"), text);
});
test("line offsets preserve blank lines and normalize newline boundaries", () => {
    for (const [text, expected] of [["", [0]], ["one", [0]], ["one\n", [0]], ["one\n\n", [0, 4]], ["\n\n\n", [0, 1, 2]], ["one\r\ntwo\rthree\nfour", [0, 5, 9, 15]]]) {
        assert.deepEqual(Array.from(context.lineStarts(text)), expected);
    }
});
test("oversized documents and long lines bypass Prism without losing or interpreting text", () => {
    const inputs = [
        "Some research words here. ".repeat(4923) + "\n",
        ("x".repeat(511) + "\n").repeat(32) + "x",
        "x".repeat(513),
        "short\r\n" + "x".repeat(513) + "\n",
        '<img src=x onerror="alert(1)">&'.repeat(30) + "\n",
    ];
    // No Prism object: any attempt to tokenize the fallback inputs fails this test.
    for (const text of inputs) {
        for (const language of ["auto", "markdown", "text"]) {
            const html = context.highlightCode(null, text, language);
            assert.doesNotMatch(html, /<[^>]*>/);
            assert.equal(html.replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&"), text);
        }
    }
});
test("structured grammars highlight long prose lines and bypass Prism only for oversized documents", () => {
    const prose = "Reflected light reveals patterns in an imagined garden. ".repeat(20);
    for (const [language, text] of [["json", `{\n  "mission": "${prose}"\n}`], ["json-ld", `{"mission": "${prose}"}`], ["yaml", `mission: ${prose}\n`], ["diff", `-before\n+${prose}\n`]]) {
        const html = highlight(text, language);
        assert.match(html, /class="token/, language);
        assert.equal(html.replace(/<[^>]*>/g, "").replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&"), text, language);
    }
    const oversized = `{"notes": "${"x".repeat(131_072)}"}`;
    assert.equal(context.highlightCode(null, oversized, "json"), oversized);
});
test("supported metadata and documentation grammars produce tokens", () => {
    for (const [language, text] of [["yaml", "title: Example\nvalid: true"], ["markdown", "# Title\n`code`"], ["rdf-xml", '<root id="1"/>'], ["diff", "-before\n+after\n"], ["jsonc", '{ /* note */ "x": 1 }'], ["turtle", '@prefix x: <https://example.org/> .'], ["zon", '.{ .name = "value" }']]) {
        assert.match(highlight(text, language), /class="token/, language);
    }
});
test("YAML aliases preserve mapping keys, scalars and source text in previews", () => {
    const text = "title: Example\nvalid: true\ncount: 42\nmissing: null\nquoted: \"false\"\nnotes: |\n  Block text\n";
    for (const language of ["yaml", "yml", "cff"]) {
        const html = highlight(text, language);
        assert.match(html, /class="token key atrule">title<\/span>/);
        assert.match(html, /class="token boolean important">true<\/span>/);
        assert.match(html, /class="token number">42<\/span>/);
        assert.match(html, /class="token null important">null<\/span>/);
        assert.equal(html.replace(/<[^>]*>/g, "").replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&"), text);
    }
});
test("YAML editor scalar colors respect parsed keys, quotes, comments and block text", () => {
    const text = 'true: false\nquoted: "42"\ncomment: text # true 42\ncount: -2.5e3\nhex: 0xFF\nmissing: null\nempty: ~\nnotes: |\n  true 42\n';
    const state = EditorState.create({ doc: text, extensions: yaml() });
    const tokens = [];
    yamlScalarHighlights(state, [{ from: 0, to: text.length }]).between(0, text.length, (from, to, mark) => tokens.push([state.sliceDoc(from, to), mark.spec.class]));
    assert.deepEqual(tokens, [["false", "tok-bool"], ["-2.5e3", "tok-number"], ["0xFF", "tok-number"], ["null", "tok-atom"], ["~", "tok-atom"], ["  true 42", "tok-string"]]);
});
test("YAML editor scalar marks stay inside the visible range", () => {
    const text = "first: true\nsecond: false\nthird: 42\n";
    const state = EditorState.create({ doc: text, extensions: yaml() });
    const from = text.indexOf("false");
    const to = from + 2;
    const tokens = [];
    yamlScalarHighlights(state, [{ from, to }]).between(0, text.length, (start, end, mark) => tokens.push([start, end, mark.spec.class]));
    assert.deepEqual(tokens, [[from, to, "tok-bool"]]);
});
