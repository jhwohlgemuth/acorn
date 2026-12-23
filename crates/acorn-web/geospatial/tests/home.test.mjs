import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { Cartographic, Math as CesiumMath, Matrix4, SceneMode } from "cesium";
import { configureHome, configureNavigation, focusLocation, ornlHome, resetView, zoomFactor } from "../src/home.ts";

test("initial view centers on ORNL and Home restores Columbus View with free navigation", async () => {
    const shard = JSON.parse(await readFile(new URL("../../assets/geospatial/ror-shards/01q.json", import.meta.url)));
    const location = shard["https://ror.org/01qz5mb56"].locations[0];
    assert.equal(ornlHome.latitude, location.latitude);
    assert.equal(ornlHome.longitude, location.longitude);
    const views = [];
    let home;
    let transform;
    const scene = { mode: SceneMode.COLUMBUS_VIEW, morphToColumbusView: (duration) => { assert.equal(duration, 0); scene.mode = SceneMode.COLUMBUS_VIEW; } };
    const viewer = { scene, camera: { lookAt: (target, offset) => views.push({target, offset}), lookAtTransform: (value) => { transform = value; }, flyToBoundingSphere: (sphere, options) => views.push({target: sphere.center, ...options}) }, homeButton: { viewModel: { command: { beforeExecute: { addEventListener: (callback) => { home = callback; } } } } } };
    configureHome(viewer);
    const initial = Cartographic.fromCartesian(views[0].target);
    assert.ok(Math.abs(CesiumMath.toDegrees(initial.latitude) - location.latitude) < 1e-8);
    assert.ok(Math.abs(CesiumMath.toDegrees(initial.longitude) - location.longitude) < 1e-8);
    assert.ok(Math.abs(initial.height) < 1e-6, "Camera targets the surface, not a point above it");
    assert.equal(views[0].offset.pitch, -Math.PI / 4);
    assert.equal(views[0].offset.heading, 0);
    assert.equal(views[0].offset.range, 8000000);
    assert.deepEqual(transform, Matrix4.IDENTITY, "Unlock the camera frame for normal globe navigation");
    assert.equal(viewer.homeButton.viewModel.tooltip, "Center on ORNL");
    try {
        for (const reduced of [false, true]) {
            globalThis.window = { matchMedia: () => ({ matches: reduced }) };
            scene.mode = reduced ? SceneMode.SCENE2D : SceneMode.SCENE3D;
            const event = { cancel: false };
            home(event);
            assert.equal(event.cancel, true);
            assert.equal(scene.mode, SceneMode.COLUMBUS_VIEW);
            assert.deepEqual(views.at(-1).target, views[0].target);
            assert.deepEqual(views.at(-1).offset, views[0].offset);
            assert.equal(views.at(-1).duration, reduced ? 0 : 1);
        }
    } finally { delete globalThis.window; }
});
test("selected ROR focuses its location with reduced motion support", () => {
    const flights = [];
    const viewer = { camera: { flyTo: (view) => flights.push(view) } };
    const location = { latitude: 35.6762, longitude: 139.6503 };
    try {
        for (const reduced of [false, true]) {
            globalThis.window = { matchMedia: () => ({ matches: reduced }) };
            focusLocation(viewer, location);
            const flight = flights.at(-1);
            const destination = Cartographic.fromCartesian(flight.destination);
            assert.ok(Math.abs(CesiumMath.toDegrees(destination.latitude) - location.latitude) < 1e-8);
            assert.ok(Math.abs(CesiumMath.toDegrees(destination.longitude) - location.longitude) < 1e-8);
            assert.ok(Math.abs(destination.height - 500000) < 1e-6);
            let duration = 1.2;
            if (reduced) duration = 0;
            assert.equal(flight.duration, duration);
        }
    } finally { delete globalThis.window; }
});
test("navigation slows zoom and orders the toolbar with Home right-most and full screen to its left", () => {
    const element = { attributes: {}, setAttribute(name, value) { this.attributes[name] = value; }, addEventListener(type, listener) { this[type] = listener; } };
    const slot = {};
    const home = {};
    const picker = {};
    // Cesium's own order; append moves a child that is already in the toolbar.
    const toolbar = {
        children: [home, picker],
        prepend(child) { this.children = [child, ...this.children]; },
        append(child) { this.children = [...this.children.filter((item) => item !== child), child]; },
    };
    const viewer = { scene: { screenSpaceCameraController: { zoomFactor: 5 } }, container: { querySelector: (selector) => ({ ".cesium-home-button": home, ".cesium-viewer-toolbar": toolbar })[selector] ?? null } };
    try {
        globalThis.document = { createElement: (tag) => ({ button: element, span: slot })[tag] };
        configureNavigation(viewer);
    } finally { delete globalThis.document; }
    assert.ok(zoomFactor < 5, "zoom is slower than Cesium's default");
    assert.equal(viewer.scene.screenSpaceCameraController.zoomFactor, zoomFactor);
    assert.deepEqual(toolbar.children.map((child) => [element, picker, slot, home].indexOf(child)), [0, 1, 2, 3], "Reset view, scene picker, full screen, Home");
    assert.equal(slot.className, "acorn-fullscreen-slot");
    assert.equal(element.type, "button");
    assert.equal(element.title, "Reset view");
    assert.equal(element.attributes["aria-label"], "Reset view");
    assert.equal(typeof element.click, "function");
});
test("Reset view flies back to the camera the globe loaded with, after leaving 2D or 3D", () => {
    const flights = [];
    const listeners = new Set();
    const scene = {
        mode: SceneMode.COLUMBUS_VIEW,
        morphComplete: { addEventListener: (listener) => { listeners.add(listener); return () => listeners.delete(listener); } },
        morphToColumbusView: (duration) => { assert.equal(duration, 0); scene.mode = SceneMode.COLUMBUS_VIEW; },
    };
    const camera = { positionCartographic: Cartographic.fromDegrees(-84.3, 35.9, 8000000), heading: 0.1, pitch: -0.7, roll: 0, lookAt: () => {}, lookAtTransform: () => {}, flyTo: (options) => flights.push(options) };
    const viewer = { scene, camera, homeButton: { viewModel: { command: { beforeExecute: { addEventListener: () => {} } } } } };
    const loaded = Cartographic.toCartesian(camera.positionCartographic);
    configureHome(viewer);
    Object.assign(camera, { positionCartographic: Cartographic.fromDegrees(140, -25, 900000), heading: 2, pitch: -1.5, roll: 0.2 });
    try {
        for (const [mode, reduced] of [[SceneMode.SCENE2D, false], [SceneMode.SCENE3D, true], [SceneMode.COLUMBUS_VIEW, false]]) {
            globalThis.window = { matchMedia: () => ({ matches: reduced }) };
            scene.mode = mode;
            const before = flights.length;
            resetView(viewer);
            assert.equal(scene.mode, SceneMode.COLUMBUS_VIEW);
            assert.equal(flights.length, mode === SceneMode.COLUMBUS_VIEW ? before + 1 : before, "A morphing scene flies only once Columbus View is ready");
            [...listeners].forEach((listener) => listener());
            assert.equal(listeners.size, 0, "Each reset stops listening once it has flown");
            assert.equal(flights.length, before + 1);
            assert.deepEqual(flights.at(-1).destination, loaded);
            assert.deepEqual(flights.at(-1).orientation, { heading: 0.1, pitch: -0.7, roll: 0 });
            assert.equal(flights.at(-1).duration, reduced ? 0 : 1);
        }
    } finally { delete globalThis.window; }
});
