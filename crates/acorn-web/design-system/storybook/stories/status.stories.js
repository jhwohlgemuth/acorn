import { metadata } from "../story.js";

export default { title: "Feedback/Status and alerts", ...metadata("status") };

export const AllStates = {};
export const Saved = { args: { specimen: "status-saved" } };
export const Invalid = { args: { specimen: "status-invalid" } };
export const Badge = { args: { specimen: "status-badge" } };
export const Error = { args: { specimen: "status-error" } };
export const Busy = { args: { specimen: "status-busy" } };
export const DisabledControls = { args: { disableControls: true } };
export const LongContent = { args: { specimen: "status-busy", text: "A long research activity name to inspect wrapping at narrow viewport sizes" } };
