import { CzmlDataSource, JulianDate, type Clock, type DataSource, type Viewer } from "cesium";
import { useEffect, useRef, useState, type RefObject } from "react";
import type { CesiumComponentRef } from "resium";
import { localPackets, maxBytes, readPackets, type ResolvedModel } from "./czml-packets";
import { gpxTracks, tracksToCzml } from "./flightlog";
import { catalogModels, type RuntimeModel } from "./models";
import { flyToOverlay } from "./overlay-view";

/** A file to load, or a retained flight log re-converted for another drone. */
type Source = { name: string; size: number; text: () => Promise<string> };
/** The drone a new flight log flies when none was chosen. */
const defaultDrone = "drone/dji-matrice-350-rtk";
const isGpx = (name: string) => /\.gpx$/i.test(name);
type SavedClock = Pick<Clock, "clockRange" | "clockStep" | "currentTime" | "multiplier" | "shouldAnimate" | "startTime" | "stopTime">;
/** The shared model resolver; it fetches nothing until an overlay references a model. */
const models = () => catalogModels(String((globalThis as { CESIUM_BASE_URL?: string }).CESIUM_BASE_URL ?? new URL(/* @vite-ignore */ "./cesium/", import.meta.url).href));

/** Parse an overlay, resolve its catalog model references and return packets that name only local resources. */
async function parsePackets(text: string) {
    const { packets, references } = readPackets(text);
    const resolved = new Map<string, ResolvedModel>();
    for (const reference of references) {
        const found = await models().lookup(reference);
        if (!found.ok) throw new Error(found.reason === "unknown" ? `${reference} is not a staged catalog model.` : found.message);
        resolved.set(reference, { model: found.model, url: found.url });
    }
    return localPackets(packets, resolved);
}

/** The overlay control; `onOverlay` reports whether an overlay is shown on the globe. */
export function LocalCzml({ viewerRef, onOverlay }: { viewerRef: RefObject<CesiumComponentRef<Viewer> | null>; onOverlay: (shown: boolean) => void }) {
    const active = useRef<CzmlDataSource | null>(null);
    const generation = useRef(0);
    const panel = useRef<HTMLDetailsElement>(null);
    const picker = useRef<HTMLInputElement>(null);
    const originalClock = useRef<{ clock: SavedClock; tracked: DataSource } | null>(null);
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState("");
    const [name, setName] = useState("");
    const [names, setNames] = useState<string[]>([]);
    const [animated, setAnimated] = useState(false);
    const [playing, setPlaying] = useState(false);
    const [position, setPosition] = useState(0);
    // A loaded flight log: its GPX text, so another drone re-converts it, and the converted CZML offered for download.
    const [flight, setFlight] = useState<{ name: string; gpx: string; czml: string } | null>(null);
    const [drones, setDrones] = useState<RuntimeModel[]>([]);
    const [drone, setDrone] = useState(defaultDrone);
    const restore = () => {
        const viewer = viewerRef.current?.cesiumElement;
        if (viewer && !viewer.isDestroyed()) {
            if (active.current) viewer.dataSources.remove(active.current, true);
            if (originalClock.current) {
                viewer.clockTrackedDataSource = originalClock.current.tracked;
                Object.assign(viewer.clock, originalClock.current.clock);
            }
            viewer.scene.requestRender();
        }
        active.current = null;
        originalClock.current = null;
    };
    useEffect(() => () => { generation.current++; restore(); }, []);
    useEffect(() => onOverlay(Boolean(name)), [name]);
    useEffect(() => {
        const viewer = viewerRef.current?.cesiumElement;
        return viewer && animated ? viewer.clock.onTick.addEventListener((clock: Clock) => {
            const duration = JulianDate.secondsDifference(clock.stopTime, clock.startTime);
            setPosition(duration > 0 ? Math.round(Math.max(0, Math.min(1, JulianDate.secondsDifference(clock.currentTime, clock.startTime) / duration)) * 1000) : 0);
            setPlaying(clock.shouldAnimate);
        }) : undefined;
    }, [animated, name]);
    /** Load a file and fly to it; `stay` keeps the camera when only the aircraft of the current log changes. */
    const load = async (file: Source, chosen = drone, stay = false) => {
        const viewer = viewerRef.current?.cesiumElement;
        const request = ++generation.current;
        setError("");
        setBusy(true);
        if (panel.current) panel.current.open = true;
        try {
            if (!viewer || viewer.isDestroyed()) throw new Error("The globe is unavailable; retry after it loads.");
            if (file.size > maxBytes) throw new Error("Choose a CZML or GPX file of at most 2 MiB.");
            const text = await file.text();
            let converted: { gpx: string; czml: string; list: RuntimeModel[] } | null = null;
            if (isGpx(file.name)) {
                const tracks = gpxTracks(text);
                const list = await models().list();
                if (list instanceof Error) throw list;
                const model = list.find((item) => item.id === chosen) ?? list.find((item) => item.id === defaultDrone) ?? list[0];
                if (!model) throw new Error("No catalog drone is staged for flight logs.");
                chosen = model.id;
                converted = { gpx: text, czml: JSON.stringify(tracksToCzml(tracks, { reference: `acorn:${model.id}`, label: model.label }, file.name), null, 2), list };
            }
            const packets = await parsePackets(converted?.czml ?? text);
            const source = await CzmlDataSource.load(packets);
            if (request === generation.current && !viewer.isDestroyed()) {
                const clock = viewer.clock;
                if (!originalClock.current) originalClock.current = { tracked: viewer.clockTrackedDataSource, clock: {
                    clockRange: clock.clockRange, clockStep: clock.clockStep, currentTime: clock.currentTime.clone(),
                    multiplier: clock.multiplier, shouldAnimate: clock.shouldAnimate, startTime: clock.startTime.clone(), stopTime: clock.stopTime.clone(),
                } };
                await viewer.dataSources.add(source);
                if (request === generation.current && !viewer.isDestroyed()) {
                    if (active.current) viewer.dataSources.remove(active.current, true);
                    active.current = source;
                    if (originalClock.current) {
                        viewer.clockTrackedDataSource = source.clock ? source : originalClock.current.tracked;
                        if (!source.clock) Object.assign(viewer.clock, originalClock.current.clock);
                    }
                    viewer.clock.shouldAnimate = false;
                    setPlaying(false); setPosition(0); setAnimated(Boolean(source.clock));
                    setName(file.name); setNames(source.entities.values.map((entity) => entity.name || entity.id));
                    setFlight(converted && { name: file.name, gpx: converted.gpx, czml: converted.czml });
                    if (converted) { setDrones(converted.list); setDrone(chosen); }
                    if (!stay) flyToOverlay(viewer, source);
                    viewer.scene.requestRender();
                } else if (!viewer.isDestroyed()) viewer.dataSources.remove(source, true);
            } else source.entities.removeAll();
        } catch (cause) {
            if (request === generation.current) setError(cause instanceof Error ? cause.message : "Cannot load this file. The previous overlay is unchanged.");
        } finally {
            if (request === generation.current) setBusy(false);
        }
    };
    // The globe's drop listener is registered once, so it reaches the current render's `load`, and its drone, through this.
    const latestLoad = useRef(load);
    useEffect(() => { latestLoad.current = load; });
    useEffect(() => {
        const host = document.getElementById("geospatial-map");
        const over = (event: DragEvent) => { event.preventDefault(); event.stopPropagation(); };
        const drop = (event: DragEvent) => {
            over(event);
            const files = event.dataTransfer?.files;
            if (files?.length === 1 && files[0]) void latestLoad.current(files[0]);
            else setError("Drop one CZML or GPX file at a time.");
        };
        host?.addEventListener("dragover", over);
        host?.addEventListener("drop", drop);
        return () => { host?.removeEventListener("dragover", over); host?.removeEventListener("drop", drop); };
    }, []);
    return <details ref={panel} className="map-layer-widget map-czml" onKeyDown={(event) => {
        if (event.key === "Escape") { event.currentTarget.open = false; event.currentTarget.querySelector("summary")?.focus(); }
    }} onDragOver={(event) => { event.preventDefault(); event.stopPropagation(); }} onDrop={(event) => {
        event.preventDefault(); event.stopPropagation();
        if (event.dataTransfer.files.length !== 1) setError("Drop one CZML or GPX file at a time.");
        else if (event.dataTransfer.files[0]) { event.currentTarget.open = true; void load(event.dataTransfer.files[0]); }
    }}>
        <summary title="Load CZML" aria-label="Load CZML"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M14 2v6h6M12 18v-7m-3 3 3-3 3 3"/></svg></summary>
        <div className="map-layer-panel map-czml-panel">
        <strong>Load CZML</strong>
        <p>Drop one CZML or GPX file here, or choose a file. Up to 2 MiB / 1,000 packets. Local geometry, and catalog drones as <code>acorn:</code> model references. A GPX flight log needs a time on every track point (at most 10,000).</p>
        <label>Choose CZML or GPX<input ref={picker} type="file" accept=".czml,.json,.gpx,application/json,application/gpx+xml" disabled={busy} onChange={(event) => {
            const file = event.target.files?.[0]; if (file) void load(file); event.target.value = "";
        }} /></label>
        {busy && <p role="status">Loading overlay…</p>}
        {error && <p role="alert">{error}</p>}
        {name && <><p role="status">{name} · {names.length} entities</p>
            {flight && <><label>Aircraft<select aria-label="Aircraft" value={drone} disabled={busy} onChange={(event) => {
                const gpx = flight.gpx;
                void load({ name: flight.name, size: gpx.length, text: async () => gpx }, event.target.value, true);
            }}>{drones.map((model) => <option key={model.id} value={model.id}>{model.label}</option>)}</select></label>
            <button type="button" onClick={() => {
                const link = document.createElement("a");
                link.href = URL.createObjectURL(new Blob([flight.czml], { type: "application/json" }));
                link.download = flight.name.replace(/\.gpx$/i, ".czml");
                link.click();
                setTimeout(() => URL.revokeObjectURL(link.href), 0);
            }}>Download CZML</button></>}
            <details><summary>Entities</summary><ul>{names.map((value, index) => <li key={index}>{value}</li>)}</ul></details>
            {animated && <><button type="button" onClick={() => {
                const viewer = viewerRef.current?.cesiumElement;
                if (viewer) { viewer.clock.shouldAnimate = !viewer.clock.shouldAnimate; setPlaying(viewer.clock.shouldAnimate); viewer.scene.requestRender(); }
            }}>{playing ? "Pause" : "Play"}</button><label>Timeline<input type="range" min={0} max={1000} value={position} onChange={(event) => {
                const viewer = viewerRef.current?.cesiumElement;
                if (viewer) { const progress = Number(event.target.value); const clock = viewer.clock;
                    clock.currentTime = JulianDate.addSeconds(clock.startTime, JulianDate.secondsDifference(clock.stopTime, clock.startTime) * progress / 1000, new JulianDate());
                    setPosition(progress); viewer.scene.requestRender();
                }
            }} /></label></>}
        </>}
        {(name || busy) && <button type="button" onClick={() => {
            generation.current++; restore(); setName(""); setNames([]); setFlight(null); setBusy(false); setError(""); setAnimated(false); setPlaying(false); setPosition(0);
            requestAnimationFrame(() => picker.current?.focus());
        }}>Clear overlay</button>}
        </div>
    </details>;
}
