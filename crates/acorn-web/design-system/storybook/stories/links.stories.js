import { metadata } from "../story.js";

export default { title: "Controls/Links", ...metadata("links") };

export const AllStates = {};
export const Inline = { args: { specimen: "links-inline" } };
export const Navigation = { args: { specimen: "links-navigation" } };
export const Active = { args: { specimen: "links-active" } };
