import { expect, userEvent } from "storybook/test";
import { metadata } from "../story.js";

const base = metadata("fields");

async function play(context) {
    await base.play(context);
    const { canvasElement, step } = context;
    const stepper = canvasElement.querySelector(".integer-stepper");
    if (stepper && !stepper.querySelector("input").disabled) {
        await step("Stepper buttons change the value within its bounds", async () => {
            const input = stepper.querySelector("input");
            const [decrease, increase] = stepper.querySelectorAll("button");
            const original = input.value;
            await userEvent.click(increase);
            await expect(input).toHaveValue(Number(original) + 1);
            await userEvent.click(decrease);
            await expect(input).toHaveValue(Number(original));
        });
    }
}

export default { title: "Controls/Fields", ...base, play };

export const AllStates = {};
export const Required = { args: { specimen: "fields-required" } };
export const Select = { args: { specimen: "fields-select" } };
export const Textarea = { args: { specimen: "fields-textarea" } };
export const Invalid = { args: { specimen: "fields-invalid" } };
export const Disabled = { args: { specimen: "fields-disabled" } };
export const NumberStepper = { args: { specimen: "fields-stepper" }, globals: { viewport: { value: "mobile", isRotated: false } }, parameters: { docs: { description: { story: "The stepper replaces the plain number input on coarse pointers and below 480px." } } } };
export const DisabledControls = { args: { disableControls: true } };
export const LongContent = { args: { specimen: "fields-required", text: "A long research activity name to inspect wrapping at narrow viewport sizes" } };
