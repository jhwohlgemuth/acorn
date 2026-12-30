import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { chromium } from "playwright";
import { build, distributionErrors } from "../design-system/build.mjs";

const root = new URL("../", import.meta.url);
const appCss = await readFile(new URL("assets/app.css", root), "utf8");
const distribution = await build();
const tokensCss = distribution.files.get("tokens/tokens.css").toString("utf8");
const { tokens } = distribution.foundations;
const { themes } = distribution.themes;

/** Ordinary properties the derived tokens stand for, read from a probe inside the workspace (first value of a list). */
const DERIVED = {
  "control-min-height": ["button", "minHeight"],
  "duration-hover": ["button", "transitionDuration"],
  "font-family": ["div", "fontFamily"],
  "radius-control": ["button", "borderRadius"],
};
// The app sets both attributes; its light rules read the color scheme, and the published tokens read only the theme.
const cases = themes.flatMap((theme) => [
  {
    name: theme.id,
    attributes:
      theme.id === "dark"
        ? {}
        : { "data-theme": theme.id, "data-color-scheme": theme.colorScheme },
  },
  ...theme.variants.map((variant) => ({
    name: `${theme.id}/${variant.id}`,
    attributes: {
      "data-theme": theme.id,
      "data-color-scheme": theme.colorScheme,
      [variant.attribute]: variant.value,
    },
  })),
]);

/** Reads each custom token and each derived property inside a `.workspace` styled by `css`. */
const sample = (page, css, attributes, mode) =>
  page.evaluate(
    ({ css, attributes, mode, ids, derived }) => {
      document.head.innerHTML = `<style>${css}</style>`;
      const workspace = document.createElement("div");
      workspace.className = "workspace";
      for (const [name, value] of Object.entries(attributes)) workspace.setAttribute(name, value);
      document.body.replaceChildren(workspace);
      const style = getComputedStyle(workspace);
      const custom = Object.fromEntries(
        ids.map((id) => [id, style.getPropertyValue(`--${id}`).trim()]),
      );
      const read = ([tag, property], id) => {
        const probe = document.createElement(tag);
        if (mode === "tokens") probe.style[property] = `var(--${id})`;
        workspace.append(probe);
        return getComputedStyle(probe)[property].split(", ")[0];
      };
      return {
        custom,
        derived: Object.fromEntries(
          Object.entries(derived).map(([id, spec]) => [id, read(spec, id)]),
        ),
      };
    },
    {
      css,
      attributes,
      mode,
      ids: tokens
        .filter(
          ({ id }) => !(id in DERIVED) && id !== "focus-outline-width" && id !== "font-size-base",
        )
        .map(({ id }) => id),
      derived: DERIVED,
    },
  );

test("foundations validate and are current", () => {
  assert.deepEqual(distributionErrors(distribution), []);
  assert.deepEqual(
    themes.map(({ id }) => id),
    ["dark", "light", "retro", "uswds", "grid"],
  );
  assert.deepEqual(
    themes.at(-1).variants.map(({ id }) => id),
    ["clu", "neon", "quorra", "rinzler"],
  );
});

test("build is byte-stable", async () => {
  const again = await build();
  assert.deepEqual([...again.files.keys()], [...distribution.files.keys()]);
  for (const [path, bytes] of again.files)
    assert.ok(bytes.equals(distribution.files.get(path)), path);
});

test("tokens.css resolves the same values as production app.css for every theme and accent", async () => {
  const browser = await chromium.launch(
    process.env.ACORN_CHROMIUM_PATH ? { executablePath: process.env.ACORN_CHROMIUM_PATH } : {},
  );
  try {
    const page = await browser.newPage();
    for (const { name, attributes } of cases) {
      const production = await sample(page, appCss, attributes, "production");
      const packaged = await sample(page, tokensCss, attributes, "tokens");
      assert.deepEqual(packaged.custom, production.custom, name);
      assert.deepEqual(packaged.derived, production.derived, name);
    }
  } finally {
    await browser.close();
  }
});
