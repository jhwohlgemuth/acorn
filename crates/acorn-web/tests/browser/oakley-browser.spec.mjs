// Oakley in the browser: what it offers without a service, how the service is set up, the chat in four themes and three sizes, and
// a conversation with `acorn serve assistant` from the debug build (see scripts/assistant-service.mjs). Pictures go to target/oakley-browser-review.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { repository } from "./support/inputs.mjs";
import { test } from "./support/test.mjs";

const output = resolve(repository, "target/oakley-browser-review");
const ACCESS = "oakley-smoke-access-bearer-0123456789";

test("Oakley explains its setup, fits every size and chats through a service", async ({
  app: { origin, prefix },
  browser,
  browserName,
  startAssistantService,
}) => {
  test.setTimeout(300_000);
  const { logs: serviceLogs, origin: serviceOrigin } = await startAssistantService({
    access: ACCESS,
    assistant: { origins: [origin], provider: { type: "fixture" }, limits: { deadlineMs: 7000 } },
  });
  // The open chat covers half of the page. At the bottom, it leaves room to scroll Settings above it.
  const page = await browser.newPage({
    viewport: { width: 1920, height: 1080 },
    reducedMotion: "reduce",
  });
  const errors = [];
  const external = [];
  // The choice control fits its arrows while it is being measured, which WebKit reports without any effect on the page.
  const benign = "ResizeObserver loop completed with undelivered notifications.";
  page.on("pageerror", (error) => {
    if (error.message !== benign) errors.push(error.message);
  });
  const serviceRequests = [];
  page.on("request", (request) => {
    if (request.url().startsWith(serviceOrigin))
      serviceRequests.push({
        method: request.method(),
        path: new URL(request.url()).pathname,
        headers: request.headers(),
      });
    else if (/^https?:/.test(request.url()) && !request.url().startsWith(origin))
      external.push(request.url());
  });
  await page.addInitScript(() => {
    localStorage.setItem("acorn.v1.state.oakley.hidden", "false");
    localStorage.setItem("acorn.v1.appearance.oakley-dock", "bottom");
    window.nativeCalls = [];
    window.__TAURI__ = {
      core: {
        invoke: (name) => {
          window.nativeCalls.push(name);
          throw new Error("Native call from browser");
        },
      },
    };
  });
  const launch = page.getByRole("button", { name: "Chat with Oakley", exact: true });
  const panel = page.getByRole("region", { name: "Oakley metadata chat" });
  const mood = () => page.locator(".oakley-dock").getAttribute("data-oakley-state");
  const settings = page.locator("#assistant-settings");
  const oakley = settings.locator(".oakley-settings");
  // The open chat covers part of Settings, which the keyboard still reaches.
  const press = async (control) => {
    await control.focus();
    await page.keyboard.press("Enter");
  };
  const openSettings = async () => {
    await page.locator('nav a[title="Settings"]').click();
    await settings.waitFor();
    if (!(await settings.evaluate((element) => element.open)))
      await settings.locator(":scope > summary").click();
    await oakley.waitFor();
  };
  await test.step("Say that the chat needs a service", async () => {
    await page.goto(`${origin}${prefix}/home`);
    await launch.click();
    await page.waitForFunction(() => document.activeElement?.id === "oakley-message");
    assert.equal(
      await panel.locator(".oakley-settings").count(),
      0,
      "The chat panel has no settings of its own",
    );
    assert.equal(await panel.getByRole("button", { name: "Send", exact: true }).isVisible(), true);
    const notice = panel.getByRole("note", { name: "Assistant service required" });
    await notice.getByText("Chat needs an assistant service", { exact: true }).waitFor();
    await page
      .locator("#oakley-state", { hasText: "Not connected" })
      .waitFor({ state: "attached" });
    const overview = panel.getByRole("group", { name: "Connection overview", exact: true });
    assert.equal(
      await overview.locator("p").textContent(),
      "Not connected · needs an assistant service",
    );
    const [input, below, action] = await Promise.all(
      [
        panel.locator("#oakley-message"),
        overview,
        panel.getByRole("button", { name: "Send", exact: true }),
      ].map((part) => part.boundingBox()),
    );
    assert.ok(
      input.y + input.height <= below.y && below.y + below.height <= action.y,
      "The connection overview is right below the message box",
    );
    await notice.getByRole("link", { name: "See settings", exact: true }).focus();
    await page.keyboard.press("Enter");
    await page.waitForURL(/\/settings$/);
    await page.waitForFunction(
      () =>
        document.querySelector("#assistant-settings")?.open &&
        document.activeElement === document.querySelector("#assistant-settings > summary"),
    );
    assert.equal(
      await panel.count(),
      0,
      "See settings closes the chat and opens the Oakley section of Settings",
    );
    assert.equal(
      await page.getByRole("button", { name: "Validate selected research activity" }).count(),
      0,
    );
  });
  await test.step("Offer only what a browser can use", async () => {
    await oakley.getByText(/Browser · Chat goes to an ACORN assistant service/).waitFor();
    assert.equal(
      await oakley
        .getByRole("group", { name: "Oakley connection" })
        .getByRole("button", { name: "Local", exact: true })
        .getAttribute("aria-pressed"),
      "true",
    );
    for (const name of ["Agent", "Endpoint"])
      assert.equal(
        await oakley
          .getByRole("group", { name: "Oakley connection" })
          .getByRole("button", { name, exact: true })
          .isDisabled(),
        true,
      );
    assert.equal(
      await oakley
        .getByRole("group", { name: "Allow this agent to receive my messages and what I share" })
        .getByRole("button", { name: "ON", exact: true })
        .isDisabled(),
      true,
    );
  });
  await test.step("Keep a drafted message until a new conversation", async () => {
    await launch.click();
    for (const name of ["Send", "Cancel"])
      assert.equal(await panel.getByRole("button", { name, exact: true }).isDisabled(), true);
    await page.locator("#oakley-message").fill("A question to draft locally");
    await page.locator("#oakley-message").press("Escape");
    await page.waitForFunction(() => document.activeElement?.id === "oakley-launcher");
    assert.equal(await panel.count(), 0);
    await launch.click();
    assert.equal(await page.locator("#oakley-message").inputValue(), "A question to draft locally");
    await page.getByRole("button", { name: "New conversation" }).click();
    assert.equal(await page.locator("#oakley-message").inputValue(), "");
  });
  const setup = oakley.locator(".oakley-service-examples");
  const choose = (group, name) =>
    setup
      .getByRole("group", { name: group, exact: true })
      .getByRole("button", { name, exact: true })
      .click();
  const step = (text) => setup.locator(".oakley-setup-steps pre").filter({ hasText: text });
  const setupThemes = async (host) => {
    for (const theme of ["light", "grid", "retro", "dark"]) {
      await page.evaluate((theme) => window.acornChrome.theme.choose(theme), theme);
      await setup.screenshot({
        path: resolve(output, `${browserName}-setup-${host}-${theme}.png`),
      });
    }
  };
  // Each step's code is highlighted, and its copy button sits in the upper right corner of the block.
  const codeBlocks = async (labels) => {
    const blocks = setup.locator(".oakley-setup-steps .code-block");
    await page.waitForFunction(() =>
      [...document.querySelectorAll(".oakley-setup-steps .code-block")].every((block) =>
        block.querySelector(".token"),
      ),
    );
    assert.deepEqual(
      await blocks
        .locator("button")
        .evaluateAll((buttons) => buttons.map((button) => button.getAttribute("aria-label"))),
      labels,
    );
    assert.equal(
      await setup.locator(".oakley-setup-steps button").count(),
      labels.length,
      "Only the blocks have copy buttons",
    );
    const corners = await blocks.evaluateAll((blocks) =>
      blocks.map((block) => {
        const [outer, button] = [block, block.querySelector("button")].map((element) =>
          element.getBoundingClientRect(),
        );
        return [
          button.top - outer.top,
          outer.right - button.right,
          outer.bottom - button.bottom,
        ].map(Math.round);
      }),
    );
    assert.ok(
      corners.every(
        ([top, right, bottom]) => top >= 0 && top < 12 && right >= 0 && right < 12 && bottom >= 0,
      ),
      `Copy buttons are in the corner: ${JSON.stringify(corners)}`,
    );
    for (const [index, label] of labels.entries()) {
      await page.evaluate(() => {
        window.acornCopy = (text) => {
          window.copiedText = text;
        };
      });
      await blocks.nth(index).getByRole("button", { name: label, exact: true }).click();
      assert.equal(
        await page.evaluate(() => window.copiedText),
        await blocks.nth(index).locator("pre").textContent(),
        `${label} copies the whole block`,
      );
    }
  };
  await test.step("Explain a hosted model with acorn", async () => {
    await openSettings();
    await setup.getByText("Set up an assistant service", { exact: true }).click();
    const answers = await setup
      .getByRole("group", { name: "Answer with", exact: true })
      .locator(".choice-bar button")
      .allTextContents();
    assert.deepEqual(
      answers.map((name) => name.trim()),
      ["Ollama", "LM Studio", "Claude", "Codex", "GitHub Copilot", "OpenCode", "Hosted"],
    );
    await choose("Answer with", "Hosted");
    await choose("Run with", "acorn");
    const command = await step("acorn serve assistant").textContent();
    for (const part of [`--origin '${origin}'`, "--provider-key-file '<path to key file>'"])
      assert.ok(command.includes(part), `The command has ${part}`);
    await codeBlocks(["Copy start command"]);
    await setupThemes("acorn");
  });
  await test.step("Explain local models and installed agents", async () => {
    await choose("Answer with", "Ollama");
    assert.equal(
      await step("acorn serve assistant").textContent(),
      `acorn serve assistant --origin '${origin}'`,
      "The default setup names only this page",
    );
    await setupThemes("ollama");
    for (const [name, agent] of [
      ["Claude", "claude"],
      ["Codex", "codex"],
      ["GitHub Copilot", "copilot"],
      ["OpenCode", "opencode"],
    ]) {
      await choose("Answer with", name);
      assert.equal(
        await step("acorn serve assistant").textContent(),
        `acorn serve assistant --agent ${agent} --origin '${origin}'`,
      );
      const packages = {
        claude: "@agentclientprotocol/claude-agent-acp",
        codex: "@agentclientprotocol/codex-acp",
        copilot: "@github/copilot",
      };
      if (packages[agent])
        assert.ok(
          (await step("npm install -g").textContent()).startsWith(
            `npm install -g ${packages[agent]}\n`,
          ),
          `${name} names the package to install`,
        );
      else assert.equal(await step("npm install -g").count(), 0, `${name} needs no package`);
      if (agent !== "opencode")
        assert.equal(
          await setup
            .locator(`img[data-mark="${agent}"]`)
            .evaluate((mark) => mark.complete && mark.naturalWidth > 0),
          true,
          `${name} shows its mark`,
        );
    }
    await codeBlocks(["Copy preparation commands", "Copy start command"]);
    await setupThemes("agent");
  });
  await test.step("Fit the setup choices on narrow pages", async () => {
    const narrow = page.viewportSize();
    const cut = () =>
      setup
        .locator(".choice-bar button")
        .evaluateAll((buttons) =>
          buttons
            .filter((button) => button.scrollWidth > button.clientWidth + 1)
            .map((button) => button.textContent),
        );
    for (const width of [320, 390, 600, 768]) {
      await page.setViewportSize({ width, height: 900 });
      await page.waitForFunction(
        () =>
          new Promise((done) =>
            requestAnimationFrame(() => requestAnimationFrame(() => done(true))),
          ),
      );
      assert.equal(
        await setup.evaluate((element) => element.scrollWidth <= element.clientWidth + 1),
        true,
        `The setup choices fit a ${width} px page`,
      );
      assert.deepEqual(await cut(), [], `Every setup choice shows its whole label at ${width} px`);
    }
    await page.setViewportSize({ width: 390, height: 900 });
    await setup.screenshot({ path: resolve(output, `${browserName}-setup-agent-narrow.png`) });
    await page.setViewportSize(narrow);
  });
  await test.step("Explain a hosted model with acornd", async () => {
    await choose("Answer with", "Hosted");
    await choose("Run with", "acornd");
    await choose("Shell", "macOS/Linux");
    // These three are only as wide as their options. Their labels are on the left, or above them on a narrow page, and nothing is cut off.
    const wide = page.viewportSize();
    for (const width of [320, 390, wide.width]) {
      await page.setViewportSize({ width, height: wide.height });
      const rows = await setup.locator(".oakley-toggle-row").evaluateAll((rows) =>
        rows.map((row) => {
          const [outer, control, label] = [
            row,
            row.querySelector("[role=group]"),
            row.querySelector(".oakley-control-label"),
          ].map((part) => part.getBoundingClientRect());
          const isCut =
            [...row.querySelectorAll("button")].some(
              (button) => button.scrollWidth > button.clientWidth + 1,
            ) || Math.max(control.right, label.right) > outer.right + 1;
          return {
            isAbove: label.bottom <= control.top,
            isCut,
            isLeft: label.left < control.left && label.right <= control.left,
            isNarrow: control.width < outer.width - 1,
            name: row.querySelector("[role=group]").getAttribute("aria-label"),
          };
        }),
      );
      const expected = ["Run with", "install from", "Shell"].map((name) => ({
        isAbove: width < 480,
        isCut: false,
        isLeft: width >= 480,
        isNarrow: true,
        name,
      }));
      assert.deepEqual(rows, expected, `The setup toggles fit a ${width} px page`);
    }
    await page.setViewportSize(wide);
    const configuration = JSON.parse(await step('"assistant"').textContent());
    assert.deepEqual(configuration.assistant.origins, [origin]);
    assert.deepEqual(configuration.assistant.provider.key, { file: "<path to key file>" });
    assert.equal(
      configuration.assistant.access,
      undefined,
      "The saved settings hold no access bearer",
    );
    assert.deepEqual(configuration.daemon, { assistant: { enabled: true } });
    // Each command that starts the service is a substep with its own code block.
  });
  await test.step("List each command that starts acornd", async () => {
    const activation = () => setup.locator(".oakley-setup-substeps > li pre").allTextContents();
    const [install, status, bearer, ...others] = await activation();
    assert.deepEqual(others, []);
    assert.equal(status, "acorn daemon service-status");
    assert.match(bearer, /^cat .*assistant-access$/);
    assert.match(
      install,
      /^acorn daemon install --config .* --bundle .*$/,
      "A signed install is installed again, because it keeps its own copy of the configuration",
    );
    await setupThemes("acornd-bundle");
    await choose("install from", "Source build");
    const reloaded = await activation();
    assert.equal(reloaded.length, 3);
    for (const [index, pattern] of [
      /^acorn daemon reload --config .*$/,
      /^acorn daemon service-status --config .*$/,
      /^cat .*assistant-access$/,
    ].entries())
      assert.match(reloaded[index], pattern);
    await codeBlocks([
      "Copy settings",
      "Copy load command",
      "Copy check command",
      "Copy access bearer command",
    ]);
    await setupThemes("acornd");
    assert.equal(
      await oakley.getByLabel("Oakley service origin").inputValue(),
      "http://127.0.0.1:8787",
      "The local service is filled in",
    );
    assert.equal(
      await oakley.getByLabel("Oakley access bearer").inputValue(),
      "",
      "The page neither makes nor knows the access bearer",
    );
  });
  const sharing = oakley.getByRole("group", { name: "Share what is loaded in the workspace" });
  await test.step("Load the sample and choose what is shared", async () => {
    await setup.getByText("Set up an assistant service", { exact: true }).click();
    await press(oakley.getByRole("link", { name: "View Desktop capabilities" }));
    await page
      .getByRole("heading", { name: "Desktop features unavailable in this browser" })
      .waitFor();
    await panel.getByRole("button", { name: "Close Oakley chat" }).click();
    await page.locator('nav a[title="Home"]').click();
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await openSettings();
    await launch.click();
    await page.waitForFunction(() => document.activeElement?.id === "oakley-message"); // The chat takes the focus once it is open.
    assert.equal(await panel.locator(".oakley-validation").count(), 0);
    await sharing.getByRole("button", { name: "OFF", exact: true }).focus();
    await page.keyboard.press("Enter");
    assert.equal(
      await sharing.getByRole("button", { name: "OFF", exact: true }).getAttribute("aria-pressed"),
      "true",
    );
    await sharing.getByRole("button", { name: "ON", exact: true }).focus();
    await page.keyboard.press("Space");
    await press(oakley.getByText("Review content to share", { exact: true }));
    await oakley.locator("details pre").filter({ hasText: "completeness:" }).waitFor();
    assert.equal(await panel.getByRole("button", { name: "Send", exact: true }).isDisabled(), true);
    await press(oakley.getByText("Review content to share", { exact: true }));
  });
  await test.step("Fit the chat in each theme and size", async () => {
    for (const theme of ["dark", "light", "uswds", "grid"]) {
      await page.evaluate((theme) => window.acornChrome.theme.choose(theme), theme);
      if (theme === "light") {
        const colors = await panel
          .getByRole("button", { name: "Send", exact: true })
          .evaluate((button) => ({
            background: getComputedStyle(button).backgroundColor,
            color: getComputedStyle(button).color,
            border: getComputedStyle(button).borderColor,
          }));
        assert.deepEqual(
          colors,
          {
            background: "rgb(247, 248, 250)",
            color: "rgb(93, 101, 112)",
            border: "rgb(214, 218, 225)",
          },
          "Disabled Send uses neutral Light colors",
        );
      }
      for (const [width, height] of [
        [1440, 900],
        [390, 900],
        [390, 500],
      ]) {
        await page.setViewportSize({ width, height });
        const bounds = await panel.boundingBox();
        assert.ok(bounds.x >= 0 && bounds.x + bounds.width <= width, "Panel fits the viewport");
        const conversation = panel.locator(".oakley-chat-body");
        assert.equal(
          await conversation.evaluate((element) => element.scrollWidth <= element.clientWidth + 1),
          true,
          "Panel has no horizontal overflow",
        );
        const close = panel.getByRole("button", { name: "Close Oakley chat" });
        for (const button of [
          close,
          ...["Send", "Cancel"].map((name) => panel.getByRole("button", { name, exact: true })),
          page.getByRole("button", { name: "New conversation" }),
        ])
          assert.equal(await button.locator("svg").count(), 1);
        assert.ok(
          (await conversation.boundingBox()).height >= 100,
          "Conversation remains visible above the composer",
        );
        const fixed = [
          page.locator("#oakley-message"),
          panel.locator(".oakley-chat-composer .oakley-chat-actions"),
          close,
          launch,
        ];
        const places = () => Promise.all(fixed.map((element) => element.boundingBox()));
        const before = await places();
        await conversation.evaluate((element) => {
          element.scrollTop = element.scrollHeight;
        });
        assert.deepEqual(
          await places(),
          before,
          "Scrolling the chat keeps the input, the actions, Close and Oakley in place",
        );
        await conversation.evaluate((element) => {
          element.scrollTop = 0;
        });
        await oakley.screenshot({
          path: resolve(output, `${browserName}-${theme}-${width}x${height}-settings.png`),
        });
        await page.screenshot({
          path: resolve(output, `${browserName}-${theme}-${width}x${height}.png`),
        });
      }
    }
  });
  const transcript = panel.getByRole("log");
  const send = panel.getByRole("button", { name: "Send", exact: true });
  const allow = oakley.getByRole("group", {
    name: "Allow this agent to receive my messages and what I share",
  });
  const message = page.locator("#oakley-message");
  await test.step("Refuse a wrong bearer, then connect and consent", async () => {
    await panel.getByRole("button", { name: "Close Oakley chat" }).click();
    await page.setViewportSize({ width: 1920, height: 1080 });
    await openSettings();
    await launch.click();
    // Typing elsewhere before the message box takes the focus would land in that box.
    await page.waitForFunction(() => document.activeElement?.id === "oakley-message");
    assert.deepEqual(serviceRequests, [], "No service request before Connect");
    await oakley.getByLabel("Oakley service origin").fill(serviceOrigin + "/");
    await oakley.getByLabel("Oakley access bearer").fill("wrong-access-bearer-0123456789abcdef");
    await press(oakley.getByRole("button", { name: "Connect", exact: true }));
    await oakley.getByText("The access bearer was refused.").waitFor();
    await oakley.getByLabel("Oakley access bearer").fill(ACCESS);
    await press(oakley.getByRole("button", { name: "Connect", exact: true }));
    await oakley.getByText("Connected · fixture · fixture-1").waitFor();
    await oakley.getByText(/Deterministic test replies/).waitFor();
    assert.equal(await panel.getByRole("note", { name: "Assistant service required" }).count(), 0);
    assert.equal(await send.isDisabled(), true, "Send waits for consent");
    await oakley
      .locator(".oakley-shared-summary")
      .filter({ hasText: "70 loaded files can be shared." })
      .waitFor();
    await press(allow.getByRole("button", { name: "ON", exact: true }));
  });
  await test.step("Answer and show the grounding", async () => {
    await message.fill("fixture:general What is a research activity?");
    await send.click();
    await transcript.getByText("Fixture general reply.").waitFor();
    await message.fill("fixture:finding Why is this file flagged?");
    await send.click();
    await transcript
      .getByText(/Fixture (finding reply about diagnostic 0|cannot answer this request)\./)
      .waitFor();
    assert.equal(
      await transcript.locator(".oakley-grounding").count(),
      2,
      "Every reply shows its grounding",
    );
  });
  await test.step("Decline a proposal", async () => {
    await message.fill("fixture:proposal Suggest a fix");
    await send.click();
    const proposal = transcript.getByRole("article", {
      name: "Proposed change fixture-title-string",
    });
    await proposal.waitFor();
    await proposal.getByText(/^Applies cleanly/).waitFor();
    await proposal
      .getByRole("button", { name: "Decline proposed change fixture-title-string" })
      .click();
    await proposal.getByText("Declined. Nothing changed.").waitFor();
    assert.equal(
      await panel.getByRole("region", { name: "Review draft" }).count(),
      0,
      "Declining creates no draft",
    );
  });
  await test.step("Accept a proposal and download the draft", async () => {
    await message.fill("fixture:proposal Suggest it again");
    await send.click();
    const second = transcript
      .getByRole("article", { name: "Proposed change fixture-title-string" })
      .nth(1);
    await second
      .getByRole("button", { name: "Accept proposed change fixture-title-string" })
      .click();
    const draft = panel.getByRole("region", { name: "Review draft" });
    await draft
      .getByRole("status")
      .filter({ hasText: /^Draft (validates|does not validate) · \d+ findings$/ })
      .waitFor();
    await draft.getByText("Preview draft").click();
    const draftText = await draft.locator("pre").textContent();
    assert.match(draftText, /"title": "[^"]+ \(reviewed\)"/, "The accepted edit is in the draft");
    const fakeNative = await page.evaluate(() => {
      const saved = window.__TAURI__;
      delete window.__TAURI__;
      window.__acornSmokeTauri = saved;
      return true;
    });
    const [download] = await Promise.all([
      page.waitForEvent("download"),
      draft.getByRole("button", { name: "Download draft" }).click(),
    ]);
    const downloaded = await readFile(await download.path(), "utf8");
    assert.equal(downloaded, draftText, "The download is the reviewed draft");
    if (fakeNative)
      await page.evaluate(() => {
        window.__TAURI__ = window.__acornSmokeTauri;
      });
    assert.match(download.suggestedFilename(), /\.json$/);
    await oakley
      .getByText("Review content to share")
      .click()
      .catch(() => {});
    assert.equal(
      await oakley
        .locator("pre")
        .first()
        .evaluate((element) => element.textContent.includes("(reviewed)"))
        .catch(() => false),
      false,
      "The loaded file is unchanged",
    );
  });
  await test.step("Cancel a request, and report errors and timeouts", async () => {
    await message.fill("fixture:slow Please wait");
    await send.click();
    await panel.getByRole("status").filter({ hasText: "Oakley is thinking" }).waitFor();
    assert.equal(await mood(), "thinking", "Oakley thinks while a request runs");
    assert.equal(
      await launch
        .locator(".oakley-chat-avatar svg *")
        .evaluateAll((nodes) =>
          nodes.every((node) => getComputedStyle(node).animationName === "none"),
        ),
      true,
      "Reduced motion stops the thinking animation",
    );
    await page.waitForTimeout(300);
    await panel.getByRole("button", { name: "Cancel", exact: true }).click();
    await panel.getByText("Cancelled", { exact: true }).waitFor();
    assert.equal(await mood(), "idle", "Cancel returns Oakley to idle");
    assert.equal(
      await message.inputValue(),
      "fixture:slow Please wait",
      "Cancel keeps the message in the composer",
    );
    await message.fill("fixture:provider-error");
    await send.click();
    await panel.getByText("The model provider failed. Try again later.").waitFor();
    await message.fill("fixture:timeout");
    await send.click();
    await panel.getByText("The assistant service timed out.").waitFor({ timeout: 15000 });
    assert.equal(await mood(), "stuck", "Oakley shows that the request failed");
  });
  await test.step("Announce a reply that arrives while the chat is closed", async () => {
    await message.fill("fixture:slow Answer while closed");
    await send.click();
    await panel.getByRole("button", { name: "Close Oakley chat" }).click();
    await page.waitForFunction(
      () => document.querySelector(".oakley-dock")?.dataset.oakleyState === "news",
      null,
      { timeout: 10000 },
    );
    assert.equal(await page.locator("#oakley-state").textContent(), "New reply");
    await page.screenshot({ path: resolve(output, `${browserName}-news.png`) });
    await launch.click();
    // Typing elsewhere before the message box takes the focus would land in that box.
    await page.waitForFunction(() => document.activeElement?.id === "oakley-message");
    assert.notEqual(await mood(), "news", "Opening the chat clears news");
    await transcript.getByText("Fixture general reply.").nth(1).waitFor();
  });
  await test.step("Ask for consent again when sharing changes", async () => {
    const turnsBefore = await transcript.locator(".oakley-turn").count();
    await press(sharing.getByRole("button", { name: "OFF", exact: true }));
    assert.equal(
      await allow.getByRole("button", { name: "ON", exact: true }).getAttribute("aria-pressed"),
      "false",
      "Turning sharing off clears consent",
    );
    assert.equal(
      await transcript.locator(".oakley-turn").count(),
      turnsBefore,
      "Turning sharing off keeps the conversation",
    );
    await press(allow.getByRole("button", { name: "ON", exact: true }));
    await message.fill("fixture:general Without a file");
    await send.click();
    await transcript.getByText("Fixture general reply.").nth(2).waitFor();
  });
  await test.step("Explain that the service is gone", async () => {
    await oakley.getByLabel("Oakley service origin").fill("http://127.0.0.1:1");
    assert.equal(
      await transcript.locator(".oakley-turn").count(),
      0,
      "Changing the service origin clears the conversation",
    );
    await press(oakley.getByRole("button", { name: "Connect", exact: true }));
    await oakley.getByText(/The assistant service is unavailable/).waitFor();
    await page
      .locator("#oakley-state", { hasText: "Something went wrong" })
      .waitFor({ state: "attached" });
    const chats = serviceRequests.filter(
      (request) => request.method === "POST" && request.path === "/v1/chat",
    );
    assert.ok(chats.length >= 6);
    assert.ok(
      serviceRequests.every(
        (request) =>
          ["/v1/sessions", "/v1/chat"].includes(request.path) &&
          !request.headers.cookie &&
          !request.headers.referer,
      ),
    );
    assert.ok(
      chats.every((request) => /^Bearer [A-Za-z0-9_-]{43}$/.test(request.headers.authorization)),
      "Chat uses the session bearer",
    );
    await page.screenshot({ path: resolve(output, `${browserName}-service.png`) });
  });
  await test.step("Settle and reset the graph", async () => {
    await panel.getByRole("button", { name: "Close Oakley chat" }).click();
    await page.locator('nav a[title="Graph"]').click();
    await page.locator('.graph-svg[data-layout-settled="true"]').waitFor({ timeout: 20000 });
    const finite = await page
      .locator(".graph-node circle")
      .evaluateAll(
        (circles) =>
          circles.length > 0 &&
          circles.every((circle) =>
            ["cx", "cy"].every((name) => Number.isFinite(Number(circle.getAttribute(name)))),
          ),
      );
    assert.equal(finite, true, "The imported force module settles the rendered graph");
    await page.screenshot({ path: resolve(output, `${browserName}-graph.png`) });
    await page.locator('[data-graph-action="reset"]').click();
    await page.locator('.graph-svg[data-layout-settled="false"]').waitFor();
    await page.locator('.graph-svg[data-layout-settled="true"]').waitFor({ timeout: 20000 });
  });
  await test.step("Contact only the service and log no message", async () => {
    assert.deepEqual(await page.evaluate(() => window.nativeCalls), []);
    assert.deepEqual(
      external.filter((url) => !url.startsWith("http://127.0.0.1:1/")),
      [],
      "Only the configured service and the deliberate outage origin are contacted",
    );
    assert.deepEqual(errors, []);
    const logText = serviceLogs.join("\n");
    assert.ok(
      !logText.includes("fixture:") && !logText.includes(ACCESS),
      "Service logs carry no message or bearer",
    );
  });
});
