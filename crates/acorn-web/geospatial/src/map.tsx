import { Cartesian3, Color, createOsmBuildingsAsync, EllipsoidTerrainProvider, GeographicTilingScheme, ImageryLayer, Ion, OpenStreetMapImageryProvider, SceneMode, Terrain, UrlTemplateImageryProvider, Viewer as CesiumViewer } from "cesium";
import { Component, useEffect, useMemo, useRef, useState } from "react";
import { type CesiumComponentRef, Entity, Scene, Viewer } from "resium";
import type { State } from "./bridge";
import { LocalCzml } from "./czml";
import { Checkbox } from "./components/ui/checkbox";
import { RadioGroup, RadioGroupItem } from "./components/ui/radio-group";
import { configureHome, configureNavigation, fitTilt, focusLocation, ornlLandmarkOrientation, ornlLandmarkPosition } from "./home";

const layers = [
    { id: "black-marble", label: "Black Marble", detail: "Offline · NASA night imagery" },
    { id: "natural-earth", label: "Natural Earth II", detail: "Offline · physical map" },
    { id: "blue-marble", label: "NASA Blue Marble", detail: "Online · NASA GIBS" },
    { id: "openstreetmap", label: "OpenStreetMap", detail: "Online · roads and labels" },
] as const;
type LayerId = typeof layers[number]["id"];
export class MapBoundary extends Component<{ children: React.ReactNode; onError: (message: string) => void }, { failed: boolean }> {
    state = { failed: false };
    static getDerivedStateFromError() { return { failed: true }; }
    componentDidCatch() { this.props.onError("The map is unavailable. All organization locations remain in the table."); }
    render() { return this.state.failed ? null : this.props.children; }
}
function createImagery(id: LayerId, base: string, onError: (message: string) => void) {
    const provider = id === "black-marble" ? new UrlTemplateImageryProvider({
        url: new URL("Assets/Textures/BlackMarble/", base).href + "{z}/{y}/{x}.png",
        maximumLevel: 3,
        credit: "NASA Earth Observatory / NOAA NGDC · Black Marble (2016), NASA GIBS",
    }) : id === "natural-earth" ? new UrlTemplateImageryProvider({
        url: new URL("Assets/Textures/NaturalEarthII/", base).href + "{z}/{x}/{reverseY}.jpg",
        tilingScheme: new GeographicTilingScheme(),
        maximumLevel: 2,
        credit: "Natural Earth II",
    }) : id === "blue-marble" ? new UrlTemplateImageryProvider({
        url: "https://gibs.earthdata.nasa.gov/wmts/epsg3857/best/BlueMarble_NextGeneration/default/GoogleMapsCompatible_Level8/{z}/{y}/{x}.jpeg",
        maximumLevel: 8,
        credit: "NASA Global Imagery Browse Services (GIBS)",
    }) : new OpenStreetMapImageryProvider({
        url: "https://tile.openstreetmap.org/",
        credit: "© OpenStreetMap contributors",
    });
    const layer = new ImageryLayer(provider);
    layer.errorEvent.addEventListener(() => onError(`${layers.find((item) => item.id === id)?.label ?? "Map"} imagery could not load. Choose another layer or use the organization table.`));
    return layer;
}
/** Window helper from `effects.js` that falls back to filling the window where element fullscreen is unavailable. */
type Fullscreen = { active(element: Element | null): boolean; toggle(element: Element | null): void };
const fullscreen = () => (window as unknown as { acornFullscreen?: Fullscreen }).acornFullscreen;
/** Fullscreen toggle in Cesium's button slot; Cesium's own button stays disabled on iPhone and older iPadOS. */
function FullscreenButton() {
    const map = () => document.getElementById("geospatial-map");
    const [active, setActive] = useState(false);
    useEffect(() => {
        const sync = () => setActive(fullscreen()?.active(map()) ?? false);
        document.addEventListener("acorn-fullscreenchange", sync);
        return () => document.removeEventListener("acorn-fullscreenchange", sync);
    }, []);
    const label = active ? "Exit full screen" : "Full screen";
    return <div className="cesium-viewer-fullscreenContainer"><button type="button" className="cesium-button cesium-fullscreenButton" title={label} aria-label={label} aria-pressed={active} onClick={() => fullscreen()?.toggle(map())}>
        <svg viewBox="0 0 24 24" aria-hidden="true">{active ? <path d="M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5" /> : <path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" />}</svg>
    </button></div>;
}
export function MapView({ state, base, select, error }: { state: State; base: string; select: (id: string) => void; error: (message: string) => void }) {
    const [layerId, setLayerId] = useState<LayerId>("natural-earth");
    const [ionToken, setIonToken] = useState("");
    const [ionEnabled, setIonEnabled] = useState(false);
    const [buildingsEnabled, setBuildingsEnabled] = useState(false);
    const viewerRef = useRef<CesiumComponentRef<CesiumViewer>>(null);
    const imagery = useMemo(() => createImagery(layerId, base, error), [base, layerId]);
    const terrain = useMemo(() => new EllipsoidTerrainProvider(), []);
    const ionTerrain = useMemo(() => {
        if (!ionEnabled) return undefined;
        Ion.defaultAccessToken = ionToken.trim();
        const value = Terrain.fromWorldTerrain({ requestVertexNormals: true, requestWaterMask: true });
        value.errorEvent.addEventListener(() => error("Cesium World Terrain could not load. Check the ion token or disable terrain."));
        return value;
    }, [ionEnabled, ionToken]);
    useEffect(() => {
        if (!buildingsEnabled || !viewerRef.current?.cesiumElement) return;
        Ion.defaultAccessToken = ionToken.trim();
        const viewer = viewerRef.current.cesiumElement;
        let cancelled = false;
        let buildings: Awaited<ReturnType<typeof createOsmBuildingsAsync>> | undefined;
        createOsmBuildingsAsync().then((tileset) => {
            if (cancelled) tileset.destroy();
            else buildings = viewer.scene.primitives.add(tileset);
        }).catch(() => error("Cesium OSM Buildings could not load. Check the ion token or disable buildings."));
        return () => {
            cancelled = true;
            if (buildings && !buildings.isDestroyed()) viewer.scene.primitives.remove(buildings);
        };
    }, [buildingsEnabled, ionToken]);
    // After entering or leaving fullscreen, resize at once and keep the taller frame on the map.
    useEffect(() => {
        const refit = () => requestAnimationFrame(() => {
            const viewer = viewerRef.current?.cesiumElement;
            if (viewer && !viewer.isDestroyed()) { viewer.resize(); fitTilt(viewer); }
        });
        document.addEventListener("acorn-fullscreenchange", refit);
        return () => document.removeEventListener("acorn-fullscreenchange", refit);
    }, []);
    const chosen = state.markers.find((marker) => marker.id === state.selected)?.location;
    useEffect(() => {
        const viewer = viewerRef.current && viewerRef.current.cesiumElement;
        if (viewer && chosen) focusLocation(viewer, chosen);
    }, [state.selected, chosen && chosen.latitude, chosen && chosen.longitude]);
    const selectedLayer = layers.find((layer) => layer.id === layerId) ?? layers[0];
    return <><LocalCzml viewerRef={viewerRef} /><Viewer ref={viewerRef} full extend={[configureHome, configureNavigation]} animation={false} timeline={false} baseLayer={imagery} terrain={ionTerrain} terrainProvider={ionTerrain ? undefined : terrain}
        baseLayerPicker={false} geocoder={false} homeButton={true} sceneMode={SceneMode.COLUMBUS_VIEW} sceneModePicker={true} navigationHelpButton={false}
        infoBox={false} selectionIndicator={true} fullscreenButton={false} requestRenderMode={true}
        onSelectedEntityChange={(entity) => { if (entity && viewerRef.current?.cesiumElement?.entities.contains(entity)) select(entity.id); }}
        >
        <Scene onRenderError={() => error("WebGL rendering stopped. Use the organization table.")} />
        <Entity id="ornl-landmark" name="Oak Ridge National Laboratory (ORNL)"
            position={ornlLandmarkPosition}
            orientation={ornlLandmarkOrientation}
            model={{ uri: new URL("Assets/Models/ornl-marker.glb", base).href, minimumPixelSize: 64, scale: 1000, silhouetteColor: Color.WHITE, silhouetteSize: 1 }} />
        {state.markers.filter((marker) => marker.location).map((marker) => <Entity key={marker.id} id={marker.id}
            name={marker.project_ids.length ? `${marker.name} · ${marker.project_ids.length} ${marker.project_ids.length === 1 ? "project" : "projects"}` : marker.name}
            properties={{ ror: marker.id, country: marker.location!.country, latitude: marker.location!.latitude, longitude: marker.location!.longitude, references: marker.references, projectCount: marker.project_ids.length }}
            position={Cartesian3.fromDegrees(marker.location!.longitude, marker.location!.latitude)}
            point={{ pixelSize: marker.id === state.selected ? 15 : Math.min(12, 8 + marker.project_ids.length), color: Color.fromCssColorString(marker.project_ids.length > 1 ? "#f0b84b" : "#39ab68"), outlineColor: Color.WHITE, outlineWidth: 2 }} />)}
    </Viewer>
    <FullscreenButton />
    <p className="map-landmark-credit">ORNL landmark · Visitor Center location. Pin geometry: ACORN (MIT); ORNL oak-leaf artwork belongs to ORNL.</p>
    {state.markers.some((marker) => marker.location) && <div className="map-project-legend" aria-label="Map marker legend">
        <span><i className="map-marker-single" aria-hidden="true" />One project or added location</span>
        <span><i className="map-marker-shared" aria-hidden="true" />Shared by projects</span>
    </div>}
    <details className="map-layer-widget">
        <summary title={`Map layers: ${selectedLayer.label}`} aria-label={`Map layers: ${selectedLayer.label}`}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m12 3 9 5-9 5-9-5 9-5Z"/><path d="m3 12 9 5 9-5M3 16l9 5 9-5"/></svg></summary>
        <div className="map-layer-panel">
            <strong>{selectedLayer.label}</strong>
            <fieldset className="map-basemap"><legend>Basemap</legend><RadioGroup value={layerId} onValueChange={(id) => { const chosen = layers.find((layer) => layer.id === id); if (chosen) setLayerId(chosen.id); }}
                onKeyDown={(event) => {
                    const step = event.key === "ArrowDown" || event.key === "ArrowRight" ? 1 : event.key === "ArrowUp" || event.key === "ArrowLeft" ? -1 : 0;
                    const index = layers.findIndex((layer) => layer.id === (event.target as HTMLElement).dataset.layerId);
                    if (step && index >= 0) setLayerId(layers[(index + step + layers.length) % layers.length].id);
                }} aria-label="Basemap layers">
                {layers.map((layer) => <label className={layer.id === layerId ? "map-basemap-option selected" : "map-basemap-option"} key={layer.id}>
                    <RadioGroupItem value={layer.id} data-layer-id={layer.id} aria-label={layer.label} />
                    <span><strong>{layer.label}</strong><small>{layer.detail}</small></span>
                </label>)}
            </RadioGroup></fieldset>
            <details className="map-ion-options">
                <summary>3D layers <span>Cesium ion</span></summary>
                <div>
                    <label className="map-token"><span>Token</span><input type="password" value={ionToken} autoComplete="off" onChange={(event) => { setIonToken(event.target.value); setIonEnabled(false); setBuildingsEnabled(false); }} placeholder="This tab only" /></label>
                    <label><Checkbox checked={ionEnabled} disabled={!ionToken.trim()} onCheckedChange={(checked) => setIonEnabled(checked === true)} /><span>World Terrain</span></label>
                    <label><Checkbox checked={buildingsEnabled} disabled={!ionToken.trim()} onCheckedChange={(checked) => setBuildingsEnabled(checked === true)} /><span>OSM Buildings</span></label>
                    <small>Online · Cesium ion plan applies</small>
                </div>
            </details>
        </div>
    </details></>;
}
