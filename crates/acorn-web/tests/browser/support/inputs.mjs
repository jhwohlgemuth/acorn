// What the browser specs are told by their environment: the folders to serve and the base path of the build.
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** The repository's root folder. Folders in the environment are relative to it, wherever the runner starts. */
export const repository = fileURLToPath(new URL("../../../../../", import.meta.url));
/**
 * Writes a base path as `""` or `/name`, so that an empty one equals `/`, and `acorn`, `/acorn` and `/acorn/` are the same.
 *
 * Git Bash rewrites an environment value that starts with `/` to a Windows path. Such a value is refused with the way to keep it.
 */
export function basePath(value = "") {
  if (/^[a-z]:/i.test(value))
    throw new Error(
      `ACORN_WEB_BASE_PATH is "${value}", which Git Bash made from a path that starts with "/". Set MSYS2_ENV_CONV_EXCL=ACORN_WEB_BASE_PATH as well, or leave out the first "/".`,
    );
  const name = value.replace(/^\/+|\/+$/g, "");
  return name && `/${name}`;
}
/** Folder of the built workspace, and the base path it is opened at. A server that already runs at `running` takes its place. */
export const workspace = {
  running: process.env.ACORN_WEB_ORIGIN?.replace(/\/+$/, ""),
  root: resolve(
    repository,
    process.env.ACORN_WEB_PUBLIC || "target/dx/acorn-web/release/web/public",
  ),
  prefix: () => basePath(process.env.ACORN_WEB_BASE_PATH),
};
/** Folder of the built site, which `make site` writes. */
export const site = { root: resolve(repository, process.env.ACORN_SITE || "target/site") };
/** Stops with both base paths when the build in `root` was made for another one than `prefix`, because none of its pages would load. */
export async function checkBuild(root, prefix) {
  const index = await readFile(join(root, "index.html"), "utf8").catch(() => {
    throw new Error(
      `${root} has no index.html. Build the workspace first, or set ACORN_WEB_PUBLIC to its public folder.`,
    );
  });
  // A release build names its script with a hash, in assets. A development build has it in wasm.
  const built = index.match(
    /(?:href|src)="([^"]*?)\/(?:\.\/)?(?:assets\/acorn-web-|wasm\/acorn-web\.js)/,
  )?.[1];
  if (built === undefined)
    throw new Error(
      `${join(root, "index.html")} does not load the workspace's script, so its base path is unknown.`,
    );
  if (built !== prefix)
    throw new Error(
      `The build in ${root} is for the base path "${built || "/"}", but the specs were asked to open "${prefix || "/"}". Set ACORN_WEB_BASE_PATH to match, or build again with WEB_BASE_PATH.`,
    );
}
