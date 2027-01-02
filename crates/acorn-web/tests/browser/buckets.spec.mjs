// Repository buckets on Home, with GitHub and GitLab mocked: adding, refreshing, removing, ACRE batches, storage modes and conflicts.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { test } from "./support/test.mjs";

const content = await readFile(
  new URL("../../assets/examples/publications.json", import.meta.url),
  "utf8",
);
const configuration = fileURLToPath(
  new URL("../../scripts/fixtures/acre-buckets.acorn.yaml", import.meta.url),
);
const acre = await readFile(configuration, "utf8");
// Repository bodies are checked against their git blob ids, so the listing carries the real ones.
const gitBlob = (text) =>
  createHash("sha1")
    .update(`blob ${Buffer.byteLength(text)}\0`)
    .update(text)
    .digest("hex");
const contentSha = gitBlob(content);
const acreSha = gitBlob(acre);
const notes = "# Notes\n\nKept beside the activity.\n";
const notesSha = gitBlob(notes);
const plan = "---\ntype: Plan\ntitle: Configured plan\n---\n\n# Configured plan\n";
const planSha = gitBlob(plan);

test("Repository buckets load, refresh, keep their edits and leave", async ({
  app: { origin, prefix },
  browser,
}) => {
  test.setTimeout(120_000);
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  page.setDefaultTimeout(15000);
  const unexpected = [],
    errors = [],
    requests = [];
  let revision = "a".repeat(40);
  let failGitLab = false;
  let serveAcre = false;
  let serveNotes = false;
  let offline = false;
  // When set, the repository at `revision` holds exactly these files (path → text).
  let fixture = null;
  // File names whose raw reads stall until `release` is called; a stalled read is then aborted.
  const stalled = new Set();
  let release = () => {};
  const raws = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.route("**/*", async (route) => {
    const url = route.request().url();
    if (url.startsWith(origin + "/")) await route.continue();
    else if (url.startsWith("https://raw.githubusercontent.com/acorn-test/bucket/")) {
      // Tokenless GitHub loads read each file at the commit from raw.githubusercontent.com.
      requests.push(url);
      raws.push(url);
      if (stalled.has(url.split("/").at(-1))) {
        await new Promise((resolve) => {
          release = resolve;
        });
        await route.abort("internetdisconnected").catch(() => {});
        return;
      }
      const fixed = fixture?.[decodeURIComponent(url.split(`/${revision}/`)[1] ?? "")];
      if (offline) await route.abort("internetdisconnected");
      else if (fixed !== undefined)
        await route.fulfill({
          status: 200,
          contentType: "text/plain",
          headers: { "Access-Control-Allow-Origin": "*" },
          body: fixed,
        });
      else
        await route.fulfill({
          status: 200,
          contentType: "text/plain",
          headers: { "Access-Control-Allow-Origin": "*" },
          body: url.endsWith("/.acorn.yaml") ? acre : url.endsWith("/notes.md") ? notes : content,
        });
    } else if (url.startsWith("https://raw.githubusercontent.com/acorn-test/planning/")) {
      requests.push(url);
      await route.fulfill({
        status: 200,
        contentType: "text/plain",
        headers: { "Access-Control-Allow-Origin": "*" },
        body: plan,
      });
    } else if (url.startsWith("https://api.github.com/repos/acorn-test/planning")) {
      // The configured wiki's repository also holds a project, which wiki scope must leave out.
      requests.push(url);
      const body = url.endsWith("/planning")
        ? { default_branch: "main" }
        : url.includes("/commits/")
          ? { sha: revision }
          : {
              tree: [
                {
                  type: "blob",
                  path: ".wiki/index.md",
                  sha: planSha,
                  size: Buffer.byteLength(plan),
                },
                {
                  type: "blob",
                  path: "project/index.json",
                  sha: contentSha,
                  size: Buffer.byteLength(content),
                },
              ],
            };
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        headers: { "Access-Control-Allow-Origin": origin },
        body: JSON.stringify(body),
      });
    } else if (
      url.startsWith("https://api.github.com/repos/acorn-test/bucket") ||
      url.startsWith("https://gitlab.com/api/v4/projects/acorn-test%2Fbucket") ||
      url === "https://gitlab.com/api/graphql"
    ) {
      requests.push(url);
      const headers = {
        "Access-Control-Allow-Origin": origin,
        "Access-Control-Allow-Headers": "authorization,accept,content-type",
        "Access-Control-Allow-Methods": "GET,POST,OPTIONS",
      };
      // GraphQL reports no project, so GitLab discovery and downloads fall back to the REST endpoints mocked below.
      const body = url.endsWith("/api/graphql")
        ? { data: { project: null } }
        : url.endsWith("/bucket") || url.endsWith("%2Fbucket")
          ? { default_branch: "main" }
          : url.includes("/commits/")
            ? { sha: revision, id: revision }
            : url.includes("/git/trees/") && fixture
              ? {
                  tree: Object.entries(fixture).map(([path, text]) => ({
                    type: "blob",
                    path,
                    sha: gitBlob(text),
                    size: Buffer.byteLength(text),
                  })),
                }
              : url.includes("/git/trees/")
                ? {
                    tree: [
                      {
                        type: "blob",
                        path: "index.json",
                        sha: contentSha,
                        size: Buffer.byteLength(content),
                      },
                      ...(serveAcre
                        ? [
                            {
                              type: "blob",
                              path: ".acorn.yaml",
                              sha: acreSha,
                              size: Buffer.byteLength(acre),
                            },
                          ]
                        : []),
                      ...(serveNotes
                        ? [
                            {
                              type: "blob",
                              path: "notes.md",
                              sha: notesSha,
                              size: Buffer.byteLength(notes),
                            },
                          ]
                        : []),
                    ],
                  }
                : url.includes(`/git/blobs/${acreSha}`)
                  ? { encoding: "base64", content: Buffer.from(acre).toString("base64") }
                  : url.includes("/git/blobs/")
                    ? { encoding: "base64", content: Buffer.from(content).toString("base64") }
                    : url.includes("/repository/tree?")
                      ? [{ type: "blob", path: "index.json" }]
                      : content;
      if (route.request().method() === "OPTIONS") await route.fulfill({ status: 204, headers });
      else if (failGitLab && url.startsWith("https://gitlab.com/"))
        await route.fulfill({ status: 500, contentType: "application/json", headers, body: "{}" });
      else
        await route.fulfill({
          status: 200,
          contentType: "application/json",
          headers,
          body: typeof body === "string" ? body : JSON.stringify(body),
        });
    } else {
      unexpected.push(url);
      await route.abort();
    }
  });
  await page.goto(`${origin}${prefix}/`);
  await page.locator(".remote-entry > summary").click();
  await page.locator(".repository-options > summary").click();
  const repository = page.getByRole("combobox", { name: "Repository or URL", exact: true });
  const reference = page.getByRole("combobox", { name: "Reference (optional)", exact: true });
  const load = page.getByRole("button", { name: "Add / refresh bucket", exact: true });
  const rows = page.locator(".bucket-source");
  const sources = page.locator(".bucket-sources");
  const persisted = async (count, revision = null) =>
    page.waitForFunction(
      async ({ count, revision }) => {
        const db = await new Promise((resolve, reject) => {
          const request = indexedDB.open("acorn.workspace", 3);
          request.onsuccess = () => resolve(request.result);
          request.onerror = () => reject(request.error);
        });
        try {
          const saved = await new Promise((resolve, reject) => {
            const request = db.transaction("state").objectStore("state").get("workspace");
            request.onsuccess = () => resolve(request.result);
            request.onerror = () => reject(request.error);
          });
          const buckets = Object.values(saved?.workspace?.buckets || {});
          return (
            buckets.length === count &&
            (!revision || buckets.some((bucket) => bucket.source.revision === revision))
          );
        } finally {
          db.close();
        }
      },
      { count, revision },
    );
  await test.step("Add a GitHub and a GitLab bucket", async () => {
    for (const [index, source] of [
      "acorn-test/bucket",
      "https://gitlab.com/acorn-test/bucket",
    ].entries()) {
      await repository.fill(source);
      await reference.fill("main");
      await load.click();
      await page
        .locator(".notifications .notification-text")
        .getByText(
          `${index + 1} buckets · ${index + 1} files · 0 entries skipped · 0 downloads unavailable.`,
          { exact: true },
        )
        .waitFor();
    }
  });
  const github = rows.filter({ hasText: "api.github.com/acorn-test/bucket" });
  const gitlab = rows.filter({ hasText: "gitlab.com/acorn-test/bucket" });
  await test.step("Show both buckets and the capacity in use", async () => {
    assert.equal(await rows.count(), 2);
    const mainSectionOrder = await page
      .locator(".remote-entry, .bucket-sources, .loaded-tree")
      .evaluateAll((elements) =>
        elements.map((element) =>
          ["remote-entry", "bucket-sources", "loaded-tree"].find((className) =>
            element.classList.contains(className),
          ),
        ),
      );
    assert.deepEqual(
      mainSectionOrder,
      ["remote-entry", "bucket-sources", "loaded-tree"],
      "Repository sources sits between repository loading and loaded files",
    );
    const mainSectionGaps = await page
      .locator(".remote-entry, .bucket-sources, .loaded-tree")
      .evaluateAll((elements) =>
        elements
          .slice(1)
          .map((element, index) =>
            Math.round(
              element.getBoundingClientRect().top - elements[index].getBoundingClientRect().bottom,
            ),
          ),
      );
    assert.deepEqual(mainSectionGaps, [16, 16], "Main-page sections share a 16px gap");
    assert.notEqual(await sources.getAttribute("open"), null, "Repository sources starts open");
    assert.equal(
      await sources.locator(":scope > summary .nav-icon").count(),
      1,
      "Repository sources has a title icon",
    );
    const capacity = sources.locator(".bucket-sources-overview progress");
    const capacityValues = sources.locator(".bucket-capacity-value");
    assert.equal(await capacity.count(), 2, "Repository capacity uses file and storage meters");
    assert.equal(
      await capacityValues.count(),
      2,
      "Repository capacity shows meter values beside their labels",
    );
    assert.equal(await capacityValues.nth(0).textContent(), "2 / 10000");
    assert.match(await capacityValues.nth(1).textContent(), /^\d+\.\d \/ 256 MiB$/);
    assert.equal(await capacity.nth(0).getAttribute("value"), "2");
    assert.equal(await capacity.nth(0).getAttribute("max"), "10000");
    assert.equal(await capacity.nth(0).getAttribute("title"), "2 / 10000");
    assert.ok(Number(await capacity.nth(1).getAttribute("value")) > 0);
    assert.equal(await capacity.nth(1).getAttribute("max"), "268435456");
    assert.match(await capacity.nth(1).getAttribute("title"), /^\d+\.\d \/ 256 MiB$/);
    assert.match(
      await github
        .locator(".bucket-source-actions")
        .evaluate((element) => getComputedStyle(element).justifyContent),
      /^(?:flex|flow)-end$/,
    );
  });
  const sourceName = (row) => row.locator(".bucket-source-identity > strong").textContent();
  const dialog = page.locator("#source-name-dialog");
  await test.step("Name, rename and collapse the sources", async () => {
    // Names: buckets start with their project's name, a second project of the same name is numbered, and a rename persists.
    assert.deepEqual([await sourceName(github), await sourceName(gitlab)], ["bucket", "bucket-2"]);
    assert.ok(
      await page
        .locator(".remote-submit")
        .evaluate((element) => element.classList.contains("primary")),
      "Add / refresh bucket is the loader's primary action",
    );
    assert.equal(
      await page.locator(".remote-loader button.primary").count(),
      1,
      "no other loader button competes with it",
    );
    await gitlab.getByRole("button", { name: "Rename…", exact: true }).click();
    assert.equal(await dialog.locator("#source-name").inputValue(), "bucket-2");
    await dialog.locator("#source-name").fill("BUCKET");
    await dialog.getByRole("button", { name: "Save name", exact: true }).click();
    await dialog.getByRole("alert").getByText("Another source is already named BUCKET.").waitFor();
    await dialog.locator("#source-name").fill("Field data");
    await page.keyboard.press("Enter");
    await dialog.waitFor({ state: "detached" });
    assert.equal(await sourceName(gitlab), "Field data");
    await page.waitForFunction(() => document.activeElement?.id === "rename-source-bucket-2");
    await sources.locator(":scope > summary").click();
    assert.equal(await sources.getAttribute("open"), null, "Repository sources can be collapsed");
    await sources.locator(":scope > summary").click();
    await page
      .locator(".sidebar-session")
      .getByText("2 activities · 2 files", { exact: true })
      .waitFor();
  });
  const selection = async () =>
    (await page.locator(".sidebar-session").getAttribute("title")).split("Selected: ")[1];
  const selected = await selection();
  await test.step("Refresh one bucket and restore both after a reload", async () => {
    await gitlab.getByRole("button", { name: "Refresh…", exact: true }).click();
    assert.match(await repository.inputValue(), /gitlab.com\/acorn-test\/bucket/);
    assert.equal(await reference.inputValue(), "main");
    revision = "b".repeat(40);
    await load.click();
    await gitlab
      .locator(".bucket-source-provenance")
      .filter({ hasText: /bbbbbbbbbbbb/ })
      .waitFor();
    assert.equal(await rows.count(), 2);
    assert.match(await github.textContent(), /aaaaaaaaaaaa/);
    assert.equal(await selection(), selected);
    await persisted(2, revision);
    await page.reload();
    await gitlab
      .locator(".bucket-source-provenance")
      .filter({ hasText: /bbbbbbbbbbbb/ })
      .waitFor();
    assert.equal(await rows.count(), 2, "Both bucket identities restore from IndexedDB");
    assert.equal(
      await sourceName(gitlab),
      "Field data",
      "A chosen name survives a refresh and a reload",
    );
  });
  const local = page.locator(".local-sources");
  await test.step("Add and remove the sample", async () => {
    // The sample joins as a local source and leaves without touching the buckets.
    await page.getByRole("button", { name: "Try Sample Data", exact: true }).click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await page.locator('nav a[title="Home"]').click();
    await local.getByText("Sample data", { exact: true }).waitFor();
    assert.equal(
      await page.locator(".bucket-sources:not(.local-sources) .bucket-source").count(),
      2,
      "The sample keeps loaded buckets",
    );
    assert.equal(
      await page.getByRole("button", { name: "Try Sample Data", exact: true }).count(),
      0,
    );
    await local.getByRole("button", { name: "Remove", exact: true }).click();
    await local.waitFor({ state: "detached" });
    assert.equal(await rows.count(), 2);
    await page.getByRole("button", { name: "Try Sample Data", exact: true }).waitFor();
    assert.equal(await selection(), selected);
  });
  await test.step("Remove one bucket", async () => {
    await gitlab.getByRole("button", { name: "Remove bucket", exact: true }).click();
    await page
      .locator(".sidebar-session")
      .getByText("1 activity · 1 file", { exact: true })
      .waitFor();
    assert.equal(await rows.count(), 1);
    assert.equal(await selection(), selected);
    await persisted(1);
    await page.reload();
    await github.waitFor();
    assert.equal(await rows.count(), 1);
  });
  await test.step("Create a project from a template and delete it", async () => {
    // So does a project created from a template, which the browser holds the only copy of.
    await page.getByRole("button", { name: /Start from template/ }).click();
    await page
      .getByRole("region", { name: "Project templates" })
      .getByRole("button", { name: /Single activity/ })
      .click();
    await page.getByRole("button", { name: "Create from template" }).click();
    await page.waitForURL(/\/review(?:\?|$)/);
    await page
      .locator(".sidebar-session")
      .getByText("2 activities · 3 files", { exact: true })
      .waitFor();
    await persisted(1);
    await page.locator('nav a[title="Home"]').click();
    await page.reload();
    await local.getByText("Single activity", { exact: true }).waitFor();
    assert.equal(
      await page.locator(".bucket-sources:not(.local-sources) .bucket-source").count(),
      1,
      "A template project keeps loaded buckets",
    );
    await page
      .locator(".saved-note")
      .getByText(/2 sources/)
      .waitFor();
    // The only copy of a project is deleted only after a second, clearly named choice.
    const asked = page.getByRole("dialog", { name: "Delete Single activity?" });
    await local.getByRole("button", { name: /^Remove/ }).click();
    await asked.waitFor();
    assert.equal(
      await page.evaluate(() => document.activeElement?.textContent),
      "Keep",
      "the safe choice has focus",
    );
    await page.keyboard.press("Escape");
    await asked.waitFor({ state: "detached" });
    await page.waitForFunction(
      () => document.activeElement?.id === "remove-source-single-activity",
    );
    await local.getByText("Single activity", { exact: true }).waitFor();
    await local.getByRole("button", { name: /^Remove/ }).click();
    await asked.getByRole("button", { name: "Delete project" }).click();
    await local.waitFor({ state: "detached" });
    assert.equal(await rows.count(), 1);
  });
  await test.step("Remove the last bucket", async () => {
    await github.getByRole("button", { name: "Remove bucket", exact: true }).click();
    await page
      .locator(".sidebar-session")
      .getByText("0 activities · 0 files", { exact: true })
      .waitFor();
    await persisted(0);
    await page.reload();
    await page
      .locator(".sidebar-session")
      .getByText("0 activities · 0 files", { exact: true })
      .waitFor();
    assert.equal(await rows.count(), 0, "Removing the final bucket persists the empty workspace");
  });
  await page.locator(".remote-entry > summary").click();
  const preview = page.getByRole("region", { name: "Configured buckets and wikis" });
  const loadConfigured = page.getByRole("button", {
    name: "Load 2 buckets and 1 wiki",
    exact: true,
  });
  await test.step("Preview an ACRE configuration from a URL and from a file", async () => {
    await page
      .getByRole("group", { name: "Load" })
      .getByRole("button", { name: "ACRE", exact: true })
      .click();
    serveAcre = true;
    await repository.fill("https://github.com/acorn-test/bucket/blob/main/.acorn.yaml");
    await page.getByRole("button", { name: "Preview ACRE configuration", exact: true }).click();
    await preview.getByText(".acorn.yaml", { exact: true }).waitFor();
    await preview.getByText("· 3 loadable · 2 not loaded").waitFor();
    serveAcre = false;
    assert.equal(await rows.count(), 0, "Previewing a configuration URL adds no bucket");
    await page.getByRole("button", { name: "Clear", exact: true }).click();
    const chooser = page.waitForEvent("filechooser");
    await page.locator("#home-source-trigger").click();
    await page
      .locator("#loader-choices")
      .getByRole("button", { name: "Files", exact: true })
      .click();
    await (await chooser).setFiles(configuration);
    await preview.getByText("acre-buckets.acorn.yaml", { exact: true }).waitFor();
    await page
      .locator('[role="status"]')
      .filter({
        hasText:
          "acre-buckets.acorn.yaml is an ACRE configuration, so it was not loaded as a file.",
      })
      .waitFor({ state: "attached" });
    assert.equal(
      await rows.count(),
      0,
      "Opening a configuration file does not load it into the workspace",
    );
    await preview.getByText("· 3 loadable · 2 not loaded").waitFor();
    assert.equal(await preview.locator('li[data-loadable="true"]').count(), 3);
    assert.match(
      await preview.locator('li[data-loadable="true"]').last().textContent(),
      /planning.*GitHub wiki.*https:\/\/github\.com\/acorn-test\/planning/,
    );
    assert.match(
      await preview.locator('li[data-loadable="false"]').last().textContent(),
      /Wiki 2.*Wiki not loaded.*Already included in github-bucket\./,
    );
    assert.match(
      await preview.locator('li[data-loadable="false"]').first().textContent(),
      /file:\.\/local-bucket.*Local paths and file: sources cannot be loaded in the browser\./,
    );
  });
  await test.step("Add nothing when one configured bucket fails", async () => {
    failGitLab = true;
    const failedStart = requests.length;
    await loadConfigured.click();
    await page
      .locator('.remote-loader [role="alert"]')
      .getByText(
        /^Loading stopped at Bucket 2 of 3: gitlab-bucket\. Nothing from this configuration was added\./,
      )
      .waitFor();
    assert.ok(
      requests
        .slice(failedStart)
        .some((url) => url.startsWith("https://api.github.com/repos/acorn-test/bucket")),
      "The first configured bucket was requested before the failure",
    );
    await page
      .locator(".sidebar-session")
      .getByText("0 activities · 0 files", { exact: true })
      .waitFor();
    assert.equal(await rows.count(), 0, "A failed batch leaves the workspace unchanged");
    await persisted(0);
  });
  await test.step("Load every configured bucket and wiki", async () => {
    failGitLab = false;
    const batchStart = requests.length;
    await loadConfigured.click();
    await page
      .locator(".notifications .notification-text")
      .getByText(
        "Loaded 3 configured entries · 3 buckets · 3 files · 0 entries skipped · 2 entries not loaded.",
        { exact: true },
      )
      .waitFor();
    await page
      .locator(".sidebar-session")
      .getByText("2 activities · 3 files", { exact: true })
      .waitFor();
    assert.equal(await rows.count(), 3);
    assert.equal(await preview.count(), 0, "A committed batch clears the preview");
    await persisted(3);
    assert.ok(
      requests
        .slice(batchStart)
        .some(
          (url) =>
            url.startsWith("https://gitlab.com/") && url.includes("/repository/commits/main"),
        ),
      "The configured GitLab revision is requested",
    );
    assert.ok(
      requests
        .slice(batchStart)
        .some((url) => url.startsWith("https://api.github.com/repos/acorn-test/bucket")),
      "The configured GitHub bucket is requested in the batch",
    );
    assert.ok(
      requests.slice(batchStart).some((url) => url.endsWith("/.wiki/index.md")),
      "The configured wiki's plan is requested",
    );
    assert.ok(
      requests.every((url) => !url.includes("/project/index.json")),
      "Projects beside the configured wiki are never requested",
    );
    assert.ok(
      requests.every((url) => !url.includes("local-bucket")),
      "The local entry is never requested",
    );
    assert.ok(requests.some((url) => url.includes("/raw?ref=" + "b".repeat(40))));
    assert.deepEqual(
      [
        await sourceName(rows.first()),
        await sourceName(rows.nth(1)),
        await sourceName(rows.nth(2)),
      ],
      ["github-bucket", "gitlab-bucket", "planning"],
      "Configured buckets use their configured names",
    );
  });
  const removeBuckets = async () => {
    for (let remaining = await rows.count(); remaining > 0; remaining -= 1) {
      await rows.first().getByRole("button", { name: "Remove bucket", exact: true }).click();
      await page.waitForFunction(
        (count) => document.querySelectorAll(".bucket-source").length === count,
        remaining - 1,
      );
    }
    await persisted(0);
  };
  const stored = () =>
    page.evaluate(async () => {
      const db = await new Promise((resolve, reject) => {
        const request = indexedDB.open("acorn.workspace", 3);
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      const all = (name) =>
        new Promise((resolve, reject) => {
          const request = db.transaction(name).objectStore(name).getAll();
          request.onsuccess = () => resolve(request.result);
          request.onerror = () => reject(request.error);
        });
      try {
        const [files, blobs, manifests] = await Promise.all([
          all("files"),
          all("blobs"),
          all("manifests"),
        ]);
        return {
          files: Object.fromEntries(
            files.map((file) => [
              file.path.split("/").slice(1).join("/"),
              file.blob ? "pointer" : file.content,
            ]),
          ),
          pointers: Object.fromEntries(
            files
              .filter((file) => file.blob)
              .map((file) => [file.path.split("/").slice(1).join("/"), file.blob]),
          ),
          blobs: blobs.length,
          modes: manifests.map((manifest) => manifest.mode),
        };
      } finally {
        db.close();
      }
    });
  const until = async (check, message) => {
    for (let attempt = 0; attempt < 100; attempt += 1) {
      const state = await stored();
      if (check(state)) return state;
      await page.waitForTimeout(100);
    }
    const state = await stored();
    assert.fail(
      `${message}: ${JSON.stringify({ ...state, files: Object.fromEntries(Object.entries(state.files).map(([path, body]) => [path, body.length > 40 ? `${body.length} chars` : body])) })}`,
    );
  };
  const keep = (row, mode) =>
    row.getByRole("group", { name: "Keep" }).getByRole("button", { name: mode, exact: true });
  const twoFiles = page.locator(".sidebar-session").getByText(/ · 2 files$/);
  await test.step("Move a bucket between storage modes and keep its edit", async () => {
    // Storage modes: load as "Fetch each visit", edit, reload online, promote to a local copy, reload offline, demote again.
    // The edit is kept locally in every mode; only a kept mode stores repository bodies.
    await removeBuckets();
    if ((await page.locator(".remote-entry").getAttribute("open")) === null)
      await page.locator(".remote-entry > summary").click();
    await page
      .getByRole("group", { name: "Load" })
      .getByRole("button", { name: "Bucket", exact: true })
      .click();
    await keep(page.locator(".remote-storage"), "Fetch each visit").click();
    serveNotes = true;
    await repository.fill("acorn-test/bucket");
    await load.click();
    await page
      .locator(".notifications .notification-text")
      .getByText("1 buckets · 2 files · 0 entries skipped · 0 downloads unavailable.", {
        exact: true,
      })
      .waitFor();
    const bucket = rows.first();
    assert.equal(
      await keep(bucket, "Fetch each visit").getAttribute("aria-pressed"),
      "true",
      "the bucket shows the mode it was loaded with",
    );
    await until(
      (state) =>
        state.modes[0] === "remote" && Object.keys(state.files).length === 0 && state.blobs === 0,
      "a remote bucket stores no body",
    );
    assert.match(await selection(), /\/index\.json$/);
    await page.locator('nav a[title="Review"]').click();
    await page.locator(".code-editor.cm-ready").first().waitFor();
    await page.locator("#content-editor").press("ControlOrMeta+End");
    await page.keyboard.insertText("\n");
    await page.locator("#tool-save:not([disabled])").click();
    const edited = await page.locator("#content").inputValue();
    assert.notEqual(edited, content);
    await until(
      (state) => state.files["index.json"] === edited && state.blobs === 0,
      "the edit is stored in the overlay",
    );
    await page.locator('nav a[title="Home"]').click();
    let fetched = raws.length;
    await page.reload();
    await twoFiles.waitFor();
    assert.deepEqual(
      raws.slice(fetched).map((url) => url.split("/").at(-1)),
      ["notes.md"],
      "a reload fetches only unchanged bodies",
    );
    await bucket.getByText(/\d+ KiB kept locally/).waitFor();
    await keep(bucket, "Keep a local copy").click();
    await until(
      (state) =>
        state.modes[0] === "saved" &&
        state.files["notes.md"] === "pointer" &&
        state.files["index.json"] === edited &&
        state.blobs === 1,
      "promotion stores every body and keeps the edit",
    );
    offline = true;
    fetched = raws.length;
    await page.reload();
    await twoFiles.waitFor();
    assert.equal(raws.length - fetched, 0, "a kept bucket reloads without the network");
    assert.equal(await page.locator(".fetch-notification").count(), 0);
    await keep(bucket, "Fetch each visit").click();
    await until(
      (state) =>
        state.modes[0] === "remote" &&
        JSON.stringify(state.files) === JSON.stringify({ "index.json": edited }) &&
        state.blobs === 0,
      "demotion collects bodies and keeps the edit",
    );
    await page.reload();
    await page
      .locator(".fetch-notification")
      .getByText(/^1 files in bucket are unavailable$/)
      .waitFor();
    await page
      .locator(".sidebar-session")
      .getByText(/ · 1 file$/)
      .waitFor();
    offline = false;
    serveNotes = false;
  });
  const readme = "# Readme\n";
  await test.step("Refresh a bucket that has a local edit", async () => {
    // Refresh with a local edit: the next commit changes the edited activity and an unedited note and keeps the readme.
    // Only the two changed bodies are fetched, the edit stays as a conflict until settled, and the note takes upstream.
    await removeBuckets();
    await page.locator(".fetch-notification").waitFor({ state: "detached" });
    const upstreamActivity = content.replace(
      "Open Methods for Watershed Observations",
      "Open Methods for Watershed Observations (revised)",
    );
    const upstreamNotes = `${notes}\nRevised upstream.\n`;
    assert.notEqual(upstreamActivity, content);
    revision = "e".repeat(40);
    fixture = { "index.json": content, "notes.md": notes, "readme.md": readme };
    if ((await page.locator(".remote-entry").getAttribute("open")) === null)
      await page.locator(".remote-entry > summary").click();
    await keep(page.locator(".remote-storage"), "Keep a local copy").click();
    await repository.fill("acorn-test/bucket");
    await load.click();
    await page
      .locator(".sidebar-session")
      .getByText(/ · 3 files$/)
      .waitFor();
    await until(
      (state) => state.modes[0] === "saved" && state.pointers["notes.md"] === gitBlob(notes),
      "the refresh fixture is saved",
    );
    await page.locator('nav a[title="Review"]').click();
    await page.locator(".code-editor.cm-ready").first().waitFor();
    await page.locator("#content-editor").press("ControlOrMeta+End");
    await page.keyboard.insertText("\n");
    await page.locator("#tool-save:not([disabled])").click();
    const mine = await page.locator("#content").inputValue();
    await until(
      (state) => state.files["index.json"] === mine,
      "the edit is saved before refreshing",
    );
    await page.locator('nav a[title="Home"]').click();
    revision = "f".repeat(40);
    fixture = { "index.json": upstreamActivity, "notes.md": upstreamNotes, "readme.md": readme };
    const fetched = raws.length;
    await rows.first().getByRole("button", { name: "Refresh…", exact: true }).click();
    await load.click();
    const conflictPanel = page.getByRole("region", { name: "Refresh conflicts" });
    await conflictPanel.getByText(/bucket-\d+\/index\.json/).waitFor();
    assert.deepEqual(
      raws
        .slice(fetched)
        .map((url) => url.split("/").at(-1))
        .sort(),
      ["index.json", "notes.md"],
      "a refresh fetches only changed bodies",
    );
    assert.equal(
      await conflictPanel.locator(".refresh-conflict").count(),
      1,
      "only the edited file whose upstream changed is a conflict",
    );
    await until(
      (state) =>
        state.pointers["notes.md"] === gitBlob(upstreamNotes) &&
        state.files["index.json"] === mine &&
        state.pointers["readme.md"] === gitBlob(readme),
      "the unedited note takes upstream and the edit stays",
    );
    await page.locator(".file-changed").first().waitFor({ state: "attached" });
    assert.deepEqual(
      await page
        .locator(".file-changed")
        .evaluateAll((marks) =>
          marks.map((mark) =>
            mark.closest("button").textContent.replace("changed locally", "").trim(),
          ),
        ),
      ["index.json"],
      "the tree marks only the edited file",
    );
    await conflictPanel.getByRole("button", { name: "Take upstream", exact: true }).click();
    await conflictPanel.waitFor({ state: "detached" });
    await until(
      (state) => state.pointers["index.json"] === gitBlob(upstreamActivity),
      "taking upstream stores the new body as a pointer",
    );
    await page.waitForFunction(() => document.querySelectorAll(".file-changed").length === 0);
  });
  await test.step("Keep the files that an interrupted fetch brought", async () => {
    // A `cached` bucket keeps fetched bodies as they arrive: its fetch stalls on one file, the visit ends, and an offline
    // reload shows the files that arrived and lists the stalled one as unavailable.
    await removeBuckets();
    revision = "1".repeat(40);
    fixture = { "index.json": content, "notes.md": notes, "readme.md": readme };
    if ((await page.locator(".remote-entry").getAttribute("open")) === null)
      await page.locator(".remote-entry > summary").click();
    await keep(page.locator(".remote-storage"), "Fetch each visit").click();
    await repository.fill("acorn-test/bucket");
    await load.click();
    await page
      .locator(".sidebar-session")
      .getByText(/ · 3 files$/)
      .waitFor();
    await until((state) => state.modes[0] === "remote", "the bucket is saved as remote");
    // Offline, the reload restores the manifest without bodies; the bucket then keeps what it fetches.
    offline = true;
    await page.reload();
    await page
      .locator(".fetch-notification")
      .getByText(/^3 files in bucket are unavailable$/)
      .waitFor();
    await keep(rows.first(), "Keep fetched files").click();
    await until(
      (state) => state.modes[0] === "cached" && Object.keys(state.files).length === 0,
      "a cached bucket without bodies stores none",
    );
    offline = false;
    stalled.add("readme.md");
    await page.reload();
    await page
      .locator(".fetch-notification")
      .getByText("Fetching bucket", { exact: true })
      .waitFor();
    await until(
      (state) =>
        state.pointers["index.json"] === contentSha && state.pointers["notes.md"] === notesSha,
      "fetched bodies are kept while the fetch is still running",
    );
    offline = true;
    release();
    stalled.clear();
    await page.reload();
    await page
      .locator(".fetch-notification")
      .getByText(/^1 files in bucket are unavailable$/)
      .waitFor();
    await page
      .locator(".sidebar-session")
      .getByText(/ · 2 files$/)
      .waitFor();
    offline = false;
    fixture = null;
  });
  assert.deepEqual(unexpected, []);
  assert.deepEqual(errors, []);
});
