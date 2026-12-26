import { Cartesian3, Math as CesiumMath, SceneMode, type Viewer } from "cesium";

/** Browser storage key of the globe's view. `assets/scripts/clear-appearance.js` removes it with the other saved settings. */
export const viewKey = "acorn.geospatial.v1";
const modes = { "2d": SceneMode.SCENE2D, "3d": SceneMode.SCENE3D, columbus: SceneMode.COLUMBUS_VIEW } as const;
/** Where the camera is and how it is turned, in degrees and metres. In 2D the height is the width of the map in view. */
export type SavedView = { mode: keyof typeof modes; longitude: number; latitude: number; height: number; heading: number; pitch: number; roll: number };
type Saved = { layer?: string; view?: SavedView };
/** Farthest height that is restored, far enough to see the whole map in every mode. */
const highest = 1e9;
const within = (value: unknown, low: number, high: number) => typeof value === "number" && value >= low && value <= high;
/** Whether stored data is a view that Cesium can show; anything else is ignored, because it can come from other versions. */
function isView(value: unknown): value is SavedView {
    const view = (value ?? {}) as Partial<SavedView>;
    const turned = [view.heading, view.pitch, view.roll].every((angle) => within(angle, -360, 360));
    return typeof view.mode === "string" && Object.hasOwn(modes, view.mode) && within(view.longitude, -180, 180) && within(view.latitude, -90, 90) && within(view.height, 1, highest) && turned;
}
/** What was saved, without the parts that are not usable. */
export function savedGlobe(): Saved {
    try {
        const { layer, view } = JSON.parse(window.localStorage.getItem(viewKey) ?? "{}") ?? {};
        return { ...(typeof layer === "string" ? { layer } : {}), ...(isView(view) ? { view } : {}) };
    } catch {
        return {};
    }
}
/** Save the basemap or the view beside the other. The globe works the same where storage is full or turned off. */
export function saveGlobe(change: Saved) {
    try { window.localStorage.setItem(viewKey, JSON.stringify({ ...savedGlobe(), ...change })); } catch {}
}
/** The current view, or nothing while the scene changes between modes. Rounded to about a tenth of a metre, because rounding
 * inside Cesium keeps moving a camera that is at rest by less than that. */
export function currentView({ camera, scene }: Viewer): SavedView | undefined {
    const mode = (Object.keys(modes) as (keyof typeof modes)[]).find((name) => modes[name] === scene.mode);
    const { height, latitude, longitude } = camera.positionCartographic;
    const degrees = (angle: number) => Number(CesiumMath.toDegrees(angle).toFixed(6));
    // A full turn is no turn.
    const turn = (angle: number) => degrees(angle) % 360;
    const view = { mode, longitude: degrees(longitude), latitude: degrees(latitude), height: Number(height.toFixed(1)), heading: turn(camera.heading), pitch: degrees(camera.pitch), roll: turn(camera.roll) };
    return isView(view) ? view : undefined;
}
/** Open the globe where it was left. Home and Reset view still go to the view that a new globe starts with. */
export function restoreView(viewer: Viewer) {
    const { view } = savedGlobe();
    if (!view) return;
    const { camera, scene } = viewer;
    const [heading, pitch, roll] = [view.heading, view.pitch, view.roll].map(CesiumMath.toRadians);
    const show = () => {
        camera.setView({ destination: Cartesian3.fromDegrees(view.longitude, view.latitude, view.height), orientation: { heading, pitch, roll } });
        scene.requestRender();
    };
    // A view that is set while the scene changes to another mode is lost.
    if (scene.mode === modes[view.mode]) show();
    else {
        const stop = scene.morphComplete.addEventListener(() => { stop(); show(); });
        if (view.mode === "2d") scene.morphTo2D(0);
        else if (view.mode === "3d") scene.morphTo3D(0);
        else scene.morphToColumbusView(0);
    }
}
/** How often the view is compared with the saved one, in milliseconds. */
export const saveInterval = 1000;
/** Save the view while it changes, and when the page is left. `camera.moveEnd` cannot tell when to save: the rounding noted on
 * `currentView` keeps it from firing after most moves. Returns what stops it, which saves once more. */
export function rememberView(viewer: Viewer) {
    let last = "";
    const save = () => {
        const view = viewer.isDestroyed() ? undefined : currentView(viewer);
        const text = JSON.stringify(view);
        if (view && text !== last) { last = text; saveGlobe({ view }); }
    };
    const timer = setInterval(save, saveInterval);
    window.addEventListener("pagehide", save);
    return () => {
        save();
        clearInterval(timer);
        window.removeEventListener("pagehide", save);
    };
}
