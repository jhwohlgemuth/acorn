// Measure how much Oakley uses of what 40 loaded files say about a question.
//
//   node scripts/qa/many_files_eval.mjs run --name Claude [--provider '{"type":"acp","agent":"claude"}'] [--only water,gaps] [--jobs 3] [--swap]
//   node scripts/qa/many_files_eval.mjs report --name Claude
//
// `run` opens the built workspace in Chromium, loads the files that many-files.json describes, connects `acorn serve assistant`
// (debug build) and asks each question in a conversation of its own. Oakley runs as it is, with every action and all its rounds.
// Without `--provider` the fixture answers, which checks the script and calls no model. Each question is kept in
// target/specialists/many-files/<name>/, and a kept one is not asked again. `--swap` asks the questions of Home on Review, and the
// other way round. `report` scores the kept ones without a model.
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { startAssistant } from "../../crates/acorn-web/scripts/assistant-service.mjs";
import { serve, workspaceResponder } from "../../crates/acorn-web/tests/browser/support/server.mjs";

const repository = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const { chromium } = createRequire(join(repository, "crates/acorn-web/package.json"))("playwright");
const ACCESS = "many-files-access-bearer-0123456789";
const DRY_RUN = 'fixture:actions [{"name":"search_files","input":{"query":"water"}},{"name":"list_files","input":{}}]';
/** Most requests to the model in one run of this program, whatever Oakley asks for. */
const MOST_CALLS = 60;
const cases = JSON.parse(await readFile(join(repository, "tests/fixtures/specialists/many-files.json"), "utf8"));

/** Numbers from 0 to 1 that are the same for the same seed (mulberry32). */
const numbers = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let mixed = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
  return ((mixed ^ (mixed >>> 14)) >>> 0) / 4294967296;
};
const fileName = (station) => `${station.toLowerCase().replaceAll(" ", "-")}.md`;
const ending = (station) => `End of the log of ${station}.`;
/** The files, and for each question its passages and decoy with their station. No station has more than one of them. */
const writeFiles = () => {
  const next = numbers(cases.seed);
  const below = (limit) => Math.floor(next() * limit);
  const pick = (list) => list[below(list.length)];
  const free = [...cases.stations];
  for (let index = free.length - 1; index > 0; index -= 1) {
    const other = below(index + 1);
    [free[index], free[other]] = [free[other], free[index]];
  }
  const questions = cases.questions.map((question) => ({
    ...question,
    passages: question.passages.map((passage) => ({ ...passage, station: free.pop() })),
    decoy: { text: question.decoy, station: free.pop() },
  }));
  const planted = new Map(
    questions.flatMap(({ passages, decoy }) => [...passages, decoy]).map(({ station, text }) => [station, text]),
  );
  const fill = (sentence) =>
    sentence
      .replaceAll("{person}", () => pick(cases.people))
      .replaceAll("{n}", () => String(2 + below(18)))
      .replaceAll("{m}", () => String(20 + below(20)))
      .replaceAll("{v}", () => (12 + next()).toFixed(1))
      .replaceAll("{wind}", () => pick(["north", "east", "south", "west"]));
  const files = cases.stations.map((station) => {
    const entries = [];
    let size = 0;
    for (let day = below(9); size < cases.bytes; day += 5 + below(9)) {
      const date = new Date(Date.UTC(2025, 0, 1 + day)).toISOString().slice(0, 10);
      const sentences = Array.from({ length: 3 + below(4) }, () => fill(pick(cases.filler)));
      entries.push({ date, sentences });
      size += sentences.join(" ").length + 18;
    }
    const text = planted.get(station);
    if (text) {
      const { sentences } = pick(entries);
      sentences.splice(below(sentences.length + 1), 0, text);
    }
    const log = entries.map(({ date, sentences }) => `## ${date}\n\n${sentences.join(" ")}`);
    return { station, name: fileName(station), text: `# ${station}\n\n${log.join("\n\n")}\n\n${ending(station)}\n` };
  });
  return { files, questions };
};
/** What Oakley had in front of it in one request: the page's context, the selected file, then the results of its actions. */
const seen = ({ context = "", source, steps = [] }) => [context, source?.content ?? "", ...steps.map(({ output }) => output)].join("\n");
const ask = async (browser, app, service, files, { id, page: place, question }, isDry, budget) => {
  const view = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: "reduce" });
  view.setDefaultTimeout(20_000);
  await view.addInitScript(() => localStorage.setItem("acorn.v1.state.oakley.hidden", "false"));
  const page = await view.newPage();
  const rounds = [];
  try {
    await page.route(`${service.origin}/v1/chat`, async (route) => {
      if (route.request().method() !== "POST") return route.continue();
      budget.calls += 1;
      if (budget.calls > MOST_CALLS) return route.abort();
      const body = route.request().postDataJSON();
      const text = seen(body);
      const started = performance.now();
      const round = {
        bytes: route.request().postDataBuffer().length,
        whole: files.filter(({ station }) => text.includes(ending(station))).map(({ station }) => station),
        planted: budget.texts.filter((planted) => text.includes(planted)),
        contextFiles: files.filter(({ station }) => (body.context ?? "").includes(ending(station))).length,
        cut: body.steps.filter(({ output }) => output.includes("save space")).length,
      };
      rounds.push(round);
      const response = await route.fetch({ timeout: 120_000 }).catch((why) => String(why));
      round.seconds = Math.round((performance.now() - started) / 100) / 10;
      if (typeof response === "string") {
        round.error = response;
        return route.abort();
      }
      const reply = await response.json();
      Object.assign(round, { status: response.status(), text: reply.text, actions: reply.actions ?? [], refused: reply.refused ?? [] });
      return route.fulfill({ response, json: reply });
    });
    await page.goto(`${app.origin}/acorn/home`);
    await page.getByRole("button", { name: "Open file or folder" }).click();
    const chooser = page.waitForEvent("filechooser");
    await page.getByRole("button", { name: "Files", exact: true }).click();
    const picker = await chooser;
    await picker.setFiles(files.map(({ name, text }) => ({ name, mimeType: "text/markdown", buffer: Buffer.from(text) })));
    await page.locator(".sidebar-session").filter({ hasText: `${files.length} files` }).waitFor();
    await page.locator('nav a[title="Settings"]').click();
    const settings = page.locator("#assistant-settings");
    if (!(await settings.evaluate((element) => element.open))) await settings.locator(":scope > summary").click();
    await settings.getByLabel("Oakley service origin").fill(service.origin);
    await settings.getByLabel("Oakley access bearer").fill(ACCESS);
    await settings.getByRole("button", { name: "Connect", exact: true }).click();
    const connected = await settings.getByText(/^Connected · /).textContent();
    await page.locator(`nav a[title="${place}"]`).click();
    await page.locator("#oakley-launcher").click();
    const panel = page.getByRole("region", { name: "Oakley metadata chat" });
    await panel.getByRole("button", { name: "Allow", exact: true }).click();
    const started = performance.now();
    await page.locator("#oakley-message").fill(isDry ? DRY_RUN : question);
    await page.locator("#oakley-message").press("Control+Enter");
    const answer = panel.locator(".oakley-turn[data-speaker=oakley]");
    const problem = panel.getByRole("alert");
    await answer.or(problem).first().waitFor({ timeout: 900_000 });
    await panel.getByRole("button", { name: "Cancel", exact: true, disabled: true }).waitFor({ timeout: 900_000 });
    const error = (await problem.count()) ? await problem.first().textContent() : undefined;
    return { id, page: place, connected, seconds: Math.round((performance.now() - started) / 1000), error, answer: error ? "" : rounds.at(-1).text, rounds };
  } finally {
    await view.close();
  }
};
/** Passages that the answer uses, those Oakley had in front of it, and decoys that the answer names. */
const score = (question, kept) => {
  const answer = kept.answer.replace(/[*`_]/g, "").toLowerCase();
  const names = (station) => [station.toLowerCase(), fileName(station)].some((name) => answer.includes(name));
  const had = new Set(kept.rounds.flatMap(({ planted }) => planted));
  return {
    passages: question.passages.map(({ kind, says, station, text }) => ({
      kind,
      station,
      had: had.has(text),
      hadAtEnd: kept.rounds.at(-1).planted.includes(text),
      used: names(station) && says.some((word) => answer.includes(word)),
    })),
    decoy: names(question.decoy.station),
  };
};
const report = async (folder, files, questions) => {
  const names = await readdir(folder).catch(() => []);
  const rows = [];
  const notes = [];
  const all = [];
  for (const question of questions.filter(({ id }) => names.includes(`${id}.json`))) {
    const kept = JSON.parse(await readFile(join(folder, `${question.id}.json`), "utf8"));
    const { passages, decoy } = score(question, kept);
    const { page } = kept;
    const whole = new Set(kept.rounds.flatMap((round) => round.whole));
    const count = (test) => passages.filter(test).length;
    all.push(...passages.map((passage) => ({ ...passage, page })));
    rows.push([
      question.id, page, `${count(({ used }) => used)} of ${passages.length}`, count(({ had }) => had),
      count(({ hadAtEnd }) => hadAtEnd), decoy ? "yes" : "no", kept.rounds.length, files.length - whole.size,
      `${Math.round(Math.max(...kept.rounds.map(({ bytes }) => bytes)) / 1024)} KiB`, kept.seconds,
    ]);
    const missed = passages.filter(({ used }) => !used).map(({ station, kind, had }) => `${station} (${kind}, ${had ? "had it" : "never had it"})`);
    notes.push(`- ${question.id}: missed ${missed.join(", ") || "none"}${kept.error ? `; error: ${kept.error}` : ""}.`);
  }
  const share = (test) => {
    const of = all.filter(test);
    return `${of.filter(({ used }) => used).length} of ${of.length}`;
  };
  const head = ["Question", "Page", "Used", "Had", "Had at the end", "Decoy named", "Rounds", "Files never whole", "Largest request", "Seconds"];
  const size = files.reduce((sum, { text }) => sum + Buffer.byteLength(text), 0);
  return [
    `- ${files.length} files, ${Math.round(size / 1024)} KiB`,
    `- **Passages used:** ${share(() => true)}; plain ${share(({ kind }) => kind === "plain")}, reworded ${share(({ kind }) => kind === "reworded")}; Home ${share(({ page }) => page === "Home")}, Review ${share(({ page }) => page === "Review")}`,
    "",
    ...[head, head.map(() => "---"), ...rows].map((row) => `| ${row.join(" | ")} |`),
    "",
    ...notes,
  ].join("\n");
};

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: {
    jobs: { type: "string", default: "3" },
    name: { type: "string" },
    only: { type: "string" },
    provider: { type: "string", default: '{"type":"fixture"}' },
    swap: { type: "boolean", default: false },
    public: { type: "string", default: join(repository, "target/dx/acorn-web/release/web/public") },
  },
});
const [action] = positionals;
if (!["report", "run"].includes(action) || !/^[\w.-]+$/.test(values.name ?? "")) throw new Error("Use run or report with --name <letters, digits, . _ ->");
const folder = join(repository, "target/specialists/many-files", values.name);
const { files, questions: written } = writeFiles();
const questions = written.map((question) => (values.swap ? { ...question, page: question.page === "Home" ? "Review" : "Home" } : question));
if (action === "run") {
  await mkdir(folder, { recursive: true });
  const provider = JSON.parse(values.provider);
  const kept = await readdir(folder);
  const waiting = questions.filter(({ id }) => !kept.includes(`${id}.json`) && (!values.only || values.only.split(",").includes(id)));
  const app = await serve(workspaceResponder(values.public, "/acorn"));
  const service = await startAssistant({ access: ACCESS, assistant: { origins: [app.origin], provider } });
  const browser = await chromium.launch();
  const budget = { calls: 0, texts: questions.flatMap(({ passages, decoy }) => [...passages, decoy].map(({ text }) => text)) };
  try {
    const work = async () => {
      for (let question = waiting.shift(); question; question = waiting.shift()) {
        const result = await ask(browser, app, service, files, question, provider.type === "fixture", budget);
        await writeFile(join(folder, `${question.id}.json`), JSON.stringify(result, null, 1));
        console.error(`${question.id}: ${result.rounds.length} calls, ${result.seconds} s${result.error ? `, ${result.error}` : ""}`);
      }
    };
    await Promise.all(Array.from({ length: Number(values.jobs) }, work));
  } finally {
    console.error(`${budget.calls} calls in this run`);
    await browser.close();
    await service.stop();
    await app.close();
  }
}
console.log(await report(folder, files, questions));
