// Clean-room checks for the static HTML consumer (WDS-05): package-only inputs, keyboard, axe and theme parity.
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const here = new URL("./", import.meta.url);
const pkg = new URL("../../", here);
const page = await readFile(new URL("index.html", here), "utf8");
const css = await readFile(new URL("styles.css", here), "utf8");
const script = await readFile(new URL("theme.js", here), "utf8");
const appCss = await readFile(new URL("../assets/app.css", pkg), "utf8");
const axePath = fileURLToPath(new URL("storybook/node_modules/axe-core/axe.min.js", pkg));
const THEMES = ["dark", "light", "retro", "uswds", "grid"];
const ALLOWED = ["tokens/", "themes/", "assets/", "examples/html/"];

test("uses only package-relative local inputs", () => {
  const references = [
    ...[...page.matchAll(/(?:href|src)="([^"#]+)"/g)].map(([, path]) => path),
    ...[...script.matchAll(/`(\.\.\/[^`$]+)/g)].map(([, path]) => path),
  ];
  for (const text of [page, css, script]) assert.doesNotMatch(text, /:\/\/|app\.css|url\(/);
  for (const reference of references) {
    const resolved = new URL(reference, here);
    const relative = resolved.href.slice(pkg.href.length);
    assert.ok(resolved.href.startsWith(pkg.href), reference);
    assert.ok(
      ALLOWED.some((prefix) => relative.startsWith(prefix)),
      reference,
    );
    assert.ok(reference.endsWith("/") || existsSync(resolved), reference);
  }
  for (const theme of THEMES)
    assert.ok(existsSync(new URL(`assets/themes/${theme}/app-icon.svg`, pkg)), theme);
});

test("renders every theme with production token values, keyboard access and no axe violations", async () => {
  const browser = await chromium.launch(
    process.env.ACORN_CHROMIUM_PATH ? { executablePath: process.env.ACORN_CHROMIUM_PATH } : {},
  );
  try {
    const reference = await browser.newPage();
    const consumer = await browser.newPage({ viewport: { width: 1200, height: 900 } });
    const errors = [];
    consumer.on("pageerror", (error) => errors.push(error.message));
    await consumer.goto(new URL("index.html", here).href);
    for (const theme of THEMES) {
      await consumer.locator("#theme").selectOption(theme);
      await consumer.waitForTimeout(400); // let the --duration-hover background transitions settle
      const attributes = theme === "dark" ? {} : { "data-theme": theme };
      const expected = await reference.evaluate(
        ({ appCss, attributes }) => {
          document.head.innerHTML = `<style>${appCss}</style>`;
          const workspace = document.createElement("div");
          workspace.className = "workspace";
          for (const [name, value] of Object.entries(attributes))
            workspace.setAttribute(name, value);
          document.body.replaceChildren(workspace);
          const style = getComputedStyle(workspace);
          return { background: style.backgroundColor, color: style.color };
        },
        { appCss, attributes },
      );
      const actual = await consumer
        .locator("#workspace")
        .evaluate((element) => ({
          background: getComputedStyle(element).backgroundColor,
          color: getComputedStyle(element).color,
        }));
      assert.deepEqual(actual, expected, theme);
      if (existsSync(axePath)) {
        await consumer.addScriptTag({ path: axePath });
        const violations = await consumer.evaluate(async () =>
          (await globalThis.axe.run(document, { resultTypes: ["violations"] })).violations
            .filter(({ impact }) => impact === "serious" || impact === "critical")
            .map(
              ({ id, nodes }) => `${id}: ${nodes.map(({ target }) => target.join(" ")).join(", ")}`,
            ),
        );
        assert.deepEqual(violations, [], theme);
      }
    }
    await consumer.reload();
    await consumer.keyboard.press("Tab");
    assert.equal(await consumer.evaluate(() => document.activeElement.className), "skip-link");
    await consumer.keyboard.press("Tab");
    const outline = await consumer.evaluate(
      () => getComputedStyle(document.activeElement).outlineStyle,
    );
    assert.equal(outline, "solid");
    await consumer.locator("button.primary").press("Enter");
    assert.equal(await consumer.locator("#title").getAttribute("aria-invalid"), "true");
    assert.equal(await consumer.evaluate(() => document.activeElement.id), "title");
    await consumer.locator('[aria-pressed="false"]').press("Space");
    assert.equal(
      await consumer.locator('[role="group"] [aria-pressed="true"]').textContent(),
      "Compact",
    );
    await consumer.setViewportSize({ width: 390, height: 844 });
    assert.equal(
      await consumer.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
      true,
    );
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
});
