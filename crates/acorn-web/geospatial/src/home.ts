import { BoundingSphere, Cartesian2, Cartesian3, Cartographic, HeadingPitchRange, HeadingPitchRoll, Math as CesiumMath, Matrix4, SceneMode, Transforms, type Viewer } from "cesium";
import type { State } from "./bridge.ts";

// ORNL's location in the bundled ROR 2.15 index (https://ror.org/01qz5mb56).
export const ornlHome = { latitude: 36.01036, longitude: -84.26964, height: 8000000 };
// ORNL Visitor Center: https://www.ornl.gov/maps-and-directions/ (35°55′52.7″N, 84°18′37.5″W).
export const ornlLandmark = { latitude: 35 + 55 / 60 + 52.7 / 3600, longitude: -(84 + 18 / 60 + 37.5 / 3600) };
export const ornlLandmarkPosition = Cartesian3.fromDegrees(ornlLandmark.longitude, ornlLandmark.latitude);
// Cesium converts the GLB's +Y pin axis to +Z; zero pitch and roll keep it along local up.
export const ornlLandmarkOrientation = Transforms.headingPitchRollQuaternion(ornlLandmarkPosition, new HeadingPitchRoll(Math.PI / 2, 0, 0));
/** Whether the globe shows the ORNL landmark: only while it holds nothing of the user's, so the pin is never mistaken for one of their locations. */
export const showsLandmark = ({ markers, projects = [], sites = [] }: Pick<State, "markers" | "projects" | "sites">, overlay: boolean) =>
    !overlay && ![markers, projects, sites].some((added) => added.length > 0);
/** Camera position and orientation that a new globe starts with, before a saved view is restored; Reset view returns to it. */
const loadedViews = new WeakMap<Viewer, { position: Cartographic; heading: number; pitch: number; roll: number }>();
export function configureHome(viewer: Viewer) {
    const target = Cartesian3.fromDegrees(ornlHome.longitude, ornlHome.latitude);
    const offset = new HeadingPitchRange(0, -Math.PI / 4, ornlHome.height);
    viewer.camera.lookAt(target, offset);
    // Keep the initial perspective without locking navigation to ORNL's local frame.
    viewer.camera.lookAtTransform(Matrix4.IDENTITY);
    const { camera } = viewer;
    loadedViews.set(viewer, { position: Cartographic.clone(camera.positionCartographic), heading: camera.heading, pitch: camera.pitch, roll: camera.roll });
    viewer.homeButton.viewModel.tooltip = "Center on ORNL";
    viewer.homeButton.viewModel.command.beforeExecute.addEventListener((event) => {
        event.cancel = true;
        if (viewer.scene.mode !== SceneMode.COLUMBUS_VIEW) viewer.scene.morphToColumbusView(0);
        viewer.camera.flyToBoundingSphere(new BoundingSphere(target, 0), { offset, duration: window.matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 1 });
    });
}
/** Wheel and pinch zoom step, slower than Cesium's default of 5. */
export const zoomFactor = 2;
/** Return the camera to exactly where and how a new globe starts, in Columbus View, whatever the current scene mode,
 * position, tilt, heading or zoom. */
export function resetView(viewer: Viewer) {
    const { camera, scene } = viewer;
    const loaded = loadedViews.get(viewer);
    const fly = () => loaded && camera.flyTo({
        destination: Cartographic.toCartesian(loaded.position),
        orientation: { heading: loaded.heading, pitch: loaded.pitch, roll: loaded.roll },
        duration: window.matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 1,
    });
    // A flight started mid-morph runs in the old mode and loses its tilt, so wait for Columbus View first.
    if (scene.mode === SceneMode.COLUMBUS_VIEW) fly();
    else {
        const stop = scene.morphComplete.addEventListener(() => { stop(); fly(); });
        scene.morphToColumbusView(0);
    }
}
/** Slow the zoom and order Cesium's toolbar as Reset view, scene picker, full screen and Home, with Home right-most.
 * The full screen slot stays empty here; the map component renders its button there. */
export function configureNavigation(viewer: Viewer) {
    viewer.scene.screenSpaceCameraController.zoomFactor = zoomFactor;
    const button = document.createElement("button");
    button.type = "button";
    button.className = "cesium-button cesium-toolbar-button acorn-reset-view-button";
    button.title = "Reset view";
    button.setAttribute("aria-label", "Reset view");
    button.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 12a9 9 0 1 0 2.64-6.36L3 8"/><path d="M3 3v5h5"/></svg>';
    button.addEventListener("click", () => resetView(viewer));
    const slot = document.createElement("span");
    slot.className = "acorn-fullscreen-slot";
    const toolbar = viewer.container.querySelector(".cesium-viewer-toolbar");
    const home = viewer.container.querySelector(".cesium-home-button");
    toolbar?.prepend(button);
    toolbar?.append(slot);
    if (home) toolbar?.append(home);
}
export function focusLocation(viewer: Viewer, location: { latitude: number; longitude: number }) {
    let duration = 1.2;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) duration = 0;
    viewer.camera.flyTo({
        destination: Cartesian3.fromDegrees(location.longitude, location.latitude, 500000),
        duration,
    });
}
// Tilt step and limit used when steepening the view until its top edge is back on the map.
const tiltStep = CesiumMath.toRadians(2.5);
const steepestTilt = -CesiumMath.toRadians(85);
/** Steepen the tilt about the view's centre after the map changes shape, such as entering fullscreen on a tall or portrait
 * screen, until the top edge of the frame shows map again instead of the black space beyond the Columbus-view plane.
 * Views that already show map at the top, and 2D, are left alone. */
export function fitTilt(viewer: Viewer) {
    const { camera, scene } = viewer;
    const canvas = scene.canvas;
    const pick = (y: number) => {
        const ray = camera.getPickRay(new Cartesian2(canvas.clientWidth / 2, y));
        return ray ? scene.globe.pick(ray, scene) : undefined;
    };
    const centre = scene.mode === SceneMode.SCENE2D ? undefined : pick(canvas.clientHeight / 2);
    const range = centre ? Cartesian3.distance(camera.positionWC, centre) : 0;
    let pitch = camera.pitch;
    viewer.render();
    while (centre && !pick(2) && pitch > steepestTilt) {
        pitch = Math.max(steepestTilt, pitch - tiltStep);
        camera.lookAt(centre, new HeadingPitchRange(camera.heading, pitch, range));
        camera.lookAtTransform(Matrix4.IDENTITY);
        viewer.render();
    }
    scene.requestRender();
}
