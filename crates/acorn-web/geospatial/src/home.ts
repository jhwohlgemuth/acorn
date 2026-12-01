import { BoundingSphere, Cartesian3, HeadingPitchRange, HeadingPitchRoll, Matrix4, SceneMode, Transforms, type Viewer } from "cesium";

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
