// Desktop Oakley with the assistant service: consent, reviewed changes and saving the approved draft.
//
// The page has Desktop's own content security policy, and `acorn serve assistant` runs with its fixture
// provider (see scripts/assistant-service.mjs). A stand-in for the native commands sends each request to that service from Node, as ACORN Desktop does
// from Rust. It records what the page asks it to save and writes no file.
import assert from "node:assert/strict";
import { checkBuild, workspace as build } from "./support/inputs.mjs";
import { desktopResponder } from "./support/server.mjs";
import { test } from "./support/test.mjs";

const ACCESS = "desktop-smoke-access-bearer-0123456789";

test("Oakley in Desktop asks the assistant service and saves only a reviewed draft", async ({
  browser,
  startAssistantService,
  startServer,
}) => {
  test.setTimeout(90_000);
  const prefix = build.prefix();
  await checkBuild(build.root, prefix);
  const origin = await startServer(await desktopResponder(build.root, prefix));
  // The origin the Desktop setup steps write. No page has it, so only a request without an origin can get through.
  const service = await startAssistantService({
    access: ACCESS,
    assistant: {
      origins: ["http://127.0.0.1:8787"],
      provider: { type: "fixture" },
      limits: { deadlineMs: 7000 },
    },
  });
  const page = await browser.newPage({
    viewport: { width: 1920, height: 1080 },
    reducedMotion: "reduce",
  });
  const errors = [];
  const external = [];
  // A browser reports this when a resize takes more than one frame. Nothing is lost.
  const benign = "ResizeObserver loop completed with undelivered notifications.";
  page.on("pageerror", (error) => {
    if (error.message !== benign) errors.push(error.message);
  });
  page.on("request", (request) => {
    if (/^https?:/.test(request.url()) && !request.url().startsWith(origin))
      external.push(request.url());
  });
  let controller = null;
  const relayed = [];
  await page.exposeFunction("nativeRelay", async (request) => {
    relayed.push(request);
    controller = new AbortController();
    const { signal } = controller;
    if (request.offline && !/^http:\/\/(127\.0\.0\.1|localhost|\[::1\])(:|$)/.test(request.origin))
      return { error: "offline" };
    const headers = {
      authorization: `Bearer ${request.bearer}`,
      "content-type": "application/json",
    };
    return fetch(request.origin + request.path, {
      method: "POST",
      redirect: "error",
      headers,
      body: JSON.stringify(request.body),
      signal,
    })
      .then(async (response) => ({
        reply: { status: response.status, body: await response.json().catch(() => null) },
      }))
      .catch(() => ({ error: signal.aborted ? "cancelled" : "unreachable" }));
  });
  await page.exposeFunction("nativeCancel", () => controller?.abort());
  // The open chat covers half of the page. At the bottom, it leaves room to scroll Settings above it.
  await page.addInitScript(() => localStorage.setItem("acorn.v1.appearance.oakley-dock", "bottom"));
  await page.addInitScript(() => {
    window.__TAURI_INTERNALS__ = {};
    window.saves = [];
    window.nativeCalls = [];
    window.notices = [];
    const commands = {
      ask_service: async ({ request }) => {
        const { error, reply } = await window.nativeRelay(request);
        if (error) throw error;
        return reply;
      },
      cancel_ask: () => window.nativeCancel(),
      companion_status: async () => "0.0.0",
      notify_person: ({ request }) =>
        new Promise((done, fail) => {
          window.notices.push(request);
          if (window.noticesFail) fail("The system did not show the notification");
          else window.clickNotice = () => done(true);
        }),
      save_draft: async (request) => {
        window.saves.push(request);
        if (typeof window.saveResult === "string") throw window.saveResult;
        return window.saveResult;
      },
    };
    window.__TAURI__ = {
      core: {
        invoke: async (name, payload) => {
          window.nativeCalls.push(name);
          if (!commands[name]) throw `No stand-in for ${name}`;
          return commands[name](payload);
        },
      },
    };
  });
  const settings = page.locator("#assistant-settings");
  const oakley = settings.locator(".oakley-settings");
  const group = (name) => oakley.getByRole("group", { name, exact: true });
  // The open chat covers part of Settings, which the keyboard still reaches.
  const press = async (control) => {
    await control.focus();
    await page.keyboard.press("Enter");
  };
  const connection = group("Oakley connection").getByRole("button");
  const panel = page.getByRole("region", { name: "Oakley metadata chat" });
  const overview = panel.getByRole("group", { name: "Connection overview", exact: true });
  const fill = async (serviceOrigin, access) => {
    await oakley.getByLabel("Oakley service origin").fill(serviceOrigin);
    await oakley.getByLabel("Oakley access bearer").fill(access);
    await press(oakley.getByRole("button", { name: "Connect", exact: true }));
  };
  await test.step("Load the sample and open the settings of Oakley", async () => {
    const opened = await page.goto(`${origin}${prefix}/home`);
    assert.match(
      opened.headers()["content-security-policy"] ?? "",
      /script-src 'sha256-/,
      "The page has the policy of Desktop",
    );
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await page.locator('nav a[title="Settings"]').click();
    await settings.waitFor();
    if (!(await settings.evaluate((node) => node.open)))
      await settings.locator(":scope > summary").click();
  });
  await test.step("Offer the connections of Desktop", async () => {
    assert.deepEqual(await connection.allInnerTexts(), ["Agent", "Endpoint", "Needle", "Service"]);
    assert.equal(
      await oakley.getByLabel("Oakley service origin").count(),
      0,
      "The service settings wait for that choice",
    );
    await page.getByRole("button", { name: "Chat with Oakley", exact: true }).click();
    await page.waitForFunction(() => document.activeElement?.id === "oakley-message");
    assert.equal(
      await panel.getByRole("note", { name: "Assistant service required" }).count(),
      0,
      "An agent needs no service",
    );
    assert.equal(
      await panel.getByRole("button", { name: "Open chat in new window", exact: true }).count(),
      1,
      "Desktop opens the chat in a window",
    );
    assert.match(
      await overview.locator("p").textContent(),
      /^Needs your OK · .+ · agent on this computer · Can share \d+ loaded files$/,
    );
  });
  await test.step("Connect to a service, also while Offline is on", async () => {
    await connection.filter({ hasText: "Service" }).focus();
    await page.keyboard.press("Enter");
    await panel.getByRole("note", { name: "Assistant service required" }).waitFor();
    await press(oakley.getByText("Set up an assistant service", { exact: true }));
    assert.equal(
      await oakley
        .locator(".oakley-setup-steps pre")
        .filter({ hasText: "acorn serve assistant" })
        .innerText(),
      "acorn serve assistant",
      "Desktop needs no settings",
    );
    assert.deepEqual(relayed, [], "Nothing is sent before Connect");
    const offline = group("Offline (local endpoints only)");
    await press(offline.getByRole("button", { name: "ON", exact: true }));
    await press(connection.filter({ hasText: "Agent" }));
    assert.match(
      await overview.locator("p").textContent(),
      /^Blocked by Offline · /,
      "The overview says why an agent cannot answer",
    );
    await press(connection.filter({ hasText: "Service" }));
    await fill("https://assistant.example.org", ACCESS);
    await oakley.getByText("Offline allows only an assistant service on this computer.").waitFor();
    await fill(service.origin, "wrong-access-bearer-0123456789abcdef");
    await oakley.getByText("The access bearer was refused.").waitFor();
    await fill(service.origin, ACCESS);
    await oakley.getByText(/^Connected · /).waitFor();
    await press(offline.getByRole("button", { name: "OFF", exact: true }));
  });
  const review = oakley.getByText("Review content to share", { exact: true });
  // What Oakley would get about the open file now.
  const shared = async () => {
    await press(review);
    const text = await oakley
      .locator("details pre")
      .filter({ hasText: "completeness:" })
      .textContent();
    await press(review);
    return text;
  };
  const before = await shared();
  const message = page.locator("#oakley-message");
  const send = panel.getByRole("button", { name: "Send", exact: true });
  const allow = () =>
    panel
      .getByRole("group", { name: "Allow Oakley to receive messages" })
      .getByRole("button", { name: "Allow", exact: true })
      .click();
  await test.step("Send after consent, and cancel a reply", async () => {
    await message.fill("fixture:general What is a research activity?");
    assert.equal(await send.isDisabled(), true, "Send waits for consent");
    await allow();
    await send.click();
    await panel.getByText("Fixture general reply.").waitFor();

    await message.fill("fixture:slow Please wait");
    await send.click();
    await panel.getByRole("status").filter({ hasText: "Oakley is thinking" }).waitFor();
    await panel.getByRole("button", { name: "Cancel", exact: true }).click();
    await panel.getByRole("alert").filter({ hasText: "Cancelled" }).waitFor();
  });
  await test.step("Notify someone who is not looking", async () => {
    // Desktop shows the notification itself, and they start on.
    assert.deepEqual(
      await page.evaluate(() => window.notices),
      [],
      "None while someone is looking",
    );
    await page.evaluate(() => {
      document.hasFocus = () => false;
    });
    await message.fill("fixture:general Away");
    await send.click();
    await page.waitForFunction(() => window.notices.length === 1);
    assert.deepEqual(await page.evaluate(() => window.notices), [
      { avatar: "smooth", text: "Your answer is ready." },
    ]);
    await panel.getByRole("button", { name: "Close Oakley chat" }).click();
    await page.locator(".oakley-dock[data-open=true]").waitFor({ state: "detached" });
    await page.waitForTimeout(1600);
    await page.evaluate(() => {
      document.hasFocus = () => true;
      window.clickNotice();
    });
    await page.locator(".oakley-dock[data-open=true]").waitFor();
    const notices = settings.getByRole("group", { name: "System notifications", exact: true });
    await notices.getByRole("button", { name: "OFF", exact: true }).click();
    await page.evaluate(() => {
      window.noticesFail = true;
    });
    await notices.getByRole("button", { name: "ON", exact: true }).click();
    await settings
      .getByRole("alert")
      .filter({ hasText: "Notifications are not available here." })
      .waitFor();
    assert.equal(
      await notices.getByRole("button", { name: "OFF", exact: true }).getAttribute("aria-pressed"),
      "true",
    );
  });
  const accept = async () => {
    await message.fill("fixture:proposal Suggest a fix");
    await send.click();
    await panel
      .getByRole("button", { name: /^Accept proposed change/ })
      .last()
      .click();
  };
  const draft = panel.getByRole("region", { name: "Review draft" });
  const save = draft.getByRole("button", { name: "Save draft", exact: true });
  const reviewed = await test.step("Review an accepted change without saving it", async () => {
    await accept();
    await draft.getByText("Preview draft").click();
    const reviewed = await draft.locator("pre").textContent();
    assert.equal(
      await draft.getByRole("button", { name: "Download draft" }).count(),
      0,
      "Desktop saves instead",
    );
    assert.deepEqual(await page.evaluate(() => window.saves), [], "Accepting saves nothing");

    return reviewed;
  });
  await test.step("Save the draft as a new file", async () => {
    await page.evaluate(() => {
      window.saveResult = null;
    });
    await save.focus();
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => window.saves.length === 1);
    await page.waitForFunction(
      () =>
        document.activeElement?.textContent?.includes("Save draft") &&
        document.activeElement.getAttribute("aria-busy") !== "true",
    );
    await page.evaluate(() => {
      window.saveResult = "That file is not the version Oakley reviewed, so it was not replaced.";
    });
    await save.click();
    await panel.getByRole("alert").filter({ hasText: "not the version Oakley reviewed" }).waitFor();
    await page.evaluate(() => {
      window.saveResult = false;
    });
    await save.click();
    await page
      .locator("#notifications")
      .getByText("Draft saved as a new file. The loaded file is unchanged.")
      .waitFor();
    assert.equal(await shared(), before, "The loaded file is unchanged so far");
    assert.equal(
      await panel.getByRole("alert").count(),
      0,
      "A later save clears the earlier error",
    );
  });
  await test.step("Keep the draft when the conversation starts again", async () => {
    // Reconnecting starts a new conversation that numbers its messages again. The draft stays, and its earlier decision does not carry over.
    await fill(service.origin, ACCESS);
    await oakley.getByText(/^Connected · /).waitFor();
    await allow();
    await message.fill("fixture:proposal Suggest a fix");
    await send.click();
    await panel.getByRole("button", { name: /^Accept proposed change .* in message 2$/ }).waitFor();
    assert.equal(
      await draft.locator("pre").textContent(),
      reviewed,
      "The draft outlives the conversation",
    );
  });
  await test.step("Save the draft over the loaded file", async () => {
    await page.evaluate(() => {
      window.saveResult = true;
    });
    await save.click();
    await page
      .locator("#notifications")
      .getByText("Draft saved. The workspace now holds the saved version.")
      .waitFor();
    await draft.waitFor({ state: "detached" });
    const saves = await page.evaluate(() => window.saves);
    assert.equal(saves.length, 4);
    for (const saved of saves) {
      assert.deepEqual(
        Object.keys(saved).sort(),
        ["content", "filename", "original"],
        "The page names no folder",
      );
      assert.equal(saved.content, reviewed);
      assert.match(saved.original, /^sha256:[0-9a-f]{64}$/);
      assert.equal(saved.original, saves[0].original);
      assert.match(saved.filename, /^[^/\\]+\.json$/);
    }
    assert.notEqual(await shared(), before, "The workspace holds the saved draft");
    assert.match(await shared(), /\(reviewed\)/);
  });
  await test.step("Keep bearers and messages where they belong", async () => {
    await press(connection.filter({ hasText: "Agent" }));
    assert.equal(await oakley.getByLabel("Oakley service origin").count(), 0);
    assert.equal(
      await page.evaluate(() => window.nativeCalls.includes("ask")),
      false,
      "No message reached an agent",
    );
    assert.deepEqual(external, [], "The page itself contacts no other host");
    const stored = await page.evaluate(() =>
      JSON.stringify([{ ...localStorage }, { ...sessionStorage }]),
    );
    assert.ok(
      relayed.length > 5 && relayed.every((request) => !stored.includes(request.bearer)),
      "No bearer is stored",
    );
    assert.ok(!service.logs.join("\n").includes(ACCESS), "The service logs no bearer");
    assert.deepEqual(errors, []);
  });
});
