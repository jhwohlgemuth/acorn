import { metadata } from "../story.js";

export default { title: "Controls/Fields", ...metadata("fields") };

export const AllStates = {};
export const Required = { args: { specimen: "fields-required" } };
export const Select = { args: { specimen: "fields-select" } };
export const Textarea = { args: { specimen: "fields-textarea" } };
export const Invalid = { args: { specimen: "fields-invalid" } };
export const Disabled = { args: { specimen: "fields-disabled" } };
export const DisabledControls = { args: { disableControls: true } };
export const LongContent = { args: { specimen: "fields-required", text: "A long research activity name to inspect wrapping at narrow viewport sizes" } };
