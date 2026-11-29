import { metadata } from "../story.js";

export default { title: "Workspace/Portfolio tiles and list", ...metadata("portfolio") };

export const AllStates = {};
export const Tile = { args: { specimen: "portfolio-tile" } };
export const List = { args: { specimen: "portfolio-list" } };
export const Empty = { args: { specimen: "portfolio-empty" } };
