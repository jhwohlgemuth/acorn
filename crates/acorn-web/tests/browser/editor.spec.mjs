// The code editor on a page of its own: editing, search, folding, issues, fixes, large documents, both themes and touch.
// Needs the built editor in assets/generated/editor, which `make web-prepare` writes.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { repository } from "./support/inputs.mjs";
import { pageResponder } from "./support/server.mjs";
import { test } from "./support/test.mjs";

const assets = resolve(repository, "crates/acorn-web/assets");
/** A button of the toolbar, as Review renders it. */
const button = (name, label, shortcut, action, text) =>
  `<button type="button" class="${name}" aria-label="${label}"${shortcut && ` aria-keyshortcuts="${shortcut}"`} onclick="acornEditors.${action}">${text}</button>`;
/** The row that steps through issues or fixes. */
const navigation = (kind, label, decision = "") =>
  [
    `<div class="editor-annotation-nav editor-${kind}-nav" data-kind="${kind}" role="group" aria-label="${label} navigation" hidden>`,
    button(
      "copy-code",
      `Previous ${kind}`,
      "ArrowLeft",
      `navigateAnnotation('content', '${kind}', -1)`,
      "prev",
    ),
    '<span class="editor-annotation-position" aria-live="polite">0 of 0</span>',
    button(
      "copy-code",
      `Next ${kind}`,
      "ArrowRight",
      `navigateAnnotation('content', '${kind}', 1)`,
      "next",
    ),
    `<span class="editor-annotation-message"></span>${decision}</div>`,
  ].join("");
const html = [
  '<div class="workspace" data-theme="dark"><div class="code-editor" data-language="json" style="--editor-height:170px"><div class="editor-toolbar">',
  `<button onclick="acornEditors.fold('content')">Fold all</button><button onclick="acornEditors.expand('content')">Expand all</button>`,
  navigation("issue", "Issue"),
  navigation(
    "fix",
    "Fix",
    [
      '<span class="editor-fix-decision" role="group" aria-label="Decision about this fix" hidden>',
      button(
        "copy-code editor-fix-accept",
        "Accept fix",
        "",
        "decideFix('content', true)",
        "Accept",
      ),
      button(
        "copy-code editor-fix-decline",
        "Decline fix",
        "",
        "decideFix('content', false)",
        "Decline",
      ),
      "</span>",
    ].join(""),
  ),
  `<button class="copy-code editor-fullscreen-toggle" aria-label="Full screen" onclick="acornEditors.toggleFullscreen('content')">`,
  '<span class="enter-fullscreen-label">Full screen</span><span class="exit-fullscreen-label">Exit full screen</span></button></div>',
  '<div class="editor-surface"></div><textarea id="content" aria-label="Content" rows="7"></textarea></div></div>',
].join("");

test("The code editor edits, searches, folds and explains issues and fixes", async ({
  browser,
  startServer,
}) => {
  test.setTimeout(120_000);
  const origin = await startServer(pageResponder(html, { "/assets/": assets }));
  const page = await browser.newPage({ permissions: ["clipboard-read", "clipboard-write"] });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  const original =
    '{\n  "project": {\n    "title": "ACORN 🌳",\n    "team": [\n      "one",\n      "two"\n    ]\n  },\n  "status": "active"\n}';
  const editor = page.locator("#content-editor");
  const tooltip = page.locator(".cm-diagnostic-tooltip");
  const issueNav = page.getByRole("group", { name: "Issue navigation" });
  const fixNav = page.getByRole("group", { name: "Fix navigation" });
  const accept = fixNav.locator(".editor-fix-accept");
  const applied = original.replace("ACORN", "Acorn").replace("active", "final");
  const mark = (marks, id = "content") =>
    page.evaluate(
      ([id, marks]) =>
        window.acornEditors.setDiagnostics(id, marks, document.getElementById(id).value),
      [id, marks],
    );
  const decisions = () => page.evaluate(() => window.decisions.splice(0));
  const put = (value) =>
    page.evaluate((value) => {
      document.getElementById("content").value = value;
      window.acornEditors.sync("content", value, "json");
    }, value);
  async function resizeEditor(delta) {
    const surface = page.locator(".editor-surface").first();
    const before = await surface.boundingBox();
    const grip = await page.locator(".editor-resize-handle").first().boundingBox();
    const x = grip.x + grip.width / 2;
    const y = grip.y + grip.height / 2;
    await page.mouse.move(x, y);
    await page.mouse.down();
    await page.mouse.move(x, y + delta, { steps: 8 });
    await page.mouse.up();
    const after = await surface.boundingBox();
    assert.ok(
      Math.abs(after.height - before.height - delta) < 5,
      "dragging the resize handle changes editor height",
    );
    return after.height;
  }
  async function replace(value, language = "json", fold = false) {
    await page.evaluate(
      ({ value, language, fold }) => {
        const input = document.getElementById("content");
        input.value = value;
        input.closest(".code-editor").dataset.language = language;
        window.acornEditors.sync("content", value, language);
        if (fold) window.acornEditors.fold("content");
      },
      { value, language, fold },
    );
  }
  await test.step("Edit before the editor loads", async () => {
    await page.goto(origin);
    await page.addStyleTag({ content: await readFile(join(assets, "app.css"), "utf8") });
    await page.addStyleTag({ content: "::-webkit-scrollbar{width:16px;height:16px}" });
    assert.ok(
      await page.locator("#content").isVisible(),
      "native editing works before the bundle loads",
    );
    await page.locator("#content").fill(original);
  });
  await test.step("Select a position asked for before the editor loaded", async () => {
    await page.evaluate(() => {
      window.acornPendingEditorReveal = { id: "content", line: 3, character: 15 };
    });
    await page.addScriptTag({ url: `${origin}/assets/generated/editor/editor.js` });
    await editor.waitFor();
    assert.equal(
      await page.evaluate(() => window.getSelection().toString()),
      "A",
      "pending source positions select once the editor mounts",
    );
    assert.equal(await page.locator("#content").isVisible(), false);
  });
  await test.step("Find and replace", async () => {
    await editor.press("ControlOrMeta+f");
    const searchPanel = page.locator(".cm-search");
    await searchPanel.getByRole("textbox", { name: "Find" }).fill("ACORN");
    assert.ok(
      (await page.locator(".cm-searchMatch").count()) > 0,
      "editor search finds source text",
    );
    assert.ok(
      await searchPanel.getByRole("textbox", { name: "Replace" }).isVisible(),
      "editable editors offer replacement",
    );
    await searchPanel.getByRole("textbox", { name: "Replace" }).fill("ACORN edited");
    await searchPanel.getByRole("button", { name: "replace", exact: true }).click();
    await searchPanel.getByRole("button", { name: "replace", exact: true }).click();
    assert.ok(
      (await page.locator("#content").inputValue()).includes("ACORN edited"),
      "replacement updates the source input",
    );
    await searchPanel.getByRole("textbox", { name: "Find" }).press("Escape");
    await searchPanel.waitFor({ state: "detached" });
    await editor.press("ControlOrMeta+z");
    assert.equal(
      await page.locator("#content").inputValue(),
      original,
      "replacement remains undoable",
    );
  });
  await test.step("Change the font size within its limits", async () => {
    const fontSize = () =>
      page.locator(".code-editor").evaluate((node) => getComputedStyle(node).fontSize);
    await page.evaluate(() => window.acornEditors.changeFontSize("content", 1));
    assert.equal(await fontSize(), "15px", "increasing the font size steps the editor up");
    await page.evaluate(() => {
      for (let step = 0; step < 10; step++) window.acornEditors.changeFontSize("content", 1);
    });
    assert.equal(await fontSize(), "25px", "font size stops at its largest step");
    await page.evaluate(() => {
      for (let step = 0; step < 10; step++) window.acornEditors.changeFontSize("content", -1);
    });
    assert.equal(await fontSize(), "9px", "font size stops at its smallest step");
    await page.evaluate(() => window.acornEditors.changeFontSize("content", 0));
    assert.equal(await fontSize(), "13px", "reset restores the readable default");
  });
  const resizedHeight = await test.step("Resize with the pointer and the keyboard", async () => {
    await resizeEditor(120);
    const resizedHeight = await resizeEditor(-60);
    await page.getByRole("separator").press("ArrowDown");
    assert.equal((await page.locator(".editor-surface").boundingBox()).height, resizedHeight + 24);
    await page.getByRole("separator").press("ArrowUp");
    return resizedHeight;
  });
  await test.step("Fill the viewport in full screen", async () => {
    await page.getByRole("button", { name: "Full screen", exact: true }).click();
    const fullScreen = page.locator(".code-editor");
    assert.equal(await fullScreen.evaluate((node) => getComputedStyle(node).position), "fixed");
    assert.equal(
      await page.locator(".editor-fullscreen-toggle").getAttribute("aria-pressed"),
      null,
      "Full screen is an action button",
    );
    assert.ok(
      (await page.locator(".editor-surface").boundingBox()).height >
        page.viewportSize().height - 100,
      "editor fills the viewport after resizing",
    );
    assert.equal(
      await page.locator("body").evaluate((node) => getComputedStyle(node).overflow),
      "hidden",
    );
    await page.keyboard.press("Escape");
    assert.equal(
      await fullScreen.evaluate((node) => node.classList.contains("is-fullscreen")),
      false,
      "Escape exits full screen",
    );
    assert.equal(
      await page.locator(".editor-fullscreen-toggle").getAttribute("aria-pressed"),
      null,
    );
    assert.equal(
      (await page.locator(".editor-surface").boundingBox()).height,
      resizedHeight,
      "exiting restores the resized editor height",
    );
    await page.getByRole("button", { name: "Full screen", exact: true }).click();
    await page.getByRole("button", { name: "Exit full screen", exact: true }).click();
    assert.equal(
      await fullScreen.evaluate((node) => node.classList.contains("is-fullscreen")),
      false,
      "the toolbar control exits full screen",
    );
  });
  await test.step("Edit around a fold, undo and redo", async () => {
    await page.evaluate(() => {
      window.changes = [];
      document.getElementById("content").addEventListener("input", (event) => {
        window.changes.push(event.target.value);
        window.acornEditors.sync(
          "content",
          null,
          event.target.closest(".code-editor").dataset.language,
        );
      });
    });
    await page.locator('.cm-foldGutter [title="Fold line"]').nth(1).click();
    assert.equal(await page.locator(".cm-foldPlaceholder").count(), 1);
    assert.equal(await page.locator("#content").inputValue(), original);
    assert.equal(await page.evaluate(() => changes.length), 0, "folding never changes input");
    await editor.press("ControlOrMeta+Home");
    await page.keyboard.insertText(" ");
    await page.waitForFunction(() => document.getElementById("content").value.startsWith(" {"));
    assert.equal(
      await page.locator(".cm-foldPlaceholder").count(),
      1,
      "editing outside a fold keeps it folded",
    );
    await editor.press("ControlOrMeta+z");
    assert.equal(
      await page.locator("#content").inputValue(),
      original,
      "undo restores source text",
    );
    assert.equal(
      (await page.locator(".editor-surface").first().boundingBox()).height,
      resizedHeight,
      "editing and folding preserve the chosen height",
    );
    await editor.press(process.platform === "darwin" ? "Meta+Shift+z" : "Control+y");
    assert.equal(
      await page.locator("#content").inputValue(),
      " " + original,
      "redo restores the edit",
    );
    await editor.press("ControlOrMeta+z");
  });
  await test.step("Copy and cut the whole source of folded text", async () => {
    await editor.press("ControlOrMeta+a");
    await editor.press("ControlOrMeta+c");
    assert.equal(
      await page.evaluate(() => navigator.clipboard.readText()),
      original,
      "copy includes folded content, without gutter numbers",
    );
    await editor.press("ControlOrMeta+x");
    await page.waitForFunction(() => document.getElementById("content").value === "");
    await editor.press("ControlOrMeta+v");
    await page.waitForFunction(
      (text) => document.getElementById("content").value === text,
      original,
    );
  });
  await test.step("Open folds one level at a time", async () => {
    await page.getByRole("button", { name: "Fold all", exact: true }).click();
    await page.getByRole("button", { name: "Fold all", exact: true }).click();
    assert.ok((await page.locator(".cm-foldPlaceholder").count()) > 0);
    async function checkNestedFolds() {
      await page.locator(".cm-foldPlaceholder").first().click();
      assert.equal(
        await page.locator(".cm-foldPlaceholder").count(),
        1,
        "opening the root leaves the project folded",
      );
      assert.equal(await editor.textContent().then((text) => text.includes("title")), false);
      await page.locator(".cm-foldPlaceholder").first().click();
      assert.equal(
        await page.locator(".cm-foldPlaceholder").count(),
        1,
        "opening the project leaves its team array folded",
      );
      assert.equal(await editor.textContent().then((text) => text.includes("one")), false);
      assert.equal(
        await page.locator("#content").inputValue(),
        original,
        "nested folding preserves the complete source",
      );
    }
    await checkNestedFolds();
    await editor.press("Control+Alt+]");
    assert.equal(await page.locator(".cm-foldPlaceholder").count(), 0);
    await editor.press("Control+Alt+[");
    assert.ok((await page.locator(".cm-foldPlaceholder").count()) > 0);
    await checkNestedFolds();
    await page.getByRole("button", { name: "Expand all", exact: true }).click();
    assert.equal(await page.locator(".cm-foldPlaceholder").count(), 0);
  });
  await test.step("Reveal a position in folded text", async () => {
    await page.getByRole("button", { name: "Fold all", exact: true }).click();
    await page.evaluate(() => window.acornEditors.reveal("content", 3, 15));
    assert.equal(
      await page.evaluate(() => window.getSelection().toString()),
      "A",
      "source positions select the matching character",
    );
    assert.equal(
      await page.locator(".cm-foldPlaceholder").count(),
      0,
      "source positions reveal folded content",
    );
  });
  await test.step("Explain an issue in a popup in both themes and in full screen", async () => {
    await page.evaluate(
      (source) =>
        window.acornEditors.setDiagnostics(
          "content",
          [
            {
              line: 3,
              character: 14,
              endLine: 3,
              endCharacter: 23,
              severity: "error",
              message: "Title check",
            },
            {
              line: 3,
              character: 14,
              endLine: 3,
              endCharacter: 23,
              severity: "warning",
              message: "Second check",
            },
            {
              line: 3,
              character: 14,
              endLine: 3,
              endCharacter: 23,
              severity: "info",
              message: "Supported evidence",
            },
          ],
          source,
        ),
      original,
    );
    assert.equal(
      await page.locator(".cm-diagnostic").first().getAttribute("title"),
      null,
      "native hover titles are replaced",
    );
    await page.locator(".cm-diagnostic").first().hover();
    await tooltip.waitFor();
    assert.equal(await tooltip.locator(".cm-diagnostic-tooltip-badge").innerText(), "ERROR");
    assert.deepEqual(
      await tooltip.locator("p").allTextContents(),
      ["Title check", "Second check"],
      "custom tooltip groups issues and excludes positive evidence",
    );
    assert.match(
      await tooltip.evaluate((node) => getComputedStyle(node).borderLeftColor),
      /235, 133, 140/,
      "tooltip uses the error accent",
    );
    assert.equal(
      await page.locator(".cm-lineNumbers .cm-diagnostic-line").count(),
      1,
      "error line receives a gutter marker",
    );
    assert.match(
      await page
        .locator(".cm-lineNumbers .cm-diagnostic-line")
        .first()
        .evaluate((node) => getComputedStyle(node).boxShadow),
      /235, 133, 140/,
      "gutter marker is red",
    );
    assert.equal(
      await page
        .locator(".cm-lineNumbers .cm-diagnostic-line")
        .first()
        .evaluate((node) => getComputedStyle(node).color),
      "rgb(235, 133, 140)",
      "issue line number is red in dark mode",
    );
    await page.locator(".workspace").evaluate((node) => {
      node.dataset.theme = "light";
    });
    assert.equal(
      await page
        .locator(".cm-lineNumbers .cm-diagnostic-line")
        .first()
        .evaluate((node) => getComputedStyle(node).color),
      "rgb(155, 51, 45)",
      "issue line number is red in light mode",
    );
    assert.equal(
      await tooltip.evaluate((node) => getComputedStyle(node).borderLeftColor),
      "rgb(161, 38, 34)",
      "tooltip uses the light theme error accent",
    );
    await page.locator(".workspace").evaluate((node) => {
      node.dataset.theme = "dark";
    });
    await page.getByRole("button", { name: "Full screen", exact: true }).click();
    assert.equal(
      (await page.locator(".cm-diagnostic").count()) > 0,
      true,
      "full screen retains check underlines",
    );
    assert.equal(
      await page.locator(".cm-lineNumbers .cm-diagnostic-line").count(),
      1,
      "full screen retains issue gutter markers",
    );
    await page.locator(".cm-diagnostic").first().hover();
    await tooltip.waitFor();
    assert.equal(
      await tooltip.locator(".cm-diagnostic-tooltip-badge").innerText(),
      "ERROR",
      "full screen retains check tooltips",
    );
    await page.getByRole("button", { name: "Exit full screen", exact: true }).click();
  });
  await test.step("Step through issues", async () => {
    await page.evaluate(
      (source) =>
        window.acornEditors.setDiagnostics(
          "content",
          [
            {
              line: 9,
              character: 13,
              endLine: 9,
              endCharacter: 21,
              severity: "warning",
              message: "Status check",
            },
            {
              line: 3,
              character: 14,
              endLine: 3,
              endCharacter: 23,
              severity: "error",
              message: "Title check",
            },
            {
              line: 3,
              character: 14,
              endLine: 3,
              endCharacter: 23,
              severity: "warning",
              message: "Same value check",
            },
            { line: 5, character: 7, severity: "info", message: "Informational check" },
            { severity: "error", message: "Document check" },
          ],
          source,
        ),
      original,
    );
    assert.equal(await issueNav.isVisible(), true, "source issues reveal navigation controls");
    assert.deepEqual(
      await issueNav.locator("button").allTextContents(),
      ["prev", "next"],
      "issue controls use text labels",
    );
    assert.equal(
      await issueNav.evaluate((node) =>
        node.nextElementSibling?.classList.contains("editor-fix-nav"),
      ),
      true,
      "issue controls precede fix controls",
    );
    assert.equal(
      await issueNav.locator(".editor-annotation-position").innerText(),
      "1 of 2",
      "same-value checks share one stop, and the first is shown",
    );
    assert.equal(
      await issueNav.locator(".editor-annotation-message").innerText(),
      "Error, line 3: Title check; Same value check",
      "the first issue is described before anyone goes to it",
    );
    assert.equal(
      await page.getByRole("group", { name: "Fix navigation" }).isVisible(),
      false,
      "issues alone show no fix navigation",
    );
    await page.getByRole("button", { name: "Previous issue" }).click();
    assert.equal(
      await page.evaluate(() => window.getSelection().toString()),
      '"active"',
      "previous starts at the last source issue",
    );
    assert.equal(await issueNav.locator(".editor-annotation-position").innerText(), "2 of 2");
    assert.equal(
      await issueNav.locator(".editor-annotation-message").innerText(),
      "Warning, line 9: Status check",
      "issue navigation exposes the message without hovering",
    );
    assert.equal(
      await issueNav.locator(".editor-annotation-message").getAttribute("data-severity"),
      "warning",
      "warning messages retain their severity",
    );
    assert.equal(
      await page.locator(".cm-diagnostic-line-warning").count(),
      1,
      "warning lines have their own marker",
    );
    assert.equal(
      await page.evaluate(() => document.activeElement?.getAttribute("aria-label")),
      "Previous issue",
      "clicking keeps issue controls focused",
    );
    await page.keyboard.press("ArrowRight");
    assert.equal(
      await page.evaluate(() => window.getSelection().toString()),
      '"ACORN 🌳"',
      "right arrow wraps to the first source issue",
    );
    assert.equal(await issueNav.locator(".editor-annotation-position").innerText(), "1 of 2");
    await page.keyboard.press("ArrowRight");
    assert.equal(await issueNav.locator(".editor-annotation-position").innerText(), "2 of 2");
    await page.keyboard.press("ArrowLeft");
    assert.equal(await issueNav.locator(".editor-annotation-position").innerText(), "1 of 2");
    await page.getByRole("button", { name: "Next issue" }).click();
    assert.equal(await issueNav.locator(".editor-annotation-position").innerText(), "2 of 2");
    await page.evaluate(() => window.acornEditors.reveal("content", 3, 14, 3, 23));
    assert.equal(
      await page.evaluate(() => window.getSelection().toString()),
      '"ACORN 🌳"',
      "source ranges select the entire value",
    );
    assert.equal(
      await issueNav.locator(".editor-annotation-position").innerText(),
      "1 of 2",
      "location links update navigation position",
    );
  });
  await test.step("Mark an issue of several lines and one without a range", async () => {
    await page.evaluate(
      (source) =>
        window.acornEditors.setDiagnostics(
          "content",
          [
            {
              line: 2,
              character: 14,
              endLine: 8,
              endCharacter: 4,
              severity: "error",
              message: "Project check",
            },
          ],
          source,
        ),
      original,
    );
    assert.equal(
      await page.locator(".cm-lineNumbers .cm-diagnostic-line").count(),
      7,
      "multiline values mark every affected line",
    );
    await page.evaluate(() => window.acornEditors.reveal("content", 2, 14, 8, 4));
    assert.match(
      await page.evaluate(() => window.getSelection().toString()),
      /^\{[\s\S]*"team"[\s\S]*\}$/,
      "multiline values select their full source range",
    );
  });
  await test.step("Show fixes in a bar like the one for issues", async () => {
    await page.evaluate(
      (source) =>
        window.acornEditors.setDiagnostics(
          "content",
          [{ line: 1, character: 1, severity: "error", message: "Syntax check" }],
          source,
        ),
      original,
    );
    assert.equal(
      await page.locator(".cm-lineNumbers .cm-diagnostic-line").count(),
      1,
      "syntax issues mark a line without an underline range",
    );
    assert.equal(await page.locator(".cm-diagnostic").count(), 0);
    assert.equal(
      await issueNav.locator(".editor-annotation-position").innerText(),
      "1 of 1",
      "line-only syntax issues are navigable",
    );
    await page.getByRole("button", { name: "Next issue" }).click();
    assert.equal(await issueNav.locator(".editor-annotation-position").innerText(), "1 of 1");
    assert.equal(
      await issueNav.locator(".editor-annotation-message").innerText(),
      "Error, line 1: Syntax check",
      "line-only issues expose their message",
    );
    await page.evaluate(
      (source) =>
        window.acornEditors.setDiagnostics(
          "content",
          [
            {
              line: 3,
              character: 14,
              endLine: 3,
              endCharacter: 23,
              severity: "error",
              message: "Title check",
            },
            {
              line: 3,
              character: 15,
              endLine: 3,
              endCharacter: 20,
              severity: "proposed",
              message: "Replace with “Acorn”: Official name",
            },
            {
              line: 9,
              character: 13,
              endLine: 9,
              endCharacter: 21,
              severity: "changed",
              message: "Replaced “draft”",
            },
          ],
          source,
        ),
      original,
    );
    const look = (nav) =>
      nav.evaluate((node) => {
        const style = (element, names) => names.map((name) => getComputedStyle(element)[name]);
        const box = node.getBoundingClientRect();
        const toolbar = node.closest(".editor-toolbar");
        const { paddingLeft, paddingRight } = getComputedStyle(toolbar);
        return {
          bar: style(node, [
            "display",
            "padding",
            "borderTopWidth",
            "borderRadius",
            "backgroundColor",
          ]),
          button: style(node.querySelector("button"), [
            "display",
            "minWidth",
            "minHeight",
            "font",
            "order",
          ]),
          fills:
            Math.abs(
              box.width -
                (toolbar.clientWidth - parseFloat(paddingLeft) - parseFloat(paddingRight)),
            ) < 1,
          message: style(node.querySelector(".editor-annotation-message"), [
            "color",
            "font",
            "position",
            "textOverflow",
          ]),
          position: style(node.querySelector(".editor-annotation-position"), [
            "font",
            "backgroundColor",
            "borderRadius",
          ]),
        };
      });
    const inPage = [await look(issueNav), await look(fixNav)];
    assert.ok(
      inPage.every(({ fills }) => fills),
      "each navigation bar takes its own row",
    );
    assert.deepEqual(
      [inPage[1].button, inPage[1].position],
      [inPage[0].button, inPage[0].position],
      "fix navigation looks like issue navigation",
    );
    await page.getByRole("button", { name: "Full screen", exact: true }).click();
    assert.deepEqual(
      [await look(issueNav), await look(fixNav)],
      inPage,
      "navigation looks the same in the page and in full screen",
    );
    await page.getByRole("button", { name: "Exit full screen", exact: true }).click();
  });
  await test.step("Mark fixes in both themes", async () => {
    const markColors = {
      dark: { changed: "rgb(199, 155, 242)", proposed: "rgb(121, 184, 255)" },
      light: { changed: "rgb(107, 53, 168)", proposed: "rgb(11, 87, 164)" },
    };
    for (const [theme, colors] of Object.entries(markColors)) {
      await page.locator(".workspace").evaluate((node, theme) => {
        node.dataset.theme = theme;
      }, theme);
      for (const [severity, color] of Object.entries(colors)) {
        assert.equal(
          await page
            .locator(`.cm-fix-${severity}`)
            .first()
            .evaluate((node) => getComputedStyle(node).textDecorationColor),
          color,
          `a ${severity} fix has its own ${theme} color`,
        );
      }
      assert.ok(
        (
          await page
            .locator(".cm-fix-line-changed")
            .evaluate((node) => getComputedStyle(node).boxShadow)
        ).includes(colors.changed),
        "the gutter marks a fixed line",
      );
      const shared = await page
        .locator(".cm-diagnostic-line.cm-fix-line")
        .evaluate((node) => getComputedStyle(node).boxShadow);
      assert.ok(
        shared.includes(colors.proposed) && shared.split("inset").length === 3,
        "a line with an issue and a fix shows both",
      );
    }
    await page.locator(".workspace").evaluate((node) => {
      node.dataset.theme = "dark";
    });
  });
  await test.step("Step through fixes apart from issues", async () => {
    await page.locator(".cm-fix-proposed").first().hover();
    await tooltip.first().waitFor();
    assert.deepEqual(
      await tooltip.locator(".cm-diagnostic-tooltip-badge").allInnerTexts(),
      ["ERROR", "SUGGESTED FIX"],
      "hovering explains the issue and its fix",
    );
    assert.equal(
      await fixNav.locator(".editor-annotation-message").innerText(),
      "Suggested fix, line 3: Replace with “Acorn”: Official name",
    );
    await page.getByRole("button", { name: "Next fix" }).click();
    assert.equal(
      await page.evaluate(() => window.getSelection().toString()),
      '"active"',
      "fix navigation selects the marked text",
    );
    assert.equal(
      await fixNav.locator(".editor-annotation-message").innerText(),
      "Unsaved fix, line 9: Replaced “draft”",
    );
    assert.equal(
      await issueNav.locator(".editor-annotation-position").innerText(),
      "1 of 1",
      "fixes and issues are counted apart",
    );
    await page.keyboard.press("ArrowRight");
    assert.equal(
      await page.evaluate(() => window.getSelection().toString()),
      "ACORN",
      "the arrow keys step through fixes",
    );
    assert.equal(await fixNav.locator(".editor-annotation-position").innerText(), "1 of 2");
    await page.evaluate(
      (source) =>
        window.acornEditors.setDiagnostics(
          "content",
          [{ line: 1, character: 1, severity: "error", message: "Syntax check" }],
          source,
        ),
      original,
    );
    assert.equal(
      await page.locator(".cm-fix, .cm-fix-line").count(),
      0,
      "fixes that no longer apply lose their marks",
    );
    assert.equal(await fixNav.isVisible(), false, "and their navigation");
  });
  const suggested = (fix, line, character, before, after) => ({
    line,
    character,
    endLine: line,
    endCharacter: character + before.length,
    severity: "proposed",
    message: `Replace with “${after}”: Official name`,
    before,
    after,
    reason: "Official name",
    fix,
  });
  const suggestions = [
    suggested("0:name", 3, 15, "ACORN", "Acorn"),
    suggested("0:name", 9, 14, "active", "final"),
    suggested("0:team", 5, 8, "one", "three"),
  ];
  await test.step("Offer a decision about a fix, also in a narrow bar", async () => {
    await page.evaluate(() => {
      window.decisions = [];
      document.addEventListener("acorn-editor-fix", (event) => window.decisions.push(event.detail));
    });
    await mark([
      {
        line: 9,
        character: 13,
        endLine: 9,
        endCharacter: 21,
        severity: "changed",
        message: "Replaced “draft”",
        before: "draft",
        after: "active",
      },
    ]);
    assert.equal(
      await fixNav.locator(".editor-fix-decision").isVisible(),
      false,
      "a fix that is already made needs no decision",
    );
    await mark(suggestions);
    assert.equal(
      await accept.innerText(),
      "Accept in 2 places",
      "one decision covers the whole fix, and says so",
    );
    const rows = async () => {
      const [message, button] = [
        await fixNav.locator(".editor-annotation-message").boundingBox(),
        await accept.boundingBox(),
      ];
      return { below: button.y >= message.y + message.height, width: message.width };
    };
    assert.equal((await rows()).below, false, "a wide fix bar is one row");
    await page
      .locator(".code-editor")
      .first()
      .evaluate((node) => {
        node.style.width = "520px";
      });
    const narrow = await rows();
    assert.ok(
      narrow.below && narrow.width >= 260,
      "a narrow fix bar moves its buttons below, so that the message can be read",
    );
    await page
      .locator(".code-editor")
      .first()
      .evaluate((node) => {
        node.style.width = "";
      });
  });
  await test.step("Decline a fix in its popup and in the bar", async () => {
    await page.locator(".cm-fix-proposed").first().hover();
    await tooltip.first().waitFor();
    assert.deepEqual(
      await tooltip
        .locator("pre > *")
        .evaluateAll((parts) => parts.map((part) => [part.localName, part.textContent])),
      [
        ["del", "ACORN"],
        ["ins", "Acorn"],
      ],
      "the popup shows the text before and after",
    );
    await tooltip.getByRole("button", { name: "Decline" }).click();
    assert.deepEqual(
      await decisions(),
      [{ accepted: false, fix: "0:name" }],
      "the popup can decline its fix",
    );
    await fixNav.getByRole("button", { name: "Next fix" }).click();
    assert.equal(await accept.innerText(), "Accept");
    await fixNav.getByRole("button", { name: "Decline fix" }).press("Enter");
    assert.deepEqual(
      await decisions(),
      [{ accepted: false, fix: "0:team" }],
      "the bar decides about the fix it shows",
    );
    await mark([
      {
        line: 3,
        character: 15,
        endLine: 3,
        endCharacter: 20,
        severity: "changed",
        message: "Added this",
      },
    ]);
    assert.equal(
      await page.evaluate(() => document.activeElement.getAttribute("aria-label")),
      "Next fix",
      "the keyboard stays in the bar when its button goes",
    );
    await mark([]);
    // It waits for a moment, because new text has no marks at first. This fails by a timeout if the focus never gets there.
    await page.waitForFunction(() => document.activeElement?.id === "content-editor");
  });
  await test.step("Keep the places among issues and fixes apart", async () => {
    await mark([
      ...suggestions,
      { line: 1, character: 1, severity: "error", message: "First" },
      { line: 2, character: 1, severity: "error", message: "Second" },
      { line: 3, character: 1, severity: "error", message: "Third" },
    ]);
    const positions = async () => [
      await fixNav.locator(".editor-annotation-position").innerText(),
      await issueNav.locator(".editor-annotation-position").innerText(),
    ];
    await page.getByRole("button", { name: "Next issue" }).click();
    await page.getByRole("button", { name: "Next fix" }).click();
    assert.deepEqual(
      await positions(),
      ["2 of 3", "2 of 3"],
      "stepping through fixes leaves the place among the issues",
    );
    await page.getByRole("button", { name: "Next issue" }).click();
    assert.deepEqual(await positions(), ["2 of 3", "3 of 3"], "and the other way around");
  });
  await test.step("Accept one fix after another with the keyboard", async () => {
    // Accepting changes the text, so for a moment the bar has nothing to show.
    const label = () => page.evaluate(() => document.activeElement.textContent);
    await mark(suggestions);
    await page.getByRole("button", { name: "Previous fix" }).click();
    await accept.focus();
    await page.keyboard.press("Enter");
    assert.deepEqual(await decisions(), [{ accepted: true, fix: "0:name" }]);
    await page.evaluate(
      (value) => {
        document.getElementById("content").value = value;
        window.acornEditors.sync("content", value, "json");
      },
      original.replace("ACORN", "Acorn").replace("active", "final"),
    );
    assert.equal(await fixNav.isVisible(), false);
    await mark([]);
    await mark([
      {
        line: 3,
        character: 15,
        endLine: 3,
        endCharacter: 20,
        severity: "changed",
        message: "Replaced “ACORN”",
      },
      suggested("0:team", 5, 8, "one", "three"),
    ]);
    assert.deepEqual(
      [await label(), await fixNav.locator(".editor-annotation-position").innerText()],
      ["Accept", "2 of 2"],
      "the keyboard stays on Accept, which is about the next fix",
    );
    await page.keyboard.press("Enter");
    assert.deepEqual(
      await decisions(),
      [{ accepted: true, fix: "0:team" }],
      "so Enter accepts that one",
    );
    await page.evaluate((value) => {
      document.getElementById("content").value = value;
      window.acornEditors.sync("content", value, "json");
    }, original);
  });
  await test.step("Undo an accepted fix", async () => {
    await mark(suggestions);
    await page.getByRole("button", { name: "Previous fix" }).click();
    await accept.click();
    assert.deepEqual(await decisions(), [{ accepted: true, fix: "0:name" }]);
    await put(applied);
    await editor.press("ControlOrMeta+z");
    assert.equal(
      await page.locator("#content").inputValue(),
      original,
      "an accepted fix can be undone",
    );
    await mark([suggested("0:team", 5, 8, "one", "three")]);
    await accept.click();
    await put(applied);
    await editor.press("ControlOrMeta+z");
    assert.equal(
      await page.locator("#content").inputValue(),
      applied,
      "text that is not the accepted fix replaces the document instead",
    );
    await put(original);
  });
  await test.step("Keep an updated label", async () => {
    await mark([{ line: 1, character: 1, severity: "error", message: "Syntax check" }]);
    await decisions();
    await page.evaluate(() => window.acornEditors.sync("content", null, "json", "Before"));
    assert.equal(
      await editor.getAttribute("aria-label"),
      "Before",
      "route changes update the accessible label",
    );
    await editor.press("ArrowRight");
    assert.equal(
      await editor.getAttribute("aria-label"),
      "Before",
      "cursor movement preserves the updated label",
    );
    assert.equal(
      await issueNav.locator(".editor-annotation-position").innerText(),
      "1 of 1",
      "plain arrows in the editor keep moving the caret",
    );
  });
  await test.step("Bring an issue into view in the page and in full screen", async () => {
    const longSource = Array.from({ length: 100 }, (_, index) => `line ${index + 1}`).join("\n");
    await replace(longSource, "markdown");
    await page.evaluate(() => {
      for (const side of ["top", "bottom"]) {
        const spacer = document.createElement("div");
        spacer.dataset.issueScrollSpacer = side;
        spacer.style.height = "900px";
        if (side === "top") document.body.prepend(spacer);
        else document.body.append(spacer);
      }
    });
    await page.evaluate(
      (source) =>
        window.acornEditors.setDiagnostics(
          "content",
          [{ line: 50, character: 1, severity: "error", message: "Middle line" }],
          source,
        ),
      longSource,
    );
    await page.getByRole("button", { name: "Next issue" }).click();
    await page.waitForFunction(() => {
      const line = document.querySelector(".code-editor .cm-activeLine")?.getBoundingClientRect();
      const scroller = document.querySelector(".code-editor .cm-scroller")?.getBoundingClientRect();
      return (
        line &&
        scroller &&
        Math.abs((line.top + line.bottom - scroller.top - scroller.bottom) / 2) < 25 &&
        Math.abs((line.top + line.bottom - innerHeight) / 2) < 40
      );
    });
    await page.getByRole("button", { name: "Full screen", exact: true }).click();
    await page.evaluate(
      (source) =>
        window.acornEditors.setDiagnostics(
          "content",
          [{ line: 80, character: 1, severity: "error", message: "Fullscreen line" }],
          source,
        ),
      longSource,
    );
    await page.getByRole("button", { name: "Next issue" }).click();
    await page.waitForFunction(() => {
      const line = document
        .querySelector(".code-editor.is-fullscreen .cm-activeLine")
        ?.getBoundingClientRect();
      const scroller = document
        .querySelector(".code-editor.is-fullscreen .cm-scroller")
        ?.getBoundingClientRect();
      return (
        line &&
        scroller &&
        Math.abs((line.top + line.bottom - scroller.top - scroller.bottom) / 2) < 25
      );
    });
    await page.getByRole("button", { name: "Exit full screen", exact: true }).click();
    await page.evaluate(() =>
      document.querySelectorAll("[data-issue-scroll-spacer]").forEach((spacer) => spacer.remove()),
    );
  });
  await test.step("Clear old marks and fold a large document", async () => {
    const largeJson = JSON.stringify(
      { items: Array.from({ length: 2000 }, (_, id) => ({ id, title: "Research" })) },
      null,
      2,
    );
    await replace(largeJson, "json", true);
    assert.equal(
      await page.locator(".cm-diagnostic").count(),
      0,
      "replacing the document clears stale check underlines",
    );
    assert.equal(
      await page.locator(".cm-lineNumbers .cm-diagnostic-line").count(),
      0,
      "replacing the document clears stale gutter markers",
    );
    assert.equal(
      await issueNav.isVisible(),
      false,
      "replacing the document hides stale issue navigation",
    );
    assert.equal(
      await editor.locator(".cm-line").count(),
      1,
      "Fold all parses offscreen JSON immediately after replacement",
    );
    assert.equal(await page.locator("#content").inputValue(), largeJson);
    await page.locator(".cm-foldPlaceholder").first().click();
    assert.equal(
      await page.locator(".cm-foldPlaceholder").count(),
      1,
      "large JSON retains its folded array inside the root",
    );
    await page.locator(".cm-foldPlaceholder").first().click();
    await editor.press("ControlOrMeta+End");
    assert.ok(
      (await page.locator(".cm-foldPlaceholder").count()) > 0,
      "offscreen nested objects stay folded at the end of a large document",
    );
    assert.equal(await editor.textContent().then((text) => text.includes('"title"')), false);
  });
  await test.step("Color YAML values", async () => {
    const yamlExample =
      'title: "Example"\nactive: true\ncount: 42\nmissing: null\nquoted: "false"\n# false 42\nnotes: |\n  true and 42 are block text\n';
    for (const language of ["yaml", "yml", "cff"]) {
      await replace(yamlExample, language);
      await editor.locator(".tok-bool").waitFor();
      assert.equal(
        await editor
          .locator(".tok-bool")
          .allTextContents()
          .then((values) => values.join("")),
        "true",
        `${language}: quoted and commented booleans stay out of primitive tokens`,
      );
      assert.equal(
        await editor
          .locator(".tok-number")
          .allTextContents()
          .then((values) => values.join("")),
        "42",
        `${language}: numbers use numeric tokens`,
      );
      assert.equal(
        await editor.locator(".tok-atom").textContent(),
        "null",
        `${language}: null uses a constant token`,
      );
      assert.ok(
        (await editor.locator(".tok-string").allTextContents()).some((value) =>
          value.includes("true and 42 are block text"),
        ),
        `${language}: block text uses string coloring`,
      );
      assert.equal(
        await editor.locator(".tok-bool").evaluate((node) => getComputedStyle(node).color),
        await editor.locator(".tok-number").evaluate((node) => getComputedStyle(node).color),
        `${language}: primitive colors match the shared syntax palette`,
      );
      assert.equal(await page.locator("#content").inputValue(), yamlExample);
    }
  });
  const frontMatterExample =
    "---\nlogbook:\n  entries:\n    - archived: false\n      count: 42\n---\n\n# Science\n\nfalse and 42 are prose\n\n## Methods\n\nMore notes\n";
  await test.step("Color front matter and Markdown", async () => {
    for (const language of ["markdown", "text", "auto"]) {
      await replace(frontMatterExample, language);
      await editor.locator(".tok-bool").waitFor();
      const tokens = (name) =>
        editor
          .locator(name)
          .allTextContents()
          .then((values) => values.join(" "));
      assert.equal(
        await tokens(".tok-bool"),
        "false",
        `${language}: only front matter booleans are primitive tokens`,
      );
      assert.equal(
        await tokens(".tok-number"),
        "42",
        `${language}: only front matter numbers are primitive tokens`,
      );
      assert.match(
        await tokens(".tok-propertyName"),
        /logbook.*entries.*archived.*count/,
        `${language}: front matter keys are colored`,
      );
      assert.match(
        await tokens(".tok-heading"),
        /Science.*Methods/,
        `${language}: Markdown after front matter keeps its headings`,
      );
      assert.equal(await page.locator("#content").inputValue(), frontMatterExample);
    }
  });
  await test.step("Fold every language", async () => {
    for (const [language, text] of [
      ["yaml", "project:\n  title: ACORN\n  team:\n    - one\n    - two\n"],
      ["markdown", "# Science\n\nResearch notes\n\n## Methods\n\nMore notes\n"],
      ["markdown", frontMatterExample],
      ["xml", "<project>\n  <team>\n    <member>ACORN</member>\n  </team>\n</project>"],
      ["javascript", "function science() {\n  if (ready) {\n    run();\n  }\n}"],
    ]) {
      await replace(text, language);
      await page.locator('.cm-foldGutter [title="Fold line"]').first().waitFor();
      await page.getByRole("button", { name: "Fold all", exact: true }).click();
      assert.ok(
        (await page.locator(".cm-foldPlaceholder").count()) > 0,
        `${language} supports folding`,
      );
      await page.locator(".cm-foldPlaceholder").first().click();
      assert.ok(
        (await page.locator(".cm-foldPlaceholder").count()) > 0,
        `${language} retains nested folds when the parent opens`,
      );
      assert.equal(await page.locator("#content").inputValue(), text);
    }
  });
  await test.step("Finish incomplete JSON", async () => {
    await replace('{\n  "incomplete": [\n    1,\n    2');
    await editor.press("ControlOrMeta+End");
    await page.keyboard.insertText("\n  ]\n}");
    await page.waitForFunction(() => document.getElementById("content").value.endsWith("\n  ]\n}"));
    assert.deepEqual(JSON.parse(await page.locator("#content").inputValue()), {
      incomplete: [1, 2],
    });
  });
  await test.step("Stay fast with large documents", async () => {
    for (const text of [
      "",
      "\n\n",
      "Some research words here. ".repeat(4923) + "\n",
      "\n".repeat(100_000),
      original,
    ]) {
      const started = Date.now();
      await replace(text, "auto", true);
      await editor.press("ControlOrMeta+End");
      assert.equal(await page.locator("#content").inputValue(), text);
      assert.ok(
        (await page.locator(".cm-line").count()) < 500,
        "large documents keep a bounded rendered viewport",
      );
      assert.ok(Date.now() - started < 3000, "large inputs remain responsive");
    }
  });
  await test.step("Resize, fold and select a word in both themes and widths", async () => {
    for (const theme of ["light", "dark"]) {
      for (const width of [220, 640]) {
        await page.evaluate(
          ({ theme, width }) => {
            document.querySelector(".workspace").dataset.theme = theme;
            document.querySelector(".code-editor").style.width = `${width}px`;
          },
          { theme, width },
        );
        await resizeEditor(40);
        await resizeEditor(-40);
        assert.ok(await editor.isVisible());
        assert.ok(await page.locator(".cm-lineNumbers").isVisible());
        await page.getByRole("button", { name: "Fold all", exact: true }).click();
        assert.ok((await page.locator(".cm-foldPlaceholder").count()) > 0);
        await page.getByRole("button", { name: "Expand all", exact: true }).click();
        await editor.locator(".tok-propertyName").filter({ hasText: '"title"' }).dblclick();
        assert.equal(
          await page.evaluate(() => window.getSelection().toString()),
          "title",
          "double-click selects a single word",
        );
        const selection = page.locator(".cm-selectionBackground").first();
        await selection.waitFor();
        const bounds = await selection.boundingBox();
        const clip = {
          x: Math.ceil(bounds.x + 2),
          y: Math.floor(bounds.y + bounds.height - 2),
          width: Math.ceil(bounds.width + 8),
          height: 1,
        };
        const screenshot = await page.screenshot({ clip });
        const pixels = await page.evaluate(async (image) => {
          const bitmap = new Image();
          bitmap.src = `data:image/png;base64,${image}`;
          await bitmap.decode();
          const canvas = document.createElement("canvas");
          canvas.width = bitmap.width;
          canvas.height = 1;
          const context = canvas.getContext("2d");
          context.drawImage(bitmap, 0, 0);
          return [0, bitmap.width - 1].map((x) =>
            Array.from(context.getImageData(x, 0, 1, 1).data),
          );
        }, screenshot.toString("base64"));
        const [selected, unselected] = pixels;
        assert.ok(
          selected[1] - selected[0] > unselected[1] - unselected[0] + 15,
          `${theme}: single-word selection visibly paints green over the active line`,
        );
        await editor.press("ArrowRight");
      }
    }
  });
  await test.step("Start a new undo history for a replaced document", async () => {
    await editor.press("ControlOrMeta+z");
    assert.equal(
      await page.locator("#content").inputValue(),
      original,
      "external replacements clear stale undo history",
    );
  });
  await test.step("Refuse edits and decisions in a read-only preview", async () => {
    await page.evaluate(() => {
      const clone = document.querySelector(".code-editor").cloneNode(true);
      clone.classList.remove("cm-ready");
      clone.querySelector(".editor-surface").replaceChildren();
      clone.querySelector("textarea").id = "after";
      clone.querySelector("textarea").readOnly = true;
      clone.querySelector("textarea").value = '{\n  "after": [1, 2]\n}';
      document.querySelector(".workspace").append(clone);
    });
    await page.locator("#after-editor").waitFor();
    const readonlySource = await page.locator("#after").inputValue();
    await page.locator("#after-editor").press("ControlOrMeta+Home");
    await page.keyboard.insertText("must not change");
    assert.equal(
      await page.locator("#after").inputValue(),
      readonlySource,
      "read-only previews reject edits",
    );
    const readonlyHost = page.locator(".code-editor").filter({ has: page.locator("#after") });
    await mark(
      [
        {
          line: 2,
          character: 4,
          endLine: 2,
          endCharacter: 9,
          severity: "proposed",
          message: "Replace",
          before: "after",
          after: "later",
          fix: "0:later",
        },
      ],
      "after",
    );
    await readonlyHost.locator(".cm-fix-proposed").hover();
    await page.locator(".cm-diagnostic-tooltip").waitFor();
    assert.equal(
      await page.locator(".cm-diagnostic-tooltip button").count(),
      0,
      "read-only previews show a fix without a decision",
    );
    await page.evaluate(() => window.acornEditors.decideFix("after", true));
    assert.deepEqual(await decisions(), [], "and cannot accept it");
    await page.evaluate(() => window.acornEditors.openFind("after"));
    assert.ok(
      await readonlyHost.locator(".cm-search input[aria-label='Find']").isVisible(),
      "read-only previews can be searched",
    );
    assert.equal(
      await readonlyHost.locator(".cm-search input[aria-label='Replace']").count(),
      0,
      "read-only previews do not offer replacement",
    );
    await page.evaluate(() => window.acornEditors.toggleFind("after"));
    await readonlyHost.locator(".cm-search").waitFor({ state: "detached" });
    await page.evaluate(() => window.acornEditors.fold("after"));
    assert.ok((await page.locator("#after-editor .cm-foldPlaceholder").count()) > 0);
    assert.equal(
      await page.locator("#content-editor .cm-foldPlaceholder").count(),
      0,
      "editors fold independently",
    );
    await editor.focus();
    await editor.press("Tab");
    assert.equal(
      await editor.evaluate((node) => node === document.activeElement),
      false,
      "Tab does not trap keyboard focus",
    );
    await page.locator("#after").evaluate((node) => node.closest(".code-editor").remove());
  });
  await test.step("Start again from the new text when the editor is replaced", async () => {
    await page.evaluate(() => {
      const host = document.querySelector(".code-editor");
      const clone = host.cloneNode(true);
      clone.classList.remove("cm-ready");
      clone.querySelector(".editor-surface").replaceChildren();
      clone.querySelector("textarea").value = "{}";
      host.remove();
      document.querySelector(".workspace").append(clone);
    });
    await page.waitForFunction(() => document.querySelectorAll(".cm-editor").length === 1);
    assert.equal(
      await editor.textContent(),
      "{}",
      "remount starts from the new input, without stale editor state",
    );
  });
  await test.step("Resize, edit, search and review fixes on a phone", async () => {
    const mobileContext = await browser.newContext({
      viewport: { width: 390, height: 844 },
      isMobile: true,
      hasTouch: true,
      deviceScaleFactor: 2,
    });
    const mobile = await mobileContext.newPage();
    await mobile.goto(origin);
    await mobile.evaluate(() => {
      const viewport = document.createElement("meta");
      viewport.name = "viewport";
      viewport.content = "width=device-width,initial-scale=1";
      document.head.append(viewport);
    });
    await mobile.addStyleTag({ content: await readFile(join(assets, "app.css"), "utf8") });
    await mobile.addScriptTag({
      content: await readFile(join(assets, "generated/editor/editor.js"), "utf8"),
    });
    await mobile.evaluate(() => {
      const toolbar = document.querySelector(".editor-toolbar");
      const find = document.createElement("button");
      find.className = "copy-code";
      find.textContent = "Find";
      find.onclick = () => window.acornEditors.openFind("content");
      const sizes = document.createElement("div");
      sizes.className = "editor-font-size";
      sizes.setAttribute("role", "group");
      sizes.setAttribute("aria-label", "Editor font size");
      for (const [change, label] of [
        [-1, "decrease"],
        [1, "increase"],
        [0, "reset"],
      ]) {
        const button = document.createElement("button");
        button.dataset.fontChange = label;
        button.textContent = label;
        button.onclick = () => window.acornEditors.changeFontSize("content", change);
        sizes.append(button);
      }
      toolbar.prepend(find, sizes);
    });
    assert.equal(
      await mobile.locator(".code-editor").evaluate((node) => getComputedStyle(node).fontSize),
      "16px",
      "touch editors start at a readable size",
    );
    assert.equal(
      await mobile
        .locator(".editor-resize-handle")
        .evaluate((node) => getComputedStyle(node).height),
      "32px",
      "touch resize handle has a larger target",
    );
    const touchGrip = await mobile.locator(".editor-resize-handle").boundingBox();
    const touchSurface = await mobile.locator(".editor-surface").boundingBox();
    const touchX = touchGrip.x + touchGrip.width / 2;
    const touchY = touchGrip.y + touchGrip.height / 2;
    const touchSession = await mobileContext.newCDPSession(mobile);
    await touchSession.send("Input.dispatchTouchEvent", {
      type: "touchStart",
      touchPoints: [{ x: touchX, y: touchY }],
    });
    await touchSession.send("Input.dispatchTouchEvent", {
      type: "touchMove",
      touchPoints: [{ x: touchX, y: touchY + 80 }],
    });
    await touchSession.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    assert.ok(
      (await mobile.locator(".editor-surface").boundingBox()).height >= touchSurface.height + 75,
      "touch dragging resizes the editor",
    );
    await mobile.locator("#content-editor").tap();
    await mobile.locator("#content-editor").focus();
    await mobile.keyboard.insertText('{"touch":true}');
    await mobile.waitForFunction(
      () => document.getElementById("content")?.value === '{"touch":true}',
    );
    assert.equal(
      await mobile.locator("#content").inputValue(),
      '{"touch":true}',
      "touch editing updates the source input",
    );
    await mobile.getByRole("button", { name: "increase" }).tap();
    assert.equal(
      await mobile.locator(".code-editor").evaluate((node) => getComputedStyle(node).fontSize),
      "18px",
      "touch font control changes size",
    );
    await mobile.getByRole("button", { name: "Find" }).tap();
    assert.ok(
      await mobile.locator(".cm-search input[aria-label='Find']").isVisible(),
      "touch opens editor search",
    );
    await mobile.evaluate(() =>
      window.acornEditors.setDiagnostics(
        "content",
        [1, 2].map((character) => ({
          line: 1,
          character,
          endLine: 1,
          endCharacter: 9,
          severity: "proposed",
          message:
            "Replace with “a much longer name than fits on one line of a phone”: Official name",
          before: "touch",
          after: "tap",
          fix: "0:tap",
        })),
        '{"touch":true}',
      ),
    );
    const fixButtons = mobile.locator(".editor-fix-nav button");
    assert.equal(await fixButtons.count(), 4);
    for (const button of await fixButtons.all()) {
      const box = await button.boundingBox();
      assert.ok(
        box.x >= 0 && box.x + box.width <= 390 && box.height >= 32,
        `${await button.innerText()} is in reach on a phone`,
      );
      assert.ok(
        await button.evaluate((node) => node.scrollWidth <= node.clientWidth),
        "and its text fits",
      );
    }
    assert.ok(
      await mobile
        .locator(".editor-fix-nav")
        .evaluate((node) => node.scrollHeight <= node.clientHeight),
      "the phone fix bar shows all of its rows",
    );
    assert.ok(
      await mobile.locator(".code-editor").evaluate((node) => node.scrollWidth <= node.clientWidth),
      "narrow editor controls do not overflow horizontally",
    );
    await mobile.getByRole("button", { name: "Full screen", exact: true }).tap();
    assert.ok(
      (await mobile.locator(".code-editor").boundingBox()).height <= 844,
      "touch full screen stays within the viewport",
    );
    await mobile.getByRole("button", { name: "Exit full screen", exact: true }).tap();
    await mobileContext.close();
  });
  assert.deepEqual(errors, []);
});
