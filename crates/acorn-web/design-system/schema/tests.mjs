import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const here = new URL("./", import.meta.url);
const readJson = async (url) => JSON.parse(await readFile(url, "utf8"));
const schemas = {
  agent: await readJson(new URL("agent-manifest.schema.json", here)),
  component: await readJson(new URL("component.schema.json", here)),
  theme: await readJson(new URL("theme.schema.json", here)),
  tokens: await readJson(new URL("tokens.schema.json", here)),
};
const catalog = await readJson(new URL("../components.json", here));
const SCHEMA_VERSION = "1.0.0";
const declaredVersions = {
  agentManifest: schemas.agent.properties.schemaVersion.const,
  component: schemas.component.$defs.recipeSet.properties.schemaVersion.const,
  theme: schemas.theme.properties.schemaVersion.const,
  tokens: schemas.tokens.properties.schemaVersion.const,
};
const ANNOTATIONS = new Set(["$schema", "$id", "$defs", "title", "description"]);
const ASSERTIONS = new Set([
  "$ref",
  "type",
  "const",
  "enum",
  "pattern",
  "minLength",
  "minimum",
  "required",
  "properties",
  "additionalProperties",
  "items",
  "minItems",
  "uniqueItems",
  "oneOf",
]);

const clone = (value) => structuredClone(value);
const isObject = (value) => typeof value === "object" && value !== null && !Array.isArray(value);
const typeMatches = (type, value) =>
  ({
    array: Array.isArray(value),
    boolean: typeof value === "boolean",
    integer: Number.isInteger(value),
    null: value === null,
    number: typeof value === "number",
    object: isObject(value),
    string: typeof value === "string",
  })[type];

function resolve(root, ref) {
  assert.match(ref, /^#\/\$defs\/[A-Za-z]+$/, `unsupported $ref ${ref}`);
  const target = root.$defs[ref.slice("#/$defs/".length)];
  assert.ok(target, `unresolved $ref ${ref}`);
  return target;
}

/**
 * Validates `value` against the subset of JSON Schema 2020-12 used by these schemas; errors are `<pointer> <keyword>`.
 * A failed oneOf reports the errors of the branch with the fewest errors (first on ties), then `<pointer> oneOf`.
 */
function validate(schema, value, root = schema, path = "") {
  const errors = [];
  for (const keyword of Object.keys(schema))
    assert.ok(
      ANNOTATIONS.has(keyword) || ASSERTIONS.has(keyword),
      `unsupported keyword ${keyword}`,
    );
  if (schema.$ref) errors.push(...validate(resolve(root, schema.$ref), value, root, path));
  if (schema.type && !typeMatches(schema.type, value)) return [...errors, `${path} type`];
  if ("const" in schema && JSON.stringify(schema.const) !== JSON.stringify(value))
    errors.push(`${path} const`);
  if (schema.enum && !schema.enum.includes(value)) errors.push(`${path} enum`);
  if (schema.pattern && typeof value === "string" && !new RegExp(schema.pattern, "u").test(value))
    errors.push(`${path} pattern`);
  if (
    schema.minLength !== undefined &&
    typeof value === "string" &&
    [...value].length < schema.minLength
  )
    errors.push(`${path} minLength`);
  if (schema.minimum !== undefined && typeof value === "number" && value < schema.minimum)
    errors.push(`${path} minimum`);
  if (isObject(value)) {
    for (const key of schema.required ?? [])
      if (!(key in value)) errors.push(`${path}/${key} required`);
    for (const [key, child] of Object.entries(value)) {
      const property =
        schema.properties && Object.hasOwn(schema.properties, key)
          ? schema.properties[key]
          : undefined;
      if (property) errors.push(...validate(property, child, root, `${path}/${key}`));
      else if (schema.additionalProperties === false)
        errors.push(`${path}/${key} additionalProperties`);
    }
  }
  if (Array.isArray(value)) {
    if (schema.minItems !== undefined && value.length < schema.minItems)
      errors.push(`${path} minItems`);
    if (
      schema.uniqueItems &&
      new Set(value.map((item) => JSON.stringify(item))).size !== value.length
    )
      errors.push(`${path} uniqueItems`);
    if (schema.items)
      value.forEach((item, index) =>
        errors.push(...validate(schema.items, item, root, `${path}/${index}`)),
      );
  }
  if (schema.oneOf) {
    const results = schema.oneOf.map((branch) => validate(branch, value, root, path));
    const closest = results.reduce((best, result) => (result.length < best.length ? result : best));
    if (results.filter((result) => result.length === 0).length !== 1)
      errors.push(...closest, `${path} oneOf`);
  }
  return errors;
}

const validateDef = (schema, name, value) => validate(schema.$defs[name], value, schema);

function duplicates(items, key, where) {
  const seen = new Set();
  const errors = [];
  for (const item of items ?? []) {
    const id = item[key];
    if (seen.has(id)) errors.push(`${where}: duplicate ${key} ${id}`);
    seen.add(id);
  }
  return errors;
}

/** Cross-document rules JSON Schema cannot express: unique IDs, resolvable references, focus states, and declared schema versions. */
function semanticErrors({ agent, components, foundations, themes }) {
  const errors = [];
  const tokenIds = new Set(foundations?.tokens.map(({ id }) => id));
  const assetIds = new Set(foundations?.assets.map(({ id }) => id));
  const missing = (kind, id, where) => errors.push(`${where}: unknown ${kind} ${id}`);
  if (foundations) {
    errors.push(
      ...duplicates(foundations.tokens, "id", "tokens"),
      ...duplicates(foundations.tokens, "cssVariable", "tokens"),
    );
    errors.push(
      ...duplicates(foundations.assets, "id", "assets"),
      ...duplicates(foundations.assets, "path", "assets"),
    );
    errors.push(...duplicates(foundations.licenses, "id", "licenses"));
    const licenseIds = new Set(foundations.licenses.map(({ id }) => id));
    for (const asset of foundations.assets)
      if (!licenseIds.has(asset.license)) missing("license", asset.license, `asset ${asset.id}`);
  }
  if (themes) {
    errors.push(...duplicates(themes.themes, "id", "themes"));
    if (!themes.themes.some(({ id }) => id === themes.defaultTheme))
      missing("theme", themes.defaultTheme, "defaultTheme");
    for (const theme of themes.themes) {
      errors.push(
        ...duplicates(theme.tokens, "token", `theme ${theme.id}`),
        ...duplicates(theme.variants, "id", `theme ${theme.id} variants`),
      );
      const overrides = [...theme.tokens, ...theme.variants.flatMap(({ tokens }) => tokens)];
      if (foundations)
        for (const { token } of overrides)
          if (!tokenIds.has(token)) missing("token", token, `theme ${theme.id}`);
      if (foundations)
        for (const asset of theme.assets)
          if (!assetIds.has(asset)) missing("asset", asset, `theme ${theme.id}`);
    }
  }
  const legacy = components?.schemaVersion === 1;
  if (legacy) errors.push(...duplicates(components.components, "id", "components"));
  if (components && !legacy) {
    errors.push(
      ...duplicates(components.components, "id", "components"),
      ...duplicates(components.patterns, "id", "patterns"),
    );
    const componentIds = new Set(components.components.map(({ id }) => id));
    for (const component of components.components) {
      const where = `component ${component.id}`;
      errors.push(...duplicates(component.states, "id", `${where} states`));
      if (component.keyboard.focusable && !component.states.some(({ id }) => id === "focus"))
        errors.push(`${where}: missing state focus`);
      if (foundations)
        for (const token of component.tokens)
          if (!tokenIds.has(token)) missing("token", token, where);
      if (foundations)
        for (const asset of component.assets)
          if (!assetIds.has(asset)) missing("asset", asset, where);
    }
    for (const pattern of components.patterns)
      for (const id of pattern.components)
        if (!componentIds.has(id)) missing("component", id, `pattern ${pattern.id}`);
  }
  if (agent) {
    const { optionalVisualEffects, prohibited, recommendedStructure, requiredAccessibleBehavior } =
      agent.guidance;
    const rules = [
      ...recommendedStructure,
      ...requiredAccessibleBehavior,
      ...optionalVisualEffects,
      ...prohibited,
    ];
    errors.push(
      ...duplicates(rules, "id", "guidance"),
      ...duplicates(agent.inputs, "id", "inputs"),
    );
    for (const [name, version] of Object.entries(agent.schemas)) {
      const declared = declaredVersions[name];
      if (version !== declared)
        errors.push(`schemas.${name}: version ${version} is not ${declared}`);
    }
    const recipes = components && !legacy ? components : { components: [], patterns: [] };
    const known = {
      asset: assetIds,
      component: new Set(recipes.components.map(({ id }) => id)),
      pattern: new Set(recipes.patterns.map(({ id }) => id)),
      theme: new Set(themes?.themes.map(({ id }) => id)),
      token: tokenIds,
    };
    for (const rule of rules) {
      for (const target of rule.appliesTo.filter((value) => value !== "*")) {
        const [, kind, id, state] = target.match(/^([a-z]+):([a-z0-9-]+)(?:#([a-z0-9-]+))?$/);
        const component = recipes.components.find((candidate) => candidate.id === id);
        if (!known[kind].has(id)) missing(kind, id, `rule ${rule.id}`);
        else if (state && kind !== "component")
          errors.push(`rule ${rule.id}: state on ${kind} ${id}`);
        else if (state && !component.states.some((candidate) => candidate.id === state))
          errors.push(`rule ${rule.id}: missing state ${id}#${state}`);
      }
    }
  }
  return errors;
}

const responsive = {
  constraints: ["Wraps to one column below 390 px."],
  forcedColors: "Uses system colors; focus outline remains visible.",
  reducedMotion: "No motion beyond instant state changes.",
  zoom: "Remains operable at 200% zoom without horizontal scrolling.",
};

/** A synthetic downstream package: foundations, themes, recipes, and agent guidance with no ACORN application data. */
function syntheticPackage() {
  return clone({
    agent: {
      consumers: ["vanilla-html-reference", "dioxus-reference"],
      contract: "contract.md",
      guidance: {
        optionalVisualEffects: [
          {
            appliesTo: ["component:buttons"],
            forcedColors: "Drop the shadow; keep the border.",
            id: "button-depth",
            reducedMotion: "Show the pressed state without translation.",
            statement: "Buttons may show a raised shadow that compresses on press.",
          },
        ],
        prohibited: [
          {
            appliesTo: ["*"],
            id: "no-runtime-claim",
            kind: "claim",
            statement:
              "Do not claim the package implements ACORN routing, workspace state, or Dioxus components.",
          },
          {
            appliesTo: ["theme:grid"],
            id: "no-remote-assets",
            kind: "effect",
            statement: "Do not load fonts, icons, or images from a network service.",
          },
        ],
        recommendedStructure: [
          {
            appliesTo: ["pattern:workspace-chrome"],
            id: "chrome-landmarks",
            statement: "Use a nav landmark for the sidebar and a main landmark for content.",
          },
        ],
        requiredAccessibleBehavior: [
          {
            appliesTo: ["component:buttons#focus", "component:tabs"],
            id: "visible-focus",
            statement: "Every focusable control shows a visible focus indicator.",
          },
        ],
      },
      inputs: [
        { id: "foundations", kind: "foundations", path: "tokens/foundations.json" },
        { id: "themes", kind: "themes", path: "themes/themes.json" },
        { id: "recipes", kind: "components", path: "components/recipes.json" },
      ],
      kind: "acorn-design-agent-manifest",
      package: { id: "acorn-workspace-design-system", version: "0.1.0" },
      schemaVersion: SCHEMA_VERSION,
      schemas: {
        agentManifest: SCHEMA_VERSION,
        component: SCHEMA_VERSION,
        theme: SCHEMA_VERSION,
        tokens: SCHEMA_VERSION,
      },
    },
    components: {
      components: [
        {
          accessibility: ["Icon-only buttons need an aria-label."],
          assets: [],
          behavior: {
            consumer: ["Wire the click action."],
            native: ["Enter and Space activate."],
            nonportable: [],
          },
          category: "control",
          id: "buttons",
          keyboard: {
            focusOwner: "native",
            focusable: true,
            interactions: [{ action: "Activate", keys: ["Enter", "Space"] }],
          },
          name: "Buttons",
          recipe: { html: "recipes/buttons.html", story: "controls-buttons--primary" },
          responsive,
          selectors: ["button", "button.primary"],
          semantics: {
            accessibleName: "Visible text or aria-label.",
            elements: ["button"],
            role: "button",
          },
          source: [{ kind: "css", path: "assets/app.css", selector: "button.primary" }],
          stability: "stable",
          states: [
            { communication: "Native default appearance.", id: "default", name: "Default" },
            {
              communication: "disabled attribute and reduced contrast text.",
              id: "disabled",
              name: "Disabled",
            },
            { communication: "2px outline in --focus.", id: "focus", name: "Focus" },
          ],
          summary: "Command buttons.",
          tokens: ["card", "focus", "text"],
        },
        {
          accessibility: ["Associate each tab with its panel through aria-controls."],
          assets: ["acorn-mark"],
          behavior: {
            consumer: ["Arrow, Home, and End move between tabs."],
            native: [],
            nonportable: ["ACORN route synchronization."],
          },
          category: "navigation",
          id: "tabs",
          keyboard: {
            focusOwner: "consumer",
            focusable: true,
            interactions: [
              { action: "Move between tabs", keys: ["ArrowLeft", "ArrowRight", "Home", "End"] },
            ],
          },
          name: "Tabs",
          responsive,
          selectors: [".tabs [role=tab]"],
          semantics: {
            accessibleName: "Tab text.",
            elements: ["div[role=tablist]", "button[role=tab]"],
            role: "tablist",
          },
          source: [{ kind: "dioxus", path: "src/ui.rs", symbol: "Tabs" }],
          stability: "experimental",
          states: [
            {
              communication: "aria-selected=true and underline.",
              id: "selected",
              name: "Selected",
            },
            { communication: "2px outline in --focus.", id: "focus", name: "Focus" },
          ],
          summary: "A tablist for switching panels.",
          tokens: ["focus", "border"],
        },
      ],
      kind: "acorn-design-components",
      patterns: [
        {
          accessibility: ["Skip link precedes the sidebar."],
          behavior: {
            consumer: ["Route between pages."],
            native: [],
            nonportable: ["ACORN workspace and session state."],
          },
          components: ["buttons", "tabs"],
          id: "workspace-chrome",
          name: "Workspace chrome",
          responsive,
          stability: "experimental",
          structure: ["nav: sidebar", "main: content"],
          summary: "Sidebar navigation with a content area.",
          syntheticData: true,
        },
      ],
      schemaVersion: SCHEMA_VERSION,
    },
    foundations: {
      assets: [
        {
          alt: "ACORN",
          id: "acorn-mark",
          kind: "brand",
          license: "acorn-mit",
          mediaType: "image/svg+xml",
          path: "assets/brand/acorn.svg",
          provenance: "ACORN-authored artwork.",
          sha256: "0".repeat(64),
        },
      ],
      kind: "acorn-design-foundations",
      licenses: [
        { id: "acorn-mit", name: "MIT License", path: "licenses/ACORN-MIT.txt", spdx: "MIT" },
      ],
      schemaVersion: SCHEMA_VERSION,
      tokens: [
        {
          category: "surface",
          cssVariable: "--card",
          description: "Raised surface background.",
          id: "card",
          stability: "stable",
          type: "color",
          value: "#252931",
        },
        {
          category: "border",
          cssVariable: "--border",
          description: "Default separator and control border.",
          id: "border",
          stability: "stable",
          type: "color",
          value: "#3c414e",
        },
        {
          category: "interactive",
          cssVariable: "--focus",
          description: "Focus indicator color.",
          id: "focus",
          stability: "stable",
          type: "color",
          value: "#61afef",
        },
        {
          category: "text",
          cssVariable: "--text",
          description: "Body text color.",
          id: "text",
          source: { kind: "css", path: "assets/app.css", selector: ".workspace" },
          stability: "stable",
          type: "color",
          value: "#abb2bf",
        },
        {
          category: "theme-accent",
          cssVariable: "--grid-accent",
          description: "Grid theme accent.",
          id: "grid-accent",
          stability: "experimental",
          type: "color",
          value: "color-mix(in srgb, #6dff3f 50%, transparent)",
        },
      ],
    },
    themes: {
      attribute: "data-theme",
      defaultTheme: "dark",
      kind: "acorn-design-themes",
      schemaVersion: SCHEMA_VERSION,
      themes: [
        {
          accessibility: {
            contrast: "WCAG AA body text.",
            forcedColors: "System colors.",
            reducedMotion: "No theme motion.",
          },
          assets: ["acorn-mark"],
          colorScheme: "dark",
          id: "dark",
          name: "Dark",
          nonportable: ["Theme persistence and URL override."],
          selector: ".workspace[data-theme=dark]",
          stability: "stable",
          summary: "Default dark appearance.",
          tokens: [],
          variants: [],
        },
        {
          accessibility: {
            contrast: "WCAG AA body text.",
            forcedColors: "System colors.",
            reducedMotion: "No theme motion.",
          },
          assets: [],
          colorScheme: "light",
          id: "light",
          name: "Light",
          nonportable: [],
          selector: ".workspace[data-theme=light]",
          stability: "stable",
          summary: "Light appearance.",
          tokens: [
            { token: "card", value: "#ffffff" },
            { token: "text", value: "#24292f" },
          ],
          variants: [],
        },
        {
          accessibility: {
            acceptanceOwner: "MTH",
            contrast: "Accent on dark canvas meets AA.",
            forcedColors: "Accent drops to system Highlight.",
            reducedMotion: "Glow animation pauses.",
          },
          assets: [],
          colorScheme: "dark",
          id: "grid",
          name: "Grid",
          nonportable: [],
          selector: ".workspace[data-theme=grid]",
          stability: "experimental",
          summary: "Neon grid appearance.",
          tokens: [{ token: "focus", value: "var(--grid-accent)" }],
          variants: [
            {
              attribute: "data-grid-accent",
              id: "neon",
              name: "Neon",
              tokens: [{ token: "grid-accent", value: "#6dff3f" }],
              value: "neon",
            },
            {
              attribute: "data-grid-accent",
              id: "clu",
              name: "CLU",
              tokens: [{ token: "grid-accent", value: "#ffb454" }],
              value: "clu",
            },
          ],
        },
      ],
    },
  });
}

const documentSchemas = {
  agent: schemas.agent,
  components: schemas.component,
  foundations: schemas.tokens,
  themes: schemas.theme,
};
const validatePackage = (pkg) =>
  Object.entries(documentSchemas).flatMap(([name, schema]) =>
    validate(schema, pkg[name]).map((error) => `${name}${error}`),
  );

function walk(schema, visit, path = "") {
  if (!isObject(schema)) return;
  visit(schema, path);
  for (const [key, value] of Object.entries(schema)) {
    if (Array.isArray(value))
      value.forEach((item, index) => walk(item, visit, `${path}/${key}/${index}`));
    else if (isObject(value) && key !== "const") walk(value, visit, `${path}/${key}`);
  }
}

test("current catalog validates as the legacy catalog shape", () => {
  assert.deepEqual(validate(schemas.component, catalog), []);
  assert.deepEqual(validateDef(schemas.component, "legacyCatalog", catalog), []);
  assert.deepEqual(semanticErrors({ components: catalog }), []);
});
test("current catalog is not yet a publishable recipe set", () => {
  const errors = validateDef(schemas.component, "recipeSet", catalog);
  assert.ok(errors.includes("/schemaVersion const"));
  assert.ok(errors.includes("/kind required"));
  assert.ok(errors.includes("/patterns required"));
  assert.ok(errors.includes("/components/0/responsive required"));
  assert.ok(errors.includes("/components/0/tokens required"));
  assert.ok(errors.includes("/components/0/behavior required"));
});
test("duplicate IDs fail deterministically", () => {
  const cases = [
    [
      "tokens",
      (pkg) =>
        pkg.foundations.tokens.push({ ...pkg.foundations.tokens[0], cssVariable: "--card-copy" }),
      "tokens: duplicate id card",
    ],
    [
      "css variables",
      (pkg) => pkg.foundations.tokens.push({ ...pkg.foundations.tokens[0], id: "card-copy" }),
      "tokens: duplicate cssVariable --card",
    ],
    [
      "assets",
      (pkg) =>
        pkg.foundations.assets.push({
          ...pkg.foundations.assets[0],
          path: "assets/brand/other.svg",
        }),
      "assets: duplicate id acorn-mark",
    ],
    [
      "licenses",
      (pkg) => pkg.foundations.licenses.push({ ...pkg.foundations.licenses[0] }),
      "licenses: duplicate id acorn-mit",
    ],
    [
      "themes",
      (pkg) => pkg.themes.themes.push({ ...pkg.themes.themes[1] }),
      "themes: duplicate id light",
    ],
    [
      "variants",
      (pkg) => pkg.themes.themes[2].variants.push({ ...pkg.themes.themes[2].variants[0] }),
      "theme grid variants: duplicate id neon",
    ],
    [
      "components",
      (pkg) => pkg.components.components.push(clone(pkg.components.components[0])),
      "components: duplicate id buttons",
    ],
    [
      "states",
      (pkg) =>
        pkg.components.components[0].states.push({ ...pkg.components.components[0].states[0] }),
      "component buttons states: duplicate id default",
    ],
    [
      "patterns",
      (pkg) => pkg.components.patterns.push(clone(pkg.components.patterns[0])),
      "patterns: duplicate id workspace-chrome",
    ],
    [
      "guidance rules across categories",
      (pkg) =>
        pkg.agent.guidance.prohibited.push({
          ...pkg.agent.guidance.prohibited[0],
          id: "visible-focus",
        }),
      "guidance: duplicate id visible-focus",
    ],
  ];
  for (const [name, mutate, expected] of cases) {
    const pkg = syntheticPackage();
    mutate(pkg);
    assert.deepEqual(validatePackage(pkg), [], name);
    assert.deepEqual(semanticErrors(pkg), [expected], name);
    assert.deepEqual(semanticErrors(pkg), semanticErrors(pkg), name);
  }
  const legacy = clone(catalog);
  legacy.components.push(clone(legacy.components[0]));
  assert.deepEqual(semanticErrors({ components: legacy }), ["components: duplicate id type-color"]);
});
test("local asset confinement rejects absolute, traversal, and URL paths", () => {
  const rejected = [
    "/assets/a.svg",
    "C:/assets/a.svg",
    "C:\\assets\\a.svg",
    "../a.svg",
    "assets/../a.svg",
    "./a.svg",
    "assets/./a.svg",
    "assets//a.svg",
    "assets/",
    "https://example.com/a.svg",
    "//example.com/a.svg",
    "file:a.svg",
    "data:image/svg+xml,a",
    "a.svg?v=1",
    ".hidden/a.svg",
    "",
  ];
  for (const path of rejected) {
    const pkg = syntheticPackage();
    pkg.foundations.assets[0].path = path;
    pkg.foundations.licenses[0].path = path;
    pkg.agent.inputs[0].path = path;
    pkg.components.components[0].recipe.html = path;
    pkg.components.components[0].source[0].path = path;
    assert.deepEqual(
      validatePackage(pkg),
      [
        "agent/inputs/0/path pattern",
        "components/components/0/recipe/html pattern",
        "components/components/0/source/0/path pattern",
        "components oneOf",
        "foundations/assets/0/path pattern",
        "foundations/licenses/0/path pattern",
      ],
      path,
    );
  }
  for (const value of [
    "url(assets/a.svg)",
    "url(https://example.com/font.woff2)",
    "https://example.com",
    "@import 'x.css'",
    "red\nblue",
  ]) {
    const pkg = syntheticPackage();
    pkg.foundations.tokens[0].value = value;
    pkg.themes.themes[1].tokens[0].value = value;
    assert.deepEqual(
      validatePackage(pkg),
      ["foundations/tokens/0/value pattern", "themes/themes/1/tokens/0/value pattern"],
      value,
    );
  }
  const pkg = syntheticPackage();
  pkg.foundations.assets[0].path = "assets/icons/brand_mark.v2-dark.svg";
  assert.deepEqual(validatePackage(pkg), []);
  pkg.foundations.assets[0].license = "missing-license";
  assert.deepEqual(semanticErrors(pkg), ["asset acorn-mark: unknown license missing-license"]);
});
test("missing states fail deterministically", () => {
  let pkg = syntheticPackage();
  pkg.components.components[0].states = [];
  assert.deepEqual(validatePackage(pkg), [
    "components/components/0/states minItems",
    "components oneOf",
  ]);
  pkg = syntheticPackage();
  delete pkg.components.components[1].states;
  assert.deepEqual(validateDef(schemas.component, "recipeSet", pkg.components), [
    "/components/1/states required",
  ]);
  pkg = syntheticPackage();
  pkg.components.components[0].states = pkg.components.components[0].states.filter(
    ({ id }) => id !== "focus",
  );
  assert.deepEqual(validatePackage(pkg), []);
  assert.deepEqual(semanticErrors(pkg), [
    "component buttons: missing state focus",
    "rule visible-focus: missing state buttons#focus",
  ]);
  const legacy = clone(catalog);
  legacy.components[2].states = [];
  assert.deepEqual(validateDef(schemas.component, "legacyCatalog", legacy), [
    "/components/2/states minItems",
  ]);
});
test("required fields fail deterministically", () => {
  const cases = [
    [
      "foundations",
      (pkg) => delete pkg.foundations.tokens[0].description,
      ["foundations/tokens/0/description required"],
    ],
    [
      "asset license",
      (pkg) => delete pkg.foundations.assets[0].license,
      ["foundations/assets/0/license required"],
    ],
    [
      "asset checksum",
      (pkg) => delete pkg.foundations.assets[0].sha256,
      ["foundations/assets/0/sha256 required"],
    ],
    [
      "license text",
      (pkg) => delete pkg.foundations.licenses[0].path,
      ["foundations/licenses/0/path required"],
    ],
    [
      "theme accessibility",
      (pkg) => delete pkg.themes.themes[0].accessibility.forcedColors,
      ["themes/themes/0/accessibility/forcedColors required"],
    ],
    [
      "theme nonportable",
      (pkg) => delete pkg.themes.themes[1].nonportable,
      ["themes/themes/1/nonportable required"],
    ],
    [
      "component keyboard",
      (pkg) => delete pkg.components.components[0].keyboard,
      ["components/components/0/keyboard required", "components oneOf"],
    ],
    [
      "component nonportable",
      (pkg) => delete pkg.components.components[0].behavior.nonportable,
      ["components/components/0/behavior/nonportable required", "components oneOf"],
    ],
    [
      "component source",
      (pkg) => delete pkg.components.components[0].source,
      ["components/components/0/source required", "components oneOf"],
    ],
    [
      "pattern structure",
      (pkg) => delete pkg.components.patterns[0].structure,
      ["components/patterns/0/structure required", "components oneOf"],
    ],
    [
      "agent prohibited",
      (pkg) => delete pkg.agent.guidance.prohibited,
      ["agent/guidance/prohibited required"],
    ],
    [
      "agent effect fallback",
      (pkg) => delete pkg.agent.guidance.optionalVisualEffects[0].reducedMotion,
      ["agent/guidance/optionalVisualEffects/0/reducedMotion required"],
    ],
    [
      "agent empty category",
      (pkg) => {
        pkg.agent.guidance.requiredAccessibleBehavior = [];
      },
      ["agent/guidance/requiredAccessibleBehavior minItems"],
    ],
  ];
  for (const [name, mutate, expected] of cases) {
    const pkg = syntheticPackage();
    mutate(pkg);
    assert.deepEqual(validatePackage(pkg), expected, name);
  }
  const legacy = clone(catalog);
  delete legacy.components[0].keyboard;
  assert.deepEqual(validateDef(schemas.component, "legacyCatalog", legacy), [
    "/components/0/keyboard required",
  ]);
  assert.deepEqual(validate(schemas.component, legacy), [
    "/components/0/keyboard required",
    " oneOf",
  ]);
});
test("schemas are 2020-12, versioned, closed, and within the validated keyword subset", () => {
  const ids = new Set();
  for (const [name, schema] of Object.entries(schemas)) {
    assert.equal(schema.$schema, "https://json-schema.org/draft/2020-12/schema", name);
    assert.match(schema.$id, /^urn:acorn-workspace-design-system:schema:[a-z-]+:1$/, name);
    ids.add(schema.$id);
    assert.match(schema.description, /Schema version 1\.0\.0/, name);
    walk(schema, (node, path) => {
      for (const keyword of Object.keys(node)) {
        if (path.endsWith("/properties") || path.endsWith("/$defs")) continue;
        assert.ok(
          ANNOTATIONS.has(keyword) || ASSERTIONS.has(keyword),
          `${name}${path}: ${keyword}`,
        );
      }
      if (node.properties && !path.endsWith("/properties"))
        assert.equal(node.additionalProperties, false, `${name}${path}`);
      if (node.$ref) resolve(schema, node.$ref);
      if (node.pattern) new RegExp(node.pattern, "u");
    });
  }
  assert.equal(ids.size, 4);
  for (const schema of [
    schemas.agent,
    schemas.theme,
    schemas.tokens,
    schemas.component.$defs.recipeSet,
  ])
    assert.equal(schema.properties.schemaVersion.const, SCHEMA_VERSION);
});
test("synthetic downstream package validates", () => {
  const pkg = syntheticPackage();
  assert.deepEqual(validatePackage(pkg), []);
  assert.deepEqual(semanticErrors(pkg), []);
  assert.deepEqual(validatePackage(pkg), validatePackage(syntheticPackage()));
});
test("unknown fields fail deterministically", () => {
  const cases = [
    [
      "foundations root",
      (pkg) => {
        pkg.foundations.extra = true;
      },
      "foundations/extra additionalProperties",
    ],
    [
      "token",
      (pkg) => {
        pkg.foundations.tokens[0].alias = "x";
      },
      "foundations/tokens/0/alias additionalProperties",
    ],
    [
      "theme",
      (pkg) => {
        pkg.themes.themes[0].persist = true;
      },
      "themes/themes/0/persist additionalProperties",
    ],
    [
      "agent rule",
      (pkg) => {
        pkg.agent.guidance.recommendedStructure[0].execute = "rm";
      },
      "agent/guidance/recommendedStructure/0/execute additionalProperties",
    ],
    [
      "agent endpoint",
      (pkg) => {
        pkg.agent.endpoint = "https://example.com";
      },
      "agent/endpoint additionalProperties",
    ],
  ];
  for (const [name, mutate, expected] of cases) {
    const pkg = syntheticPackage();
    mutate(pkg);
    assert.deepEqual(validatePackage(pkg), [expected], name);
  }
  const pkg = syntheticPackage();
  pkg.components.components[0].states[0].color = "red";
  assert.deepEqual(validateDef(schemas.component, "recipeSet", pkg.components), [
    "/components/0/states/0/color additionalProperties",
  ]);
  assert.deepEqual(validate(schemas.component, pkg.components), [
    "/components/0/states/0/color additionalProperties",
    " oneOf",
  ]);
  const legacy = clone(catalog);
  legacy.components[0].tokens = [];
  assert.deepEqual(validateDef(schemas.component, "legacyCatalog", legacy), [
    "/components/0/tokens additionalProperties",
  ]);
  assert.deepEqual(validate(schemas.component, legacy), [
    "/components/0/tokens additionalProperties",
    " oneOf",
  ]);
});
test("version mismatches fail deterministically", () => {
  for (const version of ["1.0.1", "1.1.0", "2.0.0", "1", 1]) {
    const pkg = syntheticPackage();
    pkg.foundations.schemaVersion = version;
    pkg.themes.schemaVersion = version;
    pkg.agent.schemaVersion = version;
    pkg.components.schemaVersion = version;
    const expected = [
      "agent/schemaVersion const",
      "components/schemaVersion const",
      "components oneOf",
      "foundations/schemaVersion const",
      "themes/schemaVersion const",
    ];
    assert.deepEqual(validatePackage(pkg), expected, String(version));
    assert.deepEqual(
      validateDef(schemas.component, "recipeSet", pkg.components),
      ["/schemaVersion const"],
      String(version),
    );
  }
  const legacy = clone(catalog);
  legacy.schemaVersion = 2;
  assert.deepEqual(validateDef(schemas.component, "legacyCatalog", legacy), [
    "/schemaVersion const",
  ]);
  assert.deepEqual(validate(schemas.component, legacy), ["/schemaVersion const", " oneOf"]);
  const pkg = syntheticPackage();
  pkg.agent.schemas.component = "2.0.0";
  pkg.agent.package.version = "1.0";
  assert.deepEqual(validatePackage(pkg), ["agent/package/version pattern"]);
  assert.deepEqual(semanticErrors(pkg), ["schemas.component: version 2.0.0 is not 1.0.0"]);
  pkg.agent.package.version = "1.0.0";
  pkg.agent.guidance.prohibited[1].appliesTo = ["theme:missing", "token:focus#focus"];
  assert.deepEqual(semanticErrors(pkg), [
    "schemas.component: version 2.0.0 is not 1.0.0",
    "rule no-remote-assets: unknown theme missing",
    "rule no-remote-assets: state on token focus",
  ]);
});
