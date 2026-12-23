#!/usr/bin/env node
/**
 * Verifies the distributions written by package.mjs: reproducibility, checksums, the export
 * allowlist, per-file metadata, licenses, no private or remote references, the OCI layout, and a
 * clean install of the archive that the HTML consumer (and optionally the Dioxus consumer) can use.
 *
 * Usage, from the repository root:
 *
 *   node crates/acorn-web/design-system/scripts/check-package.mjs [--out target/design-system] [--storybook <dir>] [--with-dioxus]
 */
import { execFileSync } from "node:child_process";
import { mkdtemp, readFile, readdir, rm, writeFile, mkdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { networkReferences } from "../build.mjs";
import { untar } from "./archive.mjs";
import { FORBIDDEN, MEDIA_TYPES, distributions, sha256 } from "./package.mjs";

const HERE = join(dirname(fileURLToPath(import.meta.url)), "..");
const REPO = join(HERE, "..", "..", "..");
const option = (name, fallback) => {
  const at = process.argv.indexOf(name);
  return at === -1 ? fallback : process.argv[at + 1];
};
const out = join(REPO, option("--out", "target/design-system"));
const storybookArg = option("--storybook", null);
const errors = [];
const check = (ok, message) => ok || errors.push(message);

const expected = await distributions({ storybook: storybookArg && join(REPO, storybookArg) });
const names = await readdir(out).catch(() => []);
for (const [path, bytes] of expected) {
  const actual = await readFile(join(out, path)).catch(() => null);
  check(actual?.equals(bytes), `${path}: missing or not reproducible from this checkout`);
}
check(names.length === 4, `unexpected top-level outputs: ${names.join(", ")}`);

const sums = expected
  .get("SHA256SUMS")
  .toString()
  .trim()
  .split("\n")
  .map((line) => line.split(/\s+/));
for (const [digest, name] of sums)
  check(sha256(expected.get(name)) === digest, `SHA256SUMS mismatch for ${name}`);
const archiveName = sums.find(([, name]) => name.endsWith(".tar.gz"))[1];
const archive = expected.get(archiveName);

// Archive contents.
const contents = untar(archive);
const metadata = JSON.parse(contents.get("package/dist-metadata.json").toString());
const pkg = JSON.parse(contents.get("package/package.json").toString());
const agent = JSON.parse(contents.get("package/agent-manifest.json").toString());
const foundations = JSON.parse(contents.get("package/tokens/foundations.json").toString());
check(
  metadata.version === pkg.version && agent.package.version === pkg.version,
  "version mismatch between package.json, agent manifest and metadata",
);
check(/^[0-9a-f]{40}(\+modified)?$/.test(metadata.sourceRevision), "missing source revision");
check(
  pkg.version.includes("-") || !metadata.sourceRevision.endsWith("+modified"),
  "a release version must be built from committed files",
);
check(archiveName === `${pkg.name}-${pkg.version}.tar.gz`, `archive name ${archiveName}`);
for (const [path, bytes] of contents) {
  const relative = path.slice("package/".length);
  check(path.startsWith("package/"), `${path}: outside package/`);
  check(!FORBIDDEN.test(relative), `${path}: forbidden path`);
  check(
    relative === "dist-metadata.json" || metadata.files[relative] === sha256(bytes),
    `${path}: checksum not in metadata`,
  );
  if (/\.(css|html|js|json|svg|rs|toml)$/.test(path) && !relative.startsWith("storybook/"))
    for (const url of networkReferences(bytes.toString()))
      errors.push(`${path}: network reference ${url}`);
}
check(
  Object.keys(metadata.files).length + 1 === contents.size,
  "metadata file list does not match the archive",
);
for (const { path, sha256: digest } of foundations.assets)
  check(metadata.files[path] === digest, `asset ${path} missing or changed`);
for (const { path } of foundations.licenses)
  check(contents.has(`package/${path}`), `license ${path} missing`);
for (const { path } of agent.inputs)
  check(
    [...contents.keys()].some(
      (entry) => entry === `package/${path}` || entry.startsWith(`package/${path}/`),
    ),
    `agent input ${path} missing`,
  );

// OCI image layout.
const layoutDir = `${pkg.name}-${pkg.version}-oci`;
const layout = untar(expected.get(`${layoutDir}.tar`));
const blob = (digest) => layout.get(`blobs/sha256/${digest.replace("sha256:", "")}`);
check(JSON.parse(layout.get("oci-layout")).imageLayoutVersion === "1.0.0", "oci-layout version");
for (const [path, bytes] of layout)
  if (path.startsWith("blobs/sha256/"))
    check(path.endsWith(sha256(bytes)), `${path}: digest mismatch`);
const index = JSON.parse(layout.get("index.json"));
const [entry] = index.manifests;
check(
  index.mediaType === MEDIA_TYPES.index &&
    entry.annotations["org.opencontainers.image.ref.name"] === pkg.version,
  "OCI index ref",
);
const manifestBytes = blob(entry.digest);
check(manifestBytes?.length === entry.size, "OCI manifest size");
const manifest = JSON.parse(manifestBytes);
check(
  manifest.artifactType === MEDIA_TYPES.artifact &&
    manifest.config.mediaType === MEDIA_TYPES.config,
  "OCI artifact type",
);
const [layer] = manifest.layers;
check(
  layer.digest === `sha256:${sha256(archive)}` && layer.size === archive.length,
  "OCI layer is not the archive",
);
check(blob(layer.digest)?.equals(archive), "OCI layer blob differs from the archive");

// Clean install: unpack into an empty directory and use only what was unpacked.
const install = await mkdtemp(join(tmpdir(), "acorn-design-system-"));
try {
  for (const [path, bytes] of contents) {
    await mkdir(dirname(join(install, path)), { recursive: true });
    await writeFile(join(install, path), bytes);
  }
  const { chromium } = await import("playwright");
  const browser = await chromium.launch(
    process.env.ACORN_CHROMIUM_PATH ? { executablePath: process.env.ACORN_CHROMIUM_PATH } : {},
  );
  try {
    const page = await browser.newPage();
    const failures = [];
    page.on("requestfailed", (request) => failures.push(request.url()));
    page.on(
      "request",
      (request) => request.url().startsWith("file:") || failures.push(request.url()),
    );
    page.on("pageerror", (error) => failures.push(error.message));
    await page.goto(pathToFileURL(join(install, "package/examples/html/index.html")).href);
    await page.locator("#theme").selectOption("uswds");
    const background = await page
      .locator("#workspace")
      .evaluate((element) => getComputedStyle(element).backgroundColor);
    check(
      background === "rgb(255, 255, 255)",
      `installed HTML consumer USWDS background ${background}`,
    );
    check(failures.length === 0, `installed HTML consumer failed requests: ${failures.join(", ")}`);
  } finally {
    await browser.close();
  }
  if (process.argv.includes("--with-dioxus"))
    execFileSync("cargo", ["test", "--quiet"], {
      cwd: join(install, "package/examples/dioxus"),
      stdio: "inherit",
    });
} finally {
  await rm(install, { recursive: true, force: true });
}

for (const error of errors) console.error(error);
console.log(
  errors.length === 0
    ? `checked ${archiveName}: ${contents.size} files, OCI layout and clean install`
    : `${errors.length} package error(s)`,
);
process.exitCode = errors.length === 0 ? 0 : 1;
