// The saved workspace: restoring, deleting and failed saves, private repositories, 500 files, images and touch.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { openSampleFolder, todayFolder } from "../../scripts/source-name.mjs";
import { test } from "./support/test.mjs";

const validActivity = await readFile(
  new URL("../../assets/examples/publications.json", import.meta.url),
  "utf8",
);
const imageActivity = JSON.parse(
  await readFile(
    new URL("../../assets/examples/bucket/moonlit-bamboo-grove/index.json", import.meta.url),
    "utf8",
  ),
);
imageActivity.meta.media = [
  { caption: "Fictional cover", contentUrl: "cover.png" },
  { caption: "Missing image", contentUrl: "missing.png" },
];
const sampleSummary = "4 activities · 20 files";

test.use({ missingStatus: 404 });
test("The workspace is saved, restored and deleted with its repositories and images", async ({
  app: { origin, prefix },
  browser,
}) => {
  test.setTimeout(240_000);
  const page = await browser.newPage();
  page.setDefaultTimeout(20000);
  const moonlitProject = page
    .locator(".catalog-project")
    .filter({ hasText: "Moonlit Bamboo Grove" });
  const revision = "a".repeat(40);
  await test.step("Load the sample", async () => {
    await page.goto(`${origin}${prefix}/`);
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.locator(".sidebar-session").getByText(sampleSummary, { exact: true }).waitFor();
  });
  await test.step("Select a validated record and compare two texts", async () => {
    await page.locator('nav a[title="Review"]').click();
    const selectedSample = JSON.parse(await page.locator("#content").inputValue());
    assert.ok(selectedSample.meta.identifier, "the sample selects a validated RAD record");
    await page.locator('nav a[title="Compare"]').click();
    await page.locator("#content-editor").fill('{"title":"Before"}');
    await page.locator("#after-editor").fill('{"title":"After","x":2}');
    await page.locator(".tool-settings > summary").click();
    await page.getByRole("button", { name: "JSON Patch", exact: true }).click();
    await page.getByRole("button", { name: "Compare", exact: true }).click();
    await page.getByText("2 JSON Patch operations", { exact: true }).waitFor();
    await page.locator(".patch-operation-path").getByText("/title", { exact: true }).waitFor();
    await page.locator(".patch-operation-value").getByText("After", { exact: true }).waitFor();
    await page.locator(".patch-operation-path").getByText("/x", { exact: true }).waitFor();
    await page.locator(".patch-operation-value").getByText("2", { exact: true }).waitFor();
  });
  await test.step("Show projects as cards with their images", async () => {
    await page.locator('nav a[title="Portfolio"]').click();
    assert.equal(await page.locator(".catalog-project-grid").getAttribute("data-layout"), "list");
    await page.getByRole("button", { name: "Cards", exact: true }).click();
    assert.equal(await page.locator(".catalog-project-grid").getAttribute("data-layout"), "cards");
    const cardRows = await Promise.all([
      page.locator(".catalog-project").nth(0).boundingBox(),
      page.locator(".catalog-project").nth(1).boundingBox(),
    ]);
    assert.ok(Math.abs(cardRows[0].y - cardRows[1].y) < 5);
    const cardSpacing = await page.locator(".catalog-project-grid").evaluate((grid) => ({
      rowGap: getComputedStyle(grid).rowGap,
      columnGap: getComputedStyle(grid).columnGap,
      cardMargin: getComputedStyle(grid.querySelector(".catalog-project")).marginBottom,
    }));
    assert.equal(cardSpacing.rowGap, cardSpacing.columnGap);
    assert.equal(cardSpacing.cardMargin, "0px");
    assert.equal(
      await page
        .locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)")
        .count(),
      4,
    );
    assert.equal(await page.getByRole("status").filter({ hasText: "4 activities in" }).count(), 1);
    assert.deepEqual(await moonlitProject.locator(".catalog-keyword").allInnerTexts(), [
      "plant-science",
      "visualization",
    ]);
    assert.equal(
      await moonlitProject
        .locator("h3 button")
        .evaluate((button) => getComputedStyle(button).boxShadow),
      "none",
    );
    await page.locator(".workspace").evaluate((workspace) => {
      workspace.dataset.theme = "dark";
    });
    assert.equal(
      await moonlitProject
        .locator("h3 button")
        .evaluate((button) => getComputedStyle(button).color),
      "rgb(134, 185, 151)",
    );
    assert.equal(
      await moonlitProject
        .locator("h3 button")
        .evaluate((button) => getComputedStyle(button).textDecorationLine),
      "none",
    );
    await page.locator(".workspace").evaluate((workspace) => {
      workspace.dataset.theme = "light";
    });
    assert.equal(
      await moonlitProject
        .locator("h3 button")
        .evaluate((button) => getComputedStyle(button).color),
      "rgb(0, 102, 44)",
    );
    await page.locator(".workspace").evaluate((workspace) => {
      workspace.dataset.theme = "dark";
    });
    const projectCarousel = moonlitProject.locator(".image-carousel");
    assert.equal(await projectCarousel.locator(".carousel-slide").count(), 2);
    assert.equal(
      await projectCarousel
        .locator(".carousel-track")
        .evaluate(
          (track) =>
            Math.round(track.firstElementChild.getBoundingClientRect().width) ===
            Math.round(track.clientWidth),
        ),
      true,
    );
    await projectCarousel
      .getByRole("button", { name: /Next image for Moonlit Bamboo Grove/ })
      .click();
    await projectCarousel.locator(".carousel-count").getByText("2 / 2").waitFor();
    assert.ok(
      await projectCarousel.locator(".carousel-track").evaluate((track) => track.scrollLeft > 0),
    );
    const jadeProject = page.locator(".catalog-project").filter({ hasText: "Jade River Crossing" });
    assert.match(
      await jadeProject.locator(".carousel-slide img").getAttribute("src"),
      /project-placeholder/,
    );
    await page
      .locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)")
      .filter({ hasText: "Moonlit Bamboo Grove" })
      .click();
    const activityCarousel = page.getByRole("dialog").locator(".image-carousel");
    await activityCarousel.locator(".carousel-slide").first().waitFor();
    assert.equal(await activityCarousel.locator(".carousel-slide").count(), 2);
    await activityCarousel
      .getByRole("button", { name: /Next image for Moonlit Bamboo Grove/ })
      .click();
    await activityCarousel.locator(".carousel-count").getByText("2 / 2").waitFor();
    await page.getByRole("button", { name: "Close details" }).click();
    await moonlitProject.locator("h3 button").click();
    const projectDrawer = page.getByRole("dialog").locator(".image-carousel");
    await projectDrawer.locator(".carousel-slide").first().waitFor();
    assert.equal(await projectDrawer.locator(".carousel-slide").count(), 2);
    await page.getByRole("button", { name: "Close details" }).click();
  });
  const selectedPath = await test.step("Show projects as a list", async () => {
    await page.getByRole("button", { name: "List", exact: true }).click();
    assert.equal(await page.locator(".catalog-project-grid").getAttribute("data-layout"), "list");
    assert.deepEqual(await moonlitProject.locator(".catalog-keyword").allInnerTexts(), [
      "plant-science",
      "visualization",
    ]);
    assert.equal(
      await page
        .locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)")
        .count(),
      4,
    );
    const listRows = await Promise.all([
      page.locator(".catalog-project").nth(0).boundingBox(),
      page.locator(".catalog-project").nth(1).boundingBox(),
    ]);
    assert.ok(listRows[1].y > listRows[0].y + listRows[0].height);
    assert.ok(listRows[1].y - listRows[0].y - listRows[0].height <= 4);
    assert.equal(
      await page.getByRole("button", { name: "List", exact: true }).locator("svg").count(),
      1,
    );
    const listRowHeight = (await moonlitProject.boundingBox()).height;
    assert.ok(listRowHeight <= 80, `list row height ${listRowHeight}px`);
    assert.equal(
      await moonlitProject
        .locator("h3 button")
        .evaluate((button) => button.matches(".workspace .catalog-project h3 button")),
      true,
    );
    assert.equal(
      await moonlitProject
        .locator("h3 button")
        .evaluate((button) => getComputedStyle(button).boxShadow),
      "none",
    );
    const selectedPath = await page
      .locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)")
      .nth(1)
      .getAttribute("data-path");
    await page
      .locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)")
      .nth(1)
      .click();
    await page.getByRole("button", { name: "Close details" }).click();
    return selectedPath;
  });
  await test.step("Restore the saved workspace after a reload", async () => {
    await page.locator('nav a[title="Settings"]').click();
    await page.getByText("20 files · 4 validated activities").waitFor();
    await page.waitForFunction(() => Boolean(localStorage.getItem("acorn.workspace.v1")));
    await page.getByText("On this device", { exact: true }).waitFor();
    assert.equal(
      await page.evaluate(
        () =>
          Object.keys(JSON.parse(localStorage.getItem("acorn.workspace.v1")).workspace.validations)
            .length,
      ),
      4,
    );
    assert.equal(
      await page.evaluate(
        () => JSON.parse(localStorage.getItem("acorn.workspace.v1")).workspace.selected,
      ),
      selectedPath,
    );
    await page.route("**/assets/worker-*.js", async (route) => {
      await new Promise((resolveDelay) => setTimeout(resolveDelay, 1200));
      await route.continue();
    });
    await page.reload({ waitUntil: "domcontentloaded" });
    await page.getByText("Restoring saved workspace…").waitFor();
    assert.equal(
      await page.getByRole("button", { name: "Try Sample Data" }).count(),
      0,
      "loading controls stay hidden during restore validation",
    );
    await page.waitForFunction(
      (summary) => document.querySelector(".sidebar-session")?.innerText.includes(summary),
      sampleSummary,
    );
    await page.unroute("**/assets/worker-*.js");
    await page.locator('nav a[title="Portfolio"]').click();
    assert.equal(await page.locator(".catalog-project").count(), 4);
    assert.equal(
      await page.getByRole("status").filter({ hasText: "4 activities in 4 projects" }).count(),
      1,
    );
    assert.equal(
      await page.evaluate(
        () => JSON.parse(localStorage.getItem("acorn.workspace.v1")).workspace.selected,
      ),
      selectedPath,
      "The selected activity survives a reload",
    );
  });
  await test.step("Delete all data", async () => {
    await page.locator('nav a[title="Settings"]').click();
    await page.getByRole("button", { name: "Delete all data" }).click();
    await page.waitForFunction(
      () =>
        !localStorage.getItem("acorn.workspace.v1") &&
        !localStorage.getItem("acorn.workspace-consent.v1"),
    );
    await page.reload();
    await page
      .locator(".sidebar-session")
      .getByText("0 activities · 0 files", { exact: true })
      .waitFor();
  });
  await test.step("Show the logos of the technologies", async () => {
    await page.locator('nav a[title="About"]').click();
    const driverLogo = page
      .locator(".technology-card")
      .filter({ hasText: "Driver.js" })
      .locator("img");
    await driverLogo.waitFor();
    await driverLogo.evaluate((image) => image.decode());
    assert.equal(
      await driverLogo.evaluate((image) => image.complete && image.naturalWidth > 0),
      true,
    );
    assert.match(await driverLogo.getAttribute("src"), /javascript-logo/);
    await page.locator(".technology-card").filter({ hasText: "WebMCP" }).locator("svg").waitFor();
  });
  await test.step("Load a GitHub repository with a token and without one", async () => {
    await page.locator('nav a[title="Home"]').click();
    await page.locator(".remote-entry > summary").click();
    await page.getByRole("combobox", { name: "Repository or URL" }).fill("owner/repo");
    await page.locator("#repository-token").fill("browser-test-secret");
    await page.getByRole("button", { name: "Save token for github.com", exact: true }).click();
    await page.getByText("Token •••••••• stored for github.com.").waitFor();
    assert.equal(await page.locator("#repository-token").inputValue(), "");
    const requests = [];
    await page.route("https://api.github.com/repos/owner/repo**", async (route) => {
      const request = route.request();
      requests.push({ url: request.url(), method: request.method(), headers: request.headers() });
      const headers = {
        "Access-Control-Allow-Origin": origin,
        "Access-Control-Allow-Headers": "authorization,accept",
        "Access-Control-Allow-Methods": "GET,OPTIONS",
      };
      if (request.method() === "OPTIONS") {
        await route.fulfill({ status: 204, headers });
        return;
      }
      const url = request.url();
      const body = url.endsWith("/owner/repo")
        ? { default_branch: "main" }
        : url.endsWith("/commits/main")
          ? { sha: revision }
          : // The git blob id of "{}", which the loader checks the body against.
            url.includes("/git/trees/")
            ? {
                tree: [
                  {
                    type: "blob",
                    path: "rad.json",
                    sha: "9e26dfeeb6e641a33dae4961196235bdb965b21b",
                  },
                ],
              }
            : { encoding: "base64", content: "e30=" };
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        headers,
        body: JSON.stringify(body),
      });
    });
    // Without a token GitHub files are read at the commit from raw.githubusercontent.com.
    await page.route("https://raw.githubusercontent.com/owner/repo/**", async (route) => {
      requests.push({
        url: route.request().url(),
        method: route.request().method(),
        headers: route.request().headers(),
      });
      await route.fulfill({
        status: 200,
        contentType: "text/plain",
        headers: { "Access-Control-Allow-Origin": "*" },
        body: "{}",
      });
    });
    await page.getByRole("button", { name: "Load bucket" }).click();
    await page
      .locator(".notifications .notification-text")
      .getByText(/\d+ buckets · .+ files ·/)
      .waitFor();
    await page.locator(".home").getByRole("link", { name: "Explore Portfolio" }).waitFor();
    assert.equal(
      await page.locator(".home").getByRole("link", { name: "Explore Portfolio" }).count(),
      1,
    );
    assert.ok(
      requests
        .filter((request) => request.method === "GET")
        .every(
          (request) =>
            request.headers.authorization === "Bearer browser-test-secret" &&
            !request.url.includes("browser-test-secret"),
        ),
    );
    await page.getByRole("button", { name: "Remove token" }).click();
    assert.equal(await page.evaluate(() => window.acornRemote.credentialStatus()), "");
    requests.length = 0;
    await page.getByRole("button", { name: "Load bucket" }).click();
    await page
      .locator(".notifications .notification-text")
      .getByText(/\d+ buckets · .+ files ·/)
      .waitFor();
    assert.ok(
      requests
        .filter((request) => request.method === "GET")
        .every((request) => !request.headers.authorization),
    );
  });
  await test.step("Load private GitLab projects with a token", async () => {
    const gitlabRequests = [];
    await page.route("https://code.ornl.gov/api/v4/projects/group%2F**", async (route) => {
      const request = route.request();
      gitlabRequests.push({
        url: request.url(),
        method: request.method(),
        headers: request.headers(),
        redirect: request.redirectedFrom(),
      });
      const headers = {
        "Access-Control-Allow-Origin": origin,
        "Access-Control-Allow-Headers": "authorization,accept",
        "Access-Control-Allow-Methods": "GET,OPTIONS",
      };
      if (request.method() === "OPTIONS") {
        await route.fulfill({ status: 204, headers });
        return;
      }
      if (request.headers().authorization !== "Bearer gitlab-test-secret") {
        await route.fulfill({ status: 403, headers });
        return;
      }
      const url = request.url();
      const body = /\/group%2F(?:repo|other)$/.test(url)
        ? { default_branch: "main" }
        : url.includes("/repository/commits/")
          ? { id: revision }
          : url.includes("/repository/tree?")
            ? [{ type: "blob", path: "rad.json" }]
            : validActivity;
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        headers,
        body: typeof body === "string" ? body : JSON.stringify(body),
      });
    });
    await page
      .getByRole("combobox", { name: "Repository or URL" })
      .fill("https://code.ornl.gov/group/repo");
    await page.getByRole("button", { name: "Load bucket" }).click();
    await page
      .getByRole("alert")
      .filter({ hasText: /denied access \(403\)/i })
      .waitFor();
    await page.locator("#repository-token").fill("gitlab-test-secret");
    await page.getByRole("button", { name: "Save token for code.ornl.gov", exact: true }).click();
    await page.getByText("Token •••••••• stored for code.ornl.gov.").waitFor();
    await page.getByRole("button", { name: "Load bucket" }).click();
    await page
      .locator(".notifications .notification-text")
      .getByText(/\d+ buckets · .+ files ·/)
      .waitFor();
    assert.ok(
      gitlabRequests.some(
        (request) =>
          request.method === "GET" && request.headers.authorization === "Bearer gitlab-test-secret",
      ),
    );
    assert.ok(
      gitlabRequests
        .filter((request) => request.method === "GET" && request.headers.authorization)
        .every((request) => !request.url.includes("gitlab-test-secret") && !request.redirect),
    );
    gitlabRequests.length = 0;
    await page
      .getByRole("combobox", { name: "Repository or URL" })
      .fill("https://code.ornl.gov/group/other");
    await page.getByRole("button", { name: "Load bucket" }).click();
    await page
      .locator(".notifications .notification-text")
      .getByText(/\d+ buckets · .+ files ·/)
      .waitFor();
    assert.ok(
      gitlabRequests.some(
        (request) =>
          request.url.includes("group%2Fother") &&
          request.method === "GET" &&
          request.headers.authorization === "Bearer gitlab-test-secret",
      ),
      "the app token loads a second project",
    );
  });
  await test.step("Keep a repository after a reload and forget its token", async () => {
    await page
      .getByRole("combobox", { name: "Repository or URL" })
      .fill("https://code.ornl.gov/group/repo");
    await page.getByRole("button", { name: "Load bucket" }).click();
    await page
      .locator(".notifications .notification-text")
      .getByText(/\d+ buckets · .+ files ·/)
      .waitFor();
    await page.locator('nav a[title="Portfolio"]').click();
    await page.getByRole("status").filter({ hasText: "1 activity in 1 project" }).waitFor();
    assert.equal(
      await page.getByRole("button", { name: "Validate", exact: true }).isDisabled(),
      true,
      "Loading a bucket validates it",
    );
    await page
      .locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)")
      .click();
    await page
      .getByRole("dialog")
      .getByRole("link", { name: "View source at loaded revision" })
      .waitFor();
    await page.getByRole("button", { name: "Close details" }).click();
    await page.locator('nav a[title="Settings"]').click();
    await page.getByText("gitlab · code.ornl.gov/group/repo").waitFor();
    assert.equal(
      await page.locator("#settings-repository, #settings-token").count(),
      0,
      "Home is the only token entry point",
    );
    await page.getByRole("button", { name: "Clear recent bucket inputs" }).click();
    await page.getByText("0 repository URLs · 0 refs remembered").waitFor();
    await page.waitForFunction(
      () =>
        JSON.parse(localStorage.getItem("acorn.workspace.v1") || "null")?.workspace?.source
          ?.host === "code.ornl.gov",
    );
    await page.reload();
    await page
      .locator(".sidebar-session")
      .getByText("1 activity · 1 file", { exact: true })
      .waitFor();
    await page.locator('nav a[title="Portfolio"]').click();
    await page.getByRole("status").filter({ hasText: "1 activity in 1 project" }).waitFor();
    await page.locator('nav a[title="Settings"]').click();
    await page.getByText("Repository tokens stored for code.ornl.gov.").waitFor();
    await page.getByRole("button", { name: "Forget all repository tokens" }).click();
    await page.getByText("No repository tokens in this tab.").waitFor();
    assert.equal(
      await page.evaluate(() => sessionStorage.getItem("acorn.v1.credentials.repository")),
      null,
    );
    await page.getByRole("link", { name: "Add or replace token on Home" }).click();
    await page.locator(".remote-entry > summary").click();
    await page.locator("#repository-token").fill("settings-test-secret");
    await page.getByRole("button", { name: "Save token for code.ornl.gov", exact: true }).click();
    await page.getByText("Token •••••••• stored for code.ornl.gov.").waitFor();
    assert.equal(await page.locator("#repository-token").inputValue(), "");
    await page.locator('nav a[title="Settings"]').click();
    assert.equal(
      await page.evaluate(() =>
        localStorage.getItem("acorn.workspace.v1")?.includes("settings-test-secret"),
      ),
      false,
    );
    await page.getByRole("button", { name: "Delete all data" }).click();
    await page.waitForFunction(
      () =>
        !localStorage.getItem("acorn.workspace.v1") &&
        !localStorage.getItem("acorn.v1.history.bucket") &&
        !sessionStorage.getItem("acorn.v1.credentials.repository"),
    );
  });
  await test.step("Keep the last saved copy when saving fails", async () => {
    await page.locator('nav a[title="Home"]').click();
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.locator(".sidebar-session").getByText(sampleSummary, { exact: true }).waitFor();
    await page.locator('nav a[title="Settings"]').click();
    await page.waitForFunction(() => Boolean(localStorage.getItem("acorn.workspace.v1")));
    const lastSaved = await page.evaluate(() => localStorage.getItem("acorn.workspace.v1"));
    await page.evaluate(() => {
      const original = Storage.prototype.setItem;
      Storage.prototype.setItem = function (key, value) {
        if (key === "acorn.workspace.v1") throw new DOMException("quota", "QuotaExceededError");
        return original.call(this, key, value);
      };
    });
    await page.locator('nav a[title="Portfolio"]').click();
    await page
      .locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)")
      .nth(1)
      .click();
    await page.waitForFunction(
      (saved) => localStorage.getItem("acorn.workspace.v1") === saved,
      lastSaved,
    );
    await page
      .locator(".notifications .notification-text")
      .filter({ hasText: /Workspace saving stopped/ })
      .waitFor();
    await page.getByRole("button", { name: "Close details" }).click();
    await page.locator('nav a[title="Settings"]').click();
    await page.getByText(/Workspace saving failed\. The last saved copy remains/).waitFor();
    await page.reload();
    await page.locator(".sidebar-session").getByText(sampleSummary, { exact: true }).waitFor();
    await page.locator('nav a[title="Settings"]').click();
    await page.getByRole("button", { name: "Delete all data" }).click();
    await page.waitForFunction(() => !localStorage.getItem("acorn.workspace.v1"));
  });
  await test.step("Validate and list 500 files", async () => {
    await page.locator('nav a[title="Home"]').click();
    await page.getByRole("button", { name: "Open file or folder" }).click();
    const fileChooser = page.waitForEvent("filechooser");
    await page.getByRole("button", { name: "Files", exact: true }).click();
    await (
      await fileChooser
    ).setFiles(
      Array.from({ length: 500 }, (_, index) => ({
        name: `activity-${String(index).padStart(3, "0")}.json`,
        mimeType: "application/json",
        buffer: Buffer.from(validActivity),
      })),
    );
    await page
      .locator(".sidebar-session")
      .getByText("0 activities · 500 files", { exact: true })
      .waitFor({ timeout: 60000 });
    await page.locator('nav a[title="Portfolio"]').click();
    const validationStarted = Date.now();
    await page
      .getByRole("status")
      .filter({ hasText: "500 activities in 1 project" })
      .waitFor({ timeout: 60000 });
    assert.equal(
      await page
        .locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)")
        .count(),
      500,
    );
    console.log(`500-file index validation and rendering: ${Date.now() - validationStarted} ms`);
  });
  await test.step("Swipe the images of a project", async () => {
    const touchContext = await browser.newContext({
      hasTouch: true,
      isMobile: true,
      viewport: { width: 390, height: 844 },
    });
    const touchPage = await touchContext.newPage();
    await touchPage.goto(`${origin}${prefix}/`);
    await touchPage.getByRole("button", { name: "Try Sample Data" }).click();
    await touchPage.getByRole("button", { name: "Cards", exact: true }).click();
    const touchCarousel = touchPage
      .locator(".catalog-project")
      .filter({ hasText: "Moonlit Bamboo Grove" })
      .locator(".image-carousel");
    await touchCarousel.scrollIntoViewIfNeeded();
    const bounds = await touchCarousel.locator(".carousel-track").boundingBox();
    const devtools = await touchContext.newCDPSession(touchPage);
    const y = bounds.y + bounds.height / 2;
    await devtools.send("Input.dispatchTouchEvent", {
      type: "touchStart",
      touchPoints: [{ x: bounds.x + bounds.width * 0.8, y }],
    });
    for (let step = 1; step <= 6; step += 1) {
      await devtools.send("Input.dispatchTouchEvent", {
        type: "touchMove",
        touchPoints: [{ x: bounds.x + bounds.width * (0.8 - step * 0.1), y }],
      });
    }
    await devtools.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    await touchCarousel.locator(".carousel-count").getByText("2 / 2").waitFor();
    await touchContext.close();
  });
  await test.step("Save and restore images from files and from a repository", async () => {
    const imagePage = await browser.newPage();
    await imagePage.goto(`${origin}${prefix}/`);
    await imagePage.getByRole("button", { name: "Open file or folder" }).click();
    const imageChooser = imagePage.waitForEvent("filechooser");
    await imagePage.getByRole("button", { name: "Files", exact: true }).click();
    const png = Buffer.from(
      "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/RZkAAAAASUVORK5CYII=",
      "base64",
    );
    await (
      await imageChooser
    ).setFiles([
      { name: "cover.png", mimeType: "image/png", buffer: png },
      {
        name: "index.json",
        mimeType: "application/json",
        buffer: Buffer.from(JSON.stringify(imageActivity)),
      },
    ]);
    await imagePage
      .locator(".sidebar-session")
      .getByText("0 activities · 2 files", { exact: true })
      .waitFor();
    assert.equal(
      await imagePage.evaluate(
        () => JSON.parse(localStorage.getItem("acorn.workspace.v1")).workspace.selected,
      ),
      `${await todayFolder(imagePage)}/index.json`,
    );
    await imagePage.locator('nav a[title="Portfolio"]').click();
    await imagePage
      .getByText("Research activities in this session · 1 validated record", { exact: true })
      .waitFor();
    const imageCard = imagePage
      .locator(".catalog-project")
      .filter({ hasText: "Moonlit Bamboo Grove" });
    await imageCard
      .locator(".catalog-image")
      .first()
      .evaluate((image) => image.decode());
    assert.equal(await imageCard.locator(".carousel-slide").count(), 2);
    assert.match(
      await imageCard.locator(".carousel-slide").last().locator("img").getAttribute("src"),
      /project-placeholder/,
    );
    await imagePage
      .locator(".catalog-activity-section :is(.catalog-activity-card,.catalog-activity-row)")
      .click();
    await imagePage
      .getByRole("dialog")
      .locator(".catalog-image")
      .first()
      .evaluate((image) => image.decode());
    await imagePage.getByRole("button", { name: "Close details" }).click();
    await imagePage.locator(".loaded-tree > summary").click();
    await imagePage.locator(".file-leaf").filter({ hasText: "cover.png" }).click();
    await imagePage
      .getByRole("dialog")
      .locator(".details-standalone-image")
      .evaluate((image) => image.decode());
    assert.equal(
      await imagePage.getByRole("dialog").getByRole("tab", { name: "Source" }).count(),
      0,
    );
    await imagePage.reload();
    await imagePage
      .locator(".sidebar-session")
      .getByText("1 activity · 2 files", { exact: true })
      .waitFor();
    await imagePage.locator('nav a[title="Portfolio"]').click();
    await imagePage.locator(".loaded-tree > summary").click();
    await imagePage.locator(".file-leaf").filter({ hasText: "cover.png" }).click();
    await imagePage
      .getByRole("dialog")
      .locator(".details-standalone-image")
      .evaluate((image) => image.decode());
    await imagePage.getByRole("button", { name: "Close details" }).click();
    await imagePage.locator('nav a[title="Settings"]').click();
    await imagePage.getByRole("button", { name: "Delete all data" }).click();
    await imagePage.waitForFunction(() => !localStorage.getItem("acorn.workspace.v1"));
    await imagePage.locator('nav a[title="Home"]').click();
    await imagePage.locator(".remote-entry > summary").click();
    await imagePage
      .getByRole("combobox", { name: "Repository or URL" })
      .fill("https://code.ornl.gov/group/media");
    await imagePage.locator("#repository-token").fill("fictional-media-token");
    await imagePage
      .getByRole("button", { name: "Save token for code.ornl.gov", exact: true })
      .click();
    await imagePage.route(
      "https://code.ornl.gov/api/v4/projects/group%2Fmedia**",
      async (route) => {
        const request = route.request();
        const headers = {
          "Access-Control-Allow-Origin": origin,
          "Access-Control-Allow-Headers": "authorization,accept",
          "Access-Control-Allow-Methods": "GET,OPTIONS",
        };
        if (request.method() === "OPTIONS") {
          await route.fulfill({ status: 204, headers });
          return;
        }
        assert.equal(request.headers().authorization, "Bearer fictional-media-token");
        const url = request.url();
        const body = url.endsWith("/group%2Fmedia")
          ? JSON.stringify({ default_branch: "main" })
          : url.includes("/repository/commits/")
            ? JSON.stringify({ id: revision })
            : url.includes("/repository/tree?")
              ? JSON.stringify([
                  { type: "blob", path: "index.json" },
                  { type: "blob", path: "cover.png" },
                ])
              : url.includes("cover.png")
                ? png
                : JSON.stringify(imageActivity);
        await route.fulfill({ status: 200, headers, body });
      },
    );
    await imagePage.getByRole("button", { name: "Load bucket" }).click();
    await imagePage
      .locator(".notifications .notification-text")
      .getByText(/2 files/)
      .waitFor();
    await imagePage.locator('nav a[title="Portfolio"]').click();
    await imagePage
      .locator(".catalog-project .catalog-image")
      .first()
      .evaluate((image) => image.decode());
    await imagePage.reload();
    await imagePage
      .locator(".sidebar-session")
      .getByText("1 activity · 2 files", { exact: true })
      .waitFor();
    await imagePage.locator('nav a[title="Portfolio"]').click();
    await imagePage
      .locator(".catalog-project .catalog-image")
      .first()
      .evaluate((image) => image.decode());
    assert.equal(
      await imagePage.evaluate(() =>
        localStorage.getItem("acorn.workspace.v1")?.includes("fictional-media-token"),
      ),
      false,
    );
    await imagePage.locator('nav a[title="Settings"]').click();
    await imagePage.getByRole("button", { name: "Delete all data" }).click();
    await imagePage.waitForFunction(() => !localStorage.getItem("acorn.workspace.v1"));
    await imagePage.close();
  });
  await test.step("Say when saved data could not be deleted", async () => {
    const failedDeletePage = await browser.newPage();
    await failedDeletePage.goto(`${origin}${prefix}/`);
    await failedDeletePage.getByRole("button", { name: "Try Sample Data" }).click();
    await failedDeletePage
      .locator(".sidebar-session")
      .getByText(sampleSummary, { exact: true })
      .waitFor();
    await failedDeletePage.locator('nav a[title="Portfolio"]').click();
    await failedDeletePage.locator(".loaded-tree > summary").click();
    await openSampleFolder(failedDeletePage.locator(".loaded-tree"));
    await failedDeletePage
      .locator(".loaded-tree details > summary")
      .filter({ hasText: "amaterasu-mirror-garden" })
      .click();
    await failedDeletePage.locator(".file-leaf").filter({ hasText: "00.svg" }).first().click();
    const svgImage = failedDeletePage.getByRole("dialog").locator(".details-standalone-image");
    assert.match(await svgImage.getAttribute("src"), /^data:image\/svg\+xml,/);
    await svgImage.evaluate((image) => image.decode());
    await failedDeletePage.getByRole("button", { name: "Close details" }).click();
    await failedDeletePage.locator('nav a[title="Settings"]').click();
    await failedDeletePage.waitForFunction(() =>
      Boolean(localStorage.getItem("acorn.workspace.v1")),
    );
    await failedDeletePage.evaluate(() => {
      const removeItem = Storage.prototype.removeItem;
      Storage.prototype.removeItem = function (key) {
        if (key === "acorn.workspace.v1")
          throw new DOMException("storage unavailable", "SecurityError");
        return removeItem.call(this, key);
      };
    });
    await failedDeletePage.getByRole("button", { name: "Delete all data" }).click();
    await failedDeletePage.getByText("0 files · 0 validated activities").waitFor();
    await failedDeletePage
      .getByRole("alert")
      .filter({
        hasText: "Open session cleared, but some saved browser data could not be deleted.",
      })
      .waitFor();
    assert.ok(await failedDeletePage.evaluate(() => localStorage.getItem("acorn.workspace.v1")));
    await failedDeletePage.close();
  });
});
