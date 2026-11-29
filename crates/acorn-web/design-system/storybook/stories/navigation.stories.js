import { metadata } from "../story.js";

export default { title: "Navigation/Navigation and tabs", ...metadata("navigation") };

export const AllStates = {};
export const Active = { args: { specimen: "navigation-active" } };
export const Link = { args: { specimen: "navigation-link" } };
export const Settings = { args: { specimen: "navigation-settings" } };
export const TabSelected = { args: { specimen: "navigation-tab-selected" } };
export const Tab = { args: { specimen: "navigation-tab" } };
