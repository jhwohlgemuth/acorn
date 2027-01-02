// The code editor inside the workspace: unsaved edits, its toolbar, full screen, runs and touch. Settings: browser storage and a
// saved workspace that does not respond.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { openSampleFolder } from "../../scripts/source-name.mjs";
import { test } from "./support/test.mjs";

test.use({ basePathOnly: true });
test("Review edits, saves and runs in the code editor, and Settings reports its storage", async ({
  app: { origin, prefix },
  browser,
}) => {
  test.setTimeout(180_000);
  const page = await browser.newPage();
  page.setDefaultTimeout(15000);
  const tree = page.locator(".loaded-tree");
  const selectFile = async (folder, file) => {
    if ((await tree.getAttribute("open")) === null) await tree.locator(":scope > summary").click();
    await openSampleFolder(tree);
    const summary = tree.locator(".file-tree details > summary").filter({ hasText: folder });
    if ((await summary.locator("..").getAttribute("open")) === null) await summary.click();
    await summary
      .locator("..")
      .locator(":scope > .file-tree > li > .file-leaf")
      .filter({ hasText: file })
      .click();
  };
  const editor = page.locator(".code-editor:has(#content)");
  const toolbar = editor.locator(".editor-toolbar");
  const wrapButton = editor.getByRole("button", { name: "Wrap lines" });
  const findToggle = editor.getByRole("button", { name: "Find" });
  const fullscreenRun = editor.locator(".editor-run-action");
  const exitFullscreen = editor.getByRole("button", { name: "Exit full screen" });
  const issueNav = editor.locator(".editor-issue-nav:not([hidden])");
  const issueMessage = issueNav.locator(".editor-annotation-message");
  const previousIssue = issueNav.getByRole("button", { name: "Previous issue" });
  const nextIssue = issueNav.getByRole("button", { name: "Next issue" });
  const original = await test.step("Open a record of the sample in Review", async () => {
    await page.goto(`${origin}${prefix}/`);
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await page.locator('nav a[title="Review"]').click();
    await page.getByRole("heading", { name: "Review", exact: true }).waitFor();
    await page.locator(".code-editor.cm-ready").first().waitFor();
    await tree.locator(":scope > summary").click();
    await selectFile("kitsune-lantern-atlas", "index.yaml");
    const original = await page.locator("#content").inputValue();
    assert.ok(
      original
        .split("\n")
        .some((line) => line.trimStart().startsWith("challenge: ") && line.length > 250),
      "home sample bucket includes a long text value",
    );
    return original;
  });
  await test.step("Explain unsaved edits at both widths", async () => {
    await page.locator("#content-editor").press("ControlOrMeta+End");
    await page.keyboard.insertText("\n# local draft");
    await page.locator(".editor-draft").waitFor();
    const bannerLines = page.locator(".editor-draft-message p");
    assert.equal(
      await bannerLines.count(),
      2,
      "save/discard banner keeps its two sentences separate",
    );
    assert.match(await bannerLines.nth(0).innerText(), /^Edited copy of .+\.$/);
    assert.equal(
      await bannerLines.nth(1).innerText(),
      "Changes are kept here until you save or discard them.",
    );
    for (const width of [1280, 390]) {
      await page.setViewportSize({ width, height: 900 });
      assert.ok(
        await bannerLines.evaluateAll(
          ([first, second]) =>
            first.getBoundingClientRect().bottom <= second.getBoundingClientRect().top,
        ),
        `save/discard sentences stay on separate lines at ${width}px`,
      );
      const gap = await page
        .locator(".editor-draft")
        .evaluate(
          (banner) =>
            banner.getBoundingClientRect().right -
            [...banner.querySelectorAll("button")].at(-1).getBoundingClientRect().right,
        );
      assert.ok(gap > 0 && gap < 24, `save/discard buttons sit at the right edge at ${width}px`);
    }
    await page.setViewportSize({ width: 1280, height: 720 });
  });
  await test.step("Keep unsaved edits across files and pages, then save them", async () => {
    await selectFile("bamboo-shoots-after-rain", "index.md");
    const otherOriginal = await page.locator("#content").inputValue();
    await selectFile("kitsune-lantern-atlas", "index.yaml");
    await page.waitForFunction(() =>
      document.getElementById("content")?.value.endsWith("# local draft"),
    );
    await page.locator('nav a[title="Portfolio"]').click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await page
      .locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)")
      .first()
      .click();
    await page.getByRole("button", { name: "Close details" }).click();
    await page.locator('nav a[title="Review"]').click();
    await page.getByRole("heading", { name: "Review", exact: true }).waitFor();
    await page.waitForFunction(() =>
      document.getElementById("content")?.value.endsWith("# local draft"),
    );
    assert.match(
      await page.locator(".editor-draft").textContent(),
      /kitsune-lantern-atlas\/index\.yaml/,
      "draft remains tied to its editor source after Portfolio changes the selection",
    );
    await page.getByRole("button", { name: "Save to workspace" }).click();
    await page.locator(".editor-draft").waitFor({ state: "hidden" });
    await selectFile("bamboo-shoots-after-rain", "index.md");
    assert.equal(
      await page.locator("#content").inputValue(),
      otherOriginal,
      "saving the draft leaves the other file unchanged",
    );
    await selectFile("kitsune-lantern-atlas", "index.yaml");
    assert.ok(
      (await page.locator("#content").inputValue()).endsWith("# local draft"),
      "saved source survives file switching",
    );
  });
  await test.step("Keep the saved text after a reload", async () => {
    await page.waitForFunction(async () =>
      (await window.acornWorkspaceStorage?.restore())?.files?.some(
        (file) => file.path.endsWith("index.yaml") && file.content.endsWith("# local draft"),
      ),
    );
    await page.reload();
    await page.locator(".code-editor.cm-ready").first().waitFor();
    await page.locator(".loaded-tree:has(.file-leaf)").waitFor();
    await page.waitForFunction(() =>
      document.getElementById("content")?.value.endsWith("# local draft"),
    );
    assert.ok(
      (await page.locator("#content").inputValue()).endsWith("# local draft"),
      "saved source survives reload",
    );
  });
  await test.step("Discard edits, also when they are too long to save", async () => {
    await page.locator("#content-editor").press("ControlOrMeta+End");
    await page.keyboard.insertText("\n# discard me");
    await page.getByRole("button", { name: "Discard edits" }).click();
    assert.ok(
      (await page.locator("#content").inputValue()).endsWith("# local draft"),
      "discard restores saved source",
    );
    assert.notEqual(await page.locator("#content").inputValue(), original);
    await page.locator("#content-editor").press("ControlOrMeta+A");
    await page.keyboard.insertText("x".repeat(262145));
    await page.getByRole("button", { name: "Save to workspace", disabled: true }).waitFor();
    await page.getByRole("button", { name: "Discard edits" }).click();
  });
  await test.step("Align the controls of the toolbar", async () => {
    assert.ok(
      await toolbar.evaluate((node) => node.scrollWidth <= node.clientWidth),
      "normal editor toolbar fits on one line",
    );
    const fontButtons = editor.locator(".editor-font-size button");
    assert.equal(await fontButtons.count(), 3);
    assert.equal(await fontButtons.locator("svg").count(), 3, "font size buttons use icons");
    assert.ok(
      await editor.getByRole("button", { name: "Reset font size" }).isDisabled(),
      "reset starts disabled at the default size",
    );
    const foldHeight = (await editor.getByRole("button", { name: "Fold all" }).boundingBox())
      .height;
    const foldBox = await editor.getByRole("button", { name: "Fold all" }).boundingBox();
    await page.mouse.move(foldBox.x + foldBox.width / 2, foldBox.y + foldBox.height / 2);
    await page.mouse.down();
    await page.waitForFunction(() => {
      const button = document.querySelector(
        ".code-editor:has(#content) .editor-toolbar button[aria-label='Fold all']",
      );
      return button && new DOMMatrix(getComputedStyle(button).transform).m42 >= 0.9;
    });
    await page.mouse.up();
    for (const name of ["Decrease font size", "Increase font size", "Reset font size"]) {
      const button = editor.getByRole("button", { name, exact: true });
      assert.equal(
        (await button.boundingBox()).height,
        foldHeight,
        `${name} matches toolbar control height`,
      );
    }
    const fontBox = await editor.locator(".editor-font-size").boundingBox();
    const windowGroup = editor.locator(".editor-window-group");
    const copyBox = await editor.getByRole("button", { name: "Copy code" }).boundingBox();
    assert.equal(
      await windowGroup.locator(":scope > button").first().getAttribute("aria-label"),
      "Copy code",
      "Copy starts the window controls",
    );
    assert.ok(
      copyBox.x >= fontBox.x + fontBox.width,
      "Window controls sit after font size controls",
    );
    const wrapBox = await wrapButton.boundingBox();
    assert.ok(
      wrapBox.x > (await editor.getByRole("button", { name: "Expand all" }).boundingBox()).x &&
        wrapBox.x < fontBox.x,
      "Wrap lines sits after the fold controls and before the divider",
    );
  });
  await test.step("Wrap lines and change the font size", async () => {
    assert.equal(await wrapButton.getAttribute("aria-pressed"), "true");
    await wrapButton.click();
    assert.equal(await wrapButton.getAttribute("aria-pressed"), "false");
    assert.equal(
      await editor.locator(".cm-content.cm-lineWrapping").count(),
      0,
      "Wrap lines turns wrapping off",
    );
    await wrapButton.click();
    assert.equal(
      await editor.locator(".cm-content.cm-lineWrapping").count(),
      1,
      "Wrap lines turns wrapping back on",
    );
    await editor.getByRole("button", { name: "Increase font size" }).click();
    assert.equal(await editor.evaluate((node) => getComputedStyle(node).fontSize), "15px");
    assert.ok(
      await editor.getByRole("button", { name: "Reset font size" }).isEnabled(),
      "reset is available after a size change",
    );
    await editor.getByRole("button", { name: "Reset font size" }).click();
    assert.equal(
      await editor.evaluate((node) => getComputedStyle(node).fontSize),
      "13px",
      "reset restores the default size",
    );
  });
  await test.step("Find with the options inside the field", async () => {
    assert.equal(await findToggle.getAttribute("aria-pressed"), "false", "Find starts closed");
    await findToggle.click();
    const search = editor.locator(".cm-search");
    await search.locator("input[aria-label='Find']").waitFor();
    assert.equal(
      await findToggle.getAttribute("aria-pressed"),
      "true",
      "the Find button shows the open panel",
    );
    assert.equal(
      await search.locator("button[name='close']").count(),
      0,
      "the Find button, not a close button, closes the panel",
    );
    assert.ok(
      await search.evaluate((node) => node.scrollWidth <= node.clientWidth),
      "search controls fit within the editor",
    );
    const findField = search.locator(".cm-search-field");
    assert.deepEqual(
      await findField
        .locator(".cm-search-option input[type=checkbox]")
        .evaluateAll((inputs) => inputs.map((input) => input.name)),
      ["case", "re", "word"],
      "match case, regexp and by word sit inside the Find field",
    );
    for (const option of await findField.locator(".cm-search-option").all()) {
      assert.ok((await option.getAttribute("title")).trim(), "search options have a title");
      assert.ok(
        (await option.locator("input").evaluate((input) => input.labels[0].textContent)).trim(),
        "search options keep an accessible name",
      );
      const box = await option.boundingBox();
      const field = await findField.boundingBox();
      assert.ok(
        box.x >= field.x &&
          box.x + box.width <= field.x + field.width &&
          box.y >= field.y &&
          box.y + box.height <= field.y + field.height,
        "search option stays inside the Find field",
      );
    }
    assert.ok(
      (await search.locator("button[name='next']").boundingBox()).height <= 32,
      "search buttons match compact controls",
    );
    await findToggle.click();
    await search.waitFor({ state: "detached" });
    assert.equal(
      await findToggle.getAttribute("aria-pressed"),
      "false",
      "the Find button closes the panel",
    );
  });
  const reviewExample =
    await test.step("Put Run beside the window controls in full screen", async () => {
      await page.getByRole("button", { name: "Use example" }).click();
      const reviewExample = await page.locator("#content").inputValue();
      const normalRunColor = await page
        .locator("#tool-run")
        .evaluate((node) => getComputedStyle(node).backgroundColor);
      const normalRunHeight = (await page.locator("#tool-run").boundingBox()).height;
      await editor.getByRole("button", { name: "Full screen", exact: true }).click();
      assert.equal(
        await fullscreenRun.getAttribute("aria-keyshortcuts"),
        "Control+R",
        "full-screen Run advertises its keyboard shortcut",
      );
      assert.equal(
        await fullscreenRun.evaluate((node) => getComputedStyle(node).backgroundColor),
        normalRunColor,
        "full-screen Run uses the primary action color",
      );
      assert.ok(
        (await fullscreenRun.boundingBox()).height < normalRunHeight,
        "full-screen Run is shorter than the normal action",
      );
      assert.ok(
        (await fullscreenRun.boundingBox()).width >= 96,
        "full-screen Run has a wider target",
      );
      assert.equal(
        await editor
          .locator(".editor-run-group")
          .evaluate((node) => getComputedStyle(node).borderLeftWidth),
        "0px",
        "Run divider is hidden without issue controls",
      );
      assert.equal(
        await editor
          .locator(".editor-window-group")
          .evaluate((node) => getComputedStyle(node).borderLeftWidth),
        "1px",
        "divider separates Run from the copy, full-screen and new-tab group",
      );
      assert.deepEqual(
        await editor
          .locator(".editor-window-group")
          .evaluate((node) =>
            [...node.querySelectorAll("button")].map((button) => button.getAttribute("aria-label")),
          ),
        ["Copy code", "Exit full screen", "Open code editor in new tab"],
        "copy, full screen and new tab sit together in order",
      );
      assert.ok(
        (await fullscreenRun.boundingBox()).x < (await exitFullscreen.boundingBox()).x,
        "Run sits left of Exit full screen",
      );
      assert.equal(
        (await exitFullscreen.innerText()).trim(),
        "",
        "Exit full screen is an icon-only button",
      );
      return reviewExample;
    });
  await test.step("Run with the keyboard and find the issues", async () => {
    await page.keyboard.press("Control+r");
    await page.locator(".results .empty").waitFor({ state: "hidden" });
    await fullscreenRun.focus();
    assert.equal(
      await fullscreenRun.evaluate((node) => document.activeElement === node),
      true,
      "full-screen Run accepts focus",
    );
    assert.equal(
      await fullscreenRun.evaluate((node) => getComputedStyle(node).outlineStyle),
      "none",
      "full-screen Run has no focus outline after Ctrl+R",
    );
    await issueNav.waitFor().catch(async (error) => {
      const state = await page.evaluate(() => ({
        contentLength: document.getElementById("content")?.value.length,
        fullscreen: document
          .querySelector(".code-editor:has(#content)")
          ?.classList.contains("is-fullscreen"),
        issueHidden: document.querySelector(".code-editor:has(#content) .editor-issue-nav")?.hidden,
        result: document.querySelector(".results")?.textContent,
        runDisabled: document.querySelector(".code-editor:has(#content) .editor-run-action")
          ?.disabled,
        url: location.href,
      }));
      throw new Error(`Issue navigation did not appear: ${JSON.stringify(state)}`, {
        cause: error,
      });
    });
  });
  const errorColor = await page.evaluate(() =>
    document.querySelector("[data-theme=light]") ? "rgb(155, 51, 45)" : "rgb(235, 133, 140)",
  );
  await test.step("Show the issue in a row below the controls", async () => {
    await page.waitForFunction(
      () =>
        Number(
          getComputedStyle(document.querySelector(".code-editor.is-fullscreen .editor-issue-nav"))
            .opacity,
        ) > 0.99,
    );
    assert.equal(
      await editor
        .locator(".editor-run-group")
        .evaluate((node) => getComputedStyle(node).borderLeftWidth),
      "0px",
      "issue navigation uses its own row below Run",
    );
    assert.match(
      await issueNav.locator(".editor-annotation-position").innerText(),
      /^1 of /,
      "the first source issue is selected in full screen",
    );
    assert.match(
      await issueMessage.innerText(),
      /^Error, line /,
      "the first issue appears below the full-screen controls",
    );
    assert.equal(
      await issueMessage.evaluate((node) => getComputedStyle(node).color),
      errorColor,
      "selected error uses red text",
    );
    const issueBox = await issueMessage.boundingBox();
    const fullscreenBox = await exitFullscreen.boundingBox();
    assert.ok(
      issueBox.y >= fullscreenBox.y + fullscreenBox.height - 2,
      "issue message slides below the full-screen controls",
    );
    assert.match(
      await previousIssue.innerText(),
      /Prev/,
      "full-screen issue navigation shows Prev",
    );
    assert.match(await nextIssue.innerText(), /Next/, "full-screen issue navigation shows Next");
    const previousBox = await previousIssue.boundingBox();
    const nextBox = await nextIssue.boundingBox();
    assert.ok(
      previousBox.x > issueBox.x && nextBox.x - previousBox.x - previousBox.width <= 12,
      "Prev and Next sit together beside the issue text",
    );
    assert.equal(
      await issueNav.evaluate(
        (node) =>
          getComputedStyle(node.querySelector(".editor-annotation-message")).borderLeftWidth,
      ),
      "3px",
      "issue text has a severity marker",
    );
    assert.ok(
      await issueNav.evaluate((node) => node.scrollWidth <= node.clientWidth),
      "issue row fits the full-screen width",
    );
    assert.match(
      await issueNav.evaluate((node) => getComputedStyle(node).transitionProperty),
      /max-height/,
      "issue row animates open",
    );
  });
  await test.step("Stay in full screen after a run", async () => {
    await nextIssue.click();
    assert.match(
      await issueMessage.innerText(),
      /^(Error|Warning), line /,
      "navigation updates the current issue",
    );
    assert.equal(
      await editor.locator(".editor-run-status").count(),
      0,
      "completed runs have no status message",
    );
    assert.ok(
      await editor.evaluate((node) => node.classList.contains("is-fullscreen")),
      "Run keeps the editor full screen",
    );
    assert.equal(
      await page.locator("#content").inputValue(),
      reviewExample,
      "Run keeps the latest editor content",
    );
    await page.waitForFunction(() => document.activeElement?.closest(".code-editor.is-fullscreen"));
    assert.ok(
      await editor.evaluate((node) => node.contains(document.activeElement)),
      "Run keeps focus in the full-screen editor",
    );
  });
  await test.step("Show issues the same way in the page", async () => {
    const navigationLook = async () => {
      // The pointer and the hover fades it starts change colors, so compare the bar at rest.
      await page.mouse.move(0, 0);
      return issueNav.evaluate(async (node) => {
        await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
        await Promise.allSettled(
          node.getAnimations({ subtree: true }).map((animation) => animation.finished),
        );
        return [node, ...node.children].map((element) => {
          const style = getComputedStyle(element);
          return [
            "backgroundColor",
            "borderRadius",
            "borderTopColor",
            "borderTopWidth",
            "color",
            "font",
            "height",
            "order",
            "padding",
          ].map((name) => style[name]);
        });
      });
    };
    const fullscreenLook = await navigationLook();
    await editor.getByRole("button", { name: "Exit full screen" }).click();
    await editor.locator(".editor-issue-nav:not([hidden])").waitFor();
    assert.equal(
      (await issueNav.locator(".editor-annotation-label").innerText()).toUpperCase(),
      "ISSUES",
      "issue navigation has a label",
    );
    assert.deepEqual(
      await navigationLook(),
      fullscreenLook,
      "issue navigation looks the same in the page as in full screen",
    );
    assert.match(
      await previousIssue.innerText(),
      /Prev/,
      "issue navigation in the page shows Prev",
    );
    assert.equal(
      await issueMessage.isVisible(),
      true,
      "issue navigation in the page shows the issue",
    );
    assert.ok(
      !(await editor
        .locator(".editor-issue-nav")
        .evaluate((node) => node.textContent.includes("issues in source"))),
      "issue navigation omits the generic issue message",
    );
    assert.ok(
      await toolbar.evaluate((node) => node.scrollWidth <= node.clientWidth),
      "issue navigation fits within the normal toolbar",
    );
  });
  await test.step("Report a run that fails in the toolbar", async () => {
    await editor.getByRole("button", { name: "Full screen", exact: true }).click();
    await page.locator("#content-editor").press("ControlOrMeta+A");
    await page.keyboard.press("Backspace");
    await page.waitForFunction(() => document.getElementById("content")?.value === "");
    assert.equal(
      await editor.locator(".editor-issue-nav").evaluate((node) => node.hidden),
      true,
      "editing slides the issue row closed",
    );
    await fullscreenRun.click();
    const runError = editor.locator(".editor-run-error");
    await runError.waitFor();
    assert.match(
      await runError.innerText(),
      /Enter content or load a local file first/,
      "run failures appear in the toolbar",
    );
    assert.equal(
      await runError.evaluate((node) => getComputedStyle(node).color),
      errorColor,
      "run failures use red text",
    );
    await editor.getByRole("button", { name: "Exit full screen" }).click();
  });
  await test.step("Keep the wrap choice for a long example", async () => {
    await wrapButton.click();
    await page.getByRole("button", { name: "Use example" }).click();
    await page.waitForFunction(() =>
      document
        .getElementById("content")
        ?.value.includes("Field teams collect rainfall, streamflow"),
    );
    const exampleChallenge = (await page.locator("#content").inputValue())
      .split("\n")
      .find((line) => line.includes('"challenge":'));
    assert.ok(exampleChallenge?.length > 250, "Review example includes a long text value");
    assert.equal(
      await wrapButton.getAttribute("aria-pressed"),
      "false",
      "wrap choice survives loading another source",
    );
    await page.evaluate(() => {
      const line =
        document
          .getElementById("content")
          .value.split("\n")
          .findIndex((text) => text.includes('"challenge":')) + 1;
      window.acornEditors.reveal("content", line, 1);
    });
    await page.waitForFunction(() => {
      const scroller = document.querySelector(".code-editor:has(#content) .cm-scroller");
      return scroller && scroller.scrollWidth > scroller.clientWidth;
    });
    assert.ok(
      await editor.locator(".cm-scroller").evaluate((node) => node.scrollWidth > node.clientWidth),
      "long example scrolls horizontally with wrapping off",
    );
    await wrapButton.click();
    assert.equal(
      await editor.locator(".cm-content.cm-lineWrapping").count(),
      1,
      "long example wraps when enabled",
    );
  });
  await test.step("Edit, search and run on a phone", async () => {
    const mobileContext = await browser.newContext({
      viewport: { width: 390, height: 844 },
      isMobile: true,
      hasTouch: true,
      deviceScaleFactor: 2,
    });
    const mobile = await mobileContext.newPage();
    await mobile.goto(`${origin}${prefix}/review`);
    await mobile.locator(".code-editor.cm-ready").first().waitFor();
    const mobileEditor = mobile.locator(".code-editor:has(#content)");
    assert.equal(await mobileEditor.evaluate((node) => getComputedStyle(node).fontSize), "16px");
    assert.ok(
      (await mobileEditor.getByRole("button", { name: "Increase font size" }).boundingBox())
        .width >= 44,
      "mobile font control has a touch target",
    );
    await mobile.locator("#content-editor").tap();
    await mobile.keyboard.insertText('{"touch":true}');
    await mobile.waitForFunction(
      () => document.getElementById("content")?.value === '{"touch":true}',
    );
    await mobileEditor.getByRole("button", { name: "Increase font size" }).tap();
    assert.equal(await mobileEditor.evaluate((node) => getComputedStyle(node).fontSize), "18px");
    assert.ok(
      await mobileEditor
        .locator(".editor-toolbar > .editor-tools")
        .evaluate(
          (node) =>
            getComputedStyle(node).flexWrap === "nowrap" &&
            getComputedStyle(node).overflowX === "auto",
        ),
      "mobile editor tools stay on a swipeable row",
    );
    const mobileWrap = mobileEditor.getByRole("button", { name: "Wrap lines" });
    await mobileWrap.tap();
    assert.equal(
      await mobileWrap.getAttribute("aria-pressed"),
      "false",
      "mobile wrap control turns wrapping off",
    );
    await mobileWrap.tap();
    assert.equal(
      await mobileWrap.getAttribute("aria-pressed"),
      "true",
      "mobile wrap control turns wrapping on",
    );
    await mobileEditor.getByRole("button", { name: "Find" }).tap();
    await mobileEditor.locator(".cm-search input[aria-label='Find']").waitFor();
    assert.ok(
      await mobileEditor
        .locator(".cm-search")
        .evaluate((node) => node.scrollWidth <= node.clientWidth),
      "mobile search stays within the editor",
    );
    assert.ok(
      (await mobileEditor.locator(".cm-search .cm-replace-action").boundingBox()).y +
        (await mobileEditor.locator(".cm-search .cm-replace-action").boundingBox()).height <=
        (await mobileEditor.boundingBox()).y + (await mobileEditor.boundingBox()).height,
      "mobile search shows Replace all without clipping",
    );
    await mobileEditor.getByRole("button", { name: "Find" }).tap();
    await mobileEditor.locator(".cm-search").waitFor({ state: "detached" });
    await mobileEditor.getByRole("button", { name: "Full screen", exact: true }).tap();
    assert.ok(
      (await mobileEditor.boundingBox()).height <= 844,
      "mobile full screen fits the viewport",
    );
    assert.ok(
      (await mobileEditor.locator(".editor-run-action").boundingBox()).height >= 44,
      "mobile full-screen Run has a touch target",
    );
    assert.ok(
      await mobileEditor
        .getByRole("button", { name: "Exit full screen" })
        .evaluate((node) => node.scrollWidth <= node.clientWidth),
      "mobile Exit full screen icon is not clipped",
    );
    await mobile.locator("#content-editor").press("ControlOrMeta+A");
    await mobile.keyboard.press("Backspace");
    await mobileEditor.locator(".editor-run-action").tap();
    await mobileEditor.locator(".editor-run-error").waitFor();
    const mobileErrorBox = await mobileEditor.locator(".editor-run-error").boundingBox();
    const mobileToolbarBox = await mobileEditor.locator(".editor-toolbar").boundingBox();
    assert.ok(
      mobileErrorBox.y >= mobileToolbarBox.y + 44 &&
        mobileErrorBox.y + mobileErrorBox.height <= mobileToolbarBox.y + mobileToolbarBox.height,
      "mobile error text uses a second line in the toolbar",
    );
    await mobileEditor.getByRole("button", { name: "Exit full screen", exact: true }).tap();
    await mobileContext.close();
  });
  await test.step("Show browser storage and download the workspace", async () => {
    await page.goto(`${origin}${prefix}/settings`);
    const storage = page.locator("#browser-storage");
    await page.locator("#app-data > summary").click();
    await storage.locator("summary").click();
    await storage.getByRole("heading", { name: "Browser storage" }).waitFor();
    await storage.getByText("Site usage", { exact: true }).waitFor();
    await storage.getByText("ACORN saved workspace", { exact: true }).waitFor();
    assert.match(await storage.innerText(), /Site usage.*ACORN saved workspace/s);
    assert.ok(await storage.locator("progress").count(), "browser quota has a usage meter");
    const download = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download open workspace" }).click();
    const workspaceDownload = await download;
    assert.equal(workspaceDownload.suggestedFilename(), "acorn-workspace.json");
    const exported = JSON.parse(await readFile(await workspaceDownload.path(), "utf8"));
    assert.ok(
      exported.files.some(
        (file) => file.path.endsWith("index.yaml") && file.content.endsWith("# local draft"),
      ),
    );
    await storage.getByRole("button", { name: "Refresh estimate" }).click();
    await storage.getByRole("status").getByText("Browser estimate refreshed.").waitFor();
  });
  await test.step("Keep the sidebar collapsed after a reload", async () => {
    await page.getByRole("button", { name: "Collapse sidebar" }).click();
    await page.waitForFunction(
      () => localStorage.getItem("acorn.v1.state.sidebar.closed") === "true",
    );
    await page.reload();
    await page.locator(".workspace.compact").waitFor();
    await page.locator("#browser-storage").waitFor();
  });
  await test.step("Explain in Settings that saved data does not respond", async () => {
    const stalledContext = await browser.newContext();
    await stalledContext.addInitScript(() => {
      IDBObjectStore.prototype.getAll = () => ({});
    });
    const stalled = await stalledContext.newPage();
    const errors = [];
    stalled.on("pageerror", (error) => errors.push(error.message));
    await stalled.goto(`${origin}${prefix}/settings`);
    await stalled.locator("#browser-storage").waitFor({ timeout: 15000 });
    await stalled.locator("#browser-storage > summary").click();
    await stalled
      .getByRole("alert")
      .getByText("The saved workspace database is not responding", { exact: false })
      .waitFor();
    assert.equal(
      await stalled.locator(".startup-recovery-warning").isVisible(),
      false,
      "Settings shows one recovery explanation",
    );
    assert.equal(await stalled.getByRole("button", { name: "Delete all data" }).isDisabled(), true);
    assert.equal(await stalled.getByText("Retry recovery").count(), 0);
    assert.deepEqual(errors, [], "stalled recovery does not crash Settings");
    await stalledContext.close();
  });
});
