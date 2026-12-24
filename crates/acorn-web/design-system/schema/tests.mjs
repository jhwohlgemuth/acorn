import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import {
  ANNOTATIONS,
  ASSERTIONS,
  SCHEMA_VERSION,
  isObject,
  resolve,
  schemas,
  semanticErrors,
  validate,
  validateDef,
  validatePackage,
} from "./validate.mjs";

const here = new URL("./", import.meta.url);
const readJson = async (url) => JSON.parse(await readFile(url, "utf8"));
const catalog = await readJson(new URL("fixtures/legacy-components.json", here));
const recipes = await readJson(new URL("../components.json", here));
const foundations = await readJson(new URL("../tokens/foundations.json", here));
const themes = await readJson(new URL("../themes/themes.json", here));
const agent = await readJson(new URL("../agent-manifest.json", here));
const clone = (value) => structuredClone(value);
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

function walk(schema, visit, path = "") {
  if (!isObject(schema)) return;
  visit(schema, path);
  for (const [key, value] of Object.entries(schema)) {
    if (Array.isArray(value))
      value.forEach((item, index) => walk(item, visit, `${path}/${key}/${index}`));
    else if (isObject(value) && key !== "const") walk(value, visit, `${path}/${key}`);
  }
}

test("legacy catalog fixture still validates as the legacy shape", () => {
  assert.deepEqual(validate(schemas.component, catalog), []);
  assert.deepEqual(validateDef(schemas.component, "legacyCatalog", catalog), []);
  assert.deepEqual(semanticErrors({ components: catalog }), []);
  const errors = validateDef(schemas.component, "recipeSet", catalog);
  assert.ok(errors.includes("/schemaVersion const"));
  assert.ok(errors.includes("/patterns required"));
});
test("published recipe catalog and agent manifest validate against the foundations", () => {
  assert.deepEqual(validateDef(schemas.component, "recipeSet", recipes), []);
  assert.deepEqual(validate(schemas.agent, agent), []);
  assert.deepEqual(semanticErrors({ agent, components: recipes, foundations, themes }), []);
  assert.equal(recipes.components.length, 20);
  assert.equal(recipes.patterns.length, 6);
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
