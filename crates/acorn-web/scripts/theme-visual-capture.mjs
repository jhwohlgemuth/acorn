import assert from "node:assert/strict";
import { mkdir, readFile, readdir, stat, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { arch, platform, release } from "node:os";
import { extname, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, firefox, webkit } from "playwright";
import { comparePixels, decodePng, sha256 } from "./theme-visual-compare.mjs";

const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".png": "image/png", ".svg": "image/svg+xml", ".wasm": "application/wasm", ".woff2": "font/woff2" };
async function fileManifest(directory, relative = "") {
  const entries = await readdir(resolve(directory, relative), { withFileTypes: true });
  const groups = await Promise.all(entries.sort((left, right) => left.name.localeCompare(right.name, "en")).map(async (entry) => {
    const path = relative ? `${relative}/${entry.name}` : entry.name;
    assert.ok(!entry.isSymbolicLink(), `Build assets must not be symlinks: ${path}`);
    return entry.isDirectory() ? fileManifest(directory, path) : [{ path, sha256: sha256(await readFile(resolve(directory, path))) }];
  }));
  return groups.flat();
}
async function serve(root, prefix) {
  const server = createServer(async (request, response) => {
    try {
      const path = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
      assert.ok(path.startsWith(`${prefix}/`), "Request escaped base path");
      const file = resolve(root, `.${path.slice(prefix.length)}`);
      assert.ok(file === root || file.startsWith(`${root}${sep}`), "Request escaped build directory");
      const candidate = await stat(file).then((info) => info.isDirectory() ? resolve(file, "index.html") : file).catch(() => file);
      const bytes = await readFile(candidate).catch(() => null);
      const fallback = !extname(path);
      response.writeHead(bytes || fallback ? 200 : 404, { "Content-Type": bytes ? (types[extname(candidate)] ?? "application/octet-stream") : "text/html" });
      response.end(bytes ?? (fallback ? await readFile(resolve(root, "index.html")) : "Missing asset"));
    } catch {
      response.writeHead(404).end();
    }
  });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  return server;
}
async function prepare(page, scene, origin, prefix) {
  await page.addInitScript(({ theme, accent, syntax, storage }) => {
    localStorage.setItem("acorn.theme.v1", theme);
    localStorage.setItem("acorn.grid.accent.v1", accent ?? "tron");
    localStorage.setItem("acorn.syntax.theme.v1", syntax ?? "auto");
    localStorage.setItem("acorn.tour.completed.v1", "true");
    if (storage && navigator.storage) {
      // WebKit may return another StorageManager wrapper on later reads.
      const manager = navigator.storage;
      Object.defineProperty(manager, "estimate", { value: async () => storage });
      Object.defineProperty(navigator, "storage", { value: manager });
    }
  }, scene);
  await page.clock.setFixedTime(new Date("2026-11-30T12:00:00Z"));
  await page.goto(`${origin}${prefix}${scene.route}`);
  await page.locator(".workspace").waitFor();
  await page.waitForFunction(() => Boolean(window.acornChrome?.theme && window.acornWorkspace));
  assert.equal(await page.evaluate(() => Date.now()), Date.parse("2026-11-30T12:00:00Z"), "Browser date fixture was not installed");
  for (const step of scene.steps ?? []) {
    const target = step.role ? page.getByRole(step.role, { name: step.name, exact: true }) : page.locator(step.selector);
    await target.waitFor({ state: "visible" });
    assert.equal(await target.count(), 1, `Ambiguous or missing target: ${JSON.stringify(step)}`);
    if (step.action === "click") await target.click();
    else if (step.action === "fill") await target.fill(step.value);
    else if (step.action === "focus") await target.focus();
    else if (step.action === "hover") await target.hover();
    else if (step.action === "wait") await target.waitFor();
    else throw new Error(`Unknown capture step: ${step.action}`);
  }
  if (scene.expand) {
    const opened = [];
    let remaining = await page.locator(`${scene.expand} details:not([name]):not([open]) > summary`).count();
    while (remaining > 0 && opened.length < 200) {
      const target = await page.locator(`${scene.expand} details:not([name]):not([open]) > summary`).first().elementHandle();
      assert.ok(target, "Disclosure disappeared during preparation");
      try {
        opened.push(await target.textContent());
        await target.click();
        await page.waitForFunction((summary) => !summary.isConnected || summary.parentElement.open, target);
        await page.evaluate(() => new Promise((ready) => requestAnimationFrame(ready)));
      } finally { await target.dispose(); }
      remaining = await page.locator(`${scene.expand} details:not([name]):not([open]) > summary`).count();
    }
    assert.equal(remaining, 0, `Disclosures failed to settle: ${JSON.stringify(opened)}`);
  }
  let mapState = null;
  if (scene.map) {
    await page.locator(".cesium-widget canvas").waitFor();
    // The pinned Resium build holds the production Viewer in a React ref. Read it
    // in the capture process only; no theme, layout, data or application code changes.
    const viewer = await page.evaluateHandle(() => {
      const stack = [...document.querySelectorAll("*")].flatMap((element) => Object.keys(element).filter((key) => key.startsWith("__reactContainer")).map((key) => element[key]));
      const seen = new Set();
      let found;
      while (stack.length && !found) {
        const fiber = stack.pop();
        if (fiber && !seen.has(fiber)) {
          seen.add(fiber);
          stack.push(fiber.child, fiber.sibling, fiber.alternate);
          let hook = fiber.memoizedState;
          const hooks = new Set();
          while (hook && !hooks.has(hook) && !found) {
            hooks.add(hook);
            const candidate = hook.memoizedState?.current?.cesiumElement;
            if (candidate?.scene?.globe) found = candidate;
            hook = hook.next;
          }
        }
      }
      return found;
    });
    try {
      await viewer.evaluate((viewer) => { viewer.clock.shouldAnimate = false; viewer.clock.canAnimate = false; viewer.clock.currentTime = viewer.clock.currentTime.constructor.fromIso8601("2026-11-30T12:00:00Z"); });
      await page.waitForFunction((viewer) => {
        const ready = (primitive) => {
          const manager = primitive.environmentMapManager;
          const lighting = !manager || (!Object.entries(manager).some(([key, value]) => key.endsWith("Dirty") && value === true) && !manager._radianceMapComputeCommands.some(Boolean) && !manager._convolutionComputeCommands.some(Boolean));
          return primitive.ready !== false && lighting && (typeof primitive.get !== "function" || !Number.isInteger(primitive.length) || Array.from({ length: primitive.length }, (_, index) => primitive.get(index)).every(ready));
        };
        viewer?.scene.requestRender();
        return Boolean(viewer?.scene.globe.tilesLoaded && ready(viewer.scene.primitives));
      }, viewer);
      await viewer.evaluate((viewer) => new Promise((done) => {
        const remove = viewer.scene.postRender.addEventListener(() => { remove(); done(); });
        viewer.scene.requestRender();
      }));
      mapState = await viewer.evaluate((viewer) => ({ time: { dayNumber: viewer.clock.currentTime.dayNumber, secondsOfDay: viewer.clock.currentTime.secondsOfDay }, camera: { position: viewer.camera.position, direction: viewer.camera.direction, up: viewer.camera.up } }));
    } finally { await viewer.dispose(); }
  }
  if (!(scene.steps ?? []).some((step) => step.action === "hover")) await page.mouse.move(0, 0);
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all([...document.images].filter((image) => image.getClientRects().length).map((image) => image.decode()));
    for (const animation of document.getAnimations()) {
      if (animation instanceof CSSTransition) animation.finish();
      else { animation.pause(); animation.currentTime = 0; }
    }
  });
  await page.waitForFunction(() => [...document.querySelectorAll(".code-editor")].every((editor) => !editor.getClientRects().length || editor.querySelector(".cm-content")));
  await page.evaluate(() => new Promise((ready) => requestAnimationFrame(() => requestAnimationFrame(ready))));
  return { mapState };
}

export async function capture(configuration) {
  assert.equal(configuration.version, 1);
  assert.equal(configuration.repetitions, 3, "Baseline repeatability requires three independent captures");
  assert.ok(configuration.scenes.length > 0);
  assert.equal(new Set(configuration.scenes.map((scene) => scene.id)).size, configuration.scenes.length, "Duplicate scene IDs");
  const root = resolve(configuration.build);
  const output = resolve(configuration.output);
  const prefix = configuration.prefix ?? "";
  assert.ok(prefix === "" || /^\/[a-zA-Z0-9_-]+$/.test(prefix));
  const source = JSON.parse(await readFile(configuration.sourceManifest, "utf8"));
  assert.equal(sha256(await readFile(source.source_archive)), source.source_archive_sha256, "Frozen source archive changed");
  const buildManifest = await fileManifest(root);
  const protocolSha256 = sha256(Buffer.concat(await Promise.all([readFile(fileURLToPath(import.meta.url)), readFile(new URL("theme-visual-compare.mjs", import.meta.url))])));
  const server = await serve(root, prefix);
  const origin = `http://127.0.0.1:${server.address().port}`;
  const summaries = [];
  try {
    await mkdir(output, { recursive: true });
    await writeFile(resolve(output, "build.json"), `${JSON.stringify(buildManifest, null, 2)}\n`, { flag: "wx" });
    await Promise.all([
      writeFile(resolve(output, "configuration.json"), `${JSON.stringify(configuration, null, 2)}\n`, { flag: "wx" }),
      readFile(fileURLToPath(import.meta.url)).then((bytes) => writeFile(resolve(output, "protocol-capture.mjs"), bytes, { flag: "wx" })),
      readFile(new URL("theme-visual-compare.mjs", import.meta.url)).then((bytes) => writeFile(resolve(output, "protocol-compare.mjs"), bytes, { flag: "wx" })),
    ]);
    for (const engine of configuration.engines) {
      assert.ok(["chromium", "firefox", "webkit"].includes(engine), "Native capture requires a native adapter; browser engines are not substitutes");
      const browserType = { chromium, firefox, webkit }[engine];
      const launchArgs = engine === "chromium" && configuration.renderer !== "hardware" ? ["--disable-gpu", "--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] : [];
      if (engine === "chromium" && configuration.rasterThreads === 1) launchArgs.push("--num-raster-threads=1", "--disable-partial-raster");
      const browser = await browserType.launch({ args: launchArgs });
      try {
        const environment = { engine, launchArgs, version: browser.version(), executableSha256: sha256(await readFile(browserType.executablePath())), os: platform(), osRelease: release(), arch: arch(), locale: "en-US", timezoneId: "America/New_York", deviceScaleFactor: 1, colorScheme: "light", reducedMotion: "reduce" };
        await writeFile(resolve(output, `${engine}-environment.json`), `${JSON.stringify(environment, null, 2)}\n`, { flag: "wx" });
        for (const scene of configuration.scenes) {
          assert.match(scene.id, /^[a-z0-9_-]+$/);
          assert.ok(scene.route.startsWith("/") && !scene.route.startsWith("//"));
          const images = [];
          const sceneDirectory = resolve(output, engine, scene.id);
          await mkdir(sceneDirectory, { recursive: true });
          for (let repetition = 0; repetition < 3; repetition += 1) {
            const context = await browser.newContext({ viewport: scene.viewport, deviceScaleFactor: 1, locale: environment.locale, timezoneId: environment.timezoneId, colorScheme: environment.colorScheme, reducedMotion: environment.reducedMotion, serviceWorkers: "block" });
            try {
              const page = await context.newPage();
              const failures = [];
              page.setDefaultTimeout(30000);
              page.on("pageerror", (error) => failures.push(error.message));
              page.on("response", (response) => { if (response.status() >= 400) failures.push(`${response.status()} ${new URL(response.url()).pathname}`); });
              const frames = await Promise.all((scene.animationFrames ?? []).map(async (frame) => {
                assert.equal(frame.frame, 0, "Only the declared original first frame is supported");
                const assets = buildManifest.filter((asset) => asset.sha256 === frame.sourceSha256);
                assert.ok(assets.length > 0, "Animated source is absent from the frozen build");
                const bytes = await readFile(frame.png);
                assert.equal(sha256(bytes), frame.pngSha256, "Animation frame fixture changed");
                decodePng(bytes);
                return { paths: assets.map((asset) => `${prefix}/${asset.path}`), bytes };
              }));
              await context.route("**/*", async (route) => {
                const url = new URL(route.request().url());
                if (url.origin === origin) {
                  const frame = frames.find((candidate) => candidate.paths.includes(decodeURIComponent(url.pathname)));
                  if (frame) await route.fulfill({ body: frame.bytes, contentType: "image/png" });
                  else await route.continue();
                } else { failures.push(`External request: ${url.origin}`); await route.abort(); }
              });
              const captureState = await prepare(page, scene, origin, prefix);
              assert.deepEqual(failures, [], "Capture contains missing assets, external requests or application errors");
              const observed = await page.evaluate(() => {
                const locator = (element) => {
                  const segments = [];
                  let current = element;
                  while (current && current !== document.documentElement) {
                    if (current.id && document.querySelectorAll(`#${CSS.escape(current.id)}`).length === 1) { segments.unshift(`#${CSS.escape(current.id)}`); break; }
                    const siblings = [...current.parentElement.children].filter((sibling) => sibling.tagName === current.tagName);
                    segments.unshift(`${current.tagName.toLowerCase()}:nth-of-type(${siblings.indexOf(current) + 1})`);
                    current = current.parentElement;
                  }
                  return segments.join(" > ");
                };
                const controls = [...document.querySelectorAll("button, input, textarea, select, summary, [role='radio'], [role='switch'], [role='tab'], [role='checkbox'], [role='combobox'], [contenteditable='true']")].filter((element) => element.getClientRects().length).map((element) => ({
                  tag: element.tagName, type: element.getAttribute("type"), label: element.getAttribute("aria-label") ?? element.labels?.[0]?.textContent?.trim() ?? element.textContent.trim(), id: element.id,
                  locator: locator(element), section: element.closest("details")?.querySelector(":scope > summary")?.textContent.trim() ?? null,
                  disabled: element.disabled ?? false, readOnly: element.readOnly ?? false, role: element.getAttribute("role"),
                  checked: element.checked ?? null, pressed: element.getAttribute("aria-pressed"), selected: element.getAttribute("aria-selected"), invalid: element.getAttribute("aria-invalid"), busy: element.getAttribute("aria-busy"),
                  bounds: element.getBoundingClientRect().toJSON(),
                }));
                return { theme: document.querySelector(".workspace")?.dataset.theme, controls };
              });
              assert.equal(observed.theme, scene.theme, "Requested theme was not applied");
              const bytes = scene.crop ? await page.locator(scene.crop).screenshot({ animations: "disabled", caret: "hide" }) : await page.screenshot({ animations: "disabled", fullPage: true, caret: "hide" });
              images.push(bytes);
              const metadata = { scene: `${engine}/${scene.id}`, imageSha256: sha256(bytes), sourceSha256: source.source_archive_sha256, buildSha256: sha256(JSON.stringify(buildManifest)), fixtureSha256: sha256(JSON.stringify(scene)), protocolSha256, environmentSha256: sha256(JSON.stringify({ ...environment, viewport: scene.viewport })), viewport: scene.viewport, captureState, observed, repetition, status: "repeatability-probe-not-accepted-baseline" };
              const path = resolve(sceneDirectory, `${repetition}.png`);
              await writeFile(path, bytes, { flag: "wx" });
              await writeFile(`${path}.json`, `${JSON.stringify(metadata, null, 2)}\n`, { flag: "wx" });
            } finally { await context.close(); }
          }
          const differences = [[0, 1], [0, 2], [1, 2]].map(([left, right]) => ({ ...comparePixels(decodePng(images[left]), decodePng(images[right])), pair: [left, right] }));
          const summary = { scene: `${engine}/${scene.id}`, stable: differences.every((result) => result.pass), repetitions: 3, differences: differences.map(({ changedPixels, maxChannelDelta, pair }) => ({ pair, changedPixels, maxChannelDelta })) };
          summaries.push(summary);
          console.log(JSON.stringify(summary));
        }
      } finally { await browser.close(); }
    }
  } finally {
    await new Promise((done) => server.close(done));
    await writeFile(resolve(output, "repeatability.json"), `${JSON.stringify({ complete: summaries.length === configuration.scenes.length * configuration.engines.length, scenes: summaries }, null, 2)}\n`);
  }
  assert.equal(summaries.length, configuration.scenes.length * configuration.engines.length);
  assert.ok(summaries.every((scene) => scene.stable), "Unstable repeats cannot become migration baselines");
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  assert.equal(process.argv.length, 3, "Usage: node theme-visual-capture.mjs configuration.json");
  await capture(JSON.parse(await readFile(process.argv[2], "utf8")));
}
