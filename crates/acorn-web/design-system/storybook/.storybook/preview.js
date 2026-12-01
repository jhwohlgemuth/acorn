import { themeIds } from "../../../assets/generated/themes/registry.mjs";
import "../../../assets/app.css";
import "../../../geospatial/src/map.css";
import "../../catalog.css";
import "../preview.css";

export default {
    tags: ["autodocs"],
    globalTypes: {
        appearance: {
            description: "Production component theme",
            toolbar: { title: "Appearance", icon: "paintbrush", dynamicTitle: true, items: themeIds },
        },
        motion: {
            description: "Pause specimen animations for inspection",
            toolbar: { title: "Motion", icon: "play", dynamicTitle: true, items: ["paused", "animated"] },
        },
    },
    initialGlobals: { appearance: "dark", motion: "animated" },
    parameters: {
        a11y: { context: ".story-preview", test: "todo" },
        controls: { expanded: true, sort: "alpha" },
        layout: "fullscreen",
        options: { storySort: { order: ["Foundations", "Controls", "Feedback", "Containers", "Navigation", "Overlays", "Data", "Workspace", "Patterns", "Agent"] } },
        viewport: {
            options: {
                mobile: { name: "Mobile · 390px", styles: { width: "390px", height: "844px" } },
                tablet: { name: "Tablet · 768px", styles: { width: "768px", height: "1024px" } },
                desktop: { name: "Desktop · 1280px", styles: { width: "1280px", height: "900px" } },
            },
        },
    },
};
