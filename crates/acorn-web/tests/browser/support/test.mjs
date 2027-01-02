// The `test` that browser specs import: Playwright's own, with the servers and launch flags that specs share.
import { test as base } from "playwright/test";
import { checkBuild, site, workspace } from "./inputs.mjs";
import { serve, siteResponder, workspaceResponder } from "./server.mjs";

// The runner reads a fixture's dependencies from this pattern, so it has to be written also when there are none.
/* oxlint-disable no-empty-pattern */
export const test = base.extend({
  /** Extra command-line flags for the browser. Set them with `test.use`, which keeps the project's own launch options. */
  browserFlags: [[], { option: true, scope: "worker" }],
  launchOptions: [
    async ({ browserFlags, launchOptions }, use) =>
      use({ ...launchOptions, args: [...(launchOptions.args ?? []), ...browserFlags] }),
    { scope: "worker" },
  ],
  /** The built workspace on a local server: its `origin`, and the base path `prefix` as `""` or `/name`. */
  app: [
    async ({}, use) => {
      const prefix = workspace.prefix();
      await checkBuild(workspace.root, prefix);
      const { origin, close } = await serve(workspaceResponder(workspace.root, prefix));
      await use({ origin, prefix });
      await close();
    },
    { scope: "worker" },
  ],
  /** The built site on a local server without an application fallback. */
  site: [
    async ({}, use) => {
      const { origin, close } = await serve(siteResponder(site.root));
      await use({ origin });
      await close();
    },
    { scope: "worker" },
  ],
});
