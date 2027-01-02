// Fails when a browser spec would be left out without notice: the runner ignores a name that matches no file, or no file of the
// chosen browser, as long as another name matches. Takes the same `--project` options and names as the runner.
//
// node check-names.mjs --project=chromium browser/buckets.spec browser/syntax.spec
import { readdir } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import config from "../../../playwright.config.mjs";

const posix = (path) => path.replaceAll("\\", "/");
const folder = fileURLToPath(new URL("../", import.meta.url));
const files = (await readdir(folder, { recursive: true }))
  .filter((name) => name.endsWith(".spec.mjs"))
  .map((name) => posix(resolve(folder, name)));
const listed = (project, file) =>
  project.testMatch.some((pattern) => file.endsWith(pattern.replace("**", "")));
const names = process.argv.slice(2).filter((argument) => !argument.startsWith("--"));
const chosen = process.argv
  .slice(2)
  .filter((argument) => argument.startsWith("--project="))
  .map((argument) => argument.slice("--project=".length));
const unknown = chosen.filter((name) => !config.projects.some((project) => project.name === name));
const projects = config.projects.filter(({ name }) => chosen.includes(name));
// The runner matches a name as a regular expression against the whole path.
const problems = names.flatMap((name) => {
  const found = files.filter((file) => new RegExp(name, "i").test(file));
  if (found.length !== 1)
    return [
      `"${name}" matches ${found.length} specs, not one${found.length ? `: ${found.join(", ")}` : ""}`,
    ];
  return projects
    .filter((project) => !listed(project, found[0]))
    .map((project) => `"${name}" is not listed for ${project.name} in playwright.config.mjs`);
});
problems.push(
  ...unknown.map((name) => `playwright.config.mjs has no project "${name}"`),
  ...files
    .filter((file) => !config.projects.some((project) => listed(project, file)))
    .map((file) => `${file} is not listed for any browser in playwright.config.mjs`),
);
if (!names.length || !chosen.length) problems.push("Name at least one --project and one spec");
if (problems.length) {
  console.error(`Browser specs: ${problems.join("\nBrowser specs: ")}`);
  process.exitCode = 1;
}
