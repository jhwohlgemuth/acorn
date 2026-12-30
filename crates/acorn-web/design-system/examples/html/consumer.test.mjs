// Clean-room checks for the static HTML consumer: package-only inputs, keyboard, axe and theme parity.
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
const { themes } = JSON.parse(await readFile(new URL("themes/themes.json", pkg), "utf8"));
const ALLOWED = ["tokens/", "themes/", "assets/", "examples/html/"];

/** Resolve once a frame has started the CSS transitions of the last change and all of them have ended. */
async function settled(page) {
  await page.evaluate(async () => {
    await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
    const transitions = document
      .getAnimations()
      .filter((animation) => animation instanceof CSSTransition);
    await Promise.allSettled(transitions.map(({ finished }) => finished));
  });
}

/** Serious and critical axe findings; empty when the Storybook dependencies that provide axe are not installed. */
async function violations(page) {
  if (!existsSync(axePath)) return [];
  await page.addScriptTag({ path: axePath });
  return page.evaluate(async () =>
    (await globalThis.axe.run(document, { resultTypes: ["violations"] })).violations
      .filter(({ impact }) => impact === "serious" || impact === "critical")
      .map(({ id, nodes }) => `${id}: ${nodes.map(({ target }) => target.join(" ")).join(", ")}`),
  );
}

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
      await settled(consumer);
      const { colorScheme } = themes.find(({ id }) => id === theme);
      const attributes =
        theme === "dark" ? {} : { "data-theme": theme, "data-color-scheme": colorScheme };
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
      const actual = await consumer.locator("#workspace").evaluate((element) => ({
        background: getComputedStyle(element).backgroundColor,
        color: getComputedStyle(element).color,
      }));
      assert.deepEqual(actual, expected, theme);
      assert.deepEqual(await violations(consumer), [], theme);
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
    const density = consumer.getByRole("group", { name: "Density" });
    await density.getByRole("button", { name: "Compact" }).press("Space");
    assert.equal(await density.locator('[aria-pressed="true"]').textContent(), "Compact");

    const portfolio = consumer.getByRole("region", { name: "Portfolio" });
    await portfolio.getByRole("button", { name: "List" }).click();
    assert.equal(
      await consumer.locator("#portfolio-results").getAttribute("data-layout"),
      "list",
      "the layout toggle changes the results",
    );
    await portfolio.getByRole("searchbox").fill("river");
    assert.equal(await portfolio.getByRole("status").textContent(), "1 activity");
    assert.equal(await portfolio.getByRole("listitem").count(), 1);
    await portfolio.getByRole("searchbox").fill("zzz");
    assert.equal(await portfolio.getByRole("status").textContent(), "No activities match.");
    await portfolio.getByRole("searchbox").fill("");

    const opener = consumer.getByRole("table").getByRole("button", { name: "Forest survey" });
    await opener.press("Enter");
    const drawer = consumer.getByRole("dialog", { name: "Forest survey" });
    const focused = () => consumer.evaluate(() => document.activeElement.textContent.trim());
    assert.equal(await focused(), "Close", "focus moves into the drawer");
    assert.equal(await consumer.locator("#main").evaluate((element) => element.inert), true);
    assert.deepEqual(await violations(consumer), [], "open drawer");
    await consumer.keyboard.press("Tab");
    assert.equal(await focused(), "Summary");
    await consumer.keyboard.press("ArrowRight");
    assert.equal(await focused(), "People", "arrow keys move between tabs");
    assert.match(await drawer.getByRole("tabpanel").textContent(), /Ada Example/);
    await consumer.keyboard.press("Tab");
    await consumer.keyboard.press("Tab");
    assert.equal(await focused(), "Close", "Tab cycles inside the drawer");
    await consumer.keyboard.press("Escape");
    assert.equal(await drawer.count(), 0);
    assert.equal(await focused(), "Forest survey", "focus returns to the opener");
    assert.equal(await consumer.locator("#main").evaluate((element) => element.inert), false);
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
