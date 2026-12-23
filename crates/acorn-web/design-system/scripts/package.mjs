#!/usr/bin/env node
/**
 * Builds the versioned ACORN Workspace Design System distributions:
 *
 * - `<id>-<version>.tar.gz`: deterministic archive of the allowlisted package files under `package/`,
 *   including `package/dist-metadata.json` (version, schema versions, per-file SHA-256);
 * - `<id>-<version>-oci/`: an OCI image layout (oci-layout, index.json, blobs) whose single layer
 *   is that archive, ready for `oras cp --from-oci-layout` once a registry is authorized;
 * - `<id>-<version>-oci.tar`: the same layout as one deterministic file;
 * - `SHA256SUMS` for the downloadable files.
 *
 * Nothing is uploaded. Usage, from the repository root:
 *
 *   node crates/acorn-web/design-system/scripts/package.mjs [--out target/design-system] [--storybook <static-dir>]
 */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { gzip, tar } from "./archive.mjs";

const HERE = join(dirname(fileURLToPath(import.meta.url)), "..");
const REPO = join(HERE, "..", "..", "..");

/** Files and directories that make up the package; everything else in design-system/ stays out. */
export const ALLOWLIST = [
  "AGENTS.md",
  "CHANGELOG.md",
  "README.md",
  "agent-manifest.json",
  "components.json",
  "consumers.json",
  "contract.md",
  "package.json",
  "assets/",
  "licenses/",
  "themes/",
  "tokens/",
  "schema/agent-manifest.schema.json",
  "schema/component.schema.json",
  "schema/theme.schema.json",
  "schema/tokens.schema.json",
  "examples/html/index.html",
  "examples/html/styles.css",
  "examples/html/theme.js",
  "examples/dioxus/Cargo.toml",
  "examples/dioxus/src/main.rs",
  "examples/dioxus/src/tests.rs",
];

/** Paths that must never ship, even if a directory entry above would include them. */
export const FORBIDDEN =
  /(^|\/)(node_modules|target|storybook-static|\.git)(\/|$)|\.test\.mjs$|(^|\/)\.env|Cargo\.lock$|\.DS_Store$/;

export const MEDIA_TYPES = {
  artifact: "application/vnd.acorn.design-system.v1",
  config: "application/vnd.oci.empty.v1+json",
  index: "application/vnd.oci.image.index.v1+json",
  layer: "application/vnd.oci.image.layer.v1.tar+gzip",
  manifest: "application/vnd.oci.image.manifest.v1+json",
};

export const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
const json = (value) => Buffer.from(`${JSON.stringify(value, null, 2)}\n`);

async function walk(dir) {
  const entries = await readdir(dir, { withFileTypes: true }).catch(() => []);
  const nested = await Promise.all(
    entries.map((entry) =>
      entry.isDirectory() ? walk(join(dir, entry.name)) : [join(dir, entry.name)],
    ),
  );
  return nested.flat();
}

/** Reads the allowlisted files (plus optional Storybook static output under `storybook/`). */
export async function packageFiles(storybook) {
  const paths = (
    await Promise.all(
      ALLOWLIST.map(async (entry) =>
        entry.endsWith("/")
          ? (await walk(join(HERE, entry))).map((file) =>
              relative(HERE, file).split("\\").join("/"),
            )
          : [entry],
      ),
    )
  )
    .flat()
    .filter((path) => !FORBIDDEN.test(path));
  const own = await Promise.all(
    paths.map(async (path) => [path, await readFile(join(HERE, path))]),
  );
  const book = storybook
    ? await Promise.all(
        (await walk(storybook)).map(async (file) => [
          `storybook/${relative(storybook, file).split("\\").join("/")}`,
          await readFile(file),
        ]),
      )
    : [];
  return new Map([...own, ...book].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
}

/** The commit the package was built from, marked when tracked design-system files differ from it. */
function sourceRevision() {
  const git = (...args) => execFileSync("git", args, { cwd: HERE, encoding: "utf8" }).trim();
  const modified = git("status", "--porcelain", "--", ".") !== "";
  return `${git("rev-parse", "HEAD")}${modified ? "+modified" : ""}`;
}

/** Builds every distribution as a Map of output-relative path to bytes. */
export async function distributions({ storybook } = {}) {
  const pkg = JSON.parse(await readFile(join(HERE, "package.json"), "utf8"));
  const agent = JSON.parse(await readFile(join(HERE, "agent-manifest.json"), "utf8"));
  const files = await packageFiles(storybook);
  const base = `${pkg.name}-${pkg.version}`;
  const revision = sourceRevision();
  const metadata = {
    id: pkg.name,
    version: pkg.version,
    license: pkg.license,
    sourceRevision: revision,
    schemas: agent.schemas,
    storybook: Boolean(storybook),
    files: Object.fromEntries([...files].map(([path, bytes]) => [path, sha256(bytes)])),
  };
  const contents = new Map(
    [...files, ["dist-metadata.json", json(metadata)]].map(([path, bytes]) => [
      `package/${path}`,
      bytes,
    ]),
  );
  const archive = gzip(tar(contents));

  const config = Buffer.from("{}");
  const descriptor = (mediaType, bytes, annotations) => ({
    mediaType,
    digest: `sha256:${sha256(bytes)}`,
    size: bytes.length,
    ...(annotations ? { annotations } : {}),
  });
  const manifest = json({
    schemaVersion: 2,
    mediaType: MEDIA_TYPES.manifest,
    artifactType: MEDIA_TYPES.artifact,
    config: descriptor(MEDIA_TYPES.config, config),
    layers: [
      descriptor(MEDIA_TYPES.layer, archive, {
        "org.opencontainers.image.title": `${base}.tar.gz`,
      }),
    ],
    annotations: {
      "org.opencontainers.image.title": pkg.name,
      "org.opencontainers.image.version": pkg.version,
      "org.opencontainers.image.revision": revision,
      "org.opencontainers.image.description": pkg.description,
      "org.opencontainers.image.licenses": pkg.license,
    },
  });
  const index = json({
    schemaVersion: 2,
    mediaType: MEDIA_TYPES.index,
    manifests: [
      descriptor(MEDIA_TYPES.manifest, manifest, {
        "org.opencontainers.image.ref.name": pkg.version,
      }),
    ],
  });
  const blob = (bytes) => [`blobs/sha256/${sha256(bytes)}`, bytes];
  const layout = new Map([
    ["oci-layout", json({ imageLayoutVersion: "1.0.0" })],
    ["index.json", index],
    blob(config),
    blob(manifest),
    blob(archive),
  ]);
  const ociTar = tar(layout);
  const sums = [
    [`${base}.tar.gz`, archive],
    [`${base}-oci.tar`, ociTar],
  ]
    .map(([name, bytes]) => `${sha256(bytes)}  ${name}\n`)
    .join("");
  return new Map([
    [`${base}.tar.gz`, archive],
    [`${base}-oci.tar`, ociTar],
    ["SHA256SUMS", Buffer.from(sums)],
    ...[...layout].map(([path, bytes]) => [`${base}-oci/${path}`, bytes]),
  ]);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const option = (name, fallback) => {
    const at = process.argv.indexOf(name);
    return at === -1 ? fallback : process.argv[at + 1];
  };
  const out = join(REPO, option("--out", "target/design-system"));
  const storybookArg = option("--storybook", null);
  const outputs = await distributions({ storybook: storybookArg && join(REPO, storybookArg) });
  await rm(out, { recursive: true, force: true });
  for (const [path, bytes] of outputs) {
    await mkdir(dirname(join(out, path)), { recursive: true });
    await writeFile(join(out, path), bytes);
  }
  console.log(`wrote ${relative(REPO, out)}:\n${outputs.get("SHA256SUMS").toString().trimEnd()}`);
}
