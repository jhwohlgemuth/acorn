import assert from "node:assert/strict";
import test from "node:test";
import { Cartographic, Math as CesiumMath, SceneMode } from "cesium";
import { rememberView, restoreView, savedGlobe, saveGlobe, saveInterval, viewKey } from "../src/saved-view.ts";

const tokyo = { mode: "2d", longitude: 139.65, latitude: 35.68, height: 900000, heading: 20, pitch: -90, roll: 0 };
/** Browser storage and page events, for the length of one test. */
function browser(t, stored) {
    const items = new Map(stored === undefined ? [] : [[viewKey, stored]]);
    const listeners = new Map();
    globalThis.window = {
        addEventListener: (type, listener) => listeners.set(type, listener),
        localStorage: { getItem: (key) => items.get(key) ?? null, setItem: (key, value) => items.set(key, value) },
        removeEventListener: (type) => listeners.delete(type),
    };
    t.after(() => { delete globalThis.window; });
    return { items, listeners, read: () => JSON.parse(items.get(viewKey)) };
}
function event() {
    const listeners = new Set();
    return { addEventListener: (listener) => { listeners.add(listener); return () => listeners.delete(listener); }, listeners, raise: () => [...listeners].forEach((listener) => listener()) };
}
function globe(mode = SceneMode.COLUMBUS_VIEW) {
    const views = [];
    const morphed = [];
    const scene = { mode, morphComplete: event(), requestRender: () => {} };
    for (const [name, next] of [["morphTo2D", SceneMode.SCENE2D], ["morphTo3D", SceneMode.SCENE3D], ["morphToColumbusView", SceneMode.COLUMBUS_VIEW]]) scene[name] = (duration) => { morphed.push([name, duration]); scene.mode = next; };
    const camera = { heading: 0.5, pitch: -0.7, positionCartographic: Cartographic.fromDegrees(-84.3, 35.9, 8000000), roll: 0, setView: (view) => views.push(view) };
    return { morphed, viewer: { camera, isDestroyed: () => false, scene }, views };
}

test("a globe without a saved view keeps the one it starts with", (t) => {
    browser(t);
    const { morphed, viewer, views } = globe();
    restoreView(viewer);
    assert.deepEqual([morphed, views], [[], []]);
});
test("saved data that is not a view is ignored, and the rest is kept", (t) => {
    const broken = [{ mode: "4d" }, { mode: "toString" }, { latitude: 91 }, { longitude: null }, { height: 0 }, { height: 1e12 }, { heading: "north" }, { pitch: 900 }];
    for (const change of broken) {
        browser(t, JSON.stringify({ layer: "black-marble", view: { ...tokyo, ...change } }));
        assert.deepEqual(savedGlobe(), { layer: "black-marble" }, JSON.stringify(change));
    }
    for (const text of ["", "null", "[]", "{", "7"]) {
        browser(t, text);
        assert.deepEqual(savedGlobe(), {}, text);
    }
});
test("a saved view returns once the scene is in its mode", (t) => {
    browser(t, JSON.stringify({ view: tokyo }));
    const { morphed, viewer, views } = globe();
    restoreView(viewer);
    assert.deepEqual(morphed, [["morphTo2D", 0]]);
    assert.equal(views.length, 0, "a view set during the change would be lost");
    viewer.scene.morphComplete.raise();
    viewer.scene.morphComplete.raise();
    assert.equal(views.length, 1, "later changes of mode leave the camera alone");
    const place = Cartographic.fromCartesian(views[0].destination);
    assert.ok(Math.abs(CesiumMath.toDegrees(place.longitude) - tokyo.longitude) < 1e-9 && Math.abs(CesiumMath.toDegrees(place.latitude) - tokyo.latitude) < 1e-9);
    assert.ok(Math.abs(place.height - tokyo.height) < 1e-3);
    assert.equal(views[0].orientation.heading, CesiumMath.toRadians(20));
    const same = globe(SceneMode.SCENE2D);
    restoreView(same.viewer);
    assert.deepEqual([same.morphed, same.views.length], [[], 1], "the same mode needs no change");
});
test("the view is saved while it changes and when the page is left", (t) => {
    t.mock.timers.enable({ apis: ["setInterval"] });
    const { items, listeners, read } = browser(t);
    saveGlobe({ layer: "black-marble" });
    const { viewer } = globe();
    const stop = rememberView(viewer);
    let height = 8000000;
    for (const leave of [() => t.mock.timers.tick(saveInterval), () => listeners.get("pagehide")(), stop]) {
        height += 1000;
        viewer.camera.positionCartographic.height = height;
        leave();
        const { layer, view } = read();
        assert.equal(layer, "black-marble", "the basemap stays saved");
        assert.deepEqual([view.mode, view.longitude, view.height], ["columbus", -84.3, height]);
    }
    viewer.camera.positionCartographic.height = 1;
    t.mock.timers.tick(saveInterval * 3);
    assert.deepEqual([listeners.size, read().view.height], [0, height], "nothing is saved after it stops");
    items.clear();
    const between = globe(SceneMode.MORPHING);
    rememberView(between.viewer)();
    assert.equal(items.size, 0, "a scene between two modes has no view to save");
});
test("a camera at rest is not saved again for the rounding inside Cesium", (t) => {
    t.mock.timers.enable({ apis: ["setInterval"] });
    const { items } = browser(t);
    const { viewer } = globe();
    viewer.camera.heading = CesiumMath.TWO_PI;
    const stop = rememberView(viewer);
    t.mock.timers.tick(saveInterval);
    assert.equal(savedGlobe().view.heading, 0, "a full turn is no turn");
    items.clear();
    for (const drift of [1e-13, 2e-13, 3e-12]) {
        viewer.camera.heading = drift;
        t.mock.timers.tick(saveInterval);
    }
    assert.equal(items.size, 0);
    stop();
});
test("storage that is turned off does not stop the globe", (t) => {
    browser(t);
    window.localStorage = { getItem: () => { throw new Error("off"); }, setItem: () => { throw new Error("off"); } };
    assert.deepEqual(savedGlobe(), {});
    const { viewer, views } = globe();
    restoreView(viewer);
    rememberView(viewer)();
    assert.equal(views.length, 0);
});
