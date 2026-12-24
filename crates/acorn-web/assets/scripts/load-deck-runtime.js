// SPDX-License-Identifier: MIT
// Fetch the staged RevealJS files for a presentation, in the order license, notes, reset, script and style. Rust checks
// each one against its pinned hash. The .bin names keep the release bundler from rewriting them.
const base = __acornArgs;
try {
    const names = ['LICENSE.bin', 'notes.js.bin', 'reset.css.bin', 'reveal.js.bin', 'reveal.css.bin'];
    const files = names.map(async (name) => {
        const response = await fetch(base + '/' + name);
        if (!response.ok) throw new Error('HTTP ' + response.status + ' for ' + name);
        return new TextDecoder().decode(await response.arrayBuffer());
    });
    return { Ok: await Promise.all(files) };
} catch (error) {
    return { Err: `The presentation files could not load: ${error instanceof Error ? error.message : String(error)}` };
}
