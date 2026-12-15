import { metadata } from "../story.js";

export default { title: "Workspace/Editor diagnostics", ...metadata("editor") };

export const AllStates = {};
export const Code = { args: { specimen: "editor-code" } };
export const Controls = {
    args: { specimen: "editor-controls" },
    parameters: { docs: { description: { story: "Production in-page control bar: editing, font size and window icon buttons with issue navigation." } } },
};
export const MobileControls = {
    args: { specimen: "editor-controls" },
    globals: { viewport: { value: "mobile", isRotated: false } },
    parameters: { docs: { description: { story: "At 390px every icon button shares one scrolling row with a fade at the overflowing edge, and issue navigation takes its own row with the current message in the severity color." } } },
};
export const NewTabControls = {
    args: { specimen: "editor-controls-new-tab" },
    parameters: { docs: { description: { story: "The editor opened in its own tab: document title, the full-screen toggle fixed on, and Run and Save." } } },
};
export const MobileNewTabControls = {
    args: { specimen: "editor-controls-new-tab" },
    globals: { viewport: { value: "mobile", isRotated: false } },
    parameters: { docs: { description: { story: "At 390px in a new tab, Run and Save sit at the right of the first row, the icon buttons fill one scrolling second row with Copy at its end, and issue navigation follows on its own row." } } },
};
export const Error = { args: { specimen: "editor-error" } };
export const Warning = { args: { specimen: "editor-warning" } };
export const Suggestion = { args: { specimen: "editor-suggestion" } };
export const Empty = { args: { specimen: "editor-empty" } };
