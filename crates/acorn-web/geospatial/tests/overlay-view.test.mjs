import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { BoundingSphere, Cartographic, CzmlDataSource, Math as CesiumMath } from "cesium";
import { flyToOverlay, overlayPoints } from "../src/overlay-view.ts";

// Cesium's CZML reader compares values against the browser's Image class.
globalThis.Image ??= class {};
const fixture = (name) => JSON.parse(readFileSync(new URL(`../../../../tests/fixtures/schema/czml/acorn/${name}`, import.meta.url), "utf8"));
const document = { id: "document", version: "1.0" };
const point = (id, longitude, latitude) => ({ id, position: { cartographicDegrees: [longitude, latitude, 0] }, point: {} });
const degrees = (position) => { const place = Cartographic.fromCartesian(position); return [CesiumMath.toDegrees(place.longitude), CesiumMath.toDegrees(place.latitude)]; };
/** Load packets and record where the camera is sent. */
async function fly(packets, reduced = false) {
    const flights = [];
    const camera = { flyTo: (options) => flights.push(["rectangle", options.destination, options]), flyToBoundingSphere: (sphere, options) => flights.push(["sphere", sphere, options]) };
    const source = await CzmlDataSource.load(packets);
    try {
        globalThis.window = { matchMedia: () => ({ matches: reduced }) };
        flyToOverlay({ camera }, source);
    } finally { delete globalThis.window; }
    return flights;
}
test("a flight is framed by its whole path, not the aircraft's first position", async () => {
    const [[kind, sphere, options]] = await fly(fixture("drone-flight.czml"));
    const [longitude, latitude] = degrees(sphere.center);
    assert.equal(kind, "sphere");
    assert.ok(Math.abs(longitude + 77.5811) < 1e-3 && Math.abs(latitude + 0.1037) < 1e-3, `centred on the loop: ${longitude}, ${latitude}`);
    assert.ok(sphere.radius > 450 && sphere.radius < 600, `covers the 960 m loop: ${sphere.radius}`);
    assert.ok(options.duration > 0);
    assert.equal((await fly(fixture("drone-flight.czml"), true))[0][2].duration, 0, "reduced motion jumps");
});
test("a mission covers its shapes and every aircraft, including later flights", async () => {
    const source = await CzmlDataSource.load(fixture("mission.czml"));
    const extent = overlayPoints(source).map(degrees);
    const [[, sphere]] = await fly(fixture("mission.czml"));
    assert.ok(extent.some(([longitude]) => longitude > -77.5733) && extent.some(([longitude]) => longitude < -77.5893), "reaches both ends of the fixed-wing circuit");
    assert.ok(overlayPoints(source).every((position) => BoundingSphere.distanceSquaredTo(sphere, position) < 1), "everything is in the frame");
    const shapes = await CzmlDataSource.load(fixture("mission.czml").filter((packet) => ["document", "survey-area"].includes(packet.id)));
    assert.equal(overlayPoints(shapes).length, 4, "a polygon counts without a position");
});
test("overlays without positions stay put, single points keep a distance and global ones use a rectangle", async () => {
    assert.deepEqual(await fly([document, { id: "note", name: "No place" }]), []);
    const [[, near]] = await fly([document, point("a", 10, 20)]);
    assert.equal(near.radius, 200);
    const [[kind, rectangle]] = await fly([document, point("a", 170, -40), point("b", -170, 40)]);
    assert.equal(kind, "rectangle");
    assert.ok(Math.abs(rectangle.width - CesiumMath.toRadians(20)) < 1e-6, "the short way across the antimeridian");
});
