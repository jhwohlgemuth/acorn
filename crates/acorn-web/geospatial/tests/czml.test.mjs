import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { localPackets, modelPixelSize, readPackets } from "../src/czml-packets.ts";

const document = { id: "document", version: "1.0" };
const flight = readFileSync(new URL("../../../../tests/fixtures/schema/czml/acorn/drone-flight.czml", import.meta.url), "utf8");
const staged = (id, pedestal = true) => ({ model: { id, label: id, path: `drones/${id.split("/")[1]}.glb`, sha256: "a".repeat(64), bytes: 1, pedestal, license: "MIT", provenance: "Fixture" }, url: `https://example.test/acorn/cesium/Assets/Models/drones/${id.split("/")[1]}.glb` });
const resolved = (...ids) => new Map(ids.map((id) => [`acorn:${id}`, staged(id)]));
const check = (packets, models = new Map()) => localPackets(readPackets(JSON.stringify(packets)).packets, models);

test("the drone fixture references one catalog model, rewritten to the staged GLB with the pedestal hidden", () => {
    const { packets, references } = readPackets(flight);
    assert.deepEqual(references, ["acorn:drone/quantum-trinity-f90-plus"]);
    const [, drone] = localPackets(packets, resolved("drone/quantum-trinity-f90-plus"));
    assert.deepEqual(drone.model, {
        minimumPixelSize: modelPixelSize,
        scale: 20,
        gltf: "https://example.test/acorn/cesium/Assets/Models/drones/quantum-trinity-f90-plus.glb",
        nodeTransformations: { pedestal: { scale: { cartesian: [0, 0, 0] } } },
    });
    assert.equal(drone.path.width, 3, "other properties are kept");
    assert.equal(JSON.parse(flight)[1].model.gltf, "acorn:drone/quantum-trinity-f90-plus", "the source text is not changed");
});
test("a model without a pedestal keeps its nodes, and an explicit pixel size wins", () => {
    const models = new Map([["acorn:drone/landing-pad", staged("drone/landing-pad", false)]]);
    const [, pad] = check([document, { id: "pad", model: { gltf: { uri: "acorn:drone/landing-pad" }, minimumPixelSize: 24 } }], models);
    assert.deepEqual(pad.model, { minimumPixelSize: 24, gltf: staged("drone/landing-pad").url });
});
test("references are collected once per model across packets", () => {
    const { references } = readPackets(JSON.stringify([document, { id: "a", model: { gltf: "acorn:drone/a" } }, { id: "b", model: { gltf: "acorn:drone/a" } }, { id: "c", model: { gltf: "acorn:drone/b" } }]));
    assert.deepEqual(references, ["acorn:drone/a", "acorn:drone/b"]);
});
test("unknown, malformed and non-catalog model references are rejected", () => {
    assert.throws(() => check([document, { id: "d", model: { gltf: "acorn:drone/not-staged" } }]), /acorn:drone\/not-staged is not a staged catalog model/);
    assert.throws(() => readPackets(JSON.stringify([document, { id: "d", model: { gltf: "acorn:Drone/X" } }])), /not a valid acorn: model reference/);
    assert.throws(() => readPackets(JSON.stringify([document, { id: "d", model: { gltf: "acorn:drone/../x" } }])), /not a valid acorn: model reference/);
    for (const gltf of ["https://example.test/x.glb", "drones/x.glb", "data:model/gltf-binary;base64,AA==", { reference: "other#model" }]) {
        assert.throws(() => check([document, { id: "d", model: { gltf } }]), /external resources|URI values/, JSON.stringify(gltf));
    }
});
test("a catalog model cannot carry other resources or unsupported properties, and other resources stay rejected", () => {
    const models = resolved("drone/a");
    assert.throws(() => check([document, { id: "d", model: { gltf: "acorn:drone/a", nodeTransformations: {} } }], models), /model property nodeTransformations is not supported/);
    assert.throws(() => check([document, { id: "d", model: { gltf: "acorn:drone/a", articulations: {} } }], models), /model property articulations/);
    assert.throws(() => check([document, { id: "d", model: { gltf: "acorn:drone/a", color: { uri: "x" } } }], models), /external resources/);
    assert.throws(() => check([document, { id: "d", model: { gltf: "acorn:drone/a", silhouetteColor: "https://example.test" } }], models), /URI values/);
    assert.throws(() => check([document, { id: "d", model: { gltf: "acorn:drone/a" }, billboard: { image: "data:image/png;base64,AA==" } }], models), /external resources/);
    assert.throws(() => check([document, { id: "d", description: "acorn:drone/a" }], models), /URI values/, "an acorn: string elsewhere is still a URI");
    assert.throws(() => check([document, { id: "d", properties: { model: { gltf: "acorn:drone/a" } } }], models), /external resources|URI values/, "only a packet's own model is a catalog model");
});
test("packet names are display text, while URI values elsewhere stay rejected", () => {
    const named = [{ ...document, name: "Log: day 1" }, { id: "track-1", name: "Survey: north ridge" }];
    assert.deepEqual(check(named), named);
    assert.throws(() => check([document, { id: "d", name: { uri: "https://example.test/x" } }]), /external resources/);
    assert.throws(() => check([document, { id: "d", properties: { name: "https://example.test/x" } }]), /URI values/);
});
test("the packet structure rules are unchanged", () => {
    assert.throws(() => readPackets("[]"), /1–1,000/);
    assert.throws(() => readPackets(JSON.stringify([document, { id: "document" }])), /unique/);
    assert.throws(() => readPackets(JSON.stringify([{ id: "document", version: "2.0" }])), /CZML 1.0/);
    const nested = Array.from({ length: 33 }).reduce((value) => ({ child: value }), 0);
    assert.throws(() => check([document, { id: "deep", properties: nested }]), /structure limit/);
    assert.deepEqual(check([document, { id: "p", position: { cartographicDegrees: [0, 0, 0] } }])[1], { id: "p", position: { cartographicDegrees: [0, 0, 0] } });
});
