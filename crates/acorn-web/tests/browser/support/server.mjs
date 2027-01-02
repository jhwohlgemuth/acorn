// The local server that the browser specs share. Each kind of response is a responder: it gets the request's URL and returns
// `{ status, headers, body }`. A phase that ports a script with another behavior adds a responder for it.
import { readFile, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, resolve, sep } from "node:path";

const types = {
  ".css": "text/css",
  ".html": "text/html",
  ".js": "text/javascript",
  ".json": "application/json",
  ".svg": "image/svg+xml",
  ".wasm": "application/wasm",
};
const typeOf = (file) => types[extname(file)] ?? "application/octet-stream";
const contains = (root, file) => file === root || file.startsWith(root + sep);

/**
 * Serves a built workspace at `prefix` and answers any other address with its `index.html` and status 200.
 *
 * It also serves a file requested without the prefix, as the scripts did that it replaces. That hides a wrong base path in the page.
 */
export const workspaceResponder =
  (root, prefix) =>
  async ({ pathname }) => {
    const file = resolve(
      root,
      `.${pathname.startsWith(`${prefix}/`) ? pathname.slice(prefix.length) : pathname}`,
    );
    const bytes = contains(root, file) ? await readFile(file).catch(() => null) : null;
    if (!contains(root, file)) return { status: 403 };
    if (bytes) return { status: 200, headers: { "Content-Type": typeOf(file) }, body: bytes };
    return {
      status: 200,
      headers: { "Content-Type": "text/html" },
      body: await readFile(join(root, "index.html")),
    };
  };
/** Serves a site as acorn.ornl.gov does: a folder redirects to its `/` address, and a missing file is a plain 404. */
export const siteResponder =
  (root) =>
  async ({ pathname, search }) => {
    const file = resolve(root, `.${decodeURIComponent(pathname)}`);
    const folder = contains(root, file) && (await stat(file).catch(() => null))?.isDirectory();
    if (folder && !pathname.endsWith("/"))
      return { status: 301, headers: { Location: `${pathname}/${search}` } };
    const path = folder ? join(file, "index.html") : file;
    const bytes = contains(root, file) ? await readFile(path).catch(() => null) : null;
    return {
      status: bytes ? 200 : 404,
      headers: { "Content-Type": typeOf(path) },
      body: bytes ?? "Not found",
    };
  };
/** Starts a server on a free loopback port. `close` also ends connections that a page left open. */
export async function serve(respond) {
  const server = createServer(async (request, response) => {
    const { status, headers, body } = await respond(new URL(request.url, "http://localhost"));
    response.writeHead(status, headers).end(body);
  });
  await new Promise((ready, failed) => server.once("error", failed).listen(0, "127.0.0.1", ready));
  return {
    origin: `http://127.0.0.1:${server.address().port}`,
    close: () =>
      new Promise((closed) => {
        server.close(closed);
        server.closeAllConnections();
      }),
  };
}
