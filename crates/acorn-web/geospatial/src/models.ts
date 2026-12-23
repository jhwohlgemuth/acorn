// Catalog models on the globe: the build stages allowlisted GLBs with `runtime.json`, and the map resolves `acorn:` IDs
// through that manifest. The contract is frozen in `crates/acorn-web/assets/models/README.md` (Runtime integration).

/** Catalog categories staged into the map build; other categories need a separate decision. */
export const runtimeCategories = ["drone"] as const;
/** Manifest location, relative to the Cesium base URL. */
export const runtimeManifestPath = "Assets/Models/runtime.json";
/** Upper bound on manifest entries the map accepts. */
const maximumModels = 500;
const catalogId = /^[a-z0-9]+(?:-[a-z0-9]+)*\/[a-z0-9]+(?:-[a-z0-9]+)*$/;
const modelReference = /^acorn:([a-z0-9]+(?:-[a-z0-9]+)*\/[a-z0-9]+(?:-[a-z0-9]+)*)$/;
const relativeGlb = /^[a-z0-9]+(?:-[a-z0-9]+)*(?:\/[a-z0-9]+(?:-[a-z0-9]+)*)*\.glb$/;
const sha256 = /^[0-9a-f]{64}$/;
// Renders are staged as `.png.bin`: `dx` re-encodes `.png` files inside a folder asset, which would break the manifest hash,
// but copies other files unchanged. Browsers still recognize the PNG bytes.
const relativeRender = /^[a-z0-9]+(?:-[a-z0-9]+)*(?:\/[a-z0-9]+(?:-[a-z0-9]+)*)*\.png\.bin$/;
/** Catalog render views staged as project images, smallest first. */
export const imageViews = ["small", "small-top", "front", "top"] as const;
/**
 * Square region of a 760 px catalog render that holds every drone (their union spans x 193–557, y 208–577) and leaves
 * out the viewer credit drawn in the bottom-left corner. The `small` and `small-top` views are this crop of the front and top renders at half size.
 */
export const renderCrop = { x: 150, y: 170, size: 440 } as const;

/** One catalog entry, as `catalog.json` records it. */
export type CatalogAsset = { id: string; label: string; category: string; file: string; sha256: string; bytes: number; nodes: string[]; license: string; provenance: string };
/** A render view of a catalog model. */
export type ImageView = (typeof imageViews)[number];
/** Zlib and CRC-32 functions for PNG work, passed in so this module stays loadable in the browser. */
export type PngCodec = { inflate: (bytes: Uint8Array) => Uint8Array; deflate: (bytes: Uint8Array) => Uint8Array; crc32: (bytes: Uint8Array) => number };
/** Facts about one preview file: its SHA-256, size and PNG pixel dimensions. */
export type PreviewFacts = { sha256: string; bytes: number; width: number; height: number };
/** One staged render of a model, relative to the manifest like the model path. */
export type RuntimeImage = { view: ImageView; path: string } & PreviewFacts;
/** One staged model, as `runtime.json` records it. */
export type RuntimeModel = { id: string; label: string; path: string; sha256: string; bytes: number; pedestal: boolean; license: string; provenance: string; images: RuntimeImage[] };
/** The staged model manifest. */
export type RuntimeManifest = { version: 1; models: RuntimeModel[] };
/** The outcome of resolving an `acorn:` reference. */
export type ModelLookup = { ok: true; model: RuntimeModel; url: string } | { ok: false; reason: "malformed" | "unknown" | "unavailable"; message: string };

/** Catalog preview file a staged view is cut from: the small views come from the front and top renders. */
export function previewFile(id: string, view: ImageView) {
    return `previews/${id.replace("/", "-")}-${{ small: "front", "small-top": "top", front: "front", top: "top" }[view]}.png`;
}
/** Decode a non-interlaced 8-bit RGB or RGBA PNG into RGB pixels, or null for anything else. */
export function decodePng(bytes: Uint8Array, codec: PngCodec): { width: number; height: number; pixels: Uint8Array } | null {
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    const chunks: Uint8Array[] = [];
    let header: { width: number; height: number; channels: number } | null = null;
    for (let position = 8; position + 12 <= bytes.length;) {
        const length = view.getUint32(position);
        const type = String.fromCharCode(...bytes.subarray(position + 4, position + 8));
        const data = bytes.subarray(position + 8, position + 8 + length);
        if (type === "IHDR") {
            const channels = { 2: 3, 6: 4 }[data[9] as 2 | 6];
            header = data[8] === 8 && channels && data[12] === 0 ? { width: view.getUint32(position + 8), height: view.getUint32(position + 12), channels } : null;
        }
        if (type === "IDAT") chunks.push(data);
        position += 12 + length;
    }
    if (!pngFacts(bytes, () => "") || !header || chunks.length === 0) return null;
    const { width, height, channels } = header;
    const raw = codec.inflate(concat(chunks));
    const stride = width * channels;
    if (raw.length !== height * (stride + 1)) return null;
    const rows = new Uint8Array(height * stride);
    for (let y = 0; y < height; y++) {
        const filter = raw[y * (stride + 1)];
        for (let x = 0; x < stride; x++) {
            const left = x >= channels ? rows[y * stride + x - channels] : 0;
            const up = y > 0 ? rows[(y - 1) * stride + x] : 0;
            const corner = x >= channels && y > 0 ? rows[(y - 1) * stride + x - channels] : 0;
            const guess = left + up - corner;
            const paeth = Math.abs(guess - left) <= Math.abs(guess - up) && Math.abs(guess - left) <= Math.abs(guess - corner) ? left : Math.abs(guess - up) <= Math.abs(guess - corner) ? up : corner;
            const predictor = [0, left, up, (left + up) >> 1, paeth][filter] ?? Number.NaN;
            if (Number.isNaN(predictor)) return null;
            rows[y * stride + x] = (raw[y * (stride + 1) + 1 + x] + predictor) & 255;
        }
    }
    const pixels = new Uint8Array(width * height * 3);
    for (let index = 0; index < width * height; index++) pixels.set(rows.subarray(index * channels, index * channels + 3), index * 3);
    return { width, height, pixels };
}
/** Encode RGB pixels as an 8-bit RGB PNG with no ancillary chunks. */
export function encodePng(image: { width: number; height: number; pixels: Uint8Array }, codec: PngCodec) {
    const stride = image.width * 3;
    const raw = new Uint8Array(image.height * (stride + 1));
    for (let y = 0; y < image.height; y++) raw.set(image.pixels.subarray(y * stride, (y + 1) * stride), y * (stride + 1) + 1);
    const chunk = (type: string, data: Uint8Array) => {
        const body = concat([Uint8Array.from(type, (letter) => letter.charCodeAt(0)), data]);
        const out = new Uint8Array(body.length + 8);
        const view = new DataView(out.buffer);
        view.setUint32(0, data.length);
        out.set(body, 4);
        view.setUint32(body.length + 4, codec.crc32(body));
        return out;
    };
    const header = new Uint8Array(13);
    new DataView(header.buffer).setUint32(0, image.width);
    new DataView(header.buffer).setUint32(4, image.height);
    header.set([8, 2, 0, 0, 0], 8);
    return concat([Uint8Array.of(0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a), chunk("IHDR", header), chunk("IDAT", codec.deflate(raw)), chunk("IEND", new Uint8Array())]);
}
/** Cut [`renderCrop`] from a 760 px catalog render, at half size when `halve` is set; null for any other input. */
export function cropRender(bytes: Uint8Array, codec: PngCodec, halve = false) {
    const source = decodePng(bytes, codec);
    if (!source || source.width !== 760 || source.height !== 760) return null;
    const scale = halve ? 2 : 1;
    const size = renderCrop.size / scale;
    const pixels = new Uint8Array(size * size * 3);
    for (let y = 0; y < size; y++) {
        for (let x = 0; x < size; x++) {
            for (let channel = 0; channel < 3; channel++) {
                let total = 0;
                for (let dy = 0; dy < scale; dy++) {
                    for (let dx = 0; dx < scale; dx++) total += source.pixels[((renderCrop.y + y * scale + dy) * source.width + renderCrop.x + x * scale + dx) * 3 + channel];
                }
                pixels[(y * size + x) * 3 + channel] = Math.round(total / (scale * scale));
            }
        }
    }
    return encodePng({ width: size, height: size, pixels }, codec);
}
function concat(parts: Uint8Array[]) {
    const out = new Uint8Array(parts.reduce((total, part) => total + part.length, 0));
    parts.reduce((offset, part) => (out.set(part, offset), offset + part.length), 0);
    return out;
}
/** Staged path of a model render, beside its GLB: `drones/previews/dji-matrice-350-rtk-front.png.bin`. */
export function stagedImagePath(model: { id: string; path: string }, view: ImageView) {
    return `${model.path.slice(0, model.path.lastIndexOf("/") + 1)}previews/${model.id.split("/")[1]}-${view}.png.bin`;
}
/** SHA-256, size and pixel dimensions of PNG bytes, or null when they are not a PNG. `hash` returns hex SHA-256. */
export function pngFacts(bytes: Uint8Array, hash: (bytes: Uint8Array) => string): PreviewFacts | null {
    const signature = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
    const header = bytes.length >= 24 && signature.every((byte, index) => bytes[index] === byte) && String.fromCharCode(...bytes.slice(12, 16)) === "IHDR";
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    return header ? { sha256: hash(bytes), bytes: bytes.length, width: view.getUint32(16), height: view.getUint32(20) } : null;
}
/**
 * Build the runtime manifest from the catalog. `digest` returns the SHA-256 of a catalog file; any mismatch with the
 * catalog hash refuses the whole build, so a stale or edited GLB is never staged. `render` returns the facts of the
 * staged PNG for a model view (cut from its catalog preview), or null when the preview is missing or unusable; every
 * staged model needs all of [`imageViews`].
 */
export function runtimeManifest(catalog: { assets: CatalogAsset[] }, digest: (file: string) => string, render: (id: string, view: ImageView) => PreviewFacts | null): RuntimeManifest {
    const allowed: readonly string[] = runtimeCategories;
    const models = catalog.assets.filter((asset) => allowed.includes(asset.category)).map((asset) => {
        if (!catalogId.test(asset.id) || !relativeGlb.test(asset.file) || !sha256.test(asset.sha256)) throw new Error(`Catalog model ${asset.id} has an invalid id, file or hash`);
        const actual = digest(asset.file);
        if (actual !== asset.sha256) throw new Error(`Catalog model ${asset.id}: ${asset.file} has SHA-256 ${actual}, but the catalog records ${asset.sha256}`);
        const images = imageViews.map((view) => {
            const facts = render(asset.id, view);
            if (!facts) throw new Error(`Catalog model ${asset.id} has no usable ${view} render from ${previewFile(asset.id, view)}`);
            return { view, path: stagedImagePath({ id: asset.id, path: asset.file }, view), ...facts };
        });
        return { id: asset.id, label: asset.label, path: asset.file, sha256: asset.sha256, bytes: asset.bytes, pedestal: asset.nodes.includes("pedestal"), license: asset.license, provenance: asset.provenance, images };
    }).sort((left, right) => left.id.localeCompare(right.id));
    return { version: 1, models };
}
/** The catalog ID in an `acorn:` reference, or null when the value is not one. */
export function modelId(reference: unknown) {
    const match = typeof reference === "string" ? modelReference.exec(reference) : null;
    return match ? match[1] : null;
}
/** Check a fetched manifest's shape, so a corrupt file reports as unavailable instead of resolving bad paths. */
export function validManifest(value: unknown): value is RuntimeManifest {
    const manifest = value as RuntimeManifest;
    return Boolean(manifest) && manifest.version === 1 && Array.isArray(manifest.models) && manifest.models.length <= maximumModels
        && manifest.models.every((model) => catalogId.test(model?.id) && typeof model.label === "string" && relativeGlb.test(model.path) && sha256.test(model.sha256)
            && Number.isSafeInteger(model.bytes) && model.bytes > 0 && typeof model.pedestal === "boolean" && validImages(model.images));
}
function validImages(images: unknown) {
    const list = images as RuntimeImage[];
    return Array.isArray(list) && list.length === imageViews.length && list.every((image, index) => image?.view === imageViews[index] && relativeRender.test(image.path) && sha256.test(image.sha256)
        && [image.bytes, image.width, image.height].every((value) => Number.isSafeInteger(value) && value > 0));
}
/**
 * Resolve `acorn:` references against the manifest under `base` (the Cesium base URL). The manifest is fetched on the
 * first lookup and reused, and a failed load is tried again on the next lookup; no GLB is fetched here, only its URL is returned.
 */
export function createModelResolver(base: string, load: (url: string) => Promise<unknown> = (url) => fetch(url).then((response) => {
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    return response.json();
})) {
    const manifestUrl = new URL(runtimeManifestPath, base).href;
    let models: Promise<Map<string, RuntimeModel> | Error> | undefined;
    const request = () => load(manifestUrl).then(
        (value) => validManifest(value) ? new Map(value.models.map((model) => [model.id, model])) : new Error("The model manifest is malformed"),
        (error) => new Error(`The model manifest could not load: ${error instanceof Error ? error.message : String(error)}`),
    ).then((loaded) => {
        if (loaded instanceof Error) models = undefined;
        return loaded;
    });
    const manifest = () => models ??= request();
    return {
        /** Every staged model, sorted by id, or the reason the manifest cannot be used. */
        async list(): Promise<RuntimeModel[] | Error> {
            const loaded = await manifest();
            return loaded instanceof Error ? loaded : [...loaded.values()];
        },
        manifestUrl,
        async lookup(reference: unknown): Promise<ModelLookup> {
            const id = modelId(reference);
            if (!id) return { ok: false, reason: "malformed", message: `${String(reference).slice(0, 200)} is not an acorn: model reference` };
            const loaded = await manifest();
            if (loaded instanceof Error) return { ok: false, reason: "unavailable", message: loaded.message };
            const model = loaded.get(id);
            return model ? { ok: true, model, url: new URL(model.path, manifestUrl).href } : { ok: false, reason: "unknown", message: `acorn:${id} is not a staged catalog model` };
        },
    };
}
const resolvers = new Map<string, ReturnType<typeof createModelResolver>>();
/** The shared resolver for `base`, so the overlay and the globe load the manifest once between them. */
export function catalogModels(base: string) {
    const existing = resolvers.get(base);
    const resolver = existing ?? createModelResolver(base);
    if (!existing) resolvers.set(base, resolver);
    return resolver;
}
