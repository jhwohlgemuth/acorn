// The local server that the browser specs share. Each kind of response is a responder: it gets the request's URL and returns
// `{ status, headers, body }`. A phase that ports a script with another behavior adds a responder for it.
import { createHash } from "node:crypto";
import { readFile, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, resolve, sep } from "node:path";

const types = {
  ".css": "text/css",
  ".glb": "model/gltf-binary",
  ".html": "text/html",
  ".jpg": "image/jpeg",
  ".js": "text/javascript",
  ".json": "application/json",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".wasm": "application/wasm",
  ".zip": "application/zip",
};
const typeOf = (file) => types[extname(file)] ?? "application/octet-stream";
const contains = (root, file) => file === root || file.startsWith(root + sep);
const isFolder = async (path) => Boolean((await stat(path).catch(() => null))?.isDirectory());

/**
 * Serves a built workspace at `prefix` and answers any other address with its `index.html` and the status `missing`.
 *
 * It also serves a file requested without the prefix, as most scripts did that it replaces. That hides a wrong base path in the page.
 * With `basePathOnly`, such an address is an empty 404.
 */
export const workspaceResponder =
  (root, prefix, { basePathOnly = false, missing = 200 } = {}) =>
  async ({ pathname }) => {
    if (basePathOnly && !pathname.startsWith(`${prefix}/`)) return { status: 404 };
    const file = resolve(
      root,
      `.${pathname.startsWith(`${prefix}/`) ? pathname.slice(prefix.length) : pathname}`,
    );
    if (!contains(root, file)) return { status: 403 };
    const path = (await isFolder(file)) ? join(file, "index.html") : file;
    const bytes = await readFile(path).catch(() => null);
    if (bytes) return { status: 200, headers: { "Content-Type": typeOf(path) }, body: bytes };
    return {
      status: missing,
      headers: { "Content-Type": "text/html" },
      body: await readFile(join(root, "index.html")),
    };
  };
/** Serves a built workspace as `workspaceResponder` does, with the content security policy that Desktop sends with every response. */
export async function desktopResponder(root, prefix) {
  const index = await readFile(join(root, "index.html"), "utf8");
  const { app } = JSON.parse(
    await readFile(new URL("../../../../acorn-desktop/tauri.conf.json", import.meta.url), "utf8"),
  );
  // Desktop allows the scripts written in the page by their hashes.
  const hashes = [...index.matchAll(/<script(?:\s[^>]*)?>([\s\S]*?)<\/script>/g)]
    .filter(([, script]) => script.trim())
    .map(([, script]) =>
      createHash("sha256").update(script.replace(/\r\n?/g, "\n")).digest("base64"),
    )
    .map((hash) => `'sha256-${hash}'`);
  const policy = app.security.csp.replace("script-src ", `script-src ${hashes.join(" ")} `);
  const respond = workspaceResponder(root, prefix);
  return async (url) => {
    const response = await respond(url);
    return { ...response, headers: { ...response.headers, "Content-Security-Policy": policy } };
  };
}
/** Serves a site as acorn.ornl.gov does: a folder redirects to its `/` address, and a missing file is a plain 404. */
export const siteResponder =
  (root) =>
  async ({ pathname, search }) => {
    const file = resolve(root, `.${decodeURIComponent(pathname)}`);
    const folder = contains(root, file) && (await isFolder(file));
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
/**
 * Serves a page that a spec writes itself, as `html` at each address in `pages`, and the files it loads from `folders`, which
 * maps the start of an address to a folder. The first start that fits is used, and a missing file is an empty 404.
 */
export const pageResponder =
  (html, folders, pages = ["/"]) =>
  async ({ pathname }) => {
    if (pages.includes(pathname))
      return { status: 200, headers: { "Content-Type": "text/html" }, body: html };
    const [start, root] =
      Object.entries(folders).find(([address]) => pathname.startsWith(address)) ?? [];
    const file = root && resolve(root, decodeURIComponent(pathname.slice(start.length)));
    const bytes = file && contains(root, file) ? await readFile(file).catch(() => null) : null;
    return bytes
      ? { status: 200, headers: { "Content-Type": typeOf(file) }, body: bytes }
      : { status: 404 };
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
