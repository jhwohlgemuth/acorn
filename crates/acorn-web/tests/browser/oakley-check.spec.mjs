// "Check this answer" in Oakley's chat: one more request in which the model compares its last answer with what it read for it.
// The fixture provider cannot judge an answer, so the test puts words in its mouth and checks the page's side: what the request
// carries, when the button shows, what drops the results and which replies count as a check. The service is `acorn serve assistant` from the debug build; see scripts/assistant-service.mjs.
import assert from "node:assert/strict";
import { renderDesktopAsk, startAssistant } from "../../scripts/assistant-service.mjs";
import { todayFolder } from "../../scripts/source-name.mjs";
import { test } from "./support/test.mjs";

const ACCESS = "oakley-check-access-bearer-0123456789";
const MEASURED = "The pump runs at 40 degrees.";
const NO_MISTAKES = { text: "I found no mistakes." };
const QUESTION = "Check your last answer.";
// The browser reports this when a size observer needs one more frame; nothing is lost.
const BENIGN = "ResizeObserver loop completed with undelivered notifications.";
/** Keeps the next message to the service at `url` until `finish` gets what to do with it. `sent` is what the page sent. */
const hold = async (page, url) => {
  const arrived = Promise.withResolvers();
  const decided = Promise.withResolvers();
  await page.route(
    url,
    async (route) => {
      arrived.resolve(route.request().postDataJSON());
      const act = await decided.promise;
      await act(route);
    },
    { times: 1 },
  );
  return { finish: decided.resolve, sent: arrived.promise };
};
/** What to do with a held message: let the service answer it, with `said` in place of what its reply says. */
const reply = (said) => async (route) => {
  const response = await route.fetch();
  await route.fulfill({ response, json: { ...(await response.json()), ...said } });
};
/** The chat in a page, beside the workspace or in a tab of its own. */
const chatIn = (target) => {
  const panel = target.getByRole("region", { name: "Oakley metadata chat" });
  const composer = target.locator("#oakley-message");
  const answers = panel.locator(".oakley-turn[data-speaker=oakley]");
  const settled = () =>
    panel.getByRole("button", { name: "Cancel", exact: true, disabled: true }).waitFor();
  return {
    answers,
    button: panel.getByRole("button", { name: "Check this answer", exact: true }),
    composer,
    panel,
    question: panel.getByRole("log").getByText(QUESTION),
    settled,
    ask: async (text) => {
      const before = await answers.count();
      await composer.fill(text);
      await composer.press("Control+Enter");
      await answers.nth(before).waitFor();
      await settled();
    },
  };
};
/** Opens two notes from the computer, and resolves with the folder they are in. */
const openNotes = async (page) => {
  await page.getByRole("button", { name: "Open file or folder" }).click();
  const chooser = page.waitForEvent("filechooser");
  await page.getByRole("button", { name: "Files", exact: true }).click();
  const notes = [
    ["notes.md", `# Notes\n\n${MEASURED}\n`],
    ["plan.md", "# Plan\n"],
  ];
  const picker = await chooser;
  await picker.setFiles(
    notes.map(([name, text]) => ({
      name,
      mimeType: "text/markdown",
      buffer: Buffer.from(text),
    })),
  );
  await page.locator(".sidebar-session").filter({ hasText: "2 files" }).waitFor();
  return todayFolder(page);
};
const reading = (path) =>
  `fixture:actions ${JSON.stringify([{ name: "read_file", input: { path } }])}`;

test("Oakley checks its last answer against what it read for it", async ({
  app: { origin, prefix },
  browser,
}) => {
  test.setTimeout(120_000);
  const service = await startAssistant({
    access: ACCESS,
    assistant: {
      origins: [origin],
      provider: { type: "fixture" },
      limits: { deadlineMs: 7000, sessionRate: 500 },
    },
  });
  try {
    const messages = `${service.origin}/v1/chat`;
    const context = await browser.newContext({
      viewport: { width: 1440, height: 900 },
      reducedMotion: "reduce",
    });
    await context.addInitScript(() =>
      localStorage.setItem("acorn.v1.state.oakley.hidden", "false"),
    );
    context.setDefaultTimeout(15_000);
    const page = await context.newPage();
    const errors = [];
    const requests = [];
    const watch = (target) =>
      target.on("pageerror", ({ message }) => message !== BENIGN && errors.push(message));
    watch(page);
    page.on("request", (request) => {
      if (request.url() === messages && request.method() === "POST")
        requests.push(request.postDataJSON());
    });
    const launcher = page.locator("#oakley-launcher");
    const tree = page.locator(".loaded-tree").first();
    const chat = chatIn(page);
    const openSettings = async () => {
      await page.locator('nav a[title="Settings"]').click();
      const settings = page.locator("#assistant-settings");
      if (!(await settings.evaluate((element) => element.open)))
        await settings.locator(":scope > summary").click();
      return settings;
    };
    const allow = () => chat.panel.getByRole("button", { name: "Allow", exact: true }).click();

    await page.goto(`${origin}${prefix}/home`);
    const folder = await openNotes(page);
    const settings = await openSettings();
    await settings.getByLabel("Oakley service origin").fill(service.origin);
    await settings.getByLabel("Oakley access bearer").fill(ACCESS);
    await settings.getByRole("button", { name: "Connect", exact: true }).click();
    await settings.getByText(/^Connected · /).waitFor();
    await launcher.click();
    await allow();
    assert.equal(await chat.button.count(), 0, "Without an answer there is nothing to check");

    await test.step("A check sends the results once more, from the keyboard", async () => {
      await chat.ask(reading(`${folder}/notes.md`));
      const { steps } = requests.at(-1);
      assert.ok(steps[0].output.includes(MEASURED), "Oakley read the file");
      const held = await hold(page, messages);
      await chat.button.focus();
      await page.keyboard.press("Enter");
      const sent = await held.sent;
      assert.deepEqual(sent.steps, steps, "The check gets what the answer was based on");
      assert.deepEqual(sent.capabilities, [], "A check cannot ask for actions");
      assert.ok(sent.message.startsWith(QUESTION));
      assert.equal(sent.turns.at(-1).text, "Fixture ran 1 actions: read_file ok");
      assert.equal(await chat.button.count(), 0, "Oakley checks one thing at a time");
      await chat.question.waitFor();
      const focused = () => document.activeElement?.id === "oakley-transcript";
      await page.waitForFunction(focused);
      await held.finish(reply(NO_MISTAKES));
      await chat.answers.nth(1).waitFor();
      await chat.settled();
      assert.ok(await page.evaluate(focused), "The keyboard stays in the chat");
      assert.equal(await chat.button.count(), 0, "A check is not checked again");
    });

    await test.step("The results are not part of the conversation", async () => {
      await chat.ask("fixture:general Next");
      const { steps, turns } = requests.at(-1);
      assert.deepEqual(steps, []);
      assert.ok(!JSON.stringify(turns).includes(MEASURED));
      assert.ok(turns.at(-2).text.startsWith(QUESTION), "The check stays in the conversation");
      assert.ok(!turns.at(-1).text.includes("do not run them again"), "A check is not cut short");
      // An answer from the context alone can be checked against the context.
      const held = await hold(page, messages);
      await chat.button.click();
      assert.deepEqual((await held.sent).steps, []);
      await held.finish(reply(NO_MISTAKES));
      await chat.answers.nth(3).waitFor();
      await chat.settled();
    });

    await test.step("A check without a reply can be started again", async () => {
      await chat.ask(reading(`${folder}/notes.md`));
      const turns = await chat.panel.locator(".oakley-turn").count();
      const headers = { "Access-Control-Allow-Origin": origin };
      const failures = {
        cancelled: async (held) => {
          await chat.panel.getByRole("button", { name: "Cancel", exact: true }).click();
          await held.finish((route) => route.abort().catch(() => {}));
        },
        refused: (held) =>
          held.finish((route) =>
            route.fulfill({ status: 502, json: { error: "provider_error" }, headers }),
          ),
        unsent: (held) => held.finish((route) => route.abort()),
      };
      for (const [name, fail] of Object.entries(failures)) {
        const held = await hold(page, messages);
        await chat.button.click();
        const sent = await held.sent;
        assert.ok(sent.steps[0].output.includes(MEASURED), `${name}: the results are still there`);
        await fail(held);
        await chat.button.waitFor();
        assert.equal(await chat.panel.locator(".oakley-turn").count(), turns, name);
        assert.equal(await chat.composer.inputValue(), "", `${name}: the composer stays empty`);
      }
    });

    await test.step("A reply that checks nothing is not kept", async () => {
      await chat.ask(reading(`${folder}/notes.md`));
      const turns = await chat.panel.locator(".oakley-turn").count();
      const text = "Checking my last answer...";
      const refused = [{ name: "read_file", reason: "not_offered" }];
      for (const said of [{ text }, { text, refused }]) {
        const held = await hold(page, messages);
        await chat.button.click();
        await held.finish(reply(said));
        await chat.panel.getByText("Oakley did not check its answer.").waitFor();
        await chat.button.waitFor();
        assert.equal(await chat.panel.locator(".oakley-turn").count(), turns);
      }
      const held = await hold(page, messages);
      await chat.button.click();
      const sent = await held.sent;
      assert.ok(sent.steps[0].output.includes(MEASURED), "The results are still there");
      assert.ok(!JSON.stringify(sent.turns).includes(text), "The reply is not in the conversation");
      await held.finish(reply(NO_MISTAKES));
      await chat.button.waitFor({ state: "detached" });
      await chat.settled();
      assert.equal(await chat.panel.locator(".oakley-turn").count(), turns + 2);
    });

    await test.step("Removing a file drops what Oakley read", async () => {
      // The open chat covers the file tree.
      await launcher.click();
      await page.locator('nav a[title="Home"]').click();
      if (!(await tree.evaluate((node) => node.open)))
        await tree.locator(":scope > summary").click();
      await tree.getByRole("button", { name: "Delete notes.md", exact: true }).click();
      await page
        .locator("#file-dialog")
        .getByRole("button", { name: "Delete file", exact: true })
        .click();
      await launcher.click();
      await chat.composer.waitFor();
      await chat.button.waitFor({ state: "detached" });
    });

    await test.step("Results stay behind when sharing stops", async () => {
      await chat.ask(reading(`${folder}/plan.md`));
      await chat.button.waitFor();
      await launcher.click();
      const sharing = (await openSettings()).getByRole("group", {
        name: "Share what is loaded in the workspace",
      });
      await sharing.getByRole("button", { name: "OFF", exact: true }).click();
      await launcher.click();
      await allow();
      await chat.composer.waitFor();
      assert.equal(await chat.button.count(), 0, "Nothing that was shared before is sent");
      await chat.ask("fixture:general Without files");
      assert.equal(await chat.button.count(), 0, "Without sharing there is nothing to compare");
      await launcher.click();
      await sharing.getByRole("button", { name: "ON", exact: true }).click();
      await launcher.click();
      await allow();
    });

    await test.step("The chat's own tab can start a check", async () => {
      await chat.ask(reading(`${folder}/plan.md`));
      const opened = page.waitForEvent("popup");
      await chat.panel.getByRole("button", { name: "Open chat in new tab", exact: true }).click();
      const popup = await opened;
      watch(popup);
      let strays = 0;
      popup.on("request", (request) => (strays += Number(request.url() === messages)));
      const away = chatIn(popup);
      await away.button.waitFor();
      const before = await away.answers.count();
      const held = await hold(page, messages);
      await away.button.click();
      assert.equal((await held.sent).steps.length, 1);
      await away.button.waitFor({ state: "detached" });
      await held.finish(reply({ text: 'The results contradict "Fixture ran 1 actions".' }));
      await away.answers.nth(before).waitFor();
      await away.settled();
      assert.equal(await away.button.count(), 0);
      assert.equal(strays, 0, "Only ACORN's tab sends messages");
    });
    assert.deepEqual(errors, []);
    await context.close();
  } finally {
    await service.stop();
  }
});
test("ACORN Desktop sends a check to its agent", async ({ app: { origin, prefix }, browser }) => {
  const page = await browser.newPage({
    viewport: { width: 1440, height: 900 },
    reducedMotion: "reduce",
  });
  // The native side, as far as the chat needs it: each question waits until the test answers it.
  await page.addInitScript(() => {
    window.asked = [];
    window.__TAURI_INTERNALS__ = {};
    window.__TAURI__ = {
      core: {
        invoke: (name, payload) =>
          new Promise((answer) => {
            if (name === "ask") window.asked.push({ answer, request: payload.request });
          }),
      },
    };
  });
  await page.goto(`${origin}${prefix}/home`);
  const chat = chatIn(page);
  const folder = await openNotes(page);
  const question = async (count) => {
    await page.waitForFunction((count) => window.asked.length === count, count);
    return page.evaluate(() => window.asked.at(-1).request);
  };
  const answer = (reply) =>
    page.evaluate((text) => window.asked.at(-1).answer({ text, provenance: {} }), reply);
  await page.locator("#oakley-launcher").click();
  await chat.panel.getByRole("button", { name: "Allow", exact: true }).click();
  await chat.composer.fill("How warm does the pump run?");
  await chat.composer.press("Control+Enter");
  await question(1);
  const actions = [{ name: "read_file", input: { path: `${folder}/notes.md` } }];
  await answer(JSON.stringify({ text: "Reading.", grounding: "general", references: [], actions }));
  const { steps } = JSON.parse((await question(2)).context);
  await answer("It runs at 60 degrees.");
  await chat.button.click();
  const request = await question(3);
  const sent = JSON.parse(request.context);
  assert.ok(steps[0].output.includes(MEASURED), "Oakley read the file");
  assert.deepEqual(sent.steps, steps, "The check gets what the answer was based on");
  assert.deepEqual(sent.capabilities, [], "A check cannot ask for actions");
  assert.equal(request.turns.at(-1).text, "It runs at 60 degrees.");
  const rendered = await renderDesktopAsk({ ...request, agent: "claude" });
  assert.ok(rendered.includes(QUESTION) && rendered.includes(MEASURED), "The command accepts it");
  await answer("Checking my last answer...");
  await chat.panel.getByText("Oakley did not check its answer.").waitFor();
  await chat.button.click();
  assert.deepEqual(JSON.parse((await question(4)).context).steps, steps, "It can start again");
  await answer('"It runs at 60 degrees" is wrong. The notes say 40 degrees.');
  await chat.answers.nth(1).waitFor();
  await chat.settled();
  assert.equal(await chat.button.count(), 0, "A check is not checked again");
  await page.close();
});
