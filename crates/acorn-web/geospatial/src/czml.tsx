import { CzmlDataSource, JulianDate, type Clock, type DataSource, type Viewer } from "cesium";
import { useEffect, useRef, useState, type RefObject } from "react";
import type { CesiumComponentRef } from "resium";

const maxBytes = 2 * 1024 * 1024;
const maxPackets = 1000;
const resourceKeys = new Set(["billboard", "gltf", "href", "image", "model", "uri", "url"]);
type SavedClock = Pick<Clock, "clockRange" | "clockStep" | "currentTime" | "multiplier" | "shouldAnimate" | "startTime" | "stopTime">;

function parsePackets(text: string): Record<string, unknown>[] {
    const packets: unknown = JSON.parse(text);
    if (!Array.isArray(packets) || packets.length < 1 || packets.length > maxPackets) throw new Error("Choose 1–1,000 CZML packets.");
    const ids = new Set<string>();
    for (const packet of packets) {
        if (!packet || typeof packet !== "object" || Array.isArray(packet) || typeof packet.id !== "string" || !packet.id.trim() || ids.has(packet.id)) {
            throw new Error("Every packet needs a unique, nonempty id.");
        }
        ids.add(packet.id);
    }
    if (packets[0].id !== "document" || packets[0].version !== "1.0") throw new Error("The first packet must be a CZML 1.0 document.");
    const pending: { value: unknown; depth: number }[] = [{ value: packets, depth: 0 }];
    let count = 0;
    while (pending.length) {
        const item = pending.pop();
        if (!item) break;
        if (++count > 100000 || item.depth > 32) throw new Error("CZML exceeds the supported structure limit.");
        if (typeof item.value === "string" && /^(?:[a-z][a-z\d+.-]*:|\/\/)/i.test(item.value.trim())) {
            throw new Error("External resources and URI values are not supported in local overlays.");
        }
        if (item.value && typeof item.value === "object") {
            for (const [key, value] of Object.entries(item.value)) {
                if (resourceKeys.has(key.toLowerCase())) throw new Error("Use local positions and geometry; images, billboards, models and external resources are not supported.");
                pending.push({ value, depth: item.depth + 1 });
            }
        }
    }
    return packets;
}

export function LocalCzml({ viewerRef }: { viewerRef: RefObject<CesiumComponentRef<Viewer> | null> }) {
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
    useEffect(() => {
        const viewer = viewerRef.current?.cesiumElement;
        return viewer && animated ? viewer.clock.onTick.addEventListener((clock: Clock) => {
            const duration = JulianDate.secondsDifference(clock.stopTime, clock.startTime);
            setPosition(duration > 0 ? Math.round(Math.max(0, Math.min(1, JulianDate.secondsDifference(clock.currentTime, clock.startTime) / duration)) * 1000) : 0);
            setPlaying(clock.shouldAnimate);
        }) : undefined;
    }, [animated, name]);
    const load = async (file: File) => {
        const viewer = viewerRef.current?.cesiumElement;
        const request = ++generation.current;
        setError("");
        setBusy(true);
        if (panel.current) panel.current.open = true;
        try {
            if (!viewer || viewer.isDestroyed()) throw new Error("The globe is unavailable; retry after it loads.");
            if (file.size > maxBytes) throw new Error("Choose a CZML file of at most 2 MiB.");
            const packets = parsePackets(await file.text());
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
                    viewer.scene.requestRender();
                } else if (!viewer.isDestroyed()) viewer.dataSources.remove(source, true);
            } else source.entities.removeAll();
        } catch (cause) {
            if (request === generation.current) setError(cause instanceof Error ? cause.message : "Cannot load this CZML file. The previous overlay is unchanged.");
        } finally {
            if (request === generation.current) setBusy(false);
        }
    };
    useEffect(() => {
        const host = document.getElementById("geospatial-map");
        const over = (event: DragEvent) => { event.preventDefault(); event.stopPropagation(); };
        const drop = (event: DragEvent) => {
            over(event);
            const files = event.dataTransfer?.files;
            if (files?.length === 1 && files[0]) void load(files[0]);
            else setError("Drop one CZML file at a time.");
        };
        host?.addEventListener("dragover", over);
        host?.addEventListener("drop", drop);
        return () => { host?.removeEventListener("dragover", over); host?.removeEventListener("drop", drop); };
    }, []);
    return <details ref={panel} className="map-layer-widget map-czml" onKeyDown={(event) => {
        if (event.key === "Escape") { event.currentTarget.open = false; event.currentTarget.querySelector("summary")?.focus(); }
    }} onDragOver={(event) => { event.preventDefault(); event.stopPropagation(); }} onDrop={(event) => {
        event.preventDefault(); event.stopPropagation();
        if (event.dataTransfer.files.length !== 1) setError("Drop one CZML file at a time.");
        else if (event.dataTransfer.files[0]) { event.currentTarget.open = true; void load(event.dataTransfer.files[0]); }
    }}>
        <summary title="Load CZML" aria-label="Load CZML"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M14 2v6h6M12 18v-7m-3 3 3-3 3 3"/></svg></summary>
        <div className="map-layer-panel map-czml-panel">
        <strong>Load CZML</strong>
        <p>Drop one CZML file here, or choose a file. Up to 2 MiB / 1,000 packets. Local geometry only.</p>
        <label>Choose CZML<input ref={picker} type="file" accept=".czml,.json,application/json" disabled={busy} onChange={(event) => {
            const file = event.target.files?.[0]; if (file) void load(file); event.target.value = "";
        }} /></label>
        {busy && <p role="status">Loading overlay…</p>}
        {error && <p role="alert">{error}</p>}
        {name && <><p role="status">{name} · {names.length} entities</p>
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
            generation.current++; restore(); setName(""); setNames([]); setBusy(false); setError(""); setAnimated(false); setPlaying(false); setPosition(0);
            requestAnimationFrame(() => picker.current?.focus());
        }}>Clear overlay</button>}
        </div>
    </details>;
}
