import { createHash } from "node:crypto";
import { mkdir, readdir, readFile, unlink, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";

export function locationIndex(records) {
    return Object.fromEntries(records.map((record) => {
        if (!/^https:\/\/ror.org\/0[a-z0-9]{8}$/.test(record.id)) throw new Error("Invalid ROR record ID");
        const name = record.names.find((name) => name.types.includes("ror_display"))?.value;
        if (!name) throw new Error(`Missing display name: ${record.id}`);
        const locations = (record.locations || []).map(({ geonames_details: details }) => details)
            .filter((details) => details && Number.isFinite(details.lat) && Number.isFinite(details.lng) && Math.abs(details.lat) <= 90 && Math.abs(details.lng) <= 180)
            .map((details) => ({ country: details.country_name, latitude: details.lat, longitude: details.lng }))
            .sort((a, b) => a.country < b.country ? -1 : a.country > b.country ? 1 : a.latitude - b.latitude || a.longitude - b.longitude);
        return [record.id, { name, locations: locations.slice(0, 1) }];
    }).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0));
}
export function shardIndex(index) {
    const shards = {};
    for (const [id, organization] of Object.entries(index.organizations)) {
        const prefix = id.slice("https://ror.org/".length, "https://ror.org/".length + 3);
        (shards[prefix] ??= {})[id] = { name: organization.name, locations: organization.locations.slice(0, 1) };
    }
    const metadata = { ...index };
    delete metadata.organizations;
    return { manifest: { ...metadata, shards: Object.keys(shards).sort() }, shards };
}
export async function writeShards(index, output) {
    const { manifest, shards } = shardIndex(index);
    const folder = join(dirname(output), "ror-shards");
    await mkdir(folder, { recursive: true });
    for (const file of await readdir(folder)) {
        if (/^0[a-z0-9]{1,2}\.json$/.test(file)) await unlink(join(folder, file));
    }
    for (const prefix of manifest.shards) await writeFile(join(folder, `${prefix}.json`), JSON.stringify(shards[prefix]) + "\n");
    await writeFile(output, JSON.stringify(manifest) + "\n");
    return { shards: manifest.shards.length, records: Object.keys(index.organizations).length };
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
    const [input, output] = process.argv.slice(2);
    if (!input || !output) throw new Error("Usage: node build-ror-location-index.mjs pinned-dump.json output.json");
    const bytes = await readFile(input);
    const digest = createHash("sha256").update(bytes).digest("hex");
    if (digest !== "16b2ec951d498848bf44f6a53e17fdacbcbba22b7b0d921d93a829e5d36b9930") throw new Error("Source digest does not match the pinned ROR release; review provenance before refreshing it.");
    const records = JSON.parse(bytes);
    const result = { version: "2.15", date: "2026-10-20", source: "https://doi.org/10.5281/zenodo.23500708", sourceSha256: digest, license: "CC0-1.0", organizations: locationIndex(records) };
    const generated = await writeShards(result, output);
    console.log(JSON.stringify({ ...generated, sourceSha256: digest, output }));
}
