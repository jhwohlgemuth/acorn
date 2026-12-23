import { BoundingSphere, type Cartesian3, HeadingPitchRange, JulianDate, Math as CesiumMath, type DataSource, type Entity, type Property, Rectangle, type TimeInterval, type Viewer } from "cesium";

// Smallest radius framed, so a single point or a parked aircraft is not viewed from inside its model.
const minimumRadius = 200;
// Above this radius a sphere's centre lies deep underground, so the camera frames a rectangle on the surface instead.
const maximumRadius = 1000000;
// Position samples shared by all entities of an overlay, and the range each entity gets.
const sampleBudget = 4000;
const samplesPerEntity = [8, 64] as const;

/** Positions along an entity's path over its availability, or over the overlay's clock when it states none. */
function pathPoints(entity: Entity, clock: DataSource["clock"], samples: number): Cartesian3[] {
    const position = entity.position;
    if (!position) return [];
    const availability = entity.availability;
    const spans: Pick<TimeInterval, "start" | "stop">[] = availability?.length
        ? Array.from({ length: availability.length }, (_, index) => availability.get(index)!)
        : clock ? [{ start: clock.startTime, stop: clock.stopTime }] : [];
    const times = spans.flatMap(({ start, stop }) => {
        const seconds = JulianDate.secondsDifference(stop, start);
        const steps = position.isConstant ? 0 : samples;
        return Array.from({ length: steps + 1 }, (_, step) => JulianDate.addSeconds(start, steps ? seconds * step / steps : 0, new JulianDate()));
    });
    return (times.length ? times : [JulianDate.now()]).map((time) => position.getValue(time)).filter((point) => point !== undefined);
}
/** Corner and line positions of an entity's drawn shapes. */
function shapePoints(entity: Entity, time: JulianDate): Cartesian3[] {
    const value = (property?: Property) => property?.getValue(time);
    const rectangle = value(entity.rectangle?.coordinates);
    return [
        ...(value(entity.polygon?.hierarchy)?.positions ?? []),
        ...[entity.polyline, entity.corridor, entity.wall, entity.polylineVolume].flatMap((shape) => value(shape?.positions) ?? []),
        ...(rectangle ? Rectangle.subsample(rectangle) : []),
    ];
}
/** Every position an overlay covers: whole flight paths and shapes, not only what shows at the current moment. */
export function overlayPoints(source: DataSource): Cartesian3[] {
    const entities = source.entities.values;
    const [least, most] = samplesPerEntity;
    const samples = Math.max(least, Math.min(most, Math.floor(sampleBudget / Math.max(1, entities.length))));
    const time = source.clock?.startTime ?? JulianDate.now();
    return entities.flatMap((entity) => [...pathPoints(entity, source.clock, samples), ...shapePoints(entity, time)]);
}
/** Fly to a loaded overlay so all of it is in view. An overlay without positions leaves the camera alone. */
export function flyToOverlay(viewer: Viewer, source: DataSource) {
    const points = overlayPoints(source);
    const sphere = BoundingSphere.fromPoints(points);
    const duration = window.matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 1.5;
    if (points.length && sphere.radius > maximumRadius) viewer.camera.flyTo({ destination: Rectangle.fromCartesianArray(points), duration });
    else if (points.length) {
        sphere.radius = Math.max(minimumRadius, sphere.radius);
        viewer.camera.flyToBoundingSphere(sphere, { offset: new HeadingPitchRange(0, CesiumMath.toRadians(-45), 0), duration });
    }
}
