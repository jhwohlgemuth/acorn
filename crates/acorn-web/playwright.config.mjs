// Playwright's test runner for the browser specs in tests/browser. README.md, "Browser specs", has the commands and inputs.
import { resolve } from "node:path";
import { defineConfig } from "playwright/test";
import { repository } from "./tests/browser/support/inputs.mjs";

// The specs that each browser supports. What a Make target runs is listed in the Makefile.
const specs = {
  chromium: [
    "assistant",
    "bot",
    "buckets",
    "czml",
    "desktop-assistant",
    "drone-image",
    "editor",
    "editor-app",
    "graph",
    "graph-sources",
    "indexeddb",
    "landmark",
    "local-files",
    "mermaid",
    "model-viewer",
    "models",
    "oakley-browser",
    "oakley-check",
    "page-settings",
    "planning-closeout",
    "project-map",
    "repository-feedback",
    "results-filter",
    "site",
    "syntax",
    "template",
    "workspace-storage",
  ],
  firefox: ["mermaid", "page-settings", "project-map"],
  webkit: [
    "assistant",
    "bot",
    "desktop-assistant",
    "local-files",
    "mermaid",
    "oakley-browser",
    "oakley-check",
    "page-settings",
    "project-map",
    "repository-feedback",
  ],
};
// Another build of a browser than the one that Playwright installs.
const executables = {
  chromium: process.env.ACORN_CHROMIUM_PATH,
  webkit: process.env.ACORN_WEBKIT_PATH,
};

export default defineConfig({
  testDir: "tests/browser",
  outputDir: resolve(repository, "target/browser-tests"),
  forbidOnly: Boolean(process.env.CI),
  reporter: [["list", { printSteps: true }]],
  retries: 0,
  workers: 1,
  // Also applies to contexts that a spec creates itself, so keep it small. The runner has no limit of its own for an action.
  use: {
    actionTimeout: 30_000,
    navigationTimeout: 30_000,
    screenshot: "only-on-failure",
    // Recording one made the first specs 24% slower, so ask for it with --trace on.
    trace: "off",
  },
  projects: Object.entries(specs).map(([browserName, names]) => ({
    name: browserName,
    testMatch: names.map((name) => `**/tests/browser/${name}.spec.mjs`),
    use: {
      browserName,
      launchOptions: executables[browserName] ? { executablePath: executables[browserName] } : {},
    },
  })),
});
