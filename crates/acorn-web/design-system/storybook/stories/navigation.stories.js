import { metadata } from "../story.js";

export default { title: "Navigation/Sidebar and tabs", ...metadata("navigation") };

export const AllStates = {};
export const Active = { args: { specimen: "navigation-active" } };
export const Link = { args: { specimen: "navigation-link" } };
export const Settings = { args: { specimen: "navigation-settings" } };
export const Tabs = { args: { specimen: "navigation-tabs" } };
export const DisabledControls = { args: { disableControls: true } };
