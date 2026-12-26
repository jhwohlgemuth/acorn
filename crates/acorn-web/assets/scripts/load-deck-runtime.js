// SPDX-License-Identifier: MIT
// Fetch the staged RevealJS files a presentation uses, in the order they are named. Rust checks each one against its
// pinned hash. The .bin names keep the release bundler from rewriting them.
const [base, names] = __acornArgs;
try {
    const files = names.map(async (name) => {
        const response = await fetch(base + '/' + name + '.bin');
        if (!response.ok) throw new Error('HTTP ' + response.status + ' for ' + name);
        return new TextDecoder().decode(await response.arrayBuffer());
    });
    return { Ok: await Promise.all(files) };
} catch (error) {
    return { Err: `The presentation files could not load: ${error instanceof Error ? error.message : String(error)}` };
}
