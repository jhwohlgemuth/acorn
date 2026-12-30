#!/usr/bin/env node
/**
 * Fails when the workspace and the public design-system package no longer agree, or when a change
 * needs a larger version increase than package.json declares.
 *
 * `build.mjs --check` covers generated files and recipe source locators. This script adds the
 * knowledge that is still written in more than one place (theme IDs, the component inventory,
 * Storybook stories, package versions and the export list) and semantic-version compatibility with
 * the last release. It needs no installed dependencies and no browser.
 *
 * Usage, from the repository root:
 *
 *   node crates/acorn-web/design-system/scripts/check-drift.mjs             # check against released.json
 *   node crates/acorn-web/design-system/scripts/check-drift.mjs --baseline <archive.tar.gz>
 *   node crates/acorn-web/design-system/scripts/check-drift.mjs --baseline <archive.tar.gz> --record   # after publishing it
 */
import { execFileSync } from "node:child_process";
import { readFile, readdir, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { untar } from "./archive.mjs";
import { ALLOWLIST, FORBIDDEN, packageFiles, sha256 } from "./package.mjs";

const HERE = join(dirname(fileURLToPath(import.meta.url)), "..");
const RELEASED = join(HERE, "released.json");

/** Authoring files that stay in the repository; every other file must be in the package allowlist. */
const PRIVATE = [
  "build.mjs",
  "catalog.css",
  "examples/dioxus/.gitignore",
  "index.html",
  "oakley/",
  "publication-audit.md",
  "released.json",
  "schema/fixtures/",
  "schema/tests.mjs",
  "schema/validate.mjs",
  "scripts/",
  "storybook/",
];
/** Files that state the package version, with a function that blanks it so only other changes count. */
const VERSIONED = {
  "agent-manifest.json": (manifest) => ({
    ...manifest,
    package: { ...manifest.package, version: "" },
  }),
  "package.json": (manifest) => ({ ...manifest, version: "" }),
};
/** Stories without a recipe: Oakley's playground is an ACORN-only preview. */
const UNPUBLISHED_STORIES = new Set(["agent-oakley-playground--docs"]);
const LEVELS = ["none", "patch", "minor", "major"];

const slug = (title) =>
  title
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");
const matches = (text, pattern) => [...text.matchAll(pattern)].map(([, value]) => value);

/** Reports the values that only one of two named sets holds. */
function difference(label, actual, expected) {
  const found = new Set(actual);
  const wanted = new Set(expected);
  return [
    ...[...wanted].filter((id) => !found.has(id)).map((id) => `${label}: missing ${id}`),
    ...[...found].filter((id) => !wanted.has(id)).map((id) => `${label}: unexpected ${id}`),
  ];
}

/** Compares every hand-maintained copy of the package's IDs; `sources` comes from `readSources`. */
export function driftErrors(sources) {
  const {
    agent,
    appCss,
    catalog,
    components,
    files,
    pkg,
    preview,
    registry,
    stories,
    themes,
    usage,
  } = sources;
  const ids = themes.themes.map(({ id }) => id);
  const named = ids.filter((id) => id !== themes.defaultTheme);
  const recipes = [...components.components, ...components.patterns];
  const select = (html, id) =>
    matches(
      html.match(new RegExp(`<select id="${id}"[^>]*>([\\s\\S]*?)</select>`))?.[1] ?? "",
      /<option value="([a-z-]+)"/g,
    );
  const generated = (label, uses) => (uses ? [] : [`${label}: does not use the theme registry`]);
  const owned = (path, entry) => (entry.endsWith("/") ? path.startsWith(entry) : path === entry);
  const listed = (path, entries) => entries.some((entry) => owned(path, entry));
  return [
    ...difference(
      "app.css themes",
      // Light also appears without the workspace class, so read the attribute wherever it occurs.
      matches(appCss, /\[data-theme=["']?([a-z-]+)["']?\]/g).filter(
        (id) => id !== themes.defaultTheme,
      ),
      named,
    ),
    ...difference(
      "theme packages",
      registry.map(({ id }) => id),
      ids,
    ),
    // Both menus are filled from the generated registry, so an option written by hand is an extra copy.
    ...difference("catalog appearance menu", select(catalog, "catalog-theme"), []),
    ...generated(
      "catalog appearance menu",
      catalog.includes('<script src="../assets/generated/themes/registry.js"></script>') &&
        /const themes = globalThis\.acornThemes;[\s\S]*for \(const theme of themes\) picker\.add\(/.test(
          catalog,
        ),
    ),
    ...difference("HTML example theme menu", select(usage, "theme"), ids),
    ...generated(
      "Storybook appearance menu",
      preview.includes(
        'import { themeIds } from "../../../assets/generated/themes/registry.mjs";',
      ) && /title: "Appearance"[^\n]*items: themeIds\b/.test(preview),
    ),
    ...difference(
      "catalog sections",
      matches(catalog, /<section class="specimen" id="([a-z-]+)"/g),
      components.components.map(({ id }) => id),
    ),
    ...difference(
      "Storybook stories",
      stories
        .map(
          (text) =>
            `${slug(text.match(/export default \{[\s\S]*?title: "([^"]+)"/)?.[1] ?? "")}--docs`,
        )
        .filter((story) => !UNPUBLISHED_STORIES.has(story)),
      recipes.map(({ recipe }) => recipe.story),
    ),
    ...(agent.package.version === pkg.version
      ? []
      : [`agent-manifest.json: version ${agent.package.version} is not ${pkg.version}`]),
    ...files
      .filter((path) => !listed(path, [...ALLOWLIST, ...PRIVATE]) && !FORBIDDEN.test(path))
      .map((path) => `${path}: neither exported by package.mjs nor listed as private`),
    ...ALLOWLIST.filter((entry) => !files.some((path) => owned(path, entry))).map(
      (entry) => `package.mjs: exported ${entry} does not exist`,
    ),
  ];
}

/**
 * Describes everything a consumer can depend on as sorted `key: value` pairs. `value/` keys hold
 * presentation that may change in a minor version, `limit/` keys may only be relaxed, and removing
 * or changing any other key is breaking.
 */
export function surface(files) {
  const read = (path) => JSON.parse(files.get(path).toString());
  const agent = read("agent-manifest.json");
  const components = read("components.json");
  const foundations = read("tokens/foundations.json");
  const themes = read("themes/themes.json");
  const recipe = (kind, record) => [
    [`${kind}/${record.id}`, record.recipe.story],
    ...(record.selectors ?? []).map((selector) => [
      `${kind}/${record.id}/selector/${selector}`,
      true,
    ]),
    ...(record.states ?? []).map(({ id }) => [`${kind}/${record.id}/state/${id}`, true]),
    ...(record.tokens ?? []).map((id) => [`value/${kind}/${record.id}/token/${id}`, true]),
    ...(record.semantics
      ? [
          [`${kind}/${record.id}/role`, record.semantics.role],
          [`${kind}/${record.id}/elements`, record.semantics.elements.join(" | ")],
        ]
      : []),
    ...(record.keyboard?.interactions ?? []).flatMap(({ keys, action }) =>
      keys.map((key) => [`${kind}/${record.id}/key/${key}/${slug(action)}`, true]),
    ),
    ...(record.components ?? []).map((id) => [`${kind}/${record.id}/component/${id}`, true]),
    ...(record.responsive.minInlineSize === undefined
      ? []
      : [[`limit/${kind}/${record.id}/min-inline-size`, record.responsive.minInlineSize]]),
  ];
  const content = [...files]
    .filter(([path]) => !path.startsWith("storybook/") && path !== "dist-metadata.json")
    .map(([path, bytes]) => [
      path,
      path in VERSIONED ? JSON.stringify(VERSIONED[path](read(path))) : bytes,
    ])
    .map(([path, value]) => `${path} ${sha256(value)}`)
    .sort()
    .join("\n");
  const entries = [
    ...foundations.tokens.flatMap(({ id, cssVariable, type, value }) => [
      [`token/${id}`, `${cssVariable} ${type}`],
      [`value/token/${id}`, value],
    ]),
    ...foundations.assets.map(({ id, path }) => [`asset/${id}`, path]),
    ...themes.themes.flatMap((theme) => [
      [`theme/${theme.id}`, theme.selector],
      ...theme.tokens.map(({ token, value }) => [`value/theme/${theme.id}/${token}`, value]),
      ...theme.variants.flatMap((variant) => [
        [`theme/${theme.id}/variant/${variant.id}`, `${variant.attribute}=${variant.value}`],
        ...variant.tokens.map(({ token, value }) => [
          `value/theme/${theme.id}/${variant.id}/${token}`,
          value,
        ]),
      ]),
    ]),
    ...components.components.flatMap((record) => recipe("component", record)),
    ...components.patterns.flatMap((record) => recipe("pattern", record)),
    ...Object.entries(agent.schemas).map(([id, version]) => [
      `schema/${id}`,
      version.split(".")[0],
    ]),
    ...Object.entries(agent.guidance).flatMap(([group, rules]) =>
      rules.map(({ id }) => [`guidance/${group}/${id}`, true]),
    ),
    ...[...files.keys()]
      .filter((path) => !path.startsWith("storybook/") && path !== "dist-metadata.json")
      .map((path) => [`export/${path}`, true]),
  ];
  return {
    version: read("package.json").version,
    content: sha256(content),
    surface: Object.fromEntries(entries.sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))),
  };
}

/** Lists what changed between two surfaces, each with the version increase the contract requires. */
export function changes(previous, next) {
  const before = previous.surface;
  const after = next.surface;
  const relaxed = (key) => key.startsWith("limit/") && after[key] < before[key];
  const minor = (key) => key.startsWith("value/") || relaxed(key);
  // A limit on a recipe that is itself new restricts nobody.
  const tightened = (key) => {
    const [kind, ...record] = key.split("/").slice(0, -1);
    return kind === "limit" && record.join("/") in before;
  };
  const found = [
    ...Object.keys(before)
      .filter((key) => !(key in after))
      .map((key) => ({
        level: key.startsWith("value/") || key.startsWith("limit/") ? "minor" : "major",
        change: `removed ${key}`,
      })),
    ...Object.keys(before)
      .filter((key) => key in after && after[key] !== before[key])
      .map((key) => ({
        level: minor(key) ? "minor" : "major",
        change: `changed ${key}: ${before[key]} -> ${after[key]}`,
      })),
    ...Object.keys(after)
      .filter((key) => !(key in before))
      .map((key) => ({
        level: tightened(key) ? "major" : "minor",
        change: `added ${key}`,
      })),
  ];
  return found.length === 0 && previous.content !== next.content
    ? [{ level: "patch", change: "changed packaged content" }]
    : found;
}

const parse = (version) => {
  const [core, prerelease] = version.split(/-(.*)/s);
  return { core: core.split(".").map(Number), prerelease: Boolean(prerelease) };
};

/** Checks the declared version against the last release; before 1.0 a breaking change needs a minor increase. */
export function versionErrors(previous, next) {
  const from = parse(previous.version);
  const to = parse(next.version);
  const at = [0, 1, 2].find((index) => from.core[index] !== to.core[index]);
  const increased = at !== undefined && to.core[at] > from.core[at];
  const declared = increased ? ["major", "minor", "patch"][at] : "none";
  const found = changes(previous, next);
  const strictest = LEVELS[Math.max(0, ...found.map(({ level }) => LEVELS.indexOf(level)))];
  const required = strictest === "major" && from.core[0] === 0 ? "minor" : strictest;
  const settled = at === undefined && from.prerelease; // a prerelease makes no compatibility promise
  const enough = LEVELS.indexOf(declared) >= LEVELS.indexOf(required);
  return at !== undefined && !increased
    ? [`version ${next.version} is lower than released ${previous.version}`]
    : settled || enough
      ? []
      : [
          `version ${next.version} needs a ${required} increase over released ${previous.version}:`,
          ...found
            .filter(({ level }) => level === strictest)
            .map(({ level, change }) => `  ${level === "major" ? "breaking" : level}: ${change}`),
        ];
}

/** Reads every file that `driftErrors` compares. */
export async function readSources() {
  const text = (path) => readFile(join(HERE, path), "utf8");
  const json = async (path) => JSON.parse(await text(path));
  const tracked = execFileSync("git", ["ls-files", "-co", "--exclude-standard", "-z", "."], {
    cwd: HERE,
    encoding: "utf8",
  });
  const storyFiles = await readdir(join(HERE, "storybook/stories"));
  return {
    agent: await json("agent-manifest.json"),
    appCss: await text("../assets/app.css"),
    catalog: await text("index.html"),
    components: await json("components.json"),
    files: tracked.split("\0").filter(Boolean),
    pkg: await json("package.json"),
    preview: await text("storybook/.storybook/preview.js"),
    registry: await json("../assets/generated/themes/registry.json"),
    stories: await Promise.all(
      storyFiles
        .filter((name) => name.endsWith(".stories.js"))
        .map((name) => text(`storybook/stories/${name}`)),
    ),
    themes: await json("themes/themes.json"),
    usage: await text("examples/html/index.html"),
  };
}

/** Reads a released archive as package-relative paths. */
export async function archiveFiles(path) {
  const contents = untar(await readFile(path));
  return new Map([...contents].map(([name, bytes]) => [name.slice("package/".length), bytes]));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const at = process.argv.indexOf("--baseline");
  const current = surface(await packageFiles());
  const recorded = await readFile(RELEASED, "utf8").catch(() => null);
  const baseline =
    at !== -1
      ? surface(await archiveFiles(process.argv[at + 1]))
      : recorded && JSON.parse(recorded);
  const record = process.argv.includes("--record");
  const errors = record
    ? at === -1
      ? ["--record needs --baseline with the published archive"]
      : []
    : [...driftErrors(await readSources()), ...(baseline ? versionErrors(baseline, current) : [])];
  for (const error of errors) console.error(error);
  if (errors.length === 0 && record) {
    await writeFile(RELEASED, `${JSON.stringify(baseline, null, 2)}\n`);
    console.log(`recorded ${baseline.version} as the released compatibility baseline`);
  } else if (errors.length === 0) {
    const compared = baseline
      ? `${current.version} is compatible with released ${baseline.version}`
      : `${current.version} has no recorded release to compare with`;
    console.log(`no design-system drift; ${compared}`);
  }
  process.exitCode = errors.length === 0 ? 0 : 1;
}
