import { metadata } from "../story.js";

export default { title: "Workspace/Results and charts", ...metadata("results") };

export const AllStates = {};
export const Status = { args: { specimen: "results-status" } };
export const Chart = { args: { specimen: "results-chart" } };
export const Identifiers = { args: { specimen: "results-identifiers" } };
export const Lookup = { args: { specimen: "results-lookup" } };
export const Empty = { args: { specimen: "results-empty" } };
