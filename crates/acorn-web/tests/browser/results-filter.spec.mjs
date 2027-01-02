// Severity filters of the results in Review: what they hide, how the chosen ones look, and that the layout stays in place.
// ACORN_REVIEW_CSS replaces the app's stylesheet with a file.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { repository } from "./support/inputs.mjs";
import { test } from "./support/test.mjs";

const selectedStyle = (node) => {
  const style = getComputedStyle(node);
  return {
    background: style.backgroundColor,
    border: style.borderColor,
    shadow: style.boxShadow,
    transform: style.transform,
  };
};

test.use({ missingStatus: 404 });
test("Severity filters hide findings and keep the layout in place", async ({
  app: { origin, prefix },
  browser,
}) => {
  test.setTimeout(120_000);
  const page = await browser.newPage({ reducedMotion: "reduce" });
  if (process.env.ACORN_REVIEW_CSS) {
    const body = await readFile(resolve(repository, process.env.ACORN_REVIEW_CSS), "utf8");
    await page.route(/\/app[^/]*\.css$/, (route) =>
      route.fulfill({ contentType: "text/css", body }),
    );
  }
  page.on("pageerror", (error) => console.error("Browser error:", error.message));
  page.on("response", (response) => {
    if (response.status() >= 400) console.error("HTTP error:", response.status(), response.url());
  });
  await page.goto(`${origin}${prefix}/`);
  await page.locator('nav a[title="Review"]').waitFor({ timeout: 10000 });
  for (const [tool, action, label] of [
    ["Metadata", "Validate", "Show diagnostics by severity"],
    ["FAIR assessment", "Assess FAIR", "Show FAIR findings by severity"],
  ]) {
    const filters = page.getByRole("group", { name: label });
    const all = filters.getByRole("button", { name: /^All/ });
    const sort = page
      .getByRole("group", { name: "Sort diagnostics" })
      .getByRole("button", { name: "Severity", exact: true });
    const diagnostics = page.locator(".diagnostics .diagnostic");
    const summary = page.locator(".results .result-summary").first();
    await test.step(`${tool}: Show the filters below the search field`, async () => {
      await page.locator('nav a[title="Review"]').click();
      await page
        .getByRole("tablist", { name: "Review type" })
        .getByRole("tab", { name: tool, exact: true })
        .click();
      await page.getByRole("button", { name: "Use example", exact: true }).click();
      await page.getByRole("button", { name: action, exact: true }).click();
      const settings = page.locator(".results .result-settings").first();
      assert.equal(await settings.getAttribute("open"), null, `${tool}: Settings start collapsed`);
      await settings.locator("summary").click();
      await filters.waitFor();
      const positions = await filters.evaluate((node) => ({
        showTop: node.getBoundingClientRect().top,
        searchBottom: node.parentElement.querySelector(".search-control").getBoundingClientRect()
          .bottom,
      }));
      assert.ok(
        positions.showTop >= positions.searchBottom,
        `${tool}: Show controls start below the search field`,
      );
    });
    await test.step(`${tool}: Match the filter and sort controls`, async () => {
      const layout = await filters.evaluate((node) => {
        const sort = node.closest(".result-controls").nextElementSibling;
        const filterButton = node.querySelector("button");
        const sortButton = sort.querySelector("button");
        return {
          filterFont: getComputedStyle(node.querySelector(".muted")).fontSize,
          sortFont: getComputedStyle(sort.querySelector(".muted")).fontSize,
          filterHeight: filterButton.getBoundingClientRect().height,
          sortHeight: sortButton.getBoundingClientRect().height,
          gap:
            sort.getBoundingClientRect().top -
            node.closest(".result-controls").getBoundingClientRect().bottom,
        };
      });
      assert.equal(layout.filterFont, layout.sortFont, `${tool}: Filter and Sort labels match`);
      assert.equal(
        layout.filterHeight,
        layout.sortHeight,
        `${tool}: Filter and Sort buttons match`,
      );
      assert.ok(layout.gap <= 16, `${tool}: Filter and Sort rows stay close (${layout.gap}px)`);
    });
    const { initial, summaryBox } =
      await test.step(`${tool}: Reserve the space of the hidden result count`, async () => {
        const initial = await diagnostics.count();
        assert.ok(initial > 1, `${tool}: expected multiple findings`);
        const summaryBox = await summary.evaluate((element) => ({
          gap:
            element.getBoundingClientRect().top -
            element.previousElementSibling.getBoundingClientRect().bottom,
          height: element.getBoundingClientRect().height,
        }));
        assert.ok(summaryBox.height > 0, `${tool}: result count reserves space before filtering`);
        assert.equal(
          await summary.evaluate((element) => getComputedStyle(element).visibility),
          "hidden",
        );
        return { initial, summaryBox };
      });
    await test.step(`${tool}: Mark the chosen filter, sort and review type`, async () => {
      assert.equal(await all.getAttribute("aria-pressed"), "true");
      const appearance = await all.evaluate(selectedStyle);
      assert.equal(
        appearance.border,
        "rgb(23, 109, 57)",
        `${tool}: selected toggle has a green border`,
      );
      assert.match(appearance.shadow, /inset/);
      assert.equal(appearance.transform, "matrix(1, 0, 0, 1, 2, 2)");
      await sort.click();
      assert.equal(
        await sort.evaluate((button) => getComputedStyle(button).borderColor),
        await all.evaluate((button) => getComputedStyle(button).borderColor),
        `${tool}: selected Sort and Filter have the same border`,
      );
      assert.equal(
        await sort.evaluate((button) => getComputedStyle(button).borderWidth),
        "1px",
        `${tool}: selected Sort has a single border`,
      );
      assert.equal(
        await sort.evaluate((button) => getComputedStyle(button).outlineStyle),
        "none",
        `${tool}: selected Sort has no persistent outline`,
      );
      assert.match((await sort.evaluate(selectedStyle)).shadow, /inset/);
      const review = page
        .getByRole("tablist", { name: "Review type" })
        .getByRole("tab", { selected: true });
      assert.match((await review.evaluate(selectedStyle)).shadow, /inset/);
    });
    await test.step(`${tool}: Combine the search options`, async () => {
      const options = page.getByRole("group", { name: /options$/ }).first();
      assert.deepEqual(
        await options
          .locator(".search-option")
          .evaluateAll((buttons) =>
            buttons.map((button) => [button.getAttribute("aria-label"), button.textContent]),
          ),
        [
          ["Match case", "Aa"],
          ["Regular expression", ".*"],
          ["Whole word", "ab"],
        ],
        `${tool}: search toggles match the code editor Find field`,
      );
      const regex = options.getByRole("button", { name: "Regular expression" });
      const caseSensitive = options.getByRole("button", { name: "Match case" });
      const inlinePosition = await caseSensitive.evaluate(
        (button) => button.getBoundingClientRect().left,
      );
      const unselectedBorder = await regex.evaluate(
        (button) => getComputedStyle(button).borderColor,
      );
      await regex.click();
      assert.equal(await regex.getAttribute("aria-pressed"), "true");
      assert.notEqual(
        await regex.evaluate((button) => getComputedStyle(button).borderColor),
        unselectedBorder,
        `${tool}: a pressed toggle shows its border`,
      );
      assert.equal(await regex.evaluate((button) => getComputedStyle(button).boxShadow), "none");
      assert.equal(
        await caseSensitive.evaluate((button) => button.getBoundingClientRect().left),
        inlinePosition,
        "Inline search controls stay in place when selected",
      );
      await caseSensitive.click();
      assert.equal(
        await regex.getAttribute("aria-pressed"),
        "true",
        "Match case and regular expression combine",
      );
      assert.equal(await caseSensitive.getAttribute("aria-pressed"), "true");
      await caseSensitive.click();
      await regex.click();
    });
    await test.step(`${tool}: Keep the marks in the dark theme`, async () => {
      await page.locator("#theme-toggle").click();
      const darkAppearance = await all.evaluate(selectedStyle);
      assert.equal(
        darkAppearance.border,
        "rgb(152, 195, 121)",
        `${tool}: dark theme keeps a green selected border`,
      );
      assert.equal(
        await sort.evaluate((button) => getComputedStyle(button).borderColor),
        darkAppearance.border,
      );
      await page.locator("#theme-toggle").click();
    });
    await test.step(`${tool}: Hide and restore findings by severity`, async () => {
      await all.click();
      assert.equal(await diagnostics.count(), 0, `${tool}: All hides findings`);
      assert.equal(
        await summary.evaluate((element) => getComputedStyle(element).visibility),
        "visible",
      );
      const filteredSummaryBox = await summary.evaluate((element) => ({
        gap:
          element.getBoundingClientRect().top -
          element.previousElementSibling.getBoundingClientRect().bottom,
        height: element.getBoundingClientRect().height,
      }));
      assert.equal(
        filteredSummaryBox.gap,
        summaryBox.gap,
        `${tool}: filtering keeps the gap below Settings`,
      );
      assert.equal(
        filteredSummaryBox.height,
        summaryBox.height,
        `${tool}: filtering keeps the count row height`,
      );
      await all.click();
      assert.equal(await diagnostics.count(), initial, `${tool}: All restores findings`);
      assert.equal(
        await summary.evaluate((element) => getComputedStyle(element).visibility),
        "hidden",
      );
      await all.click();
      for (const button of (await filters.getByRole("button").all()).slice(1)) await button.click();
      assert.equal(
        await all.getAttribute("aria-pressed"),
        "true",
        `${tool}: reselecting every available severity restores All`,
      );
      assert.equal(await diagnostics.count(), initial);
      const error = filters.getByRole("button", { name: /^Error/ });
      if (await error.count()) {
        await error.click();
        assert.equal(
          await page.locator('.diagnostics .diagnostic[data-tone="danger"]').count(),
          0,
          `${tool}: Error filter hides errors`,
        );
        await error.click();
        assert.equal(await diagnostics.count(), initial, `${tool}: Error filter restores errors`);
      }
    });
    await page.getByRole("button", { name: "Clear", exact: true }).click();
  }
});
