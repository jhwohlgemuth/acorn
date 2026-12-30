// Drift, semantic-version and package-only update checks for the design-system package.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { build, staleErrors } from "../build.mjs";
import { untar } from "./archive.mjs";
import { changes, driftErrors, readSources, surface, versionErrors } from "./check-drift.mjs";
import { distributions, packageFiles } from "./package.mjs";

const sources = await readSources();
const files = await packageFiles();

/** Copies the package as `version` with some text files rewritten. */
function release(version, edits = {}) {
  const pkg = JSON.parse(files.get("package.json").toString());
  const next = new Map(files);
  next.set("package.json", Buffer.from(JSON.stringify({ ...pkg, version })));
  for (const [path, edit] of Object.entries(edits)) {
    const before = next.get(path).toString();
    const after = edit(before);
    assert.notEqual(after, before, `${path}: the edit must change something`);
    next.set(path, Buffer.from(after));
  }
  return next;
}
const editJson = (edit) => (text) => {
  const value = JSON.parse(text);
  edit(value);
  return JSON.stringify(value);
};
const versions = (from, to, edits) =>
  versionErrors(surface(release(from)), surface(release(to, edits)));

test("the checkout has no drift", () => {
  assert.deepEqual(driftErrors(sources), []);
});

test("the book's theme previews use the published colors", async () => {
  const read = async (path) => JSON.parse(await readFile(new URL(path, import.meta.url), "utf8"));
  const page = await readFile(
    new URL("../../../../docs/src/concepts/leaf.md", import.meta.url),
    "utf8",
  );
  const { tokens } = await read("../tokens/foundations.json");
  const { themes } = await read("../themes/themes.json");
  const previews = [...page.matchAll(/data-leaf-theme="([^"]+)" style="([^"]+)"/g)];
  assert.deepEqual(
    previews.map(([, id]) => id),
    themes.map(({ id }) => id),
  );
  previews.forEach(([, , style], index) => {
    const values = Object.fromEntries([
      ...tokens.map(({ id, value }) => [id, value]),
      ...themes[index].tokens.map(({ token, value }) => [token, value]),
    ]);
    style.split(";").forEach((declaration) => {
      const [name, ...value] = declaration.split(":");
      assert.equal(value.join(":"), values[name.slice(2)], `${themes[index].id} ${name}`);
    });
  });
});

test("every kind of drift is reported", () => {
  const cases = [
    [
      { appCss: `${sources.appCss}.workspace[data-theme=sepia]{color:red}` },
      "app.css themes: unexpected sepia",
    ],
    [
      { catalog: sources.catalog.replace("registry.js", "themes.js") },
      "catalog appearance menu: does not use the theme registry",
    ],
    [
      {
        catalog: sources.catalog.replace(
          'aria-label="Appearance">',
          'aria-label="Appearance"><option value="gird">',
        ),
      },
      "catalog appearance menu: unexpected gird",
    ],
    [
      { registry: sources.registry.filter(({ id }) => id !== "grid") },
      "theme packages: missing grid",
    ],
    [{ registry: [...sources.registry, { id: "sepia" }] }, "theme packages: unexpected sepia"],
    [
      {
        catalog: sources.catalog.replace(
          'class="specimen" id="cards"',
          'class="specimen" id="card"',
        ),
      },
      "catalog sections: missing cards",
    ],
    [
      { usage: sources.usage.replace('<option value="retro">', '<option value="">') },
      "HTML example theme menu: missing retro",
    ],
    [
      { preview: sources.preview.replace("items: themeIds", 'items: ["dark"]') },
      "Storybook appearance menu: does not use the theme registry",
    ],
    [{ stories: sources.stories.slice(1) }, "Storybook stories: missing "],
    [{ pkg: { ...sources.pkg, version: "9.9.9" } }, "agent-manifest.json: version "],
    [{ files: [...sources.files, "notes.md"] }, "notes.md: neither exported"],
    [
      { files: sources.files.filter((path) => path !== "AGENTS.md") },
      "package.mjs: exported AGENTS.md does not exist",
    ],
  ];
  for (const [change, expected] of cases) {
    const errors = driftErrors({ ...sources, ...change });
    assert.ok(
      errors.some((error) => error.startsWith(expected)),
      `${expected}\n${errors.join("\n")}`,
    );
  }
});

test("generated files that no longer match production are stale", async () => {
  const { files: generated } = await build();
  assert.deepEqual(await staleErrors(generated), []);
  const changed = new Map(generated).set("tokens/tokens.css", Buffer.from(".workspace {}\n"));
  assert.match((await staleErrors(changed)).join("\n"), /^stale tokens\/tokens\.css/);
});

test("a recorded release still matches the package it came from", () => {
  const recorded = JSON.parse(JSON.stringify(surface(files)));
  assert.deepEqual(changes(recorded, surface(files)), []);
});

test("versions must rise as far as the change requires", () => {
  const dropToken = {
    "tokens/foundations.json": editJson(({ tokens }) =>
      tokens.splice(
        tokens.findIndex(({ id }) => id === "canvas"),
        1,
      ),
    ),
  };
  const addState = {
    "components.json": editJson(({ components }) => components[0].states.push({ id: "extra" })),
  };
  const recolor = {
    "tokens/foundations.json": editJson(({ tokens }) => {
      tokens.find(({ id }) => id === "canvas").value = "#123456";
    }),
  };
  const prose = { "AGENTS.md": (text) => `${text}\nMore.` };
  const widen = {
    "components.json": editJson(({ components }) => {
      components[0].responsive.minInlineSize += 100;
    }),
  };
  const dropLimit = {
    "components.json": editJson(({ components }) => {
      delete components[0].responsive.minInlineSize;
    }),
  };
  const addLimit = {
    "components.json": editJson(({ components }) => {
      components.find(
        ({ responsive }) => responsive.minInlineSize === undefined,
      ).responsive.minInlineSize = 320;
    }),
  };
  const addComponent = {
    "components.json": editJson(({ components }) => {
      components.push({ ...components[0], id: "extra" });
    }),
  };
  const dropRule = {
    "agent-manifest.json": editJson(({ guidance }) => guidance.prohibited.pop()),
  };
  const rewordRule = {
    "agent-manifest.json": editJson(({ guidance }) => {
      guidance.prohibited[0].statement += " More.";
    }),
  };
  const editManifest = {
    "package.json": editJson((pkg) => {
      pkg.description += " More.";
    }),
  };
  assert.deepEqual(versions("1.0.0", "1.0.0"), []);
  for (const [from, to, edits, needed] of [
    ["1.0.0", "1.0.0", prose, "patch"],
    ["1.0.0", "1.0.1", prose, null],
    ["1.0.0", "1.0.1", recolor, "minor"],
    ["1.0.0", "1.1.0", recolor, null],
    ["1.0.0", "1.0.1", addState, "minor"],
    ["1.0.0", "1.1.0", dropToken, "major"],
    ["1.0.0", "1.1.0", widen, "major"],
    ["1.0.0", "1.1.0", addLimit, "major"],
    ["1.0.0", "1.1.0", addComponent, null],
    ["1.0.0", "1.0.1", dropLimit, "minor"],
    ["1.0.0", "1.1.0", dropLimit, null],
    ["1.0.0", "1.1.0", dropRule, "major"],
    ["1.0.0", "1.0.0", rewordRule, "patch"],
    ["1.0.0", "1.0.0", editManifest, "patch"],
    ["1.0.0", "2.0.0", dropToken, null],
    ["0.1.0", "0.1.1", dropToken, "minor"],
    ["0.1.0", "0.2.0", dropToken, null],
    ["0.1.0-candidate", "0.1.0", dropToken, null],
  ]) {
    const errors = versions(from, to, edits);
    if (needed === null) assert.deepEqual(errors, [], `${from} -> ${to}`);
    else
      assert.match(errors[0] ?? "", new RegExp(`needs a ${needed} increase`), `${from} -> ${to}`);
  }
  assert.match(versions("1.1.0", "1.0.0")[0], /is lower than released/);
  assert.ok(versions("1.0.0", "1.1.0", dropToken).includes("  breaking: removed token/canvas"));
});

test("a downstream page takes a compatible release by replacing only the package", async () => {
  const project = await mkdtemp(join(tmpdir(), "acorn-design-consumer-"));
  const browser = await chromium.launch(
    process.env.ACORN_CHROMIUM_PATH ? { executablePath: process.env.ACORN_CHROMIUM_PATH } : {},
  );
  try {
    const install = async (contents) => {
      await rm(join(project, "vendor/leaf"), { recursive: true, force: true });
      for (const [path, bytes] of contents) {
        await mkdir(dirname(join(project, "vendor/leaf", path)), { recursive: true });
        await writeFile(join(project, "vendor/leaf", path), bytes);
      }
    };
    const page = join(project, "index.html");
    const source = `<!doctype html><html lang="en"><title>Consumer</title><link rel="stylesheet" href="vendor/leaf/tokens/tokens.css"><style>.workspace{background:var(--canvas);color:var(--text)}</style><div class="workspace">Sample <img src="vendor/leaf/assets/acorn.svg" alt="ACORN"></div></html>`;
    await writeFile(page, source);
    const tab = await browser.newPage();
    const rendered = async () => {
      await tab.goto(pathToFileURL(page).href);
      return tab.evaluate(() => ({
        background: getComputedStyle(document.querySelector(".workspace")).backgroundColor,
        artwork: document.querySelector("img").naturalWidth > 0,
      }));
    };

    // Start from the real archive, exactly as a consumer would unpack it.
    const outputs = await distributions();
    const [archive] = [...outputs].find(([name]) => name.endsWith(".tar.gz"));
    const unpacked = [...untar(outputs.get(archive))].map(([path, bytes]) => [
      path.slice("package/".length),
      bytes,
    ]);
    await install(new Map(unpacked));
    const before = await rendered();
    assert.equal(before.artwork, true);

    const recolored = release("0.2.0", {
      "tokens/tokens.css": (text) => text.replace(/--canvas: [^;]+;/, "--canvas: #123456;"),
      "tokens/foundations.json": editJson(({ tokens }) => {
        tokens.find(({ id }) => id === "canvas").value = "#123456";
      }),
    });
    assert.deepEqual(versionErrors(surface(release("0.1.0")), surface(recolored)), []);
    await install(recolored);
    const after = await rendered();
    assert.notEqual(after.background, before.background);
    assert.deepEqual(after, { background: "rgb(18, 52, 86)", artwork: true });
    assert.equal(await readFile(page, "utf8"), source, "the consumer's own file is unchanged");

    // A release that would break this page is classified as breaking.
    const broken = release("0.2.1", {
      "tokens/tokens.css": (text) => text.replaceAll("--canvas:", "--page:"),
      "tokens/foundations.json": editJson(({ tokens }) => {
        Object.assign(
          tokens.find(({ id }) => id === "canvas"),
          { id: "page", cssVariable: "--page" },
        );
      }),
    });
    await install(broken);
    assert.equal((await rendered()).background, "rgba(0, 0, 0, 0)");
    assert.ok(
      changes(surface(recolored), surface(broken)).some(
        ({ level, change }) => level === "major" && change === "removed token/canvas",
      ),
    );
  } finally {
    await browser.close();
    await rm(project, { recursive: true, force: true });
  }
});
