// The site that site.mjs writes, behind a server without an application fallback, as on acorn.ornl.gov.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "./support/test.mjs";

const pages = JSON.parse(
  await readFile(new URL("../../scripts/site-pages.json", import.meta.url), "utf8"),
);

test("The built site opens without an application fallback", async ({
  browser,
  site: { origin },
}) => {
  const failures = [];
  async function open(address) {
    const page = await browser.newPage();
    // The book loads badges and MathJax from other hosts; this check covers only the site's own files.
    await page.route(
      (url) => url.origin !== origin,
      (route) => route.abort(),
    );
    page.on("pageerror", (error) => failures.push(`${address}: ${error.message}`));
    page.on("response", (response) => {
      if (response.status() >= 400)
        failures.push(`${address}: ${response.status()} ${response.url()}`);
    });
    await page.goto(`${origin}${address}`);
    return page;
  }
  async function checkWorkspace(name) {
    const page = await open(`/${name}`);
    await page.locator("#boot").waitFor({ state: "hidden" });
    await page.locator(".workspace h1").first().waitFor();
    assert.equal(
      await page.getByRole("heading", { name: "Page not found", exact: true }).count(),
      0,
      `/${name} opens its page`,
    );
    await page.close();
  }
  async function checkForward(from, to) {
    const page = await open(from);
    await page.waitForURL(`${origin}${to}`);
    await page.locator("main h1").first().waitFor();
    await page.close();
  }
  await test.step("Open every workspace page", async () => {
    while (pages.length) await Promise.all(pages.splice(0, 4).map(checkWorkspace));
  });
  await test.step("Keep the address of a review through a reload", async () => {
    const review = await open("/review?code=%7B%7D#readability");
    await review.getByRole("tab", { name: "Readability", exact: true, selected: true }).waitFor();
    await review.waitForFunction(() => document.querySelector(".cm-content")?.textContent === "{}");
    assert.equal(
      new URL(review.url()).pathname,
      "/review",
      "The slash that the server adds is removed",
    );
    await review.reload();
    await review.getByRole("tab", { name: "Readability", exact: true, selected: true }).waitFor();
    await review.close();
  });
  await test.step("Open Home", async () => {
    const home = await open("/");
    await home.locator(".home-docs").waitFor();
    await home.close();
  });
  await test.step("Forward the old addresses of the book", async () => {
    await Promise.all([
      checkForward("/getting-started.html", "/docs/getting-started.html"),
      checkForward("/learn", "/docs/learn/"),
      checkForward("/packages/mcpb.html", "/docs/packages/mcpb.html"),
      checkForward(
        "/learn/oakley.html#use-claude-codex-github-copilot-or-opencode",
        "/docs/browser/oakley.html#use-claude-codex-github-copilot-or-opencode",
      ),
    ]);
  });
  await test.step("Keep the old address of the ontology", async () => {
    const ontology = await fetch(`${origin}/_assets/ontology/rads.owl`);
    assert.equal(ontology.status, 200, "The ontology keeps its old address");
    await ontology.arrayBuffer();
  });
  assert.deepEqual(failures, []);
});
