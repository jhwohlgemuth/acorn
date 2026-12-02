import { metadata } from "../story.js";

export default { title: "Controls/Buttons", ...metadata("buttons") };

export const AllStates = {};
export const Default = { args: { specimen: "buttons-default" } };
export const Primary = { args: { specimen: "buttons-primary" } };
export const Danger = { args: { specimen: "buttons-danger" } };
export const Disabled = { args: { specimen: "buttons-disabled" } };
export const PrimaryDisabled = { args: { specimen: "buttons-primary-disabled" } };
export const DisabledControls = { args: { disableControls: true } };
export const LongContent = { args: { specimen: "buttons-primary", text: "A long research activity name to inspect wrapping at narrow viewport sizes" } };
