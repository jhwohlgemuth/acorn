import { metadata } from "../story.js";

export default { title: "Containers/Details drawer", ...metadata("drawer") };

export const AllStates = {};
export const Shell = { args: { specimen: "drawer-shell" } };
export const Close = { args: { specimen: "drawer-close" } };
export const RecordActions = { args: { specimen: "drawer-tools" } };
export const NarrowTable = { args: { specimen: "drawer-table" } };
export const TableWithRoom = { args: { specimen: "drawer-table-wide" } };
export const AspectProfile = { args: { specimen: "drawer-aspect" } };
export const AspectQuarterExplained = { args: { specimen: "drawer-aspect-marked" } };
export const RelatedItems = { args: { specimen: "drawer-related" } };
export const Assets = { args: { specimen: "drawer-assets" } };
export const FileActions = { args: { specimen: "drawer-footer" } };
export const Empty = { args: { specimen: "drawer-empty" } };
export const Error = { args: { specimen: "drawer-error" } };
export const DisabledControls = { args: { disableControls: true } };
