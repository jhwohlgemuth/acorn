import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const assets = new URL("../docs/src/_assets/", import.meta.url);
// Text colour per variant: `auto` follows `prefers-color-scheme` (the repository README), while the book swaps the fixed
// `light` and `dark` files with its own theme, which an image's media queries cannot see.
const styles = {
    auto: '\n  <style>@media (prefers-color-scheme: dark) { .banner-text { fill: #fff; } }</style>',
    dark: '\n  <style>.banner-text { fill: #fff; }</style>',
    light: "",
};
/** Output file for each variant. */
export const docsBanners = { auto: "banner-docs.svg", dark: "banner-dark.svg", light: "banner-light.svg" };

export async function makeDocsBanner(variant = "auto") {
    const [banner, acorn, leaf] = await Promise.all([
        readFile(new URL("banner.svg", assets), "utf8"),
        readFile(new URL("acorn.svg", assets)),
        readFile(new URL("leaf.svg", assets)),
    ]);
    // Embed LF bytes so a CRLF Windows checkout and a Linux CI checkout generate identical banners.
    const embedded = (bytes) => `data:image/svg+xml;base64,${Buffer.from(bytes.toString("utf8").replaceAll("\r\n", "\n")).toString("base64")}`;
    const replacements = [
        ['href="acorn.svg"', `href="${embedded(acorn)}"`],
        ['href="leaf.svg"', `href="${embedded(leaf)}"`],
        ["<title>ACORN</title>", `<title>ACORN</title>${styles[variant]}`],
    ];
    return replacements.reduce((result, [oldValue, newValue]) => {
        if (!result.match(oldValue)) throw new Error(`Missing banner element: ${oldValue}`);
        return result.replace(oldValue, newValue);
    }, banner);
}

if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) {
    await Promise.all(Object.entries(docsBanners).map(async ([variant, file]) => writeFile(new URL(file, assets), await makeDocsBanner(variant))));
}
