// Local CZML overlay checks. Overlays carry local geometry only; the one resource they may name is a staged catalog
// model, as `model.gltf: "acorn:<category>/<id>"`, which is rewritten to the bundled GLB before Cesium sees it.
import { modelId, type RuntimeModel } from "./models.ts";

/** Largest overlay file the picker accepts. */
export const maxBytes = 2 * 1024 * 1024;
/** Most packets in one overlay, including the document packet. */
export const maxPackets = 1000;
const resourceKeys = new Set(["billboard", "gltf", "href", "image", "model", "uri", "url"]);
/** Model properties an overlay may set; resources, node transformations and articulations stay under ACORN's control. */
const modelKeys = new Set(["color", "colorblendamount", "colorblendmode", "distancedisplaycondition", "gltf", "heightreference", "maximumscale", "minimumpixelsize", "runanimations", "scale", "shadows", "show", "silhouettecolor", "silhouettesize"]);
const resourceError = "Use local positions and geometry; images, billboards and external resources are not supported. Models must be acorn: catalog references.";
/** Default on-screen size of a catalog model, so a meter-scale miniature stays visible from orbit. */
export const modelPixelSize = 64;
/** A staged model, resolved from the runtime manifest. */
export type ResolvedModel = { model: RuntimeModel; url: string };

/** Parse an overlay and check its packet structure, returning the packets and the catalog model references they make. */
export function readPackets(text: string): { packets: Record<string, unknown>[]; references: string[] } {
    const packets: unknown = JSON.parse(text);
    if (!Array.isArray(packets) || packets.length < 1 || packets.length > maxPackets) throw new Error("Choose 1–1,000 CZML packets.");
    const ids = new Set<string>();
    for (const packet of packets) {
        if (!packet || typeof packet !== "object" || Array.isArray(packet) || typeof packet.id !== "string" || !packet.id.trim() || ids.has(packet.id)) {
            throw new Error("Every packet needs a unique, nonempty id.");
        }
        ids.add(packet.id);
    }
    if (packets[0].id !== "document" || packets[0].version !== "1.0") throw new Error("The first packet must be a CZML 1.0 document.");
    const references = new Set<string>();
    for (const packet of packets) {
        const reference = modelReference(packet.model);
        if (reference) references.add(reference);
    }
    return { packets, references: [...references] };
}
/**
 * Check every value of the overlay and rewrite its catalog model references. `models` holds each reference that
 * `readPackets` found and the manifest resolved; any other resource key or URI value still fails the overlay.
 */
export function localPackets(packets: Record<string, unknown>[], models: Map<string, ResolvedModel>): Record<string, unknown>[] {
    const rewritten = packets.map((packet) => {
        const reference = modelReference(packet.model);
        const resolved = reference ? models.get(reference) : undefined;
        if (reference && !resolved) throw new Error(`${reference} is not a staged catalog model.`);
        return resolved ? { ...packet, model: catalogModel(packet.model as Record<string, unknown>, resolved) } : packet;
    });
    const pending: { value: unknown; depth: number }[] = [];
    for (const [index, packet] of rewritten.entries()) {
        for (const [key, value] of Object.entries(packet)) {
            // The rewritten catalog model is the one resource allowed: its other properties are still checked.
            const catalog = key === "model" && modelReference(packets[index].model) !== null;
            if (catalog) pending.push(...Object.entries(value as Record<string, unknown>).filter(([name]) => name !== "gltf" && name !== "nodeTransformations").map(([, field]) => ({ value: field, depth: 2 })));
            else if (resourceKeys.has(key.toLowerCase())) throw new Error(resourceError);
            // A packet name is only shown as text, so "Survey: north ridge" is not a URI.
            else if (key !== "name" || typeof value !== "string") pending.push({ value, depth: 1 });
        }
    }
    let count = 0;
    while (pending.length) {
        const item = pending.pop();
        if (!item) break;
        if (++count > 100000 || item.depth > 32) throw new Error("CZML exceeds the supported structure limit.");
        if (typeof item.value === "string" && /^(?:[a-z][a-z\d+.-]*:|\/\/)/i.test(item.value.trim())) {
            throw new Error("External resources and URI values are not supported in local overlays.");
        }
        if (item.value && typeof item.value === "object") {
            for (const [key, value] of Object.entries(item.value)) {
                if (resourceKeys.has(key.toLowerCase())) throw new Error(resourceError);
                pending.push({ value, depth: item.depth + 1 });
            }
        }
    }
    return rewritten;
}
/** The `acorn:` reference a packet's `model` names, or null when it names none; a malformed reference is an error. */
function modelReference(model: unknown) {
    const gltf = model && typeof model === "object" && !Array.isArray(model) ? (model as Record<string, unknown>).gltf : undefined;
    const value = gltf && typeof gltf === "object" && !Array.isArray(gltf) ? (gltf as Record<string, unknown>).uri : gltf;
    const id = modelId(value);
    if (gltf !== undefined && typeof value === "string" && value.startsWith("acorn:") && !id) throw new Error(`${value.slice(0, 200)} is not a valid acorn: model reference.`);
    return id ? `acorn:${id}` : null;
}
/** The packet's model with the staged URL, the hidden pedestal and a minimum pixel size; unknown properties fail. */
function catalogModel(model: Record<string, unknown>, resolved: ResolvedModel) {
    for (const key of Object.keys(model)) if (!modelKeys.has(key.toLowerCase())) throw new Error(`The model property ${key.slice(0, 60)} is not supported in local overlays.`);
    return {
        minimumPixelSize: modelPixelSize,
        ...model,
        gltf: resolved.url,
        ...(resolved.model.pedestal ? { nodeTransformations: { pedestal: { scale: { cartesian: [0, 0, 0] } } } } : {}),
    };
}
