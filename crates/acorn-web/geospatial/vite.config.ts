import react from "@vitejs/plugin-react";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { crc32, deflateSync, inflateSync } from "node:zlib";
import { defineConfig } from "vite";
import { cropRender, type ImageView, pngFacts, previewFile, runtimeManifest, runtimeManifestPath } from "./src/models.ts";

const frontend = new URL(process.env.ACORN_WEB_DEV_ORIGIN || "http://127.0.0.1:8080");
const frontendOrigins = new RegExp(`^http://(?:localhost|(?:[0-9]{1,3}\\.){3}[0-9]{1,3}|\\[[0-9a-fA-F:.]+\\]):${frontend.port}$`);
for (const folder of ["Assets", "ThirdParty", "Widgets", "Workers"]) {
    const target = resolve("public/cesium", folder);
    mkdirSync(target, { recursive: true });
    cpSync(resolve("node_modules/cesium/Build/Cesium", folder), target, { recursive: true });
    if (folder === "ThirdParty") {
        // Optional OSM Buildings can use Draco-compressed 3D Tiles; KTX, splats and ZIP imports remain unavailable.
        for (const decoder of ["basis_transcoder.wasm", "zip-module.wasm", "wasm_splats_bg.wasm"]) rmSync(resolve(target, decoder), { force: true });
    }
}
cpSync(resolve("imagery/BlackMarble"), resolve("public/cesium/Assets/Textures/BlackMarble"), { recursive: true });
mkdirSync(resolve("public/cesium/Assets/Models"), { recursive: true });
cpSync(resolve("../assets/models/research/ornl-marker.glb"), resolve("public/cesium/Assets/Models/ornl-marker.glb"));
// Allowlisted catalog models and their manifest; a GLB whose bytes differ from the catalog hash fails the build.
const library = resolve("../assets/models");
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
// Each model also stages front and top project images, each full and small, cut from its catalog renders; a missing render fails the build.
const codec = { inflate: inflateSync, deflate: (bytes: Uint8Array) => deflateSync(bytes, { level: 9 }), crc32 };
const renders = new Map<string, Uint8Array>();
const render = (id: string, view: ImageView) => {
    const source = resolve(library, previewFile(id, view));
    const bytes = existsSync(source) ? cropRender(readFileSync(source), codec, view.startsWith("small")) : null;
    if (bytes) renders.set(`${id} ${view}`, bytes);
    return bytes ? pngFacts(bytes, hash) : null;
};
const manifest = runtimeManifest(JSON.parse(readFileSync(resolve(library, "catalog.json"), "utf8")), (file) => hash(readFileSync(resolve(library, file))), render);
for (const folder of new Set(manifest.models.map((model) => model.path.split("/")[0]))) rmSync(resolve("public/cesium/Assets/Models", folder), { recursive: true, force: true });
for (const model of manifest.models) {
    mkdirSync(resolve("public/cesium/Assets/Models", model.path, ".."), { recursive: true });
    cpSync(resolve(library, model.path), resolve("public/cesium/Assets/Models", model.path));
    for (const image of model.images) {
        mkdirSync(resolve("public/cesium/Assets/Models", image.path, ".."), { recursive: true });
        writeFileSync(resolve("public/cesium/Assets/Models", image.path), renders.get(`${model.id} ${image.view}`) ?? new Uint8Array());
    }
}
writeFileSync(resolve("public/cesium", runtimeManifestPath), `${JSON.stringify(manifest, null, 1)}\n`);
export default defineConfig(({ command }) => ({
    base: "./",
    define: { "process.env.NODE_ENV": JSON.stringify(command === "serve" ? "development" : "production") },
    plugins: [react()],
    resolve: { alias: { "@": resolve("src") } },
    build: {
        lib: { entry: resolve("src/main.tsx"), formats: ["es"], fileName: () => "map.js", cssFileName: "map" },
        sourcemap: false,
        assetsInlineLimit: 0,
    },
    // Library mode has no index.html for Vite's dependency scanner. Without an explicit entry, a cold cache
    // discovers Cesium/React on the first cross-origin import and reloads mid-load, failing that import.
    optimizeDeps: { entries: ["src/main.tsx"] },
    server: { host: process.env.ACORN_MAP_DEV_HOST || "127.0.0.1", cors: { origin: frontendOrigins }, warmup: { clientFiles: ["./src/main.tsx"] } },
}));
