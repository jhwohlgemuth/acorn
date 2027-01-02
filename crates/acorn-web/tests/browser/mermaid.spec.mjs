// Draws Mermaid and Pikchr sources through acorn-export's assets/diagram.js, in plan details and on request, and checks that each
// image decodes. DIAGRAM_OUTPUT names a folder for the drawings that the deck samples in acorn-export use.
import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { test } from "./support/test.mjs";

const ORIGIN = "http://mermaid.test";
const assets = {
  "/diagram.js": new URL("../../../acorn-export/assets/diagram.js", import.meta.url),
  "/mermaid.js": new URL("../../assets/mermaid.js", import.meta.url),
  "/pikchr.js": new URL("../../assets/pikchr.js", import.meta.url),
  "/vendor/pikchr.js": new URL(
    "../../../acorn-export/assets/vendor/pikchr/pikchr.js",
    import.meta.url,
  ),
  "/vendor/pikchr.wasm": new URL(
    "../../../acorn-export/assets/vendor/pikchr/pikchr.wasm",
    import.meta.url,
  ),
  "/vendor/mermaid.min.js": new URL(
    "../../../acorn-export/assets/vendor/mermaid/mermaid.min.js",
    import.meta.url,
  ),
};
const sources = {
  plain: "flowchart LR\n  A[Draft] --> B[Review]",
  breaks: "flowchart LR\n  A[USER<br/>Submit] --> B[DEVELOPER<br>Review &amp; apply]",
  sequence: "sequenceDiagram\n  Author->>Reviewer: First line<br/>Second line",
  invalid: "flowchart LR\n  A[Draft --> B",
};
const workflows = Object.fromEntries(
  await Promise.all(
    [
      ["mermaid", "mmd"],
      ["pikchr", "pikchr"],
    ].map(async ([language, extension]) => {
      const file = new URL(
        `../../../../.agents/skills/diagrams/assets/workflow-map.${extension}`,
        import.meta.url,
      );
      return [language, (await readFile(file, "utf8")).replaceAll("\r\n", "\n")];
    }),
  ),
);
const escape = (text) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
const figures = Object.entries(sources).map(
  ([name, source]) => `<figure id="${name}" class="plan-detail-mermaid">
    <div class="plan-detail-mermaid-canvas" aria-label="Mermaid diagram ${name}"></div><p class="plan-detail-mermaid-error"></p>
    <details class="plan-detail-mermaid-source"><pre><code>${escape(source)}</code></pre></details></figure>`,
);
figures.push(`<figure id="process" class="plan-detail-pikchr">
    <div class="plan-detail-pikchr-canvas" aria-label="Pikchr diagram"></div><p class="plan-detail-pikchr-error"></p>
    <details class="plan-detail-pikchr-source"><pre><code>box "Plan"; arrow; box "Done"</code></pre></details></figure>`);
// diagram.js runs last here, as it may in the app, where scripts are added one by one.
const html = `<!doctype html><html lang="en"><body>${figures.join("")}<script src="/mermaid.js"></script><script src="/pikchr.js"></script><script src="/diagram.js" data-mermaid="/vendor" data-pikchr="/vendor"></script></body></html>`;

test("Mermaid and Pikchr sources become images", async ({ browser, browserName }) => {
  const page = await browser.newPage();
  await page.route(`${ORIGIN}/**`, async (route) => {
    const file = assets[new URL(route.request().url()).pathname];
    await route.fulfill(
      file
        ? {
            body: await readFile(file),
            contentType: file.pathname.endsWith(".wasm") ? "application/wasm" : "text/javascript",
          }
        : { body: html, contentType: "text/html" },
    );
  });
  await page.goto(ORIGIN);
  await page.waitForFunction(() =>
    [...document.querySelectorAll("figure")].every(({ dataset }) =>
      ["ready", "error"].includes(dataset.mermaidState ?? dataset.pikchrState),
    ),
  );
  await test.step("Draw the diagrams of a plan", async () => {
    for (const name of ["plain", "breaks", "sequence", "process"]) {
      const figure = page.locator(`#${name}`);
      assert.equal(
        (await figure.getAttribute("data-mermaid-state")) ??
          (await figure.getAttribute("data-pikchr-state")),
        "ready",
        `${browserName}: ${name} is drawn`,
      );
      const size = await figure.locator("img").evaluate(async (image) => {
        await image.decode().catch(() => {});
        return [image.naturalWidth, image.naturalHeight];
      });
      assert.ok(
        size.every((length) => length > 20),
        `${browserName}: ${name} loads as an image with its own size, not ${size}`,
      );
    }
  });
  await test.step("Report an invalid source and show it", async () => {
    const invalid = page.locator("#invalid");
    assert.equal(
      await invalid.getAttribute("data-mermaid-state"),
      "error",
      `${browserName}: an invalid source is reported`,
    );
    assert.equal(await invalid.locator("img").count(), 0);
    assert.equal(await invalid.locator("details").evaluate((node) => node.open), true);
  });
  await test.step("Draw the workflow maps on request", async () => {
    for (const [language, source] of Object.entries(workflows)) {
      const drawn = await page.evaluate(
        async ([language, source]) => {
          const { error, svg } = await window.acornDiagram.draw(language, source);
          const root = new DOMParser().parseFromString(svg ?? "", "image/svg+xml").documentElement;
          const image = new Image();
          image.src = `data:image/svg+xml;base64,${btoa(String.fromCharCode(...new TextEncoder().encode(svg ?? "")))}`;
          await image.decode().catch(() => {});
          return {
            error,
            size: [image.naturalWidth, image.naturalHeight],
            svg,
            root: root.localName,
            stated: [root.getAttribute("width"), root.getAttribute("height")],
          };
        },
        [language, source],
      );
      assert.equal(drawn.error, undefined, `${browserName}: the ${language} workflow map is drawn`);
      assert.equal(drawn.root, "svg", `${browserName}: the ${language} drawing is valid XML`);
      assert.ok(
        drawn.stated.every((length) => Number(length) > 20),
        `${browserName}: the ${language} drawing states its size, not ${drawn.stated}`,
      );
      assert.ok(
        drawn.size.every((length) => length > 20),
        `${browserName}: the ${language} drawing loads as a data URL, not ${drawn.size}`,
      );
      if (process.env.DIAGRAM_OUTPUT)
        await writeFile(`${process.env.DIAGRAM_OUTPUT}/${browserName}-${language}.svg`, drawn.svg);
    }
  });
});
