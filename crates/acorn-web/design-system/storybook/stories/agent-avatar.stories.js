import { metadata } from "../story.js";

export default { title: "Agent/Oakley avatar", ...metadata("agent-avatar") };

export const AllStates = {};
export const Idle = { args: { specimen: "agent-avatar-idle" } };
export const Thinking = { args: { specimen: "agent-avatar-thinking" } };
export const Speaking = { args: { specimen: "agent-avatar-speaking" } };
export const Pixel = { args: { specimen: "agent-avatar-pixel" } };
export const LookChoice = { args: { specimen: "agent-avatar-look" } };
export const Favicon = { args: { specimen: "agent-avatar-favicon" } };
export const Launcher = { args: { specimen: "agent-avatar-launcher" } };
export const DisabledControls = { args: { disableControls: true } };
