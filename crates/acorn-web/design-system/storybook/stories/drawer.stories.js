import { metadata } from "../story.js";

export default { title: "Containers/Details drawer", ...metadata("drawer") };

export const AllStates = {};
export const Shell = { args: { specimen: "drawer-shell" } };
export const Close = { args: { specimen: "drawer-close" } };
export const Empty = { args: { specimen: "drawer-empty" } };
export const Error = { args: { specimen: "drawer-error" } };
export const DisabledControls = { args: { disableControls: true } };
