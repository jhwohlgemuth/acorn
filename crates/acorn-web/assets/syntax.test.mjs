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
context.nameShellCommands(context.Prism);
const highlight = (text, language) => context.highlightCode(context.Prism, text, language);
test("the word that starts a shell command is highlighted, and no other plain word", () => {
    const named = (text, language = "bash") => Array.from(highlight(text, language).matchAll(/<span class="token (?:command-name )?function">([^<]*)<\/span>/g), (match) => match[1]);
    assert.deepEqual(named("ollama pull gemma3\nacorn serve assistant --agent codex\n  claude auth login"), ["ollama", "acorn", "claude"]);
    assert.deepEqual(named("acorn check a.json && opencode auth login | tidy"), ["acorn", "opencode", "tidy"]);
    assert.deepEqual(named("echo 'acorn\nplain words' done.txt\n--flag value"), []);
    assert.deepEqual(named('Get-Content "$env:LOCALAPPDATA\\acorn"', "powershell"), ["Get-Content"]);
    assert.deepEqual(named("NAME=value\nif true; then acorn check; fi"), []);
});
test("bounded highlighting still tokenizes Markdown blocks at the size limits", () => {
    let calls = 0;
    const prism = { languages: { markdown: {} }, highlight: (input) => { calls += 1; return input; } };
    const block = "x".repeat(2_046) + "\n\n";
    assert.equal(context.highlightCode(prism, "x".repeat(2_048), "text"), "x".repeat(2_048));
    assert.equal(context.highlightCode(prism, block.repeat(16), "markdown"), block.repeat(16));
    assert.equal(calls, 17);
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
test("oversized documents bypass Prism without losing or interpreting text", () => {
    const inputs = [
        "Some research words here. ".repeat(4923) + "\n",
        ("x".repeat(511) + "\n").repeat(64) + "x",
        '<img src=x onerror="alert(1)">&'.repeat(1_100) + "\n",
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
test("Markdown blocks split after blank lines and keep front matter and fenced code whole", () => {
    const text = "---\na: 1\n\nb: 2\n---\n# T\n\npara\r\n\r\n```\nx\n\ny\n```\nend";
    assert.deepEqual(Array.from(context.markdownBlocks(text)), ["---\na: 1\n\nb: 2\n---\n# T\n\n", "para\r\n\r\n", "```\nx\n\ny\n```\nend"]);
    assert.deepEqual(Array.from(context.markdownBlocks("````\n```\n\n````\n\ntail")), ["````\n```\n\n````\n\n", "tail"]);
    assert.deepEqual(Array.from(context.markdownBlocks("")), []);
});
test("front matter is highlighted as YAML at any length and apart from the Markdown after it", () => {
    const entry = "  - archived: false\n    count: 42\n    summary: Published the *illustrative* protocol.\n";
    for (const newline of ["\n", "\r\n"]) {
        for (const count of [1, 100]) {
            const text = `---\nlogbook:\n  entries:\n${entry.repeat(count)}---\n\n# Title\n\n---\n\nkey: false\n`.replaceAll("\n", newline);
            for (const language of ["auto", "markdown", "text"]) {
                const html = highlight(text, language);
                assert.equal(html.match(/token key atrule/g).length, 2 + 3 * count);
                assert.equal(html.match(/token boolean/g).length, count);
                assert.equal(html.match(/token number/g).length, count);
                assert.doesNotMatch(html, /token italic/);
                assert.match(html, /token title/);
                assert.equal(html.replace(/<[^>]*>/g, ""), text);
            }
        }
    }
    assert.equal(context.frontMatter("---\n---\nText"), "---\n---");
    for (const text of ["", "---", "---\na: 1\n", "--- a\nb\n---\n", "\n---\na: 1\n---\n", "---\na: 1\n----\n"]) assert.equal(context.frontMatter(text), "");
});
test("Markdown with long lines is highlighted except blocks over the block limit", async () => {
    const long = '<img src=x onerror="alert(1)">&*a* '.repeat(80);
    const text = `# Title\n\n${long}\n\n${"Prose with `code` and **bold**. ".repeat(40)}\n\n\`\`\`js\nconst a = 1;\n\nconst b = 2;\n\`\`\`\n`;
    const html = highlight(text, "markdown");
    assert.match(html, /token title/);
    assert.match(html, /token bold/);
    assert.match(html, /token code/);
    assert.ok(html.includes(context.escapeCode(long + "\n\n")));
    assert.equal(html.replace(/<[^>]*>/g, "").replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&"), text);
    // The shipped skill no longer has a line over 512 characters, so append one to keep a real skill's long line covered.
    const shipped = await readFile(new URL("../../acorn-cli/assets/skills/acorn/SKILL.md", import.meta.url), "utf8");
    const skill = `${shipped}\n${"Use `acorn check` on **every** activity. ".repeat(16)}\n`;
    assert.ok(skill.split("\n").some((line) => line.length > 512));
    assert.match(highlight(skill, "markdown"), /token front-matter-block[\s\S]*token title[\s\S]*token code-snippet/);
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
function fakeElement(name, { matches = false, hosts = [], enclosing = null } = {}) {
    return { name, nodeType: 1, closest: () => enclosing, matches: () => matches, querySelectorAll: () => hosts };
}
test("added viewports come only from added subtrees and incomplete enclosing viewports", () => {
    const selector = ".code-viewport";
    const added = fakeElement("added", { matches: true });
    const nested = fakeElement("nested");
    const pending = fakeElement("pending");
    const attached = fakeElement("attached");
    const records = [
        { target: fakeElement("root"), addedNodes: [added, fakeElement("panel", { hosts: [nested, added] }), { nodeType: 3 }] },
        { target: fakeElement("pre", { enclosing: pending }), addedNodes: [] },
        { target: fakeElement("gutter", { enclosing: attached }), addedNodes: [fakeElement("number", { hosts: [nested] })] },
        { target: fakeElement("label"), addedNodes: [fakeElement("text")] },
    ];
    const names = Array.from(context.addedViewports(records, selector, (host) => host === attached), (host) => host.name);
    assert.deepEqual(names, ["added", "nested", "pending"]);
    assert.deepEqual(Array.from(context.addedViewports([], selector, () => false)), []);
});
test("the line-number observer queries the whole document only once", async () => {
    let queries = 0;
    let observe;
    const probed = [];
    const host = { ...fakeElement("host", { matches: true }), querySelector: (part) => { probed.push(part); return null; } };
    const document = { documentElement: {}, querySelectorAll: () => { queries += 1; return []; } };
    class MutationObserver {
        constructor(callback) { observe = callback; }
        observe() {}
    }
    runInNewContext(await readFile(new URL("syntax.js", import.meta.url), "utf8"), { document, MutationObserver });
    assert.equal(queries, 1);
    observe([{ target: fakeElement("status"), addedNodes: [fakeElement("text")], removedNodes: [fakeElement("old")] }]);
    observe([{ target: fakeElement("panel"), addedNodes: [host], removedNodes: [] }]);
    assert.equal(queries, 1, "unrelated and added-subtree mutations never query the document");
    assert.deepEqual(probed, ["pre", ".line-numbers"], "an added viewport is offered for attachment");
});
