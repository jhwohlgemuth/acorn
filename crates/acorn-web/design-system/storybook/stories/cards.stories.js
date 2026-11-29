import { metadata } from "../story.js";

export default { title: "Containers/Cards", ...metadata("cards") };

export const AllStates = {};
export const Standard = { args: { specimen: "cards-standard" } };
export const Linked = { args: { specimen: "cards-linked" } };
export const Selected = { args: { specimen: "cards-selected" } };
