import { spawnSync } from "node:child_process";
import { resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const inputs = ["themes", "assets/app.template.css", "geospatial/src/map.template.css", "index.template.html", "scripts/build-themes.py"].map((path) => resolve(root, path));
function generate() {
    const result = spawnSync("python3", [resolve(root, "scripts/build-themes.py")], { encoding: "utf8" });
    if (result.status !== 0) throw new Error(result.stderr || result.error?.message || "Theme generation failed");
}
export function themePackages() {
    return {
        name: "acorn-theme-packages",
        buildStart: generate,
        configureServer(server) {
            server.watcher.add(inputs);
            const update = (_event, file) => {
                if (inputs.some((input) => file === input || file.startsWith(input + sep))) {
                    try { generate(); }
                    catch (error) { server.config.logger.error(error.message); }
                }
            };
            server.watcher.on("all", update);
            server.httpServer?.once("close", () => server.watcher.off("all", update));
        },
    };
}
