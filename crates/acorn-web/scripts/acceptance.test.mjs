import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { docsBanners, makeDocsBanner } from "../../../scripts/generate-docs-banner.mjs";

const assets = new URL("../assets/", import.meta.url);
const css = await readFile(new URL("app.css", assets), "utf8");
// oxlint-disable-next-line unicorn/no-useless-spread -- String characters must be iterable before mapping.
const tokens = (selector) => Object.fromEntries([...css.match(selector)[1].matchAll(/--([a-z]+):(#[a-f0-9]{3,6})/g)].map(([, key, value]) => [key, value.length === 4 ? "#" + [...value.slice(1)].map((digit) => digit + digit).join("") : value]));
const luminance = (color) => color.slice(1).match(/../g).map((hex) => parseInt(hex, 16) / 255).map((value) => value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4).reduce((sum, value, index) => sum + value * [0.2126, 0.7152, 0.0722][index], 0);
const contrast = (a, b) => (Math.max(luminance(a), luminance(b)) + 0.05) / (Math.min(luminance(a), luminance(b)) + 0.05);

test("documentation banners are self-contained and up to date", async () => {
    for (const [variant, file] of Object.entries(docsBanners)) {
        const banner = await readFile(new URL(`../../../docs/src/_assets/${file}`, assets), "utf8");
        assert.equal(banner, await makeDocsBanner(variant), `${file} is regenerated`);
        assert.doesNotMatch(banner, /href="(?!data:)/);
    }
    const [auto, dark, light] = await Promise.all(["auto", "dark", "light"].map((variant) => readFile(new URL(`../../../docs/src/_assets/${docsBanners[variant]}`, assets), "utf8")));
    assert.match(auto, /@media \(prefers-color-scheme: dark\)/, "the README banner follows the system scheme");
    assert.match(dark, /<style>\.banner-text \{ fill: #fff; \}<\/style>/, "the dark book banner always has white text");
    assert.doesNotMatch(light, /<style>/, "the light book banner keeps its dark text");
});

test("both themes retain readable normal, hover, selected and disabled text and visible focus", () => {
    for (const theme of [tokens(/\.workspace\{([^}]+)/), tokens(/\.workspace:is\(\[data-theme=light\],\[data-theme=retro\],\[data-theme=uswds\]\)\{([^}]+)/), tokens(/\.workspace\[data-theme=retro\]\{([^}]+)/), tokens(/\.workspace\[data-theme=uswds\]\{([^}]+)/)]) {
        for (const foreground of [theme.text, theme.muted]) {
            for (const background of [theme.canvas, theme.side, theme.card, theme.hover, theme.active]) {
                assert.ok(contrast(foreground, background) >= 4.5, `${foreground} on ${background}`);
            }
        }
        for (const background of [theme.canvas, theme.side, theme.card, theme.hover, theme.active]) {
            assert.ok(contrast(theme.focus, background) >= 3, `focus ${theme.focus} on ${background}`);
        }
    }
    for (const background of ["#00662c", "#087f3c"]) assert.ok(contrast("#ffffff", background) >= 4.5);
});

test("technology views embed unchanged attributed bytes with no external image requests", async () => {
    const svg = await readFile(new URL("technology.svg", assets), "utf8");
    const notice = await readFile(new URL("NOTICE.md", assets), "utf8");
    const views = [...svg.matchAll(/<view id="([a-z-]+)"[^>]+\/><image[^>]+href="data:image\/svg\+xml;base64,([^"]+)"/g)];
    assert.equal(views.length, 5);
    for (const [, name, data] of views) {
        const bytes = Buffer.from(data, "base64");
        const digest = createHash("sha256").update(bytes).digest("hex");
        assert.ok(notice.includes(`| ${name} |`) && notice.includes(digest), name);
        assert.doesNotMatch(bytes.toString(), /<script|(?:href|src)=["']https?:/);
        if (["rust", "webassembly"].includes(name)) assert.deepEqual(bytes, await readFile(new URL(`../../../docs/src/_assets/logos/${name}.svg`, assets)));
    }
});

test("staged theme artwork matches the canonical repository assets", async () => {
    for (const file of ["acorn-pixel.svg", "acorn.svg", "banner.svg", "leaf.svg"]) {
        assert.deepEqual(await readFile(new URL(`generated/${file}`, assets)), await readFile(new URL(`../../../docs/src/_assets/${file}`, assets)));
    }
    const themeFiles = {
        grid: ["banner-still.svg", "banner.svg"],
        retro: ["app-icon.svg"],
        uswds: ["flag.svg"],
    };
    for (const [theme, files] of Object.entries(themeFiles)) {
        for (const file of files) {
            assert.deepEqual(await readFile(new URL(`generated/themes/${theme}/${file}`, assets)), await readFile(new URL(`../../../docs/src/_assets/themes/${theme}/${file}`, assets)));
        }
    }
});

test("banners isolate letters and compose the appropriate artwork", async () => {
    const banners = ["banner.svg", "themes/grid/banner-still.svg", "themes/grid/banner.svg"];
    for (const file of banners) {
        const banner = await readFile(new URL(`../../../docs/src/_assets/${file}`, assets), "utf8");
        for (const letter of ["a", "c", "r", "n"]) assert.match(banner, new RegExp(`id="${letter}"`));
        assert.match(banner, /<rect id="r-stem"/);
        assert.match(banner, /<path id="r-shape"/);
    }
    const banner = await readFile(new URL("../../../docs/src/_assets/banner.svg", assets), "utf8");
    assert.match(banner, /<image id="acorn" href="acorn\.svg"/);
    assert.match(banner, /<image id="leaf" href="leaf\.svg"/);
    for (const file of banners.slice(1)) {
        const themeBanner = await readFile(new URL(`../../../docs/src/_assets/${file}`, assets), "utf8");
        assert.match(themeBanner, /href="\.\.\/\.\.\/acorn-pixel\.svg"/);
        assert.match(themeBanner, /href="\.\.\/\.\.\/leaf\.svg"/);
    }
    assert.match(banner, /<image id="acorn" href="acorn\.svg" x="832\.706" y="116\.867" width="380\.281" height="520\.283" transform="rotate\(29\.95 1025\.5 290\)"/);
    assert.ok(banner.indexOf('id="r"') < banner.indexOf('id="acorn"'));
    assert.ok(banner.indexOf('id="acorn"') < banner.indexOf('id="c"'));
    assert.doesNotMatch(banner, /id="flag"|href="themes\/uswds\/flag\.svg"/);
    const canvases = { "banner.svg": "257 13 1403 577", "themes/grid/banner-still.svg": "125 -10 1898 769", "themes/grid/banner.svg": "125 -10 1898 769" };
    for (const [file, viewBox] of Object.entries(canvases)) {
        const [, , width, height] = viewBox.split(" ");
        assert.match(await readFile(new URL(`../../../docs/src/_assets/${file}`, assets), "utf8"), new RegExp(`viewBox="${viewBox}" width="${width}" height="${height}"`), file);
    }
    assert.match(await readFile(new URL("../../../docs/src/_assets/acorn.svg", assets), "utf8"), /width="430" height="589" viewBox="302 224 430 589"/);
    assert.match(await readFile(new URL("../../../docs/src/_assets/themes/uswds/flag.svg", assets), "utf8"), /viewBox="815 124 244 190" width="244" height="190"/);
    for (const file of ["themes/grid/banner-still.svg", "themes/grid/banner.svg"]) {
        assert.match(await readFile(new URL(`../../../docs/src/_assets/${file}`, assets), "utf8"), /<image id="acorn-art" href="\.\.\/\.\.\/acorn-pixel\.svg" x="834\.595" y="89\.419" width="536\.218" height="714\.957" transform="rotate\(30 1105\.69 336\.531\)"/, file);
        assert.match(await readFile(new URL(`../../../docs/src/_assets/${file}`, assets), "utf8"), /<g id="leaf-holo" filter="url\(#holo\)"><rect class="leaf-fill" x="1027\.21" y="18\.034" width="149\.24" height="202\.8"/, file);
    }
});

test("tour and disclosure assets match their recorded source hashes", async () => {
    const notice = await readFile(new URL("NOTICE.md", assets), "utf8");
    for (const file of ["vendor/driver.js", "vendor/driver.css", "vendor/driver.LICENSE", "ai-assisted.svg"]) {
        const bytes = await readFile(new URL(file, assets));
        assert.ok(notice.includes(createHash("sha256").update(bytes).digest("hex")), file);
    }
    assert.ok(notice.includes(await readFile(new URL("vendor/driver.LICENSE", assets), "utf8")), "the shipped notice retains Driver.js attribution");
    const marks = await readFile(new URL("agent-marks.svg", assets), "utf8");
    const embedded = [...marks.matchAll(/href="data:image\/svg\+xml;base64,([^"]+)"/g)];
    assert.equal(embedded.length, 4);
    for (const [, data] of embedded) {
        const bytes = Buffer.from(data, "base64");
        assert.ok(notice.includes(createHash("sha256").update(bytes).digest("hex")));
        assert.doesNotMatch(bytes.toString(), /<script|(?:href|src)=["']https?:/);
    }
});
