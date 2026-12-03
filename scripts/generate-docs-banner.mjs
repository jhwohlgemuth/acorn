import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const assets = new URL("../docs/src/_assets/", import.meta.url);

export async function makeDocsBanner() {
    const [banner, acorn, leaf] = await Promise.all([
        readFile(new URL("banner.svg", assets), "utf8"),
        readFile(new URL("acorn.svg", assets)),
        readFile(new URL("leaf.svg", assets)),
    ]);
    const embedded = (bytes) => `data:image/svg+xml;base64,${bytes.toString("base64")}`;
    const replacements = [
        ['href="acorn.svg"', `href="${embedded(acorn)}"`],
        ['href="leaf.svg"', `href="${embedded(leaf)}"`],
        [/<image id="flag"[^>]*\/>\s*/, ""],
        ["<title>ACORN</title>", '<title>ACORN</title>\n  <style>@media (prefers-color-scheme: dark) { .banner-text { fill: #fff; } }</style>'],
    ];
    return replacements.reduce((result, [oldValue, newValue]) => {
        if (!result.match(oldValue)) throw new Error(`Missing banner element: ${oldValue}`);
        return result.replace(oldValue, newValue);
    }, banner);
}

if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) {
    await writeFile(new URL("banner-docs.svg", assets), await makeDocsBanner());
}
