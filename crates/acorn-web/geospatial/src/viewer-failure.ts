/** Shown when the globe cannot start; matches the error boundary's wording. */
export const viewerUnavailable = "The map is unavailable. All organization locations remain in the table.";

/**
 * Whether an unhandled rejection is the Cesium viewer failing to construct.
 *
 * Resium creates the viewer inside an async effect, so a constructor error (for example a browser without
 * `OffscreenCanvas`) surfaces only as an unhandled rejection, never reaching the React error boundary. A rejection
 * counts when it is an error raised from this map bundle, or from Cesium or Resium sources during development.
 */
export function viewerConstructionFailed(reason: unknown, moduleUrl: string): boolean {
    const stack = reason instanceof Error ? reason.stack ?? "" : "";
    const file = moduleUrl.split(/[?#]/)[0];
    return stack.includes(file) || /\/node_modules\/(?:\.vite\/deps\/)?(?:@cesium|cesium|resium)[/_.]/.test(stack);
}
