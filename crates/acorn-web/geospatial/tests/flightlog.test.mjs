import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { localPackets, readPackets } from "../src/czml-packets.ts";
import { gpxTracks, maxSamples, maxTracks, parseXml, tracksToCzml } from "../src/flightlog.ts";

const fixture = readFileSync(new URL("../../../../tests/fixtures/schema/czml/acorn/flight.gpx", import.meta.url), "utf8");
const drone = { reference: "acorn:drone/dji-matrice-350-rtk", label: "DJI Matrice 350 RTK" };
const point = (seconds, extra = "") => `<trkpt lat="35.93" lon="-84.31"${extra}><time>2026-06-01T14:00:${String(seconds).padStart(2, "0")}Z</time></trkpt>`;
const gpx = (body, root = `<gpx version="1.1" xmlns="http://www.topografix.com/GPX/1/1">`) => `<?xml version="1.0"?>${root}${body}</gpx>`;
const track = (...points) => `<trk><trkseg>${points.join("")}</trkseg></trk>`;

test("the fixture becomes a timed drone CZML document that passes the overlay checks", () => {
    const tracks = gpxTracks(fixture);
    assert.equal(tracks.length, 1);
    assert.equal(tracks[0].name, "Survey loop & return");
    assert.equal(tracks[0].points.length, 13);
    const czml = tracksToCzml(tracks, drone, "flight.gpx");
    assert.deepEqual(czml[0].clock, { interval: "2026-06-01T14:00:00.000Z/2026-06-01T14:02:00.000Z", currentTime: "2026-06-01T14:00:00.000Z", multiplier: 10 });
    const [, flight] = czml;
    assert.equal(flight.name, "Survey loop & return · DJI Matrice 350 RTK");
    assert.equal(flight.position.epoch, "2026-06-01T14:00:00.000Z");
    assert.equal(flight.position.cartographicDegrees.length, 13 * 4);
    assert.deepEqual(flight.position.cartographicDegrees.slice(0, 4), [0, -77.577251, -0.1037, 1400]);
    assert.equal(flight.position.cartographicDegrees.at(-4), 120);
    assert.deepEqual(flight.model, { gltf: drone.reference });
    assert.equal(flight.path.trailTime, 120);
    const { packets, references } = readPackets(JSON.stringify(czml));
    assert.deepEqual(references, [drone.reference]);
    const staged = { model: { id: "drone/dji-matrice-350-rtk", label: drone.label, path: "drones/dji-matrice-350-rtk.glb", sha256: "a".repeat(64), bytes: 1, pedestal: true, license: "MIT", provenance: "Fixture" }, url: "https://example.test/x.glb" };
    assert.equal(localPackets(packets, new Map([[drone.reference, staged]]))[1].model.gltf, staged.url);
});
test("GPX 1.0, prefixed names, several tracks and segments convert", () => {
    const tracks = gpxTracks(gpx(`<g:trk><g:name>A</g:name><g:trkseg>${point(0).replaceAll("trkpt", "g:trkpt").replaceAll("time>", "g:time>")}</g:trkseg><g:trkseg>${point(5).replaceAll("trkpt", "g:trkpt").replaceAll("time>", "g:time>")}</g:trkseg></g:trk>`, `<g:gpx version="1.0" xmlns:g="http://www.topografix.com/GPX/1/0">`).replace("</gpx>", "</g:gpx>"));
    assert.deepEqual(tracks.map((item) => [item.name, item.points.length]), [["A", 2]]);
    const two = gpxTracks(gpx(track(point(0), point(1)) + track(point(10), point(20))));
    assert.deepEqual(two.map((item) => item.name), ["Track 1", "Track 2"]);
    const czml = tracksToCzml(two, drone, "two.gpx");
    assert.deepEqual(czml.map((packet) => packet.id), ["document", "track-1", "track-2"]);
    assert.equal(czml[0].clock.interval, "2026-06-01T14:00:00.000Z/2026-06-01T14:00:20.000Z");
});
test("points without times, out of order, or out of range are rejected", () => {
    assert.throws(() => gpxTracks(gpx(track(point(0), `<trkpt lat="35.9" lon="-84.3"><ele>300</ele></trkpt>`))), /needs an ISO 8601 time/);
    assert.throws(() => gpxTracks(gpx(track(point(0), point(0).replace("14:00:00Z", "yesterday")))), /ISO 8601 time/);
    assert.throws(() => gpxTracks(gpx(track(point(5), point(1)))), /times must increase/);
    assert.throws(() => gpxTracks(gpx(track(point(0), point(0)))), /times must increase/);
    assert.throws(() => gpxTracks(gpx(track(point(0)))), /at least two timed points/);
    assert.throws(() => gpxTracks(gpx(track(point(0), point(1).replace('lat="35.93"', 'lat="95"')))), /in range/);
    assert.throws(() => gpxTracks(gpx(track(point(0), point(1).replace(' lon="-84.31"', "")))), /in range/);
    assert.throws(() => gpxTracks(gpx(track(point(0), point(1).replace("<time>", "<ele>high</ele><time>")))), /invalid elevation/);
    assert.throws(() => gpxTracks(gpx("")), /1–999 tracks/);
    assert.throws(() => gpxTracks(`<kml xmlns="http://www.opengis.net/kml/2.2"></kml>`), /GPX 1.0 or 1.1/);
    assert.throws(() => gpxTracks(gpx(track(point(0), point(1)), `<gpx version="1.1" xmlns="http://example.test/other">`)), /GPX 1.0 or 1.1/);
});
test("sample and track bounds are enforced", () => {
    const many = Array.from({ length: maxSamples + 1 }, (_, number) => `<trkpt lat="1" lon="1"><time>${new Date(Date.UTC(2026, 0, 1) + number * 1000).toISOString()}</time></trkpt>`);
    assert.throws(() => gpxTracks(gpx(track(...many))), /more than 10,000 track points/);
    assert.equal(gpxTracks(gpx(track(...many.slice(0, maxSamples))))[0].points.length, maxSamples);
    assert.throws(() => gpxTracks(gpx(Array.from({ length: maxTracks + 1 }, () => track(point(0), point(1))).join(""))), /1–999 tracks/);
});
test("malformed XML is rejected", () => {
    for (const [text, message] of [
        ["", /incomplete/],
        ["<gpx>", /incomplete/],
        ["<gpx></trk>", /does not close/],
        ["<gpx><trk></gpx>", /does not close/],
        ["<gpx a='1' a='2'></gpx>", /repeated/],
        ["<gpx>&unknown;</gpx>", /unknown entity/],
        ["<gpx>fish & chips</gpx>", /unknown entity/],
        ["<gpx></gpx><gpx></gpx>", /more than one root/],
        ["text<gpx></gpx>", /outside the root/],
        ["<gpx <trk></gpx>", /not closed/],
        ['<!DOCTYPE gpx [<!ENTITY x SYSTEM "file:///etc/passwd">]><gpx>&x;</gpx>', /document type/],
        [`${"<a>".repeat(65)}${"</a>".repeat(65)}`, /nested too deeply/],
    ]) assert.throws(() => parseXml(text), message, text.slice(0, 40));
    assert.deepEqual(parseXml("<?xml version='1.0'?><!-- c --><a x=\"&lt;1&#x26;&#38;\"><![CDATA[<b>]]>&amp;</a>"), { name: "a", attributes: { x: "<1&&" }, children: [], text: "<b>&" });
});
