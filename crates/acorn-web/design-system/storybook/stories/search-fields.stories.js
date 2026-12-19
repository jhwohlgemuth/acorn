import { metadata } from "../story.js";

export default { title: "Controls/Search fields", ...metadata("search-fields") };

export const AllStates = {};
export const Default = { args: { specimen: "search-fields-default" } };
export const PressedToggles = { args: { specimen: "search-fields-pressed" } };
export const Compact = { args: { specimen: "search-fields-compact" } };
export const Disabled = { args: { specimen: "search-fields-disabled" } };
export const InvalidRegex = { args: { specimen: "search-fields-invalid" } };
export const EditorFindAndReplace = { args: { specimen: "search-fields-editor-find" } };
export const DisabledControls = { args: { disableControls: true } };
