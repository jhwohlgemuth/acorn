// The `test` that browser specs import: Playwright's own, with the servers and launch flags that specs share.
import { test as base } from "playwright/test";
import { startAssistant } from "../../../scripts/assistant-service.mjs";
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
  /** Whether `app` refuses an address outside the base path, so that a wrong one in the page fails. */
  basePathOnly: [false, { option: true, scope: "worker" }],
  /** Status that `app` sends with the workspace's page when an address has no file, as `test.use({ missingStatus: 404 })`. */
  missingStatus: [200, { option: true, scope: "worker" }],
  /**
   * The built workspace on a local server: its `origin`, and the base path `prefix` as `""` or `/name`.
   *
   * With ACORN_WEB_ORIGIN, a server that is already running.
   */
  app: [
    async ({ basePathOnly, missingStatus }, use) => {
      const { root, running } = workspace;
      const prefix = workspace.prefix();
      if (running) await use({ origin: running, prefix });
      else {
        await checkBuild(root, prefix);
        const { origin, close } = await serve(
          workspaceResponder(root, prefix, { basePathOnly, missing: missingStatus }),
        );
        await use({ origin, prefix });
        await close();
      }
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
  /**
   * Starts `acorn serve assistant` with settings for scripts/assistant-service.mjs, and returns its `origin` and its `logs`.
   * It stops after the test, also when the test fails or runs out of time.
   */
  startAssistantService: async ({}, use) => {
    const services = [];
    await use(async (settings) => {
      const service = await startAssistant(settings);
      services.push(service);
      return service;
    });
    await Promise.all(services.map(({ stop }) => stop()));
  },
  /** Starts a server for a responder of server.mjs and returns its origin. It stops after the test. */
  startServer: async ({}, use) => {
    const servers = [];
    await use(async (respond) => {
      const server = await serve(respond);
      servers.push(server);
      return server.origin;
    });
    await Promise.all(servers.map(({ close }) => close()));
  },
});
