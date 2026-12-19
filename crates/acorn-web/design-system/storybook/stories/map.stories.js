import { metadata } from "../story.js";

export default { title: "Workspace/Map controls", ...metadata("map") };

export const AllStates = {};
export const Shell = { args: { specimen: "map-shell" } };
export const SingleProject = { args: { specimen: "map-single-project" } };
export const SharedLocation = { args: { specimen: "map-shared-location" } };
export const Basemap = { args: { specimen: "map-basemap" } };
export const Attribution = { args: { specimen: "map-attribution" } };
export const Fallback = { args: { specimen: "map-fallback" } };
export const DisabledControls = { args: { disableControls: true } };
