import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { Cartesian3, Ellipsoid, Matrix3 } from "cesium";
import { ornlLandmark, ornlLandmarkOrientation, ornlLandmarkPosition, showsLandmark } from "../src/home.ts";

test("ORNL pin points outward along the globe's surface normal", () => {
    const rotation = Matrix3.fromQuaternion(ornlLandmarkOrientation);
    const pinAxis = Matrix3.multiplyByVector(rotation, Cartesian3.UNIT_Z, new Cartesian3());
    const surfaceNormal = Ellipsoid.WGS84.geodeticSurfaceNormal(ornlLandmarkPosition, new Cartesian3());
    assert.ok(Cartesian3.equalsEpsilon(pinAxis, surfaceNormal, 1e-12), "Pin must stand perpendicular to the local tangent plane");
    const surface = Ellipsoid.WGS84.scaleToGeodeticSurface(ornlLandmarkPosition, new Cartesian3());
    assert.ok(Cartesian3.distance(ornlLandmarkPosition, surface) < 1e-6, "Pin tip stays anchored to the surface");
});

test("ORNL landmark uses the published campus visitor center and a self-contained GLB", async () => {
    assert.ok(Math.abs(ornlLandmark.latitude - 35.9313055556) < 1e-9);
    assert.ok(Math.abs(ornlLandmark.longitude + 84.3104166667) < 1e-9);
    const bytes = await readFile(new URL("../../assets/models/research/ornl-marker.glb", import.meta.url));
    assert.equal(bytes.toString("ascii", 0, 4), "glTF");
    assert.equal(bytes.readUInt32LE(4), 2);
    assert.equal(bytes.length, bytes.readUInt32LE(8));
    const gltf = JSON.parse(bytes.toString("utf8", 20, 20 + bytes.readUInt32LE(12)));
    assert.ok(gltf.meshes.length > 0);
    assert.ok((gltf.buffers ?? []).every(buffer => !buffer.uri));
    assert.ok((gltf.images ?? []).every(image => !image.uri));
});

test("ORNL landmark leaves the globe once the user adds a project, location, campaign site or overlay", () => {
    const empty = { markers: [], projects: [], sites: [] };
    assert.equal(showsLandmark(empty, false), true);
    assert.equal(showsLandmark({ markers: [] }, false), true);
    assert.equal(showsLandmark(empty, true), false);
    for (const added of ["markers", "projects", "sites"]) assert.equal(showsLandmark({ ...empty, [added]: [{}] }, false), false, added);
});
