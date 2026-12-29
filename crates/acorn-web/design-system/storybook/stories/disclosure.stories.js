import { metadata } from "../story.js";

export default { title: "Containers/Disclosure", ...metadata("disclosure") };

export const AllStates = {};
export const Closed = { args: { specimen: "disclosure-closed" } };
export const Open = { args: { specimen: "disclosure-open" } };
export const Settings = { args: { specimen: "disclosure-settings" } };
export const SectionHeaders = { args: { specimen: "disclosure-section-headers" } };
