import { metadata } from "../story.js";

export default { title: "Workspace/Editor diagnostics", ...metadata("editor") };

export const AllStates = {};
export const Code = { args: { specimen: "editor-code" } };
export const Controls = {
    args: { specimen: "editor-controls" },
    parameters: { docs: { description: { story: "Production in-page control bar: editing, font size and window icon buttons, then a row each for issue navigation and fix navigation. Accept and Decline belong to the fix shown." } } },
};
export const MobileControls = {
    args: { specimen: "editor-controls" },
    globals: { viewport: { value: "mobile", isRotated: false } },
    parameters: { docs: { description: { story: "At 390px every icon button shares one scrolling row with a fade at the overflowing edge, and issue and fix navigation take their own rows with the current message in the color of its mark. Accept and Decline take a second line." } } },
};
export const NewTabControls = {
    args: { specimen: "editor-controls-new-tab" },
    parameters: { docs: { description: { story: "The editor opened in its own tab: document title, the full-screen toggle fixed on, and Run and Save." } } },
};
export const MobileNewTabControls = {
    args: { specimen: "editor-controls-new-tab" },
    globals: { viewport: { value: "mobile", isRotated: false } },
    parameters: { docs: { description: { story: "At 390px in a new tab, Run and Save sit at the right of the first row, the icon buttons fill one scrolling second row with Copy at its end, and issue and fix navigation follow on their own rows." } } },
};
export const Error = { args: { specimen: "editor-error" } };
export const Warning = { args: { specimen: "editor-warning" } };
export const Suggestion = { args: { specimen: "editor-suggestion" } };
export const Empty = { args: { specimen: "editor-empty" } };
