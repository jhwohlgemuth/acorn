import assert from "node:assert/strict";
import { readdir, readFile, stat } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
const root = process.argv[2];
assert.ok(root, "Pass the built public directory");
const walk = async (path) => (await Promise.all((await readdir(path, { withFileTypes: true })).map(async (entry) => entry.isDirectory() ? walk(join(path, entry.name)) : [join(path, entry.name)]))).flat();
const files = await walk(root);
const wasm = files.filter((path) => /acorn-web_bg(?:-dxh[^/\\]+)?\.wasm$/.test(path));
assert.equal(wasm.length, 1, "The UI and ACORN must share exactly one application WASM payload");
const compiled = await WebAssembly.compile(await readFile(wasm[0]));
for (const section of [".debug_info", ".debug_line", ".debug_abbrev", ".debug_str"]) {
    assert.equal(WebAssembly.Module.customSections(compiled, section).length, 0, `Release payload retains ${section}; build with --debug-symbols false`);
}
const modulePath = files.find((p) => /acorn-web(?:-dxh[^/]+)?\.js$/.test(p));
assert.ok(modulePath, "Missing application JS module");
const bindings = await readFile(modulePath, "utf8");
for (const name of ["assessFairMetadata", "checkReadability", "compareBigO", "crosswalkMetadata", "diffContent", "discoverPersistentIdentifiers", "exportSchema", "formatMetadata", "inspectPersistentIdentifier", "validateMetadataStandard", "validateResearchActivity", "validateWorkspaceSettings"]) {
    assert.ok(bindings.includes(`export function ${name}(`) || bindings.includes(`as ${name},`) || bindings.includes(`as ${name}}`), `Missing ${name}`);
}
const html = await readFile(join(root, "index.html"), "utf8");
assert.ok(!html.includes("fonts.googleapis.com"), "Runtime fonts must be local");
const stylesheet = html.match(/<link id="initial-app-stylesheet" rel="stylesheet" href="([^"]+)"/)?.[1];
assert.ok(stylesheet?.includes("/assets/"), "The application stylesheet must load from the HTML head");
assert.ok(files.includes(join(root, stylesheet.slice(stylesheet.indexOf("/assets/") + 1))), "The HTML stylesheet must reference a packaged asset");
const reveal = new URL("../../acorn-export/assets/vendor/revealjs/", import.meta.url);
const payload = await readFile(wasm[0]);
for (const name of ["LICENSE", "PLUGIN-LICENSES", "copycode.css", "copycode.js", "glossary.js", "highlight.js", "katex.css", "katex.js", "markdown.js", "menu.css", "menu.js", "notes.js", "pointer.css", "pointer.js", "reset.css", "reveal.css", "reveal.js", "search.js", "sequence.js", "simplemenu.css", "simplemenu.js", "tablechart.css", "tablechart.js", "verticator.css", "verticator.js", "zoom.js"]) {
    const packaged = files.find((path) => /[\\/]reveal(?:-dxh[^\\/]+)?$/.test(dirname(path)) && basename(path) === `${name}.bin`);
    assert.ok(packaged, `Missing RevealJS file: ${name}`);
    const source = await readFile(new URL(name, reveal));
    assert.ok((await readFile(packaged)).equals(source), `The release bundler changed the RevealJS file ${name}`);
    assert.equal(payload.indexOf(source.subarray(0, 512)), -1, `RevealJS file ${name} must not be embedded in the WASM payload`);
}
// The bundler minifies the renderers' scripts, so only the other files keep the bytes of their source.
for (const name of ["mermaid/LICENSE", "mermaid/mermaid.min.js", "pikchr/LICENSE", "pikchr/pikchr.js", "pikchr/pikchr.wasm"]) {
    const [folder, file] = name.split("/");
    const packaged = files.find((path) => basename(dirname(path)).split("-dxh")[0] === folder && basename(path) === file);
    assert.ok(packaged, `Missing diagram renderer: ${name}`);
    const source = await readFile(new URL(`../${name}`, reveal));
    const shipped = await readFile(packaged);
    assert.ok(file.endsWith(".js") ? shipped.length > 0 : shipped.equals(source), `The release bundler changed the diagram renderer ${name}`);
}
console.log(`Single WASM payload verified: ${(await stat(wasm[0])).size} bytes; bindings: ${Buffer.byteLength(bindings)} bytes; ten operation exports.`);
