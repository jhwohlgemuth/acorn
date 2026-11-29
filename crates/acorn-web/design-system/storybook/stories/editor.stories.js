import { metadata } from "../story.js";

export default { title: "Workspace/Editor diagnostics", ...metadata("editor") };

export const AllStates = {};
export const Code = { args: { specimen: "editor-code" } };
export const Error = { args: { specimen: "editor-error" } };
export const Warning = { args: { specimen: "editor-warning" } };
export const Suggestion = { args: { specimen: "editor-suggestion" } };
export const Empty = { args: { specimen: "editor-empty" } };
