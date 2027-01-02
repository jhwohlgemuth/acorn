// Oakley against the assistant service, `acorn serve assistant` from the debug build (see scripts/assistant-service.mjs).
//
// The fixture run checks consent, chat about the loaded data, grounding, decline/accept/download with an unchanged source,
// rejection of tampered proposals, cancellation, errors, outage, privacy, keyboard use, an accessibility
// snapshot, and unchanged WebMCP registrations. Evidence goes to target/assistant-acceptance/.
//
// Live model (opt in, never in CI): set ACORN_ASSISTANT_LIVE=1 with ACORN_ASSISTANT_BASE_URL,
// ACORN_ASSISTANT_MODEL and ACORN_ASSISTANT_PROVIDER_KEY, or with ACORN_ASSISTANT_AGENT (claude,
// codex, copilot or opencode) for an installed agent. The run records the replies instead of asserting
// fixture text.
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { checkBuild, repository, workspace as build } from "./support/inputs.mjs";
import { workspaceResponder } from "./support/server.mjs";
import { test } from "./support/test.mjs";

const live = process.env.ACORN_ASSISTANT_LIVE === "1";
const ACCESS = "assistant-smoke-access-bearer-0123456789";
const agent = process.env.ACORN_ASSISTANT_AGENT;
const model = process.env.ACORN_ASSISTANT_MODEL;
const liveProvider = agent
  ? { type: "acp", agent, ...(model ? { model } : {}) }
  : {
      type: "openai-compatible",
      baseUrl: process.env.ACORN_ASSISTANT_BASE_URL,
      model,
      ...(process.env.ACORN_ASSISTANT_PROVIDER_KEY
        ? { key: { env: "${ACORN_ASSISTANT_PROVIDER_KEY}" } }
        : {}),
    };
const provider = live ? liveProvider : { type: "fixture" };
const DISCARDED = "Oakley's reply did not match what was sent, so it was discarded.";
const PROPOSAL = /^Proposed change fixture-title-string in message \d+$/;
const ACCEPT = /^Accept proposed change fixture-title-string in message \d+$/;
const DECLINE = /^Decline proposed change fixture-title-string in message \d+$/;
const EXPLANATION =
  "Explanation only: this proposal does not apply to the shared file as it is now.";

test("Oakley chats through the assistant service and changes nothing without consent", async ({
  browser,
  browserName,
  startAssistantService,
  startServer,
}) => {
  // A live model may take 90 seconds for each of its three answers.
  test.setTimeout(live ? 480_000 : 180_000);
  const prefix = build.prefix();
  await checkBuild(build.root, prefix);
  const label = prefix || "root";
  const output = resolve(repository, "target/assistant-acceptance", label.replace(/^\//, ""));
  await mkdir(output, { recursive: true });
  const escaped = [];
  const respond = workspaceResponder(build.root, prefix, { basePathOnly: true });
  // Also records each address that is not under the base path.
  const origin = await startServer(async (url) => {
    if (!url.pathname.startsWith(`${prefix}/`)) escaped.push(url.pathname);
    return respond(url);
  });
  const service = await startAssistantService({
    access: ACCESS,
    assistant: {
      origins: [origin],
      provider,
      limits: {
        deadlineMs: live ? Number(process.env.ACORN_ASSISTANT_DEADLINE_MS || 60000) : 7000,
      },
      ...(live
        ? {
            privacyNotice:
              process.env.ACORN_ASSISTANT_PRIVACY_NOTICE ||
              "Live acceptance run against the configured model.",
          }
        : {}),
    },
  });
  const serviceOrigin = service.origin;
  const serviceLogs = service.logs;
  const evidence = { base: label, provider: provider.type, engines: {} };
  const record = { checks: [] };
  evidence.engines[browserName] = record;
  const check = (name) => {
    record.checks.push(name);
  };
  const page = await browser.newPage({
    viewport: { width: 1920, height: 1080 },
    reducedMotion: "reduce",
    acceptDownloads: true,
  });
  const errors = [];
  const external = [];
  const serviceRequests = [];
  page.on("pageerror", (error) => errors.push(error.message));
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
    // The open chat covers half of the page. At the bottom, it leaves room to scroll Settings above it.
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
    // A recording WebMCP host, so registrations can be compared before and after chat.
    window.webmcpTools = [];
    Object.defineProperty(document, "modelContext", {
      configurable: true,
      value: {
        registerTool: async (tool) => {
          window.webmcpTools.push(tool);
        },
      },
    });
  });
  const readability = () =>
    page.evaluate(async () => {
      const tool = window.webmcpTools.find((item) => item.name === "acorn_check_readability");
      const metric = tool.inputSchema.properties.metric.enum[0];
      return JSON.stringify(
        await tool.execute(
          { metric, text: "The quick brown fox jumps over the lazy dog. It was not amused." },
          {},
        ),
      );
    });
  const { readabilityBefore, toolsBefore } =
    await test.step("Register the WebMCP operations once", async () => {
      await page.goto(`${origin}${prefix}/home`);
      await page
        .locator("#webmcp-status")
        .filter({ hasText: /^WebMCP ✔ installed$/ })
        .waitFor();
      const toolsBefore = await page.evaluate(() => window.webmcpTools.map((tool) => tool.name));
      assert.ok(
        toolsBefore.length >= 10 && new Set(toolsBefore).size === toolsBefore.length,
        "WebMCP registers its bounded operations once",
      );
      assert.ok(
        toolsBefore.every((name) => name.startsWith("acorn_")) &&
          !toolsBefore.some((name) => /oakley|assistant|chat/.test(name)),
        "Oakley adds no WebMCP registration",
      );
      const readabilityBefore = await readability();
      record.webmcp = toolsBefore;
      check("webmcp-registered");

      return { readabilityBefore, toolsBefore };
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
  const reviewToggle = oakley.getByText("Review content to share", { exact: true });
  const projection = oakley.locator("details pre").filter({ hasText: "completeness:" });
  // What Oakley would get about the open file now, read again each time.
  const shared = async () => {
    await press(reviewToggle);
    const text = await projection.textContent();
    await press(reviewToggle);
    await projection.waitFor({ state: "detached" });
    return text;
  };
  await test.step("Open and close the chat with the keyboard", async () => {
    await launch.click();
    await page.waitForFunction(() => document.activeElement?.id === "oakley-message");
    const notice = panel.getByRole("note", { name: "Assistant service required" });
    await notice.getByRole("link", { name: "See settings", exact: true }).focus();
    await page.keyboard.press("Enter");
    await page.waitForURL(new RegExp(`${prefix}/settings$`));
    await page.waitForFunction(
      () =>
        document.querySelector("#assistant-settings")?.open &&
        document.activeElement === document.querySelector("#assistant-settings > summary"),
    );
    await launch.click();
    await page.locator("#oakley-message").press("Escape");
    await page.waitForFunction(() => document.activeElement?.id === "oakley-launcher");
    check("keyboard-open-close-focus-return");
  });
  await test.step("Send nothing before Connect", async () => {
    await page.locator('nav a[title="Home"]').click();
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await openSettings();
    await launch.click();
    // Typing elsewhere before the message box takes the focus would land in that box.
    await page.waitForFunction(() => document.activeElement?.id === "oakley-message");
    assert.deepEqual(serviceRequests, [], "No service request before Connect");
    check("no-request-before-connect");
  });
  const sourceBefore = await test.step("Preview what is shared", async () => {
    const sharing = oakley.getByRole("group", { name: "Share what is loaded in the workspace" });
    await sharing.getByRole("button", { name: "ON", exact: true }).focus();
    await page.keyboard.press("Space");
    await press(reviewToggle);
    await projection.waitFor();
    await press(reviewToggle);
    const sourceBefore = await shared();
    assert.match(
      sourceBefore,
      /^focus\{"?[^{]+index\.json/m,
      "The context starts with the selected file",
    );
    assert.match(sourceBefore, /^loaded\{files:70,/m, "The context counts the loaded files");
    const summary = oakley.locator(".oakley-shared-summary").first();
    record.sharedSummary = await summary.textContent();
    assert.equal(record.sharedSummary, "70 loaded files can be shared.");
    check("consent-preview-shows-the-context");

    return sourceBefore;
  });
  const transcript = panel.getByRole("log");
  const send = panel.getByRole("button", { name: "Send", exact: true });
  const message = page.locator("#oakley-message");
  const allow = oakley.getByRole("group", {
    name: "Allow this agent to receive my messages and what I share",
  });
  await test.step("Refuse a wrong bearer, then connect and consent", async () => {
    await oakley.getByLabel("Oakley service origin").fill(serviceOrigin + "/");
    await oakley.getByLabel("Oakley access bearer").fill("wrong-access-bearer-0123456789abcdef");
    await press(oakley.getByRole("button", { name: "Connect", exact: true }));
    await oakley.getByText("The access bearer was refused.").waitFor();
    await oakley.getByLabel("Oakley access bearer").fill(ACCESS);
    await press(oakley.getByRole("button", { name: "Connect", exact: true }));
    await oakley.getByText(/^Connected · /).waitFor();
    record.connected = await oakley.getByText(/^Connected · /).textContent();
    assert.equal(await send.isDisabled(), true, "Send waits for consent");
    await press(allow.getByRole("button", { name: "ON", exact: true }));
    check("bearer-refused-then-session-and-consent");
  });
  // Sends one message and waits for its chat response to be handled.
  const ask = async (text, timeout = 15000) => {
    await message.fill(text);
    const chat = (response) =>
      response.url() === `${serviceOrigin}/v1/chat` && response.request().method() === "POST";
    await Promise.all([page.waitForResponse(chat, { timeout }), send.click()]);
    await page.waitForFunction(
      () => document.querySelector(".oakley-dock")?.dataset.oakleyState !== "thinking",
      null,
      { timeout },
    );
  };

  if (live) {
    await test.step("Record the replies of a live model", async () => {
      const questions = [
        "Why is this file flagged? Cite the finding.",
        "Suggest one fix for the first finding.",
        "What is the capital of France?",
      ];
      record.live = [];
      for (const question of questions) {
        const replies = await transcript.locator(".oakley-grounding").count();
        await ask(question, 90000);
        const grounded = (await transcript.locator(".oakley-grounding").count()) > replies;
        const alert = panel.getByRole("alert");
        record.live.push({
          question,
          grounding: grounded
            ? await transcript.locator(".oakley-grounding").last().getAttribute("data-grounding")
            : null,
          reply: grounded
            ? await transcript
                .locator('.oakley-turn[data-speaker="oakley"] .oakley-turn-text')
                .last()
                .innerText()
            : null,
          failure: grounded || !(await alert.count()) ? null : await alert.first().innerText(),
        });
      }
      record.liveTranscript = await transcript.innerText();
      check("live-model-replies-recorded");
    });
  } else {
    await test.step("Answer about the open file and show the grounding", async () => {
      await ask("fixture:general What is a research activity?");
      await transcript.getByText("Fixture general reply.").waitFor();
      await ask("fixture:finding Why is this file flagged?");
      await transcript
        .getByText(/Fixture (finding reply about diagnostic 0|cannot answer this request)\./)
        .waitFor();
      assert.equal(
        await transcript.locator(".oakley-grounding").count(),
        2,
        "Every reply shows its grounding",
      );
      record.grounding = await transcript
        .locator(".oakley-grounding")
        .evaluateAll((nodes) => nodes.map((node) => node.dataset.grounding));
      check("selected-file-chat-with-grounding");
    });
    await test.step("Decline a proposal", async () => {
      await ask("fixture:proposal Suggest a fix");
      const proposal = transcript.getByRole("article", { name: PROPOSAL });
      await proposal.getByText(/^Applies cleanly/).waitFor();
      await proposal.getByRole("button", { name: DECLINE }).click();
      await proposal.getByText("Declined. Nothing changed.").waitFor();
      assert.equal(
        await panel.getByRole("region", { name: "Review draft" }).count(),
        0,
        "Declining creates no draft",
      );
      assert.equal(await shared(), sourceBefore, "Declining leaves what is loaded unchanged");
      check("decline-zero-mutation");
    });
    await test.step("Accept a proposal and download the draft", async () => {
      await ask("fixture:proposal Suggest it again");
      const second = transcript.getByRole("article", { name: PROPOSAL }).nth(1);
      await second.getByRole("button", { name: ACCEPT }).click();
      const draft = panel.getByRole("region", { name: "Review draft" });
      const draftStatus = draft
        .getByRole("status")
        .filter({ hasText: /^Draft (validates|does not validate) · \d+ findings$/ });
      await draftStatus.waitFor();
      record.draftStatus = await draftStatus.textContent();
      await draft.getByText("Preview draft").click();
      const draftText = await draft.locator("pre").textContent();
      assert.match(draftText, /"title": "[^"]+ \(reviewed\)"/, "The accepted edit is in the draft");
      await page.evaluate(() => {
        window.__acornSmokeTauri = window.__TAURI__;
        delete window.__TAURI__;
      });
      const [download] = await Promise.all([
        page.waitForEvent("download"),
        draft.getByRole("button", { name: "Download draft" }).click(),
      ]);
      const downloaded = await readFile(await download.path(), "utf8");
      await page.evaluate(() => {
        window.__TAURI__ = window.__acornSmokeTauri;
      });
      assert.equal(downloaded, draftText, "The download is the reviewed draft");
      assert.match(download.suggestedFilename(), /\.json$/);
      await writeFile(resolve(output, `${browserName}-draft.json`), downloaded);
      assert.equal(
        await shared(),
        sourceBefore,
        "What is loaded is byte-identical after accept and download",
      );
      await ask("fixture:proposal Against the unchanged source");
      await transcript
        .getByRole("article", { name: PROPOSAL })
        .nth(2)
        .getByText(/^Applies cleanly/)
        .waitFor();
      check("accept-revalidate-download-source-unchanged");
    });
    await test.step("Refuse proposals that were tampered with", async () => {
      // Tamper with genuine fixture replies in flight: the browser must refuse every one.
      let tamper = null;
      await page.route(`${serviceOrigin}/v1/chat`, async (route) => {
        if (route.request().method() !== "POST" || !tamper) return route.fallback();
        const response = await route.fetch();
        const body = await response.json();
        tamper(body.cards[0]);
        return route.fulfill({ response, json: body });
      });
      const cases = [
        [
          "stale-edit",
          (card) => {
            card.edits[0].expected = '"title": "text that is not in this file"';
          },
          "explanation",
        ],
        [
          "foreign-fingerprint",
          (card) => {
            card.fingerprint = "sha256:" + "0".repeat(64);
          },
          "explanation",
        ],
        [
          "extra-command-key",
          (card) => {
            card.command = "rm -rf /";
          },
          "discarded",
        ],
        [
          "too-many-edits",
          (card) => {
            card.edits = Array.from({ length: 9 }, () => card.edits[0]);
          },
          "discarded",
        ],
        [
          "unknown-diagnostic",
          (card) => {
            card.diagnostic = 999;
          },
          "discarded",
        ],
        [
          "oversized-replacement",
          (card) => {
            card.edits[0].replacement = "x".repeat(5000);
          },
          "discarded",
        ],
      ];
      record.tampered = {};
      for (const [name, mutate, expected] of cases) {
        const articles = await transcript.getByRole("article").count();
        const acceptButtons = await panel
          .getByRole("button", { name: /^Accept proposed change/ })
          .count();
        tamper = mutate;
        await ask(`fixture:proposal tamper ${name}`);
        tamper = null;
        if (expected === "explanation") {
          await transcript.getByRole("article").nth(articles).getByText(EXPLANATION).waitFor();
        } else {
          await panel.getByText(DISCARDED).last().waitFor();
          assert.equal(
            await transcript.getByRole("article").count(),
            articles,
            `${name}: no card is shown`,
          );
        }
        assert.equal(
          await panel.getByRole("button", { name: /^Accept proposed change/ }).count(),
          acceptButtons,
          `${name}: nothing becomes acceptable`,
        );
        record.tampered[name] = expected;
      }
      await page.unroute(`${serviceOrigin}/v1/chat`);
      assert.equal(await shared(), sourceBefore, "Tampered replies leave what is loaded unchanged");
      check("malformed-oversized-out-of-scope-proposals-refused");
    });
    await test.step("Cancel a request, and report errors and timeouts", async () => {
      await message.fill("fixture:slow Please wait");
      await send.click();
      await panel.getByRole("status").filter({ hasText: "Oakley is thinking" }).waitFor();
      assert.equal(await mood(), "thinking");
      await page.waitForTimeout(300);
      await panel.getByRole("button", { name: "Cancel", exact: true }).click();
      await panel.getByText("Cancelled", { exact: true }).waitFor();
      assert.equal(await mood(), "idle", "Cancel returns Oakley to idle");
      assert.equal(
        await message.inputValue(),
        "fixture:slow Please wait",
        "Cancel gives the message back",
      );
      await message.fill("fixture:provider-error");
      await send.click();
      await panel.getByText("The model provider failed. Try again later.").waitFor();
      await message.fill("fixture:timeout");
      await send.click();
      await panel.getByText("The assistant service timed out.").waitFor({ timeout: 15000 });
      check("cancel-provider-error-timeout");
    });
  }

  await test.step("Name the chat's controls and follow them with Tab", async () => {
    // Accessibility: record the panel's accessibility tree and check the named landmarks and controls.
    const tree = await panel.ariaSnapshot();
    await writeFile(resolve(output, `${browserName}-oakley-aria.yaml`), tree);
    for (const pattern of [
      /- log/,
      /button "Send"/,
      /button "Cancel"/,
      /button "Close Oakley chat"/,
      /textbox/,
    ])
      assert.match(tree, pattern, `Accessibility tree names ${pattern}`);
    const proposalNames = [
      ...tree.matchAll(
        /(?:article|button) "((?:Proposed|Accept proposed|Decline proposed) change [^"]+)"/g,
      ),
    ].map((match) => match[1]);
    assert.equal(
      new Set(proposalNames).size,
      proposalNames.length,
      "Every proposal and its Accept and Decline buttons have distinct names",
    );
    assert.ok(
      live || proposalNames.filter((name) => name.startsWith("Proposed")).length >= 3,
      "Repeated proposals are present to compare",
    );
    record.proposalNames = proposalNames;
    await message.focus();
    const order = [];
    for (let index = 0; index < 4; index += 1) {
      await page.keyboard.press("Tab");
      order.push(
        await page.evaluate(() => {
          const active = document.activeElement;
          const name =
            active?.getAttribute("aria-label") || active?.innerText?.trim() || active?.id;
          return active === document.body || !active
            ? "body"
            : `${active.tagName.toLowerCase()}${name ? ` "${name.slice(0, 60)}"` : ""}`;
        }),
      );
    }
    record.tabOrderFromComposer = order;
    check("accessibility-tree-and-tab-order-recorded");
  });
  if (!live) {
    await test.step("Keep the conversation when another file is opened", async () => {
      // Select another file while a reply about this one is on its way: the conversation goes on, and the proposal still
      // belongs to the file it was made for.
      const proposals = await transcript.getByRole("article", { name: PROPOSAL }).count();
      let release;
      const held = new Promise((done) => {
        release = done;
      });
      await page.route(`${serviceOrigin}/v1/chat`, async (route) => {
        await held;
        await route.continue();
      });
      await message.fill("fixture:proposal Answer late");
      await send.click();
      await panel.getByRole("status").filter({ hasText: "Oakley is thinking" }).waitFor();
      await page.locator('nav a[title="Review"]').click();
      await page.getByRole("heading", { name: "Review", exact: true }).waitFor();
      await page.locator(".loaded-tree").evaluate((tree) =>
        [tree, ...tree.querySelectorAll("details")].forEach((node) => {
          node.open = true;
        }),
      );
      await page
        .locator(".loaded-tree .file-leaf")
        .filter({ hasText: "index.md" })
        .first()
        .evaluate((leaf) => leaf.click());
      release();
      await transcript
        .getByRole("article", { name: PROPOSAL })
        .nth(proposals)
        .getByText(/^Applies cleanly/)
        .waitFor();
      await page.unroute(`${serviceOrigin}/v1/chat`);
      await openSettings();
      check("conversation-survives-a-file-change");
    });
  }

  await test.step("Keep the other tools when the service is gone", async () => {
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
    await panel.getByRole("button", { name: "Close Oakley chat" }).click();
    await page.locator('nav a[title="Graph"]').click();
    await page.locator('.graph-svg[data-layout-settled="true"]').waitFor({ timeout: 20000 });
    assert.ok(
      (await page.locator(".graph-node").count()) > 0,
      "The manual graph renders the loaded sample after an outage",
    );
    check("outage-leaves-manual-tools");
  });
  await test.step("Leave the WebMCP operations unchanged", async () => {
    const toolsAfter = await page.evaluate(() => window.webmcpTools.map((tool) => tool.name));
    assert.deepEqual(toolsAfter, toolsBefore, "WebMCP registrations are unchanged after chat");
    assert.equal(
      await readability(),
      readabilityBefore,
      "A WebMCP operation answers the same after chat",
    );
    check("webmcp-unchanged");
  });
  await test.step("Contact only the service, with no cookie or referrer", async () => {
    const chats = serviceRequests.filter(
      (request) => request.method === "POST" && request.path === "/v1/chat",
    );
    assert.ok(chats.length >= (live ? 3 : 6));
    assert.ok(
      serviceRequests.every(
        (request) =>
          ["/v1/sessions", "/v1/chat"].includes(request.path) &&
          !request.headers.cookie &&
          !request.headers.referer,
      ),
      "Only session and chat calls, without cookies or referrer",
    );
    assert.ok(
      chats.every((request) => /^Bearer [A-Za-z0-9_-]{43}$/.test(request.headers.authorization)),
      "Chat uses the session bearer",
    );
    assert.deepEqual(
      await page.evaluate(() => window.nativeCalls),
      [],
      "No native call from the browser",
    );
    assert.deepEqual(
      external.filter((url) => !url.startsWith("http://127.0.0.1:1/")),
      [],
      "Only the configured service and the deliberate outage origin are contacted",
    );
    assert.deepEqual(escaped, [], `Every page request stays under ${prefix || "/"}`);
    assert.deepEqual(errors, []);
    record.serviceRequests = serviceRequests.map(({ method, path }) => `${method} ${path}`);
    check("privacy-network-trace");
    await page.screenshot({ path: resolve(output, `${browserName}-final.png`) });
  });
  await test.step("Keep messages and keys out of the logs and the page", async () => {
    const logText = serviceLogs.join("\n");
    assert.ok(
      !logText.includes("fixture:") && !logText.includes(ACCESS),
      "Service logs carry no message or bearer",
    );
    assert.ok(
      !process.env.ACORN_ASSISTANT_PROVIDER_KEY ||
        !logText.includes(process.env.ACORN_ASSISTANT_PROVIDER_KEY),
      "Service logs carry no provider key",
    );
    const bundle = await readFile(resolve(build.root, "index.html"), "utf8");
    assert.ok(
      !/ACORN_ASSISTANT_PROVIDER_KEY|sk-[A-Za-z0-9]{20}/.test(bundle),
      "The page carries no provider key",
    );
  });
  const evidenceFile = resolve(output, live ? "live-evidence.json" : "evidence.json");
  // Runs of one engine at a time keep the other engines' latest evidence.
  const earlier = await readFile(evidenceFile, "utf8")
    .then(JSON.parse)
    .catch(() => ({ engines: {} }));
  const merged = { ...evidence, engines: { ...earlier.engines, ...evidence.engines } };
  await writeFile(evidenceFile, JSON.stringify(merged, null, 2) + "\n");
});
