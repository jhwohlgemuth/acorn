import { metadata } from "../story.js";

export default { title: "Workspace/File tree", ...metadata("workspace-tree") };

export const AllStates = {};
export const Folder = { args: { specimen: "workspace-tree-folder" } };
export const File = { args: { specimen: "workspace-tree-file" } };
export const RenameAndDelete = { args: { specimen: "workspace-tree-actions" } };
export const Empty = { args: { specimen: "workspace-tree-empty" } };
export const DisabledControls = { args: { disableControls: true } };
export const LongContent = { args: { specimen: "workspace-tree-file", text: "A long research activity name to inspect wrapping at narrow viewport sizes" } };
