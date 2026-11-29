import { metadata } from "../story.js";

export default { title: "Workspace/Workspace tree", ...metadata("workspace-tree") };

export const AllStates = {};
export const Folder = { args: { specimen: "workspace-tree-folder" } };
export const File = { args: { specimen: "workspace-tree-file" } };
export const Empty = { args: { specimen: "workspace-tree-empty" } };
