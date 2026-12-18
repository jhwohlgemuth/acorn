import { BoundingSphere, Cartesian2, Cartesian3, HeadingPitchRange, HeadingPitchRoll, Math as CesiumMath, Matrix4, SceneMode, Transforms, type Viewer } from "cesium";

// ORNL's location in the bundled ROR 2.15 index (https://ror.org/01qz5mb56).
export const ornlHome = { latitude: 36.01036, longitude: -84.26964, height: 8000000 };
// ORNL Visitor Center: https://www.ornl.gov/maps-and-directions/ (35°55′52.7″N, 84°18′37.5″W).
export const ornlLandmark = { latitude: 35 + 55 / 60 + 52.7 / 3600, longitude: -(84 + 18 / 60 + 37.5 / 3600) };
export const ornlLandmarkPosition = Cartesian3.fromDegrees(ornlLandmark.longitude, ornlLandmark.latitude);
// Cesium converts the GLB's +Y pin axis to +Z; zero pitch and roll keep it along local up.
export const ornlLandmarkOrientation = Transforms.headingPitchRollQuaternion(ornlLandmarkPosition, new HeadingPitchRoll(Math.PI / 2, 0, 0));
export function configureHome(viewer: Viewer) {
    const target = Cartesian3.fromDegrees(ornlHome.longitude, ornlHome.latitude);
    const offset = new HeadingPitchRange(0, -Math.PI / 4, ornlHome.height);
    viewer.camera.lookAt(target, offset);
    // Keep the initial perspective without locking navigation to ORNL's local frame.
    viewer.camera.lookAtTransform(Matrix4.IDENTITY);
    viewer.homeButton.viewModel.tooltip = "Center on ORNL";
    viewer.homeButton.viewModel.command.beforeExecute.addEventListener((event) => {
        event.cancel = true;
        if (viewer.scene.mode !== SceneMode.COLUMBUS_VIEW) viewer.scene.morphToColumbusView(0);
        viewer.camera.flyToBoundingSphere(new BoundingSphere(target, 0), { offset, duration: window.matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 1 });
    });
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
