// GPX flight logs to CZML overlays. A strict, small XML reader keeps browser and test behavior identical; the CZML it
// produces names its drone as an `acorn:` reference and goes through the same overlay checks as any other file.

/** Most track points in one log, across all tracks. */
export const maxSamples = 10000;
/** Most tracks in one log; each becomes one CZML packet beside the document packet. */
export const maxTracks = 999;
/** Supported GPX namespaces (1.0 and 1.1), or none. */
const namespaces = new Set(["", "http://www.topografix.com/GPX/1/0", "http://www.topografix.com/GPX/1/1"]);
/** XML nesting bound, so a hostile file cannot exhaust the parser. */
const maxDepth = 64;
const entities: Record<string, string> = { amp: "&", apos: "'", gt: ">", lt: "<", quot: "\"" };

type XmlElement = { name: string; attributes: Record<string, string>; children: XmlElement[]; text: string };
/** One timed track point. */
export type TrackPoint = { time: number; latitude: number; longitude: number; elevation: number };
/** One GPX track with its points in time order. */
export type Track = { name: string; points: TrackPoint[] };

function decode(text: string) {
    return text.replace(/&(#x[0-9a-fA-F]+|#[0-9]+|[a-z]+);|&/g, (match, entity: string | undefined) => {
        const value = entity === undefined ? undefined : entity.startsWith("#x") ? String.fromCodePoint(Number.parseInt(entity.slice(2), 16)) : entity.startsWith("#") ? String.fromCodePoint(Number.parseInt(entity.slice(1), 10)) : entities[entity];
        if (value === undefined) throw new Error(`Malformed XML: unknown entity ${match.slice(0, 20)}.`);
        return value;
    });
}
/** Parse well-formed XML into elements (no DTDs or external entities). Namespace prefixes are kept in names. */
export function parseXml(text: string): XmlElement {
    const stack: XmlElement[] = [];
    let root: XmlElement | undefined;
    let index = 0;
    const token = /<!--[\s\S]*?-->|<!\[CDATA\[([\s\S]*?)\]\]>|<\?[\s\S]*?\?>|<!DOCTYPE|<\/([^\s>]+)\s*>|<([^\s/>!?]+)((?:\s+[^\s=/>]+\s*=\s*(?:"[^"]*"|'[^']*'))*)\s*(\/?)>|<|[^<]+/gy;
    while (index < text.length) {
        token.lastIndex = index;
        const match = token.exec(text);
        if (!match) throw new Error("Malformed XML.");
        index = token.lastIndex;
        const [whole, cdata, closing, opening, attributes, selfClosing] = match;
        const parent = stack.at(-1);
        if (whole === "<!DOCTYPE") throw new Error("Malformed XML: document type declarations are not supported.");
        if (whole === "<") throw new Error("Malformed XML: a tag is not closed.");
        if (closing !== undefined) {
            if (!parent || parent.name !== closing) throw new Error(`Malformed XML: </${closing.slice(0, 40)}> does not close an open element.`);
            stack.pop();
        } else if (opening !== undefined) {
            if (root && !parent) throw new Error("Malformed XML: more than one root element.");
            if (stack.length >= maxDepth) throw new Error("Malformed XML: elements are nested too deeply.");
            const element: XmlElement = { name: opening, attributes: {}, children: [], text: "" };
            for (const [, name, double, single] of (attributes ?? "").matchAll(/([^\s=]+)\s*=\s*(?:"([^"]*)"|'([^']*)')/g)) {
                if (name in element.attributes) throw new Error(`Malformed XML: attribute ${name.slice(0, 40)} is repeated.`);
                element.attributes[name] = decode(double ?? single ?? "");
            }
            if (parent) parent.children.push(element);
            else root = element;
            if (!selfClosing) stack.push(element);
        } else if (cdata !== undefined || !whole.startsWith("<")) {
            const value = cdata ?? decode(whole);
            if (parent) parent.text += value;
            else if (value.trim()) throw new Error("Malformed XML: text outside the root element.");
        }
    }
    if (!root || stack.length) throw new Error("Malformed XML: the document is incomplete.");
    return root;
}
const local = (name: string) => name.slice(name.indexOf(":") + 1);
const children = (element: XmlElement, name: string) => element.children.filter((child) => local(child.name) === name);
/** Read the tracks of a GPX 1.0 or 1.1 document; every point needs a time, valid coordinates and increasing order. */
export function gpxTracks(text: string): Track[] {
    const root = parseXml(text);
    const namespace = root.attributes.xmlns ?? root.attributes[`xmlns:${root.name.split(":")[0]}`] ?? "";
    if (local(root.name) !== "gpx" || !namespaces.has(namespace)) throw new Error("Choose a GPX 1.0 or 1.1 file.");
    const tracks = children(root, "trk");
    if (tracks.length < 1 || tracks.length > maxTracks) throw new Error(`The GPX file needs 1–${maxTracks} tracks.`);
    let samples = 0;
    return tracks.map((track, number) => {
        const points = children(track, "trkseg").flatMap((segment) => children(segment, "trkpt")).map((point) => {
            if (++samples > maxSamples) throw new Error(`The GPX file has more than ${maxSamples.toLocaleString("en-US")} track points.`);
            const latitude = Number(point.attributes.lat);
            const longitude = Number(point.attributes.lon);
            const time = children(point, "time")[0]?.text.trim();
            const instant = time && /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})$/.test(time) ? Date.parse(time) : Number.NaN;
            const elevationText = children(point, "ele")[0]?.text.trim();
            const elevation = elevationText === undefined ? 0 : Number(elevationText);
            if (!point.attributes.lat?.trim() || !point.attributes.lon?.trim() || !Number.isFinite(latitude) || !Number.isFinite(longitude) || Math.abs(latitude) > 90 || Math.abs(longitude) > 180) throw new Error("Every track point needs a latitude and longitude in range.");
            if (!Number.isFinite(instant)) throw new Error("Every track point needs an ISO 8601 time; this flight log has a point without one.");
            if (!Number.isFinite(elevation) || elevationText === "") throw new Error("A track point has an invalid elevation.");
            return { time: instant, latitude, longitude, elevation };
        });
        if (points.length < 2) throw new Error("Each track needs at least two timed points.");
        if (points.some((point, position) => position > 0 && point.time <= points[position - 1].time)) throw new Error("Track point times must increase.");
        const name = children(track, "name")[0]?.text.trim().slice(0, 200);
        return { name: name || `Track ${number + 1}`, points };
    });
}
/** Convert tracks to a CZML document: one sampled drone per track, flying `model`, with a trailing path. */
export function tracksToCzml(tracks: Track[], model: { reference: string; label: string }, title: string) {
    const start = Math.min(...tracks.map((track) => track.points[0].time));
    const stop = Math.max(...tracks.map((track) => track.points.at(-1)!.time));
    const iso = (time: number) => new Date(time).toISOString();
    return [
        { id: "document", version: "1.0", name: title.slice(0, 200), clock: { interval: `${iso(start)}/${iso(stop)}`, currentTime: iso(start), multiplier: 10 } },
        ...tracks.map((track, number) => {
            const epoch = track.points[0].time;
            return {
                id: `track-${number + 1}`,
                name: `${track.name} · ${model.label}`,
                availability: `${iso(epoch)}/${iso(track.points.at(-1)!.time)}`,
                position: { epoch: iso(epoch), cartographicDegrees: track.points.flatMap((point) => [(point.time - epoch) / 1000, point.longitude, point.latitude, point.elevation]) },
                orientation: { velocityReference: "#position" },
                model: { gltf: model.reference },
                path: { material: { solidColor: { color: { rgba: [57, 171, 104, 255] } } }, width: 3, leadTime: 0, trailTime: (track.points.at(-1)!.time - epoch) / 1000 },
            };
        }),
    ];
}
