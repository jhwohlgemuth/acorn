// The research graph: lists, canvas, selection, touch, settings, neighborhoods, Turtle download and an oversized workspace.
// GRAPH_PICTURE saves pictures of it.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { repository } from "./support/inputs.mjs";
import { test } from "./support/test.mjs";

const screenshot = process.env.GRAPH_PICTURE && resolve(repository, process.env.GRAPH_PICTURE);

test.use({ basePathOnly: true, missingStatus: 404 });
test("The graph shows, filters, focuses and exports the loaded research", async ({
  app: { origin, prefix },
  browser,
}) => {
  test.setTimeout(120_000);
  await test.step("Draw the loader in the palette of the chosen theme", async () => {
    const loaderPage = await browser.newPage({ colorScheme: "dark", reducedMotion: "reduce" });
    const loaderPalette = async () =>
      loaderPage.locator("#boot img").evaluate(async (img) => {
        await img.decode();
        const canvas = document.createElement("canvas");
        canvas.width = 180;
        canvas.height = 180;
        const context = canvas.getContext("2d");
        context.drawImage(img, 0, 0, 180, 180);
        const pixels = context.getImageData(0, 0, 180, 180).data;
        let light = 0;
        let dark = 0;
        for (let i = 0; i < pixels.length; i += 4) {
          if (pixels[i] === 23 && pixels[i + 1] === 107 && pixels[i + 2] === 58) light += 1;
          if (pixels[i] === 145 && pixels[i + 1] === 212 && pixels[i + 2] === 161) dark += 1;
        }
        return { light, dark };
      });
    // The loader draws itself in from a blank first frame, so sample until its strokes show either palette.
    const drawnPalette = async () => {
      let palette = await loaderPalette();
      for (
        const deadline = Date.now() + 5000;
        palette.light + palette.dark === 0 && Date.now() < deadline;
        palette = await loaderPalette()
      )
        await loaderPage.waitForTimeout(50);
      return palette;
    };
    await loaderPage.goto(`${origin}${prefix}/?preview-loader=1&theme=light`);
    assert.match(await loaderPage.locator("#boot img").getAttribute("src"), /#theme-light$/);
    assert.ok((await drawnPalette()).light > 0);
    await loaderPage.goto(`${origin}${prefix}/?preview-loader=1&theme=uswds`);
    assert.match(
      await loaderPage.locator("#boot img").getAttribute("src"),
      /#theme-light$/,
      "USWDS loader uses the light SVG palette",
    );
    const uswdsPalette = await drawnPalette();
    assert.ok(
      uswdsPalette.light > 0 && uswdsPalette.dark === 0,
      `USWDS SVG renders light strokes under a dark system setting: ${JSON.stringify(uswdsPalette)}`,
    );
    await loaderPage.emulateMedia({ colorScheme: "light" });
    await loaderPage.goto(`${origin}${prefix}/?preview-loader=1&theme=grid`);
    assert.match(
      await loaderPage.locator("#boot img").getAttribute("src"),
      /#theme-dark$/,
      "Grid loader uses the dark SVG palette",
    );
    const gridPalette = await drawnPalette();
    assert.ok(
      gridPalette.dark > 0 && gridPalette.light === 0,
      `Grid SVG renders dark strokes under a light system setting: ${JSON.stringify(gridPalette)}`,
    );
    await loaderPage.close();
  });
  const page = await browser.newPage({
    viewport: { width: 1280, height: 850 },
    reducedMotion: "reduce",
    acceptDownloads: true,
  });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("request", (request) => {
    if (/^https?:/.test(request.url()) && !request.url().startsWith(origin + "/"))
      errors.push(`External request: ${request.url()}`);
  });
  const diagram = page.locator(".graph-svg");
  const firstNode = diagram.locator(".graph-node").first();
  const emptyGraphPoint = () =>
    diagram.evaluate((svg) => {
      const box = svg.getBoundingClientRect();
      for (let y = Math.max(0, box.top) + 15; y < Math.min(innerHeight, box.bottom) - 15; y += 20) {
        for (
          let x = Math.max(0, box.left) + 15;
          x < Math.min(innerWidth, box.right) - 15;
          x += 20
        ) {
          if (document.elementFromPoint(x, y) === svg) return { x, y };
        }
      }
      return null;
    });
  const panelReachesCanvas = () =>
    page
      .locator(".graph-side-panel")
      .evaluate(
        (panel) =>
          Math.abs(
            panel.getBoundingClientRect().bottom -
              document.querySelector(".graph-visual").getBoundingClientRect().bottom,
          ) < 2,
      );
  // NumberStepper also renders a touch-stepper input that CSS hides at desktop widths.
  const radiusInput = page.locator('input.number-plain[aria-label="Focus radius"]');
  const neighborhoodChoices = page.locator(".graph-neighborhood-choices");
  const neighborhoodOff = neighborhoodChoices.locator("button").first();
  const neighborhoodOn = neighborhoodChoices.locator("button").last();
  const settings = page.locator(".graph-settings");
  const openSettings = async () => {
    if (!(await settings.evaluate((element) => element.open)))
      await settings.locator("summary").click();
  };
  await test.step("Open an empty graph from the navigation", async () => {
    await page.goto(`${origin}${prefix}/graph`);
    await page.getByRole("heading", { name: "Graph", exact: true }).waitFor();
    const navOrder = await page
      .locator('nav[aria-label="Primary"] a')
      .evaluateAll((links) => links.map((link) => link.getAttribute("title")));
    assert.equal(navOrder.indexOf("Graph"), navOrder.indexOf("Geospatial") + 1);
    assert.equal(
      await page.locator('nav a[title="Graph"] .legacy-icon circle').count(),
      3,
      "Graph navigation uses connected node artwork",
    );
    assert.equal(
      await page.locator('nav a[title="Graph"] .usa-icon use[href$="#share"]').count(),
      1,
      "USWDS Graph navigation uses its share network icon",
    );
    await page.getByRole("heading", { name: "No validated research activities loaded" }).waitFor();
  });
  await test.step("List, filter and sort the entities of the sample", async () => {
    await page.locator('nav a[title="Home"]').click();
    await page.getByRole("button", { name: "Try Sample Data" }).click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await page.waitForFunction(
      () => !document.querySelector(".sidebar-session")?.textContent.includes("0 activities"),
    );
    await page.locator('nav a[title="Graph"]').click();
    await page.getByRole("tab", { name: "Entities" }).click();
    await page
      .locator(".graph-item button")
      .first()
      .waitFor()
      .catch(async (error) => {
        console.error("Graph page:", await page.locator(".research-graph").innerText());
        console.error("Browser errors:", errors);
        throw error;
      });
    assert.ok((await page.locator(".graph-item button").count()) > 1);
    const canvasNodeCount = await page.locator(".graph-node").count();
    const entitySettings = page.locator(".graph-list .graph-tab-settings");
    assert.equal(
      await entitySettings.evaluate((element) => element.open),
      false,
      "entity list settings start collapsed",
    );
    await entitySettings.locator("summary").click();
    await page
      .getByRole("group", { name: "Filter listed entities" })
      .getByRole("button", { name: /Activities/ })
      .click();
    assert.ok(
      (await page.locator(".graph-item").count()) > 0,
      "entity kind filter retains matching rows",
    );
    assert.ok(
      (await page.locator(".graph-item .graph-kind").allTextContents()).every(
        (kind) => kind === "activity",
      ),
    );
    assert.equal(
      await page.locator(".graph-node").count(),
      canvasNodeCount,
      "entity list filter leaves canvas unchanged",
    );
    await page
      .getByRole("group", { name: "Filter listed entities" })
      .getByRole("button", { name: /All entities/ })
      .click();
    await page
      .getByRole("searchbox", { name: "Search listed entities" })
      .fill("unlikelygraphsearchterm");
    assert.equal(await page.locator(".graph-item").count(), 0, "entity list search filters rows");
    await page.getByRole("searchbox", { name: "Search listed entities" }).fill("");
    await page
      .getByRole("group", { name: "Sort listed entities" })
      .getByRole("button", { name: "Type" })
      .click();
    assert.equal(
      await page
        .getByRole("group", { name: "Sort listed entities" })
        .getByRole("button", { name: "Type" })
        .getAttribute("aria-pressed"),
      "true",
    );
    await page.getByRole("button", { name: "Sort entities descending" }).click();
    assert.equal(await page.getByRole("button", { name: "Sort entities ascending" }).count(), 1);
    await page.getByRole("button", { name: "Sort entities ascending" }).click();
  });
  await test.step("List, filter and sort the relationships", async () => {
    await page.getByRole("tab", { name: "Relationships" }).click();
    assert.ok((await page.locator(".graph-relationships li").count()) > 0);
    const canvasEdgeCount = await page.locator(".graph-edge").count();
    const relationshipSettings = page.locator(".graph-relationships .graph-tab-settings");
    assert.equal(
      await relationshipSettings.evaluate((element) => element.open),
      false,
      "relationship list settings start collapsed",
    );
    await relationshipSettings.locator("summary").click();
    await page
      .getByRole("group", { name: "Filter listed relationships" })
      .getByRole("button", { name: /Contains/ })
      .click();
    assert.ok(
      (await page.locator(".graph-relationships li[data-graph-edge-id]").count()) > 0,
      "relationship kind filter retains matching rows",
    );
    assert.ok(
      (await page.locator(".graph-relationships .graph-kind").allTextContents()).every(
        (kind) => kind === "contains",
      ),
    );
    assert.equal(
      await page.locator(".graph-edge").count(),
      canvasEdgeCount,
      "relationship list filter leaves canvas unchanged",
    );
    await page
      .getByRole("group", { name: "Filter listed relationships" })
      .getByRole("button", { name: /All relationships/ })
      .click();
    await page
      .getByRole("searchbox", { name: "Search listed relationships" })
      .fill("unlikelygraphsearchterm");
    assert.equal(
      await page.locator(".graph-relationships li[data-graph-edge-id]").count(),
      0,
      "relationship list search filters rows",
    );
    await page.getByRole("searchbox", { name: "Search listed relationships" }).fill("");
    await page
      .getByRole("group", { name: "Sort listed relationships" })
      .getByRole("button", { name: "Source" })
      .click();
    assert.equal(
      await page
        .getByRole("group", { name: "Sort listed relationships" })
        .getByRole("button", { name: "Source" })
        .getAttribute("aria-pressed"),
      "true",
    );
    await page.getByRole("button", { name: "Sort relationships descending" }).click();
    assert.equal(
      await page.getByRole("button", { name: "Sort relationships ascending" }).count(),
      1,
    );
    await relationshipSettings.locator("summary").click();
  });
  await test.step("Highlight a relationship under the pointer and the focus", async () => {
    assert.ok(
      (await page.locator(".graph-relationships .graph-entity-link").count()) > 0,
      "relationship entity titles link to PID sites",
    );
    const relationshipRow = page.locator(".graph-relationships li[data-graph-edge-id]").first();
    const relationshipId = await relationshipRow.getAttribute("data-graph-edge-id");
    const relationshipWidth = await page
      .locator(".graph-edge")
      .evaluateAll(
        (edges, id) =>
          getComputedStyle(edges.find((edge) => edge.dataset.edgeId === id)).strokeWidth,
        relationshipId,
      );
    await relationshipRow.hover();
    assert.equal(
      await page.locator(".graph-edge[data-hovered]").getAttribute("data-edge-id"),
      relationshipId,
      "hovering a relationship highlights its edge",
    );
    assert.equal(
      await page
        .locator(".graph-edge[data-hovered]")
        .evaluate((edge) => getComputedStyle(edge).strokeWidth),
      relationshipWidth,
      "hovered relationship keeps its normal width",
    );
    assert.equal(
      await page.locator(".graph-node[data-relationship-hovered]").count(),
      2,
      "relationship hover highlights both endpoints",
    );
    assert.ok(
      await page
        .locator(".graph-node[data-relationship-hovered] > circle")
        .evaluateAll((circles) =>
          circles.every((circle) => parseFloat(getComputedStyle(circle).strokeWidth) < 3),
        ),
      "relationship endpoint highlights use thin borders",
    );
    if (screenshot)
      await page.screenshot({
        path: screenshot.replace(/\.png$/, "-relation-hover.png"),
        fullPage: true,
      });
    await page.mouse.move(0, 0);
    assert.equal(
      await page.locator(".graph-edge[data-hovered]").count(),
      0,
      "relationship highlight clears when the pointer leaves",
    );
    await relationshipRow.focus();
    assert.equal(
      await page.locator(".graph-edge[data-hovered]").getAttribute("data-edge-id"),
      relationshipId,
      "keyboard focus highlights a relationship",
    );
    await page.getByRole("tab", { name: "Relationships" }).focus();
    assert.equal(
      await page.locator(".graph-edge[data-hovered]").count(),
      0,
      "relationship highlight clears when focus moves",
    );
  });
  const canvasWidth =
    await test.step("Place the canvas, legend, settings and details", async () => {
      await page.setViewportSize({ width: 1440, height: 850 });
      const canvasWidth = (await page.locator(".graph-visual").boundingBox()).width;
      const panelWidth = (await page.locator(".graph-side-panel").boundingBox()).width;
      assert.ok(
        canvasWidth / panelWidth > 1.45 && canvasWidth / panelWidth < 1.55,
        `canvas and details use a 60/40 split (${canvasWidth}, ${panelWidth})`,
      );
      const legendWidth = (await page.locator(".graph-legend").boundingBox()).width;
      assert.ok(
        Math.abs(legendWidth - canvasWidth) < 3,
        `legend stays within the graph column (${legendWidth}, ${canvasWidth})`,
      );
      const legendTop = (await page.locator(".graph-legend").boundingBox()).y;
      const canvasBottom =
        (await page.locator(".graph-visual").boundingBox()).y +
        (await page.locator(".graph-visual").boundingBox()).height;
      assert.ok(
        legendTop >= canvasBottom && legendTop - canvasBottom < 16,
        `legend stays directly below the graph canvas (${legendTop}, ${canvasBottom})`,
      );
      assert.ok(
        await page
          .locator(".graph-legend")
          .evaluate((element) => element.parentElement.classList.contains("graph-layout")),
        "legend has its own row below the canvas",
      );
      assert.ok(
        await page
          .locator(".graph-panel-body")
          .evaluate((element) => element.clientHeight < element.scrollHeight),
        "long relationship lists scroll within the details panel",
      );
      assert.ok(await panelReachesCanvas(), "expanded details panel ends at the canvas bottom");
      const settingsWidth = (await page.locator(".graph-settings").boundingBox()).width;
      assert.ok(
        Math.abs(settingsWidth - canvasWidth) < 3,
        `settings align with the graph canvas (${settingsWidth}, ${canvasWidth})`,
      );
      assert.ok(
        Math.abs(
          (await page.locator(".graph-settings").boundingBox()).y -
            (await page.locator(".graph-side-panel").boundingBox()).y,
        ) < 3,
        "details column starts beside Settings",
      );
      assert.equal(
        await page
          .locator(".graph-legend")
          .evaluate((element) => getComputedStyle(element).position),
        "static",
      );
      assert.equal(
        await page
          .locator(".graph-legend")
          .evaluate((element) => getComputedStyle(element).backgroundColor),
        "rgba(0, 0, 0, 0)",
        "legend has no background",
      );
      assert.ok(
        await page
          .locator(".graph-view-controls")
          .evaluate((element) => element.closest(".graph-visual") === element.offsetParent),
        "graph controls overlay the canvas",
      );
      assert.ok(
        await page
          .locator(".graph-view-controls")
          .evaluate((element) => element.classList.contains("skip-check-choices")),
        "zoom and fit controls share the segmented settings treatment",
      );
      assert.equal(
        await page.locator(".graph-view-controls button").count(),
        5,
        "graph view controls include fullscreen",
      );
      assert.equal(
        await page.locator(".graph-view-controls button .nav-icon").count(),
        6,
        "graph view controls use icons for both fullscreen states",
      );
      return canvasWidth;
    });
  await test.step("Show the canvas and its legend in full screen", async () => {
    const fullscreenLegend = page.locator(".graph-fullscreen-legend");
    assert.equal(
      await fullscreenLegend.isVisible(),
      false,
      "the page shows only the legend below the canvas",
    );
    await page.getByRole("button", { name: "Fullscreen graph" }).click();
    await page.waitForFunction(() =>
      document.fullscreenElement?.classList.contains("graph-visual"),
    );
    assert.ok(
      await page.evaluate(() => document.fullscreenElement?.classList.contains("graph-visual")),
      "fullscreen expands the graph canvas",
    );
    assert.ok(
      await page.getByRole("button", { name: "Exit fullscreen graph" }).isVisible(),
      "fullscreen control becomes an exit action",
    );
    assert.equal(await fullscreenLegend.isVisible(), true, "fullscreen shows the legend");
    assert.equal(
      await fullscreenLegend.textContent(),
      await page.locator(".graph-legend").textContent(),
      "both legends name the same marks",
    );
    const [legendBox, minimapBox] = [
      await fullscreenLegend.boundingBox(),
      await page.locator(".graph-minimap").boundingBox(),
    ];
    assert.ok(
      legendBox.x + legendBox.width <= minimapBox.x,
      "the fullscreen legend clears the minimap",
    );
    await page.getByRole("button", { name: "Exit fullscreen graph" }).click();
    await page.waitForFunction(() => document.fullscreenElement === null);
    assert.equal(
      await page.evaluate(() => document.fullscreenElement),
      null,
      "fullscreen control restores the page",
    );
  });
  await test.step("Collapse both panels with the keyboard", async () => {
    await page.keyboard.press("Control+\\");
    assert.equal(
      await page.locator(".nav-controls button.collapse").getAttribute("aria-expanded"),
      "false",
      "Ctrl+backslash collapses the left sidebar",
    );
    await page.keyboard.press("Meta+\\");
    assert.equal(
      await page.locator(".nav-controls button.collapse").getAttribute("aria-expanded"),
      "true",
      "Command+backslash expands the left sidebar",
    );
    await page.keyboard.press("Control+Shift+\\");
    assert.equal(
      await page
        .getByRole("button", { name: "Toggle graph details" })
        .getAttribute("aria-expanded"),
      "false",
      "Ctrl+Shift+backslash collapses graph details",
    );
    await page.keyboard.press("Meta+Shift+\\");
    assert.equal(
      await page
        .getByRole("button", { name: "Toggle graph details" })
        .getAttribute("aria-expanded"),
      "true",
      "Command+Shift+backslash expands graph details",
    );
  });
  await test.step("Draw plain entities and arrows, also in the minimap", async () => {
    assert.equal(
      await page.locator(".graph-export-control .nav-icon").count(),
      1,
      "Turtle download uses an icon",
    );
    assert.equal(
      await page
        .locator(".graph-node .legacy-icon, .graph-node .usa-icon, .graph-node-mark")
        .count(),
      0,
      "graph nodes draw plain circles without icons",
    );
    const kindFills = await page
      .locator(".graph-node > circle")
      .evaluateAll(
        (circles) =>
          new Set(
            circles.map(
              (circle) =>
                `${circle.closest(".graph-node").dataset.kind}:${getComputedStyle(circle).fill}`,
            ),
          ).size,
      );
    assert.ok(kindFills >= 3, "entity kinds keep distinct circle colors");
    assert.deepEqual(
      await page
        .locator(".graph-svg marker")
        .evaluateAll((markers) => markers.map((marker) => marker.getAttribute("markerWidth"))),
      ["5", "5"],
      "relationship arrowheads are smaller in normal and hover states",
    );
    assert.equal(
      await page.locator(".graph-mini-node").count(),
      await page.locator(".graph-node").count(),
      "minimap shows each graph node",
    );
  });
  const longestPath = await test.step("Describe the graph and limit the focus radius", async () => {
    const graphParameters = page.getByLabel("Graph parameters");
    assert.match(
      await graphParameters.innerText(),
      /Longest path[\s\S]*Average shortest path[\s\S]*Graph clustering[\s\S]*Components[\s\S]*Density/,
    );
    const longestPath = Number(
      (await graphParameters.innerText()).match(/Longest path\s+(\d+) hops/)?.[1],
    );
    assert.equal(
      await radiusInput.getAttribute("type"),
      "number",
      "focus radius uses a number picker",
    );
    assert.equal(Number(await radiusInput.getAttribute("min")), 1);
    assert.equal(
      Number(await radiusInput.getAttribute("max")),
      Math.max(1, longestPath),
      "focus radius is capped at graph diameter",
    );
    assert.ok(
      await radiusInput.isEnabled(),
      "focus radius remains available with Neighborhood off",
    );
    return longestPath;
  });
  await test.step("Offer Neighborhood before an entity is selected", async () => {
    assert.equal(
      await page.locator(".graph-svg .graph-node.selected").count(),
      0,
      "sample starts without a selected entity",
    );
    assert.ok(
      (await neighborhoodOff.isEnabled()) && (await neighborhoodOn.isEnabled()),
      "Neighborhood is available without a selected entity",
    );
    await page.locator(".graph-settings > summary").click();
    await neighborhoodOn.click();
    assert.equal(
      await neighborhoodOn.getAttribute("aria-pressed"),
      "true",
      "Neighborhood can be enabled before selecting an entity",
    );
    await neighborhoodOff.click();
    await page.locator(".graph-settings > summary").click();
  });
  await test.step("Collapse the details panel", async () => {
    const toggleAppearance = (locator) =>
      locator.evaluate((element) => {
        const style = getComputedStyle(element);
        return {
          background: style.backgroundColor,
          border: style.borderTopWidth,
          padding: style.padding,
          shadow: style.boxShadow,
          iconWidth: getComputedStyle(element.querySelector(".nav-icon")).width,
        };
      });
    assert.deepEqual(
      await toggleAppearance(page.locator(".graph-panel-toggle")),
      await toggleAppearance(page.locator(".nav-controls button.collapse")),
      "panel toggles share the same button treatment",
    );
    const sidebarExpandedIcon = await page
      .locator(".nav-controls button.collapse .legacy-icon")
      .innerHTML();
    assert.notEqual(
      await page.locator(".graph-panel-toggle .legacy-icon").innerHTML(),
      sidebarExpandedIcon,
      "expanded graph panel uses the opposite panel icon",
    );
    await page.getByRole("button", { name: "Toggle graph details" }).click();
    assert.equal(
      await page
        .getByRole("button", { name: "Toggle graph details" })
        .getAttribute("aria-expanded"),
      "false",
    );
    assert.equal(
      await page.locator(".graph-panel-toggle .legacy-icon").innerHTML(),
      sidebarExpandedIcon,
      "collapsed graph panel uses the swapped icon",
    );
    assert.ok((await page.locator(".graph-side-panel").boundingBox()).width < 70);
    assert.ok(await panelReachesCanvas(), "collapsed details panel ends at the canvas bottom");
    assert.ok((await page.locator(".graph-visual").boundingBox()).width > canvasWidth);
    assert.ok(
      Math.abs(
        (await page.locator(".graph-settings").boundingBox()).width -
          (await page.locator(".graph-visual").boundingBox()).width,
      ) < 3,
      "settings follow the expanded canvas",
    );
  });
  await test.step("Stack the details in a narrow window and keep two columns on a tablet", async () => {
    await page.setViewportSize({ width: 700, height: 850 });
    assert.ok(
      (await page.locator(".graph-side-panel").boundingBox()).y >
        (await page.locator(".graph-visual").boundingBox()).y,
      "details stack below the graph canvas",
    );
    assert.equal(
      await page.locator(".graph-panel-toggle").isVisible(),
      false,
      "stacked graph details cannot be collapsed",
    );
    assert.equal(
      await page.getByRole("tab", { name: "Relationships" }).isVisible(),
      true,
      "stacked graph tabs remain visible after collapsing on desktop",
    );
    assert.equal(
      await page.locator(".graph-panel-body").isVisible(),
      true,
      "stacked graph detail content remains visible",
    );
    await page.setViewportSize({ width: 1440, height: 850 });
    assert.ok(
      (await page.locator(".graph-side-panel").boundingBox()).width < 70,
      "desktop graph details keep their collapsed state",
    );
    await page.getByRole("button", { name: "Toggle graph details" }).click();
    await page.setViewportSize({ width: 1024, height: 768 });
    const tabletCanvas = await page.locator(".graph-visual").boundingBox();
    const tabletPanel = await page.locator(".graph-side-panel").boundingBox();
    assert.ok(
      tabletPanel.x > tabletCanvas.x + tabletCanvas.width &&
        Math.abs((await page.locator(".graph-settings").boundingBox()).y - tabletPanel.y) < 3,
      "graph details stay beside the canvas on an iPad in landscape",
    );
    assert.ok(
      tabletCanvas.width >= 400 && tabletPanel.width >= 270,
      `both graph columns remain usable on an iPad (${tabletCanvas.width}, ${tabletPanel.width})`,
    );
    assert.ok(
      await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1),
      "the graph fits the iPad viewport without horizontal scrolling",
    );
    await page.setViewportSize({ width: 1280, height: 850 });
    await page.locator('.graph-svg[data-layout-settled="true"]').waitFor({ timeout: 20000 });
    if (screenshot) await page.screenshot({ path: screenshot, fullPage: true });
  });
  const { defaultViewBox, defaultFirstX, defaultFirstY } =
    await test.step("Select an entity and open its DOI", async () => {
      const defaultViewBox = (await diagram.getAttribute("viewBox")).split(" ").map(Number);
      const defaultFirstCircle = diagram.locator(".graph-node").first().locator(":scope > circle");
      const defaultFirstX = Number(await defaultFirstCircle.getAttribute("cx"));
      const defaultFirstY = Number(await defaultFirstCircle.getAttribute("cy"));
      const personNode = diagram.locator('.graph-node[data-kind="contributor"]').first();
      await personNode.locator(":scope > circle").click();
      assert.equal(
        await personNode.getAttribute("class"),
        "graph-node selected",
        "clicking a contributor circle selects it",
      );
      await firstNode.scrollIntoViewIfNeeded();
      await firstNode.locator("circle").click();
      assert.equal(
        await diagram.locator(".graph-node.selected").count(),
        1,
        "diagram nodes remain selectable by click",
      );
      const selectedPidLink = page.locator(".graph-inspector h3 .graph-entity-link");
      assert.match(
        await selectedPidLink.getAttribute("href"),
        /^https:\/\/doi\.org\//,
        "selected activity title links to its DOI",
      );
      assert.equal(await selectedPidLink.getAttribute("target"), "_blank");
      assert.equal(await selectedPidLink.getAttribute("rel"), "noopener noreferrer");
      await page
        .context()
        .route("https://doi.org/**", (route) =>
          route.fulfill({ status: 200, contentType: "text/html", body: "<title>PID</title>" }),
        );
      const pidTabPromise = page.context().waitForEvent("page");
      await selectedPidLink.click();
      const pidTab = await pidTabPromise;
      await pidTab.waitForURL("https://doi.org/**");
      await pidTab.close();
      return { defaultViewBox, defaultFirstX, defaultFirstY };
    });
  await test.step("Outline the selection in each theme", async () => {
    const selectedCircle = diagram.locator(".graph-node.selected circle");
    assert.equal(
      await selectedCircle.evaluate((element) => getComputedStyle(element).stroke),
      "rgb(171, 0, 93)",
      "light theme selected outline uses magenta",
    );
    assert.ok(
      (await selectedCircle.evaluate((element) =>
        parseFloat(getComputedStyle(element).strokeWidth),
      )) < 3,
      "selected outline stays thin",
    );
    await page.locator(".workspace").evaluate((element) => {
      element.dataset.theme = "uswds";
    });
    assert.equal(
      await selectedCircle.evaluate((element) => getComputedStyle(element).stroke),
      "rgb(171, 0, 93)",
      "USWDS selected outline uses magenta",
    );
    if (screenshot)
      await page.screenshot({ path: screenshot.replace(/\.png$/, "-uswds.png"), fullPage: true });
    await page.locator(".workspace").evaluate((element) => {
      element.dataset.theme = "dark";
    });
    assert.equal(
      await selectedCircle.evaluate((element) => getComputedStyle(element).stroke),
      "rgb(255, 121, 183)",
      "dark theme selected outline uses light magenta",
    );
    await page.locator(".workspace").evaluate((element) => {
      element.dataset.theme = "light";
    });
    assert.ok(
      await diagram
        .locator(".graph-edge")
        .evaluateAll((edges) => edges.some((edge) => edge.style.opacity === "1")),
      "selection emphasizes incident edges",
    );
  });
  const stableTarget =
    await test.step("Keep the look of a relationship when the selection moves", async () => {
      const stableEdge = diagram.locator(".graph-edge").first();
      const stableWidth = await stableEdge.evaluate(
        (element) => getComputedStyle(element).strokeWidth,
      );
      const stableSource = await stableEdge.getAttribute("data-source");
      const stableTarget = await stableEdge.getAttribute("data-target");
      await diagram.locator(`.graph-node[data-node-id="${stableSource}"] circle`).click();
      const sourceStroke = await stableEdge.evaluate((element) => getComputedStyle(element).stroke);
      assert.equal(
        await stableEdge.evaluate((element) => getComputedStyle(element).strokeWidth),
        stableWidth,
        "selected source keeps the relationship width",
      );
      await diagram.locator(`.graph-node[data-node-id="${stableTarget}"] circle`).click();
      assert.equal(
        await stableEdge.evaluate((element) => getComputedStyle(element).stroke),
        sourceStroke,
        "an edge keeps its color when selection moves between endpoints",
      );
      assert.equal(
        await stableEdge.evaluate((element) => getComputedStyle(element).strokeWidth),
        stableWidth,
        "selected target keeps the relationship width",
      );
      return stableTarget;
    });
  await test.step("Clear the selection on the empty canvas", async () => {
    const emptyCanvas = await emptyGraphPoint();
    assert.ok(emptyCanvas, "graph has a visible empty canvas point");
    await page.mouse.click(emptyCanvas.x, emptyCanvas.y);
    assert.equal(
      await diagram.locator(".graph-node.selected").count(),
      0,
      "clicking empty graph space clears the selected node",
    );
    assert.equal(
      new URL(page.url()).searchParams.get("gsel"),
      null,
      "clearing the selection removes it from the URL",
    );
    assert.match(
      await page.locator(".graph-inspector").innerText(),
      /Select an entity in the diagram or list/,
    );
    await diagram.locator(`.graph-node[data-node-id="${stableTarget}"] circle`).click();
  });
  await test.step("Drag an entity", async () => {
    const initialX = Number(await firstNode.locator("circle").getAttribute("cx"));
    const box = await firstNode.locator("circle").boundingBox();
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width / 2 + 75, box.y + box.height / 2 + 35, { steps: 5 });
    const draggedX = Number(await firstNode.locator("circle").getAttribute("cx"));
    assert.ok(
      Math.abs(draggedX - initialX) > 10,
      `node dragging changes its position (${initialX} -> ${draggedX}; ${JSON.stringify(box)}; ${errors.join("; ")})`,
    );
    await page.mouse.up();
    assert.match(
      await diagram
        .locator(".graph-edge")
        .first()
        .evaluate((edge) => getComputedStyle(edge).markerEnd),
      /graph-arrow/,
    );
  });
  await test.step("Zoom with the wheel and pan by dragging", async () => {
    const beforeWheel = await diagram.getAttribute("viewBox");
    const miniBeforeWheel = await page.locator(".graph-mini-viewport").getAttribute("width");
    await diagram.hover();
    await page.mouse.wheel(0, -50);
    assert.notEqual(
      await diagram.getAttribute("viewBox"),
      beforeWheel,
      "wheel zoom updates the graph view",
    );
    const zoomRatio =
      Number((await diagram.getAttribute("viewBox")).split(" ")[2]) /
      Number(beforeWheel.split(" ")[2]);
    assert.ok(
      zoomRatio > 0.95 && zoomRatio < 1,
      `small wheel movement zooms gently (${zoomRatio})`,
    );
    assert.notEqual(
      await page.locator(".graph-mini-viewport").getAttribute("width"),
      miniBeforeWheel,
      "minimap viewport follows zoom",
    );
    const beforePan = await diagram.getAttribute("viewBox");
    const diagramBox = await diagram.boundingBox();
    await page.mouse.move(diagramBox.x + 25, diagramBox.y + 120);
    await page.mouse.down();
    await page.mouse.move(diagramBox.x + 75, diagramBox.y + 150, { steps: 3 });
    await page.mouse.up();
    assert.equal(
      await diagram.locator(".graph-node.selected").count(),
      1,
      "panning the canvas keeps the selection",
    );
    assert.notEqual(
      await diagram.getAttribute("viewBox"),
      beforePan,
      "dragging empty canvas pans the graph",
    );
  });
  await test.step("Pinch and pan with two fingers", async () => {
    const touchSession = await page.context().newCDPSession(page);
    const touchBox = await diagram.boundingBox();
    const touchX = touchBox.x + touchBox.width / 2;
    const touchY = touchBox.y + touchBox.height / 2;
    const touchPoint = (id, x, y) => ({ id, x, y, radiusX: 1, radiusY: 1, force: 1 });
    const touchView = async () => (await diagram.getAttribute("viewBox")).split(" ").map(Number);
    // Each finger's move is an event of its own, so wait for the size that both fingers give.
    const touchSize = (size) =>
      page.waitForFunction(
        (size) =>
          Math.abs(
            Number(document.querySelector(".graph-svg").getAttribute("viewBox").split(" ")[2]) /
              size -
              1,
          ) < 0.005,
        size,
      );
    const beforePinch = await touchView();
    await touchSession.send("Input.dispatchTouchEvent", {
      type: "touchStart",
      touchPoints: [touchPoint(1, touchX - 40, touchY), touchPoint(2, touchX + 40, touchY)],
    });
    await touchSession.send("Input.dispatchTouchEvent", {
      type: "touchMove",
      touchPoints: [touchPoint(1, touchX - 65, touchY), touchPoint(2, touchX + 65, touchY)],
    });
    await touchSize(Math.max(160, (beforePinch[2] * 80) / 130));
    const afterPinch = await touchView();
    assert.ok(afterPinch[2] < beforePinch[2], "pinching outward zooms in");
    await touchSession.send("Input.dispatchTouchEvent", {
      type: "touchMove",
      touchPoints: [
        touchPoint(1, touchX - 35, touchY + 20),
        touchPoint(2, touchX + 95, touchY + 20),
      ],
    });
    await page.waitForFunction(
      (previous) => document.querySelector(".graph-svg").getAttribute("viewBox") !== previous,
      afterPinch.join(" "),
    );
    await touchSize(afterPinch[2]);
    const afterTouchPan = await touchView();
    assert.ok(
      afterTouchPan[0] < afterPinch[0] && afterTouchPan[1] < afterPinch[1],
      "moving two fingers pans the graph",
    );
    await touchSession.send("Input.dispatchTouchEvent", {
      type: "touchEnd",
      touchPoints: [touchPoint(1, touchX - 35, touchY + 20)],
    });
    await touchSession.send("Input.dispatchTouchEvent", {
      type: "touchMove",
      touchPoints: [touchPoint(2, touchX + 125, touchY + 45)],
    });
    await page.waitForFunction(
      (previous) => document.querySelector(".graph-svg").getAttribute("viewBox") !== previous,
      afterTouchPan.join(" "),
    );
    assert.ok(
      (await touchView())[0] < afterTouchPan[0],
      "the remaining finger continues panning after a pinch",
    );
    await touchSession.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    await touchSession.detach();
    assert.equal(
      await diagram.locator(".graph-node.selected").count(),
      1,
      "touch gestures keep the selected entity",
    );
    await page.locator('.graph-svg[data-layout-settled="true"]').waitFor({ timeout: 20000 });
  });
  await test.step("Filter by type without moving the camera", async () => {
    const viewBeforeFilter = await diagram.getAttribute("viewBox");
    const allNodeCount = await diagram.locator(".graph-node").count();
    const activityNode = diagram.locator('.graph-node[data-kind="activity"]').first();
    const activityId = await activityNode.getAttribute("data-node-id");
    await page.locator(".graph-settings > summary").click();
    await page.getByLabel("Entity type", { exact: true }).selectOption("activity");
    await page.waitForFunction(() =>
      [...document.querySelectorAll(".graph-svg .graph-node")].every(
        (node) => node.dataset.kind === "activity",
      ),
    );
    assert.equal(
      await diagram.getAttribute("viewBox"),
      viewBeforeFilter,
      "filtering preserves the current graph camera",
    );
    await page.locator('.graph-svg[data-layout-settled="true"]').waitFor({ timeout: 20000 });
    assert.ok(
      Number.isFinite(
        Number(
          await diagram
            .locator(`.graph-node[data-node-id="${activityId}"] circle`)
            .getAttribute("cx"),
        ),
      ),
      "filtered topology settles with finite node positions",
    );
    await page.getByLabel("Entity type", { exact: true }).selectOption("");
    await page.waitForFunction(
      (count) => document.querySelectorAll(".graph-svg .graph-node").length === count,
      allNodeCount,
    );
    assert.equal(
      await diagram.getAttribute("viewBox"),
      viewBeforeFilter,
      "clearing a filter does not refit the graph",
    );
    await page.locator('.graph-svg[data-layout-settled="true"]').waitFor({ timeout: 20000 });
    assert.ok(
      Number.isFinite(
        Number(
          await diagram
            .locator(`.graph-node[data-node-id="${activityId}"] circle`)
            .getAttribute("cx"),
        ),
      ),
      "clearing a filter recomputes the full topology",
    );
    await page.locator(".graph-settings > summary").click();
  });
  const resetViewBox =
    await test.step("Restore positions and view after a reload, then reset them", async () => {
      const savedX = Number(await firstNode.locator("circle").getAttribute("cx"));
      const savedViewBox = await diagram.getAttribute("viewBox");
      assert.ok(
        await page.evaluate(() => Boolean(localStorage.getItem("acorn.v1.view.graph"))),
        "graph view is saved locally",
      );
      await page.reload();
      await page.locator('.graph-svg[data-layout-settled="true"]').waitFor({ timeout: 20000 });
      assert.ok(
        Math.abs(Number(await firstNode.locator("circle").getAttribute("cx")) - savedX) < 0.01,
        "node layout survives reload",
      );
      assert.equal(
        await diagram.getAttribute("viewBox"),
        savedViewBox,
        "pan and zoom survive reload",
      );
      await page.getByRole("button", { name: "Reset graph layout and view" }).click();
      await page.locator('.graph-svg[data-layout-settled="true"]').waitFor({ timeout: 20000 });
      const resetX = Number(await firstNode.locator("circle").getAttribute("cx"));
      const resetY = Number(await firstNode.locator("circle").getAttribute("cy"));
      assert.ok(
        Math.abs(resetX - defaultFirstX) < 1 && Math.abs(resetY - defaultFirstY) < 1,
        `reset restores default node orientation (${defaultFirstX}, ${defaultFirstY}) -> (${resetX}, ${resetY})`,
      );
      assert.equal(
        await diagram.getAttribute("viewBox"),
        savedViewBox,
        "reset keeps the current zoom and pan",
      );
      await page.getByRole("button", { name: "Fit graph", exact: true }).click();
      const resetViewBox = (await diagram.getAttribute("viewBox")).split(" ").map(Number);
      assert.ok(
        resetViewBox.every((value, index) => Math.abs(value - defaultViewBox[index]) < 2),
        `fitting after a reset restores the default view (${defaultViewBox} -> ${resetViewBox})`,
      );
      return resetViewBox;
    });
  await test.step("Highlight an entity and its neighbors under the pointer", async () => {
    await page.getByRole("tab", { name: "Entities" }).click();
    const selectedBeforeHover = await diagram
      .locator(".graph-node.selected")
      .getAttribute("data-node-id");
    const hoverCandidate = await diagram.evaluate((svg, selectedId) => {
      const ids = [...svg.querySelectorAll(".graph-node")].map((node) => node.dataset.nodeId);
      const edges = [...svg.querySelectorAll(".graph-edge")].map((edge) => [
        edge.dataset.source,
        edge.dataset.target,
      ]);
      const expand = (reachable) =>
        new Set([
          ...reachable,
          ...edges
            .filter(([source, target]) => reachable.has(source) || reachable.has(target))
            .flat(),
        ]);
      return ids.find(
        (id) =>
          id !== selectedId && expand(expand(new Set([id]))).size > expand(new Set([id])).size,
      );
    }, selectedBeforeHover);
    assert.ok(hoverCandidate, "sample graph has a hover target with a two-hop neighbor");
    const hoverItem = page.locator(
      `.graph-list .graph-item[data-graph-node-id="${hoverCandidate}"]`,
    );
    const hoverId = await hoverItem.getAttribute("data-graph-node-id");
    const outerNeighborId = await diagram.evaluate((svg, id) => {
      const edges = [...svg.querySelectorAll(".graph-edge")].map((edge) => [
        edge.dataset.source,
        edge.dataset.target,
      ]);
      const expand = (reachable) =>
        new Set([
          ...reachable,
          ...edges
            .filter(([source, target]) => reachable.has(source) || reachable.has(target))
            .flat(),
        ]);
      const first = expand(new Set([id]));
      return [...expand(first)].find((nodeId) => !first.has(nodeId));
    }, hoverId);
    assert.ok(
      (await page.locator(".graph-item .graph-entity-link").count()) > 0,
      "entity list titles link to PID sites",
    );
    const radiusSettings = page.locator(".graph-settings");
    await radiusSettings.locator("summary").click();
    await radiusInput.fill("1");
    await radiusInput.press("Tab");
    await hoverItem.hover();
    assert.equal(
      await diagram.locator(".graph-node[data-hovered]").getAttribute("data-node-id"),
      hoverId,
      "hovering an entity highlights its node",
    );
    assert.ok(
      await diagram
        .locator(".graph-node[data-hovered] > circle")
        .evaluate((circle) => parseFloat(getComputedStyle(circle).strokeWidth) < 3),
      "entity hover uses a thin border",
    );
    assert.equal(
      await diagram
        .locator(`.graph-node[data-node-id="${outerNeighborId}"]`)
        .evaluate((node) => node.style.opacity),
      "0.32",
      "one-hop hover dims nodes two hops away",
    );
    await radiusInput.fill("2");
    await radiusInput.press("Tab");
    await hoverItem.hover();
    await page.waitForFunction(
      (id) =>
        document.querySelector(`.graph-svg .graph-node[data-node-id="${id}"]`)?.style.opacity ===
        "",
      outerNeighborId,
    );
    assert.equal(
      await diagram
        .locator(`.graph-node[data-node-id="${outerNeighborId}"]`)
        .evaluate((node) => node.style.opacity),
      "",
      "two-hop hover reveals the outer neighbor",
    );
    const outlineColors = await diagram.evaluate((svg) => ({
      fills: [...svg.querySelectorAll(".graph-node > circle")].map(
        (circle) => getComputedStyle(circle).fill,
      ),
      hover: getComputedStyle(svg.querySelector(".graph-node[data-hovered] > circle")).stroke,
      selected: getComputedStyle(svg.querySelector(".graph-node.selected > circle")).stroke,
    }));
    assert.ok(
      !outlineColors.fills.includes(outlineColors.hover),
      "hover outline uses no node fill color",
    );
    assert.ok(
      !outlineColors.fills.includes(outlineColors.selected),
      "selection outline uses no node fill color",
    );
    await radiusInput.fill(String(longestPath + 100));
    await radiusInput.press("Tab");
    assert.equal(
      await radiusInput.inputValue(),
      String(Math.max(1, longestPath)),
      "radius clamps to graph diameter",
    );
    await radiusInput.fill("1");
    await radiusInput.press("Tab");
    assert.equal(
      await diagram.locator(".graph-node.selected").getAttribute("data-node-id"),
      selectedBeforeHover,
      "hover does not change selection",
    );
    await radiusSettings.locator("summary").click();
    await hoverItem.locator(".graph-item-select").click();
    assert.equal(
      await diagram.locator(".graph-node.selected").getAttribute("data-node-id"),
      hoverId,
      "clicking an entity selects its node",
    );
    assert.equal(
      await diagram.locator(".graph-node[data-hovered]").count(),
      0,
      "hover highlight clears after selection",
    );
    await page.getByRole("tab", { name: "Entities" }).click();
  });
  await test.step("Select with the keyboard and show the analysis", async () => {
    await page.locator(".graph-item button").first().focus();
    await page.keyboard.press("Enter");
    await page.getByRole("heading", { name: "Selected entity" }).waitFor();
    assert.ok(await page.locator(".graph-inspector h3").isVisible());
    const analysis = page.locator(".graph-algorithms");
    assert.equal(
      await analysis.evaluate((element) => element.open),
      true,
      "graph analysis starts expanded",
    );
    await analysis.locator("summary").click();
    assert.equal(
      await analysis.evaluate((element) => element.open),
      false,
      "graph analysis can collapse",
    );
    await analysis.locator("summary").click();
    assert.equal(
      await analysis.evaluate((element) => element.open),
      true,
      "graph analysis can reopen",
    );
    assert.deepEqual(await page.locator(".graph-algorithm-grid dt").allTextContents(), [
      "Local clustering",
      "Degree centrality",
      "Closeness centrality",
      "Betweenness centrality",
    ]);
    const displayedScores = await page
      .locator(".graph-algorithm-grid .graph-score")
      .allTextContents();
    assert.ok(
      displayedScores.every((value) => /^\d+\.\d{2}$/.test(value)),
      `analysis values show two decimals: ${displayedScores}`,
    );
    const scores = displayedScores.map(Number);
    assert.equal(scores.length, 4);
    assert.ok(
      scores.every((score) => Number.isFinite(score) && score >= 0 && score <= 1),
      `graph scores are normalized numbers: ${scores}`,
    );
    assert.ok(scores[1] > 0, "the selected connected entity has nonzero degree centrality");
    assert.equal(
      await page.locator(".graph-rank").count(),
      0,
      "rank text is replaced by spectrum bars",
    );
    const spectra = await page.locator(".graph-algorithm-grid > div").evaluateAll((cards) =>
      cards.map((card) => {
        const bar = card.querySelector(".graph-spectrum-track");
        const [minimum, maximum] = [...card.querySelectorAll(".graph-spectrum-scale span")].map(
          (label) => Number(label.textContent.match(/[\d.]+$/)?.[0]),
        );
        return {
          score: Number(card.querySelector(".graph-score").textContent),
          minimum,
          maximum,
          position: parseFloat(bar.style.getPropertyValue("--graph-spectrum-position")),
          color: getComputedStyle(bar).backgroundImage,
          description: bar.getAttribute("aria-label"),
          pointerEvents: getComputedStyle(bar).pointerEvents,
          height: getComputedStyle(bar).height,
          markerWidth: getComputedStyle(bar.querySelector(".graph-spectrum-marker")).width,
          markerHeight: getComputedStyle(bar.querySelector(".graph-spectrum-marker")).height,
          edge: bar.querySelector(".graph-spectrum-marker").dataset.edge,
        };
      }),
    );
    assert.equal(spectra.length, 4);
    assert.ok(
      await page
        .locator(".graph-spectrum-scale span")
        .evaluateAll((labels) => labels.every((label) => /^\d+\.\d{2}$/.test(label.textContent))),
      "spectrum endpoints show only their values, to two decimals",
    );
    assert.ok(
      spectra.every(
        ({ score, minimum, maximum, position, description }) =>
          minimum <= score + 0.001 &&
          score <= maximum + 0.001 &&
          position >= 0 &&
          position <= 100 &&
          description.includes("Smallest") &&
          description.includes("largest"),
      ),
      `selected scores sit on their loaded-graph spectra: ${JSON.stringify(spectra)}`,
    );
    assert.equal(
      new Set(spectra.map(({ color }) => color)).size,
      4,
      "each graph metric has a distinct colored bar",
    );
    assert.ok(
      spectra.every(
        ({ pointerEvents, height, markerWidth, markerHeight, edge }) =>
          pointerEvents === "none" &&
          height === "12px" &&
          markerWidth === (edge === "inside" ? "16px" : "8px") &&
          markerHeight === "32px",
      ),
      "spectrum bars are prominent static indicators with an hourglass marker, halved into right triangles at either end",
    );
    assert.ok(
      spectra.every(
        ({ position, minimum, maximum, edge }) =>
          edge ===
          (maximum > minimum && position <= 0
            ? "min"
            : maximum > minimum && position >= 100
              ? "max"
              : "inside"),
      ),
      `markers at an end name it: ${JSON.stringify(spectra)}`,
    );
    if (screenshot)
      await page.screenshot({
        path: screenshot.replace(/\.png$/, "-analysis.png"),
        fullPage: true,
      });
  });
  const fullTurtle = await test.step("Restore the selection after a reload", async () => {
    assert.equal(
      await page.locator(".graph-direct-relationships").evaluate((element) => element.open),
      false,
      "direct relationships start collapsed",
    );
    await page.locator(".graph-direct-relationships > summary").click();
    assert.equal(
      await page.locator(".graph-direct-relationships").evaluate((element) => element.open),
      true,
    );
    assert.ok(new URL(page.url()).searchParams.has("gsel"));
    await page.reload();
    await page
      .locator(".graph-inspector h3")
      .waitFor()
      .catch(async (error) => {
        console.error("Graph after reload:", await page.locator(".research-graph").innerText());
        console.error("URL after reload:", page.url());
        console.error("Browser errors:", errors);
        throw error;
      });
    assert.ok(
      (await diagram.getAttribute("viewBox"))
        .split(" ")
        .map(Number)
        .every((value, index) => Math.abs(value - resetViewBox[index]) < 2),
      "the fitted view survives reload",
    );
    const fullDownloadEvent = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download Turtle" }).click();
    const fullTurtle = await readFile(await (await fullDownloadEvent).path(), "utf8");
    return fullTurtle;
  });
  await test.step("Lay out the settings beside the details", async () => {
    assert.equal(
      await settings.evaluate((element) => element.open),
      false,
      "graph settings start collapsed",
    );
    const panelTopBeforeSettings = (await page.locator(".graph-side-panel").boundingBox()).y;
    const canvasTopBeforeSettings = (await page.locator(".graph-visual").boundingBox()).y;
    await openSettings();
    assert.ok(
      Math.abs((await page.locator(".graph-side-panel").boundingBox()).y - panelTopBeforeSettings) <
        3,
      "opening Settings does not move details column",
    );
    assert.ok(
      (await page.locator(".graph-visual").boundingBox()).y > canvasTopBeforeSettings,
      "Settings expands within the canvas column",
    );
    const searchBox = await page.locator(".graph-settings .search-control").boundingBox();
    const entityTypeBox = await page.getByLabel("Entity type", { exact: true }).boundingBox();
    const relationshipTypeBox = await page.getByLabel("Relationship type").boundingBox();
    const displayControlsBox = await page.locator(".graph-display-controls").boundingBox();
    assert.ok(
      entityTypeBox.y >= searchBox.y + searchBox.height,
      "type filters follow search on a new row",
    );
    assert.ok(
      Math.abs(entityTypeBox.y - relationshipTypeBox.y) < 3,
      "entity and relationship types share a row",
    );
    assert.ok(
      displayControlsBox.y >= entityTypeBox.y + entityTypeBox.height,
      "display controls follow type filters",
    );
    const sortBox = await page.locator(".graph-sort-control").boundingBox();
    const focusBox = await page.locator(".graph-focus-control").boundingBox();
    const radiusBox = await page.locator(".graph-radius-control").boundingBox();
    assert.ok(
      focusBox.x - sortBox.x - sortBox.width >= 10 && focusBox.x - sortBox.x - sortBox.width <= 24,
      "Neighborhood sits directly beside Sort entities",
    );
    assert.ok(
      Math.abs(sortBox.y - focusBox.y) < 3 && Math.abs(sortBox.y - radiusBox.y) < 3,
      "Sort, Neighborhood, and Focus radius share a row",
    );
    const sortControlBox = await page
      .locator(".graph-sort-control .skip-check-choices")
      .boundingBox();
    const neighborhoodControlBox = await page.locator(".graph-neighborhood-choices").boundingBox();
    const radiusControlBox = await radiusInput.boundingBox();
    assert.ok(
      Math.abs(sortControlBox.y - neighborhoodControlBox.y) < 2 &&
        Math.abs(sortControlBox.y - radiusControlBox.y) < 2,
      `last-row controls align at the top (${sortControlBox.y}, ${neighborhoodControlBox.y}, ${radiusControlBox.y})`,
    );
    assert.ok(
      Math.abs(
        sortControlBox.y +
          sortControlBox.height -
          neighborhoodControlBox.y -
          neighborhoodControlBox.height,
      ) < 2 &&
        Math.abs(
          sortControlBox.y + sortControlBox.height - radiusControlBox.y - radiusControlBox.height,
        ) < 3,
      `last-row controls align at the bottom (${sortControlBox.height}, ${neighborhoodControlBox.height}, ${radiusControlBox.height})`,
    );
    assert.ok(
      Math.abs(sortBox.width - radiusBox.width) < 20,
      "Focus radius is about the width of Sort entities",
    );
    // System fonts differ in width, so widen the labels to stand in for a wide one.
    const wideLabels = await page.addStyleTag({
      content: ".graph-display-controls .field > span { letter-spacing: 2px }",
    });
    const [wideSortTop, wideRadiusTop] = [
      (await page.locator(".graph-sort-control .skip-check-choices").boundingBox()).y,
      (await radiusInput.boundingBox()).y,
    ];
    assert.ok(
      Math.abs(wideSortTop - wideRadiusTop) < 2,
      `last-row controls stay aligned under a wide font (${wideSortTop}, ${wideRadiusTop})`,
    );
    await wideLabels.evaluate((element) => element.remove());
    assert.ok(
      await page
        .locator(".graph-neighborhood-choices")
        .evaluate((element) => element.classList.contains("vocabulary-choices")),
      "Neighborhood reuses the Review Settings choice styling",
    );
    assert.equal(
      await page.locator(".graph-neighborhood-choices button").count(),
      2,
      "Neighborhood offers two choices",
    );
    assert.ok(
      (await page.locator(".graph-legend").boundingBox()).y >=
        (await page.locator(".graph-visual").boundingBox()).y +
          (await page.locator(".graph-visual").boundingBox()).height,
      "expanded Settings keeps legend below canvas",
    );
    assert.ok(
      await panelReachesCanvas(),
      "expanded Settings keeps the details panel aligned with the canvas bottom",
    );
    if (screenshot)
      await page.screenshot({ path: screenshot.replace(/\.png$/, "-open.png"), fullPage: true });
  });
  await test.step("Fit the settings on a narrow screen", async () => {
    await page.setViewportSize({ width: 390, height: 844 });
    const narrowSortBox = await page.locator(".graph-sort-control").boundingBox();
    const narrowFocusBox = await page.locator(".graph-focus-control").boundingBox();
    const narrowRadiusBox = await page.locator(".graph-radius-control").boundingBox();
    assert.ok(
      Math.abs(narrowSortBox.y - narrowFocusBox.y) < 3 &&
        Math.abs(narrowSortBox.y - narrowRadiusBox.y) < 3,
      "display controls share a row on narrow screens",
    );
    assert.ok(
      await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1),
      "expanded Settings fit a narrow screen",
    );
    await page.setViewportSize({ width: 1280, height: 850 });
  });
  await test.step("Sort the entities and keep the type filter in the address", async () => {
    await page.getByRole("tab", { name: "Entities" }).click();
    await page.getByRole("button", { name: "Sort by entity type" }).click();
    assert.equal(
      await page.getByRole("button", { name: "Sort by entity type" }).getAttribute("aria-pressed"),
      "true",
    );
    const sortedKinds = await page.locator(".graph-list .graph-kind").allTextContents();
    assert.deepEqual(sortedKinds, [...sortedKinds].sort(), "entity type sort groups the list");
    await page.getByRole("button", { name: "Sort by name" }).click();
    assert.equal(
      await page.getByRole("button", { name: "Sort by name" }).getAttribute("aria-pressed"),
      "true",
    );
    await page.getByLabel("Entity type", { exact: true }).selectOption("activity");
    assert.equal(new URL(page.url()).searchParams.get("gkind"), "activity");
    await page.reload();
    await openSettings();
    assert.equal(await page.getByLabel("Entity type", { exact: true }).inputValue(), "activity");
    await page.getByLabel("Entity type", { exact: true }).selectOption("");
    assert.equal(new URL(page.url()).searchParams.has("gkind"), false);
    await page.locator('nav a[title="Portfolio"]').click();
    await page.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
    await page.locator('nav a[title="Graph"]').click();
    await openSettings();
    assert.equal(await page.getByLabel("Entity type", { exact: true }).inputValue(), "");
  });
  await test.step("Search by relationship, expression and case", async () => {
    await page.getByLabel("Relationship type").selectOption("relatesTo");
    await page.getByRole("tab", { name: "Relationships" }).click();
    assert.ok((await page.locator(".graph-relationships li").count()) > 0);
    await page.getByRole("searchbox", { name: "Search entities" }).fill("Jade");
    await page.getByRole("tab", { name: "Entities" }).click();
    assert.ok((await page.locator(".graph-item button").count()) > 0);
    await page.getByRole("searchbox", { name: "Search entities" }).fill("materials.*science");
    await settings.getByRole("button", { name: "Regular expression" }).click();
    assert.ok((await page.locator(".graph-item button").count()) > 0);
    await settings.getByRole("button", { name: "Match case" }).click();
    await page.getByRole("searchbox", { name: "Search entities" }).fill("MATERIALS-SCIENCE");
    assert.equal(await page.locator(".graph-item button").count(), 0);
    await settings.getByRole("button", { name: "Match case" }).click();
    await page.getByRole("searchbox", { name: "Search entities" }).fill("materials-science");
    assert.ok((await page.locator(".graph-item button").count()) > 0);
    await page.locator(".graph-item button").first().click();
    assert.match(
      await page.locator(".graph-inspector").innerText(),
      /Keywords[\s\S]*materials-science/,
    );
    await page.getByRole("searchbox", { name: "Search entities" }).fill("");
    await page.getByLabel("Relationship type").selectOption("");
  });
  const { focusCandidate, twoHopCount } =
    await test.step("Show the neighborhood of an entity within a radius", async () => {
      const focusCandidate = await diagram.evaluate((svg) => {
        const ids = [...svg.querySelectorAll(".graph-node")].map((node) => node.dataset.nodeId);
        const edges = [...svg.querySelectorAll(".graph-edge")].map((edge) => [
          edge.dataset.source,
          edge.dataset.target,
        ]);
        const expand = (reachable) =>
          new Set([
            ...reachable,
            ...edges
              .filter(([source, target]) => reachable.has(source) || reachable.has(target))
              .flat(),
          ]);
        return ids.find((id) => expand(expand(new Set([id]))).size > expand(new Set([id])).size);
      });
      assert.ok(focusCandidate, "sample graph contains a two-hop neighborhood");
      await diagram.locator(`.graph-node[data-node-id="${focusCandidate}"] circle`).click();
      const focusView = await diagram.getAttribute("viewBox");
      assert.equal(await neighborhoodOff.getAttribute("aria-pressed"), "true");
      await neighborhoodOn.click();
      assert.equal(await neighborhoodOn.getAttribute("aria-pressed"), "true");
      assert.equal(
        await diagram.getAttribute("viewBox"),
        focusView,
        "enabling Neighborhood keeps the camera",
      );
      await page.locator('.graph-svg[data-layout-settled="true"]').waitFor({ timeout: 20000 });
      assert.equal(
        await diagram.getAttribute("viewBox"),
        focusView,
        "Neighborhood settles without moving the camera",
      );
      await radiusInput.fill("2");
      await radiusInput.press("Tab");
      await neighborhoodOff.click();
      assert.equal(await neighborhoodOff.getAttribute("aria-pressed"), "true");
      assert.equal(
        await radiusInput.inputValue(),
        "2",
        "turning Neighborhood off keeps the chosen radius",
      );
      await radiusInput.fill("1");
      await radiusInput.press("Tab");
      await neighborhoodOn.click();
      const oneHopCount = Number(
        (await page.locator(".graph-count").innerText()).match(/^Showing (\d+)/)?.[1],
      );
      await radiusInput.fill("2");
      await radiusInput.press("Tab");
      const twoHopCount = Number(
        (await page.locator(".graph-count").innerText()).match(/^Showing (\d+)/)?.[1],
      );
      assert.ok(
        twoHopCount > oneHopCount,
        `two connections show more entities than one (${oneHopCount} -> ${twoHopCount})`,
      );
      assert.equal(await radiusInput.inputValue(), "2");
      assert.equal(
        await diagram.locator(".graph-node").count(),
        twoHopCount,
        "radius expands the diagram along with the entity list",
      );
      assert.equal(
        await diagram.getAttribute("viewBox"),
        focusView,
        "changing Focus radius keeps the camera",
      );
      await page.waitForFunction(() =>
        [...document.querySelectorAll(".graph-svg .graph-node, .graph-svg .graph-edge")].every(
          (element) => element.style.opacity === "",
        ),
      );
      assert.equal(
        await diagram.getAttribute("data-focused"),
        "true",
        "focused diagram shows the full two-connection neighborhood",
      );
      await radiusInput.fill("3");
      await radiusInput.press("Tab");
      const threeHopCount = Number(
        (await page.locator(".graph-count").innerText()).match(/^Showing (\d+)/)?.[1],
      );
      assert.equal(await radiusInput.inputValue(), "3", "radius supports values beyond two");
      assert.ok(threeHopCount >= twoHopCount, "adding another hop never removes entities");
      await radiusInput.fill("1");
      await radiusInput.press("Tab");
      assert.equal(
        Number((await page.locator(".graph-count").innerText()).match(/^Showing (\d+)/)?.[1]),
        oneHopCount,
        "one connection restores the smaller neighborhood",
      );
      await radiusInput.fill("2");
      await radiusInput.press("Tab");
      return { focusCandidate, twoHopCount };
    });
  await test.step("Keep Neighborhood when the selection is cleared", async () => {
    const focusedCanvas = await emptyGraphPoint();
    assert.ok(focusedCanvas, "focused graph has a visible empty canvas point");
    await page.mouse.click(focusedCanvas.x, focusedCanvas.y);
    assert.equal(
      await diagram.locator(".graph-node.selected").count(),
      0,
      "empty-canvas click clears the selected entity",
    );
    assert.equal(
      await neighborhoodOn.getAttribute("aria-pressed"),
      "true",
      "empty-canvas click keeps Neighborhood enabled",
    );
    assert.equal(await radiusInput.inputValue(), "2", "empty-canvas click keeps Focus radius");
    await diagram.locator(`.graph-node[data-node-id="${focusCandidate}"] circle`).click();
    assert.equal(
      Number((await page.locator(".graph-count").innerText()).match(/^Showing (\d+)/)?.[1]),
      twoHopCount,
      "new selection applies the retained Neighborhood setting",
    );
  });
  await test.step("Download the whole graph as Turtle, whatever is filtered", async () => {
    await page.getByRole("button", { name: "Zoom in" }).click();
    await page.getByRole("button", { name: "Fit graph", exact: true }).click();
    await page.getByRole("button", { name: "Fit graph from minimap" }).click();
    const downloadEvent = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download Turtle" }).click();
    const download = await downloadEvent;
    assert.equal(download.suggestedFilename(), "acorn-research-graph.ttl");
    const turtle = await readFile(await download.path(), "utf8");
    assert.match(turtle, /<urn:acorn:graph:class:/);
    assert.match(turtle, /<urn:acorn:graph:[0-9a-f]{64}>/);
    assert.match(turtle, /<urn:acorn:graph:predicate:/);
    assert.ok(turtle.length > 100);
    assert.equal(turtle, fullTurtle, "Filters do not change Turtle export scope");
  });
  await test.step("Open the source file in Review", async () => {
    const sourcePath = await page
      .locator(".graph-provenance div")
      .filter({ has: page.locator("dt", { hasText: "RAD file" }) })
      .locator("dd")
      .innerText();
    await page.getByRole("link", { name: "Open source file in Review" }).click();
    await page.getByRole("heading", { name: "Review", exact: true }).waitFor();
    assert.ok((await page.locator(".sidebar-session").getAttribute("title")).includes(sourcePath));
    assert.ok(
      (await page.locator(".code-editor .cm-content").first().innerText()).trim().length > 0,
      "Review loads the selected source content",
    );
    await page.locator(".code-editor .cm-content").first().focus();
    await page.keyboard.press("Control+\\");
    assert.equal(
      await page.locator(".nav-controls button.collapse").getAttribute("aria-expanded"),
      "false",
      "left sidebar hotkey works from the editor",
    );
    await page.keyboard.press("Control+\\");
    assert.equal(
      await page.locator(".nav-controls button.collapse").getAttribute("aria-expanded"),
      "true",
      "left sidebar hotkey restores the sidebar on Review",
    );
  });
  await test.step("Offer the example again once the input changes", async () => {
    const inputHeadingHeight = (await page.locator(".input-heading").boundingBox()).height;
    await page.getByRole("button", { name: "Use example" }).click();
    assert.equal(await page.getByRole("button", { name: "Use example" }).count(), 0);
    assert.equal(
      await page
        .locator(".input-heading .sample-action")
        .evaluate((button) => getComputedStyle(button).visibility),
      "hidden",
      "loaded example hides its action",
    );
    assert.ok(
      Math.abs((await page.locator(".input-heading").boundingBox()).height - inputHeadingHeight) <
        1,
      "Input heading keeps its height when the example action is hidden",
    );
    await page.locator('nav a[title="Graph"]').click();
    await page.locator('nav a[title="Review"]').click();
    assert.equal(
      await page.getByRole("button", { name: "Use example" }).count(),
      0,
      "example state survives navigation",
    );
    await page.locator(".loaded-tree > summary").click();
    await page.locator(".loaded-tree .file-tree details").evaluateAll((folders) =>
      folders.forEach((folder) => {
        folder.open = true;
      }),
    );
    await page.locator(".loaded-tree .file-leaf:not([disabled])").first().click();
    await page.getByRole("button", { name: "Use example" }).waitFor();
    await page.locator(".loaded-tree > summary").click();
    await page.getByRole("button", { name: "Use example" }).click();
    await page.locator(".code-editor .cm-content").first().focus();
    await page.keyboard.press("ControlOrMeta+A");
    await page.keyboard.press("Backspace");
    await page.getByRole("button", { name: "Use example" }).waitFor();
    await page.getByRole("button", { name: "Use example" }).click();
    await page.getByRole("button", { name: "Clear", exact: true }).click();
    await page.getByRole("button", { name: "Use example" }).waitFor();
    assert.ok(
      Math.abs((await page.locator(".input-heading").boundingBox()).height - inputHeadingHeight) <
        1,
      "Input heading keeps its height when the example action returns",
    );
    await page.locator('nav a[title="Graph"]').click();
  });
  await test.step("Open the menu with the keyboard on a narrow screen", async () => {
    await page.setViewportSize({ width: 390, height: 844 });
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1));
    await page.keyboard.press("Control+\\");
    assert.equal(
      await page.locator("#nav-toggle").getAttribute("aria-expanded"),
      "true",
      "left panel hotkey opens the mobile drawer",
    );
    await page.keyboard.press("Control+\\");
    assert.equal(
      await page.locator("#nav-toggle").getAttribute("aria-expanded"),
      "false",
      "left panel hotkey closes the mobile drawer",
    );
    await page.setViewportSize({ width: 1280, height: 850 });
  });
  await test.step("Load more records than the diagram draws", async () => {
    await page.locator('nav a[title="Home"]').click();
    await page.getByRole("button", { name: "Open file or folder", exact: false }).click();
    const fileEvent = page.waitForEvent("filechooser");
    await page.getByRole("button", { name: "Files", exact: true }).click();
    const seed = JSON.parse(
      await readFile(new URL("../../assets/examples/publications.json", import.meta.url), "utf8"),
    );
    // 160 records author more relationships than the 3,000 the diagram draws.
    const files = Array.from({ length: 160 }, (_, index) => {
      const activity = structuredClone(seed);
      activity.meta.identifier = `graph-scale-${index}`;
      activity.meta.pid = `10.5072/acorn-graph-scale-${index}`;
      for (const entry of activity.logbook.entries) entry.projectId = activity.meta.identifier;
      return {
        name: `graph-scale-${index}.json`,
        mimeType: "application/json",
        buffer: Buffer.from(JSON.stringify(activity)),
      };
    });
    await (await fileEvent).setFiles(files);
    await page
      .locator(".load-status")
      .getByText("160 files loaded", { exact: false })
      .waitFor({ timeout: 60000 })
      .catch(async (error) => {
        console.error("Loader state:", await page.locator(".home").innerText());
        console.error("Session state:", await page.locator(".sidebar-session").innerText());
        throw error;
      });
    assert.match(
      await page.locator(".sidebar-session").innerText(),
      /0 activities · 160 files/,
      "Only index files count as projects; Graph reads every valid activity",
    );
    const largeGraphStarted = Date.now();
    await page.locator('nav a[title="Graph"]').click();
    await page.getByText("Overview:", { exact: false }).waitFor();
    console.log(`The oversized graph was shown after ${Date.now() - largeGraphStarted} ms.`);
    assert.equal(await page.locator(".graph-svg").count(), 1);
    const [largeEntities, largeRelationships] = (await page.locator(".graph-count").innerText())
      .match(/from (\d+) entities and (\d+) relationships/)
      .slice(1)
      .map(Number);
    assert.ok(
      largeRelationships > 3000,
      `the fixture exceeds the diagram budget (${largeRelationships} relationships)`,
    );
    const drawnNodes = await page.locator(".graph-node").count();
    assert.ok(
      drawnNodes > 0 && drawnNodes <= 1500,
      `the overview draws at most 1,500 entities (${drawnNodes})`,
    );
    const drawnEdges = await page.locator(".graph-edge").count();
    assert.ok(
      drawnEdges > 0 && drawnEdges <= 3000,
      `the overview draws at most 3,000 relationships (${drawnEdges})`,
    );
    const largeDownloadEvent = page.waitForEvent("download");
    await page.getByRole("button", { name: "Download Turtle" }).click();
    const largeTurtle = await readFile(await (await largeDownloadEvent).path(), "utf8");
    assert.match(
      largeTurtle,
      /graph-scale-159/,
      "oversized graph still exports the complete Turtle projection",
    );
    await page.getByRole("tab", { name: "Entities" }).click();
    assert.equal(
      await page.locator(".graph-item").count(),
      largeEntities,
      "the entity list keeps every match beyond the diagram budget",
    );
    await openSettings();
    await page.getByLabel("Entity type", { exact: true }).selectOption("activity");
    await page.locator(".graph-svg").waitFor();
    await page.locator(".graph-item button").first().click();
    assert.equal(
      await page.locator(".graph-direct-relationships").evaluate((element) => element.open),
      false,
      "new selections start with relationships closed",
    );
    await page.locator(".graph-direct-relationships > summary").click();
    assert.match(await page.locator(".graph-inspector").innerText(), /relation type: References/);
  });
  await test.step("Delete the saved graph with all data", async () => {
    await page.locator('nav a[title="Settings"]').click();
    await page.waitForFunction(() => localStorage.getItem("acorn.v1.view.graph") !== null);
    await page.locator("#browser-storage > summary").click();
    await page.getByRole("button", { name: "Delete all data" }).click();
    await page
      .locator(".sidebar-session")
      .getByText("0 activities · 0 files", { exact: true })
      .waitFor();
    const graphDeletion = await page.evaluate(() => ({
      saved: localStorage.getItem("acorn.v1.view.graph") !== null,
      clearAvailable: typeof window.acornGraphView?.clear === "function",
      status:
        document.querySelector('.page[data-page="settings"] [role="alert"]')?.textContent ?? "",
    }));
    assert.equal(
      graphDeletion.saved,
      false,
      `Delete all data removes the saved graph view, which names the files: ${JSON.stringify(graphDeletion)}`,
    );
    await page.locator("#appearance-settings > summary").click();
    await page.getByRole("button", { name: "Clear saved settings" }).click();
    await page.waitForFunction(() => localStorage.getItem("acorn.v1.view.graph") === null);
    await page.locator('nav a[title="Graph"]').click();
    await page.getByRole("heading", { name: "No validated research activities loaded" }).waitFor();
    assert.equal(new URL(page.url()).searchParams.has("gsel"), false);
  });
  assert.deepEqual(errors, []);
});
