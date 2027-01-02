// Graph page over a combined workspace: one GitHub bucket, one GitLab bucket and one local file that all hold the same
// relative path and project identifier. Checks identity, provenance, replacement, removal, reload and Turtle export.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { todayFolder } from "../../scripts/source-name.mjs";
import { test } from "./support/test.mjs";

const seed = JSON.parse(
  await readFile(new URL("../../assets/examples/publications.json", import.meta.url), "utf8"),
);
const path = "index.json";
/** A record that shares its path, project identifier and ORNL's ROR with every other source. */
const record = (title) => {
  const activity = structuredClone(seed);
  for (const field of ["contributors", "pid", "raid", "related"]) delete activity.meta[field];
  activity.meta.identifier = "shared-project";
  activity.meta.organizations = [seed.meta.organizations[0]];
  for (const entry of activity.logbook.entries) entry.projectId = activity.meta.identifier;
  return JSON.stringify({ ...activity, title });
};
const gitBlob = (text) =>
  createHash("sha1")
    .update(`blob ${Buffer.byteLength(text)}\0`)
    .update(text)
    .digest("hex");
const github = { revision: "a".repeat(40), content: record("GitHub activity") };
const gitlab = { revision: "b".repeat(40), content: record("GitLab activity") };

test("The graph keeps a GitHub, a GitLab and a local record at one path apart", async ({
  app: { origin, prefix },
  browser,
}) => {
  test.setTimeout(120_000);
  const page = await browser.newPage({
    viewport: { width: 1440, height: 900 },
    reducedMotion: "reduce",
    acceptDownloads: true,
  });
  page.setDefaultTimeout(20000);
  const errors = [],
    remote = [],
    unexpected = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.route("**/*", async (route) => {
    const request = route.request(),
      url = request.url();
    const headers = {
      "Access-Control-Allow-Origin": "*",
      "Access-Control-Allow-Headers": "authorization,accept,content-type",
      "Access-Control-Allow-Methods": "GET,POST,OPTIONS",
    };
    const onGitHub = url.startsWith("https://api.github.com/repos/acorn-test/bucket"),
      onGitLab = url.startsWith("https://gitlab.com/api/");
    const text = url.startsWith("https://raw.githubusercontent.com/acorn-test/bucket/")
      ? github.content
      : url.includes("/repository/files/")
        ? gitlab.content
        : null;
    if (url.startsWith(origin + "/") || !url.startsWith("http")) await route.continue();
    else if (text === null && !onGitHub && !onGitLab) {
      unexpected.push(url);
      await route.abort();
    } else {
      remote.push(url);
      const { revision } = onGitHub ? github : gitlab;
      // GraphQL reports no project, so GitLab falls back to the REST endpoints below.
      const body = url.endsWith("/api/graphql")
        ? { data: { project: null } }
        : url.includes("/commits/")
          ? { sha: revision, id: revision }
          : url.includes("/git/trees/")
            ? {
                tree: [
                  {
                    type: "blob",
                    path,
                    sha: gitBlob(github.content),
                    size: Buffer.byteLength(github.content),
                  },
                ],
              }
            : url.includes("/repository/tree?")
              ? [{ type: "blob", path }]
              : { default_branch: "main" };
      if (request.method() === "OPTIONS") await route.fulfill({ status: 204, headers });
      else
        await route.fulfill({
          status: 200,
          contentType: text === null ? "application/json" : "text/plain",
          headers,
          body: text ?? JSON.stringify(body),
        });
    }
  });
  const session = (text) =>
    page.locator(".sidebar-session").getByText(text, { exact: true }).waitFor();
  const open = async (title) => page.locator(`nav a[title="${title}"]`).click();
  const load = async (source) => {
    await page.getByRole("combobox", { name: "Repository or URL", exact: true }).fill(source);
    await page.getByRole("combobox", { name: "Reference (optional)", exact: true }).fill("main");
    await page.getByRole("button", { name: "Add / refresh bucket", exact: true }).click();
  };
  const item = (title) =>
    page
      .locator(".graph-item")
      .filter({ has: page.getByRole("button", { name: `Select ${title}`, exact: true }) });
  const showGraph = async (activities) => {
    await open("Graph");
    await page.getByRole("tab", { name: "Entities" }).click();
    await page.waitForFunction(
      (count) =>
        [...document.querySelectorAll(".graph-item .graph-kind")].filter(
          (kind) => kind.textContent === "activity",
        ).length === count,
      activities,
    );
    const kinds = await page.locator(".graph-item .graph-kind").allTextContents();
    return Object.fromEntries(
      [...new Set(kinds)]
        .sort()
        .map((kind) => [kind, kinds.filter((value) => value === kind).length]),
    );
  };
  const provenance = async (title) => {
    await page.getByRole("tab", { name: "Entities" }).click();
    await item(title).getByRole("button").focus();
    await page.keyboard.press("Enter");
    await page.locator(".graph-inspector h3").getByText(title, { exact: true }).waitFor();
    return page.locator(".graph-provenance").innerText();
  };
  const turtle = async () => {
    const download = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download Turtle" }).click();
    return readFile(await (await download).path(), "utf8");
  };
  const graphCount = async () =>
    (await page.locator(".graph-count").innerText())
      .match(/from (\d+) entities and (\d+) relationships/)
      .slice(1)
      .map(Number);

  const localName = await test.step("Load one local file and two buckets", async () => {
    await page.goto(`${origin}${prefix}/`);
    // Loading a local file replaces the workspace, while buckets join it, so the local file comes first.
    await page.getByRole("button", { name: "Open file or folder", exact: false }).click();
    const chooser = page.waitForEvent("filechooser");
    await page.getByRole("button", { name: "Files", exact: true }).click();
    await (
      await chooser
    ).setFiles([
      { name: path, mimeType: "application/json", buffer: Buffer.from(record("Local activity")) },
    ]);
    const folder = await todayFolder(page);
    await session("1 activity · 1 file");
    await open("Home");
    await page.locator(".remote-entry > summary").click();
    await page.locator(".repository-options > summary").click();
    await load("acorn-test/bucket");
    await session("2 activities · 2 files");
    await load("https://gitlab.com/acorn-test/bucket");
    await session("3 activities · 3 files");
    return folder;
  });
  const fetched = remote.length;
  await test.step("Keep equal paths and identifiers apart by source", async () => {
    // Equal paths and project identifiers stay separate per source; only the ROR joins the sources.
    assert.deepEqual(await showGraph(3), {
      activity: 3,
      identifier: 1,
      organization: 1,
      project: 3,
    });
    const details = {};
    for (const title of ["GitHub activity", "GitLab activity", "Local activity"])
      details[title] = await provenance(title);
    assert.match(details["GitHub activity"], /github[\s\S]*acorn-test\/bucket[\s\S]*index\.json/i);
    assert.match(details["GitLab activity"], /gitlab[\s\S]*acorn-test\/bucket[\s\S]*index\.json/i);
    assert.match(details["Local activity"], /local[\s\S]*index\.json/i);
    assert.equal(
      new Set(Object.values(details)).size,
      3,
      `each activity names its own source: ${JSON.stringify(details)}`,
    );
    assert.ok(
      details["GitHub activity"].includes(github.revision) &&
        details["GitLab activity"].includes(gitlab.revision),
      "remote activities name their pinned revision",
    );
  });
  await test.step("Export each entity once, without paths or revisions", async () => {
    // Every projected entity is one Turtle subject, and paths and revisions stay out of the export.
    const full = await turtle();
    const [entities, relationships] = await graphCount();
    assert.equal(
      new Set(
        full
          .trim()
          .split("\n")
          .map((line) => line.split(" ")[0]),
      ).size,
      entities,
    );
    const predicates = full.match(/<urn:acorn:graph:predicate:/g).length;
    assert.equal(
      predicates,
      relationships - 2,
      "Turtle states the shared organization's identifier once instead of once per source",
    );
    for (const hidden of [path, github.revision, gitlab.revision, localName])
      assert.ok(!full.includes(hidden), `Turtle omits ${hidden}`);
    assert.equal(remote.length, fetched, "Browsing and exporting the graph fetch nothing");
  });
  await test.step("Open the file that the inspector names", async () => {
    // The inspector opens the file it names, not another source's file at the same path.
    await provenance("GitLab activity");
    await page.getByRole("link", { name: "Open source file in Review" }).click();
    await page.getByRole("heading", { name: "Review", exact: true }).waitFor();
    await page
      .locator(".code-editor .cm-content")
      .first()
      .getByText("GitLab activity", { exact: false })
      .first()
      .waitFor();
  });
  await test.step("Replace only the source that is refreshed", async () => {
    // A refresh replaces only its own source and leaves no stale entity or selection.
    await showGraph(3);
    await provenance("GitHub activity");
    github.revision = "c".repeat(40);
    github.content = record("GitHub activity, revised");
    await open("Home");
    await page
      .locator(".bucket-source")
      .filter({ hasText: "api.github.com/acorn-test/bucket" })
      .getByRole("button", { name: "Refresh…", exact: true })
      .click();
    await page.getByRole("button", { name: "Add / refresh bucket", exact: true }).click();
    await page
      .locator(".bucket-source-provenance")
      .filter({ hasText: /cccccccccccc/ })
      .waitFor();
    assert.deepEqual(await showGraph(3), {
      activity: 3,
      identifier: 1,
      organization: 1,
      project: 3,
    });
    assert.equal(await item("GitHub activity").count(), 0, "the replaced record is gone");
    assert.equal(
      await page.locator(".graph-node.selected").count(),
      0,
      "a replaced record does not stay selected",
    );
    assert.ok((await provenance("GitHub activity, revised")).includes(github.revision));
    assert.ok(
      (await provenance("GitLab activity")).includes(gitlab.revision),
      "the other bucket keeps its revision",
    );
  });
  await test.step("Restore the sources and the selection", async () => {
    // Sources and the selection restore together.
    await page.waitForFunction(() => new URL(location.href).searchParams.has("gsel"));
    await page.reload();
    await page
      .locator(".graph-inspector h3")
      .getByText("GitLab activity", { exact: true })
      .waitFor();
    assert.deepEqual(await showGraph(3), {
      activity: 3,
      identifier: 1,
      organization: 1,
      project: 3,
    });
    await page.setViewportSize({ width: 390, height: 844 });
    assert.ok(
      await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1),
      "the combined graph fits a phone",
    );
    await page.setViewportSize({ width: 1440, height: 900 });
  });
  await test.step("Drop only the entities of a removed source", async () => {
    // Removing one source drops its entities and keeps the rest.
    const remove = async (host) => {
      await open("Home");
      await page
        .locator(".bucket-source")
        .filter({ hasText: `${host}/acorn-test/bucket` })
        .getByRole("button", { name: "Remove bucket", exact: true })
        .click();
    };
    await provenance("GitLab activity");
    await remove("gitlab.com");
    await session("2 activities · 2 files");
    assert.deepEqual(await showGraph(2), {
      activity: 2,
      identifier: 1,
      organization: 1,
      project: 2,
    });
    assert.equal(await item("GitLab activity").count(), 0);
    assert.equal(
      await page.locator(".graph-node.selected").count(),
      0,
      "a removed record does not stay selected",
    );
    await remove("api.github.com");
    await session("1 activity · 1 file");
    assert.deepEqual(await showGraph(1), {
      activity: 1,
      identifier: 1,
      organization: 1,
      project: 1,
    });
    assert.match(await turtle(), /"Local activity"/);
  });
  assert.deepEqual(unexpected, []);
  assert.deepEqual(errors, []);
});
